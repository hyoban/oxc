//! Ground-truth validation for the in-pass liveness collection.
//!
//! [`compute_dead_symbols`] re-derives the dead set with an INDEPENDENT
//! standalone walk of the settled tree — its own scope-depth tracking, its
//! own export/for-head state, the same shared gate predicates from the
//! parent module. [`super::propagate_collected`] asserts every flushed
//! in-pass set against it, so the whole test and conformance corpus diffs
//! the interleaved collection against ground truth. Deliberately a second
//! implementation: sharing traversal code with the hooks would make the
//! oracle blind to exactly the bugs it exists to catch.

use std::cell::Cell;

use oxc_allocator::{Allocator, BitSet, Vec as ArenaVec};
use oxc_ast::ast::*;
use oxc_ast_visit::{
    Visit,
    walk::{
        walk_class, walk_export_default_declaration, walk_export_named_declaration,
        walk_for_statement_init, walk_for_statement_left, walk_function, walk_variable_declarator,
    },
};
use oxc_ecmascript::BoundNames;
use oxc_semantic::Scoping;
use oxc_syntax::scope::{ScopeFlags, ScopeId};
use oxc_syntax::symbol::SymbolId;

use crate::{
    CompressOptions,
    peephole::{ClassRemovability, PeepholeOptimizations},
};

use super::{
    CANDIDATE_KINDS, LivenessCtx, analysis_enabled, init_fully_removable,
    is_unmodeled_annex_b_alias, propagate, symbol_is_script_global,
};

/// Compute the dead set with a standalone walk of a settled tree. Returns
/// `(dead, candidates)`; bits are `SymbolId::index()`.
///
/// Debug-only ground truth: the release pipeline never walks — collection
/// rides the Normalize and peephole traversals — but every
/// [`super::propagate_collected`] validates its dead set against this walk
/// of the post-flush tree, so the whole test corpus checks the in-pass
/// collection.
pub fn compute_dead_symbols<'a>(
    program: &Program<'a>,
    scoping: &Scoping,
    options: &CompressOptions,
    allocator: &'a Allocator,
) -> (BitSet<'a>, BitSet<'a>) {
    let empty = || (BitSet::new_in(0, allocator), BitSet::new_in(0, allocator));
    if !analysis_enabled(scoping, options) {
        return empty();
    }

    let symbols_len = scoping.symbols_len();
    let mut collector = Collector {
        ctx: LivenessCtx { scoping, options },
        is_script: program.source_type.is_script(),
        scope_depth: 0,
        for_init_depth: None,
        for_head_depth: None,
        in_export: false,
        enclosing_candidate: None,
        candidates: BitSet::new_in(symbols_len, allocator),
        live: BitSet::new_in(symbols_len, allocator),
        roots: ArenaVec::new_in(&allocator),
        edges: ArenaVec::new_in(&allocator),
    };
    collector.visit_program(program);

    let Collector { candidates, mut live, roots, mut edges, .. } = collector;
    if candidates.is_empty() {
        return empty();
    }

    let mut worklist = roots;
    propagate(&candidates, &mut live, &mut worklist, &mut edges);

    let mut dead = BitSet::new_in(symbols_len, allocator);
    for candidate in candidates.ones() {
        if !live.contains(candidate) {
            dead.set_bit(candidate);
        }
    }
    (dead, candidates)
}

struct Collector<'a, 'b> {
    ctx: LivenessCtx<'b>,
    is_script: bool,
    /// Scope nesting depth; 1 = the program (root) scope.
    scope_depth: usize,
    /// Depth at which a `ForStatementInit` subtree is being visited (the
    /// for's own scope is already entered). Its direct declarators' removal
    /// site runs one scope above; the exact-depth match leaves declarators
    /// nested deeper inside the init (function bodies) unadjusted.
    for_init_depth: Option<usize>,
    /// Depth at which a `ForStatementLeft` (for-in/of head) subtree is being
    /// visited. Head declarators have no removal site at all.
    for_head_depth: Option<usize>,
    /// The visited node is the `declaration` of an export statement (or a
    /// sibling declarator of one). Cleared for the declaration's subtree so
    /// declarations nested inside an exported function/class stay eligible.
    in_export: bool,
    /// Innermost candidate whose deferred region we are inside.
    enclosing_candidate: Option<SymbolId>,
    candidates: BitSet<'a>,
    /// Marked at record time for roots, during propagation for edge targets.
    live: BitSet<'a>,
    /// Deduplicated live-context references to candidate-kind symbols (plus
    /// force-rooted position-ineligible declarations); the propagation
    /// worklist.
    roots: ArenaVec<'a, SymbolId>,
    /// `(innermost enclosing candidate, referenced candidate-kind symbol)`.
    /// May contain duplicates (one entry per reference); propagation dedups
    /// via the `live` bitset.
    edges: ArenaVec<'a, (SymbolId, SymbolId)>,
}

impl Collector<'_, '_> {
    /// `keep_top_level_var_in_script_mode` mirror: script-mode statements
    /// whose removal site runs at the root scope are not removable. `depth`
    /// is the visitation depth of that removal site.
    fn scope_allows_removal(&self, depth: usize) -> bool {
        !(self.is_script && depth <= 1)
    }

    /// Mark a symbol live and enqueue it for propagation; deduplicated at
    /// record time via the `live` bitset. Used for references in live
    /// context and for force-rooted position-ineligible declarations.
    fn mark_live_root(&mut self, symbol_id: SymbolId) {
        if !self.live.contains(symbol_id.index()) {
            self.live.set_bit(symbol_id.index());
            self.roots.push(symbol_id);
        }
    }

    /// Shared visitor skeleton for the three declaration kinds: clear
    /// `in_export` for the subtree, track the innermost enclosing candidate
    /// across the walk, restore both.
    fn walk_declaration(&mut self, candidate: Option<SymbolId>, walk: impl FnOnce(&mut Self)) {
        let saved_export = std::mem::replace(&mut self.in_export, false);
        let saved_candidate = self.enclosing_candidate;
        if let Some(symbol_id) = candidate {
            self.candidates.set_bit(symbol_id.index());
            self.enclosing_candidate = Some(symbol_id);
        }
        walk(self);
        self.enclosing_candidate = saved_candidate;
        self.in_export = saved_export;
    }
}

impl<'a> Visit<'a> for Collector<'_, '_> {
    fn enter_scope(&mut self, _flags: ScopeFlags, _scope_id: &Cell<Option<ScopeId>>) {
        self.scope_depth += 1;
    }

    fn leave_scope(&mut self) {
        self.scope_depth -= 1;
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        if let Some(reference_id) = it.reference_id.get()
            && let Some(symbol_id) = self.ctx.scoping.get_reference(reference_id).symbol_id()
            && self.ctx.scoping.symbol_flags(symbol_id).intersects(CANDIDATE_KINDS)
        {
            match self.enclosing_candidate {
                None => self.mark_live_root(symbol_id),
                Some(from) => self.edges.push((from, symbol_id)),
            }
        }
    }

    fn visit_export_named_declaration(&mut self, it: &ExportNamedDeclaration<'a>) {
        let saved = std::mem::replace(&mut self.in_export, true);
        walk_export_named_declaration(self, it);
        self.in_export = saved;
    }

    fn visit_export_default_declaration(&mut self, it: &ExportDefaultDeclaration<'a>) {
        let saved = std::mem::replace(&mut self.in_export, true);
        walk_export_default_declaration(self, it);
        self.in_export = saved;
    }

    fn visit_for_statement_init(&mut self, it: &ForStatementInit<'a>) {
        let saved = self.for_init_depth.replace(self.scope_depth);
        walk_for_statement_init(self, it);
        self.for_init_depth = saved;
    }

    fn visit_for_statement_left(&mut self, it: &ForStatementLeft<'a>) {
        let saved = self.for_head_depth.replace(self.scope_depth);
        walk_for_statement_left(self, it);
        self.for_head_depth = saved;
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        let mut candidate = None;
        if it.is_declaration()
            && let Some(symbol_id) = it.id.as_ref().and_then(|id| id.symbol_id.get())
        {
            if self.in_export
                || !self.scope_allows_removal(self.scope_depth)
                || symbol_is_script_global(self.ctx.scoping, self.is_script, symbol_id)
                || is_unmodeled_annex_b_alias(self.ctx.scoping, it, symbol_id)
            {
                self.mark_live_root(symbol_id);
            } else {
                candidate = Some(symbol_id);
            }
        }
        self.walk_declaration(candidate, |v| walk_function(v, it, flags));
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        let mut candidate = None;
        if it.is_declaration()
            && let Some(symbol_id) = it.id.as_ref().and_then(|id| id.symbol_id.get())
        {
            if self.in_export
                || !self.scope_allows_removal(self.scope_depth)
                || symbol_is_script_global(self.ctx.scoping, self.is_script, symbol_id)
            {
                self.mark_live_root(symbol_id);
            } else if matches!(
                PeepholeOptimizations::classify_class_removability(it, &self.ctx, self.ctx.scoping),
                ClassRemovability::RemovesClean
            ) {
                // Shape failures (`Keep` / `Extracts`) do NOT force-root:
                // the class survives whole, or its extraction's references
                // were never deferred (non-candidates attribute outward).
                candidate = Some(symbol_id);
            }
        }
        self.walk_declaration(candidate, |v| walk_class(v, it));
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        // The for-init removal site (`handle_for_statement`'s retain) runs
        // while the traversal sits at the scope CONTAINING the for statement
        // — one level above this visit, since the walk has already entered
        // the for's own scope. Mirror its script-root gate at that depth.
        let statement_depth = if self.for_init_depth == Some(self.scope_depth) {
            self.scope_depth - 1
        } else {
            self.scope_depth
        };
        let site_removable = !self.in_export
            && self.for_head_depth != Some(self.scope_depth)
            && !it.kind.is_using()
            && self.scope_allows_removal(statement_depth);
        let mut candidate = None;
        if site_removable {
            if let BindingPattern::BindingIdentifier(id) = &it.id
                && let Some(symbol_id) = id.symbol_id.get()
            {
                if symbol_is_script_global(self.ctx.scoping, self.is_script, symbol_id) {
                    self.mark_live_root(symbol_id);
                } else if init_fully_removable(it.init.as_ref(), &self.ctx) {
                    candidate = Some(symbol_id);
                }
            }
        } else {
            // Position-ineligible site: force-root every symbol it binds
            // (see the module doc). Shape failures land in the `if` arm
            // above and deliberately do not force-root.
            it.id.bound_names(&mut |ident| {
                if let Some(symbol_id) = ident.symbol_id.get() {
                    self.mark_live_root(symbol_id);
                }
            });
        }
        self.walk_declaration(candidate, |v| walk_variable_declarator(v, it));
    }
}

/// Debug backstop for the residue paths in `handle_variable_declaration`
/// and `handle_for_statement`: when a DEAD-marked declarator's initializer
/// survives (as an expression statement, or kept whole in a for-init),
/// none of its references may resolve to a dead-marked symbol. Residue
/// from a dead-cycle member can only contain references that were
/// attributed outward as roots (hence live) — candidacy excludes
/// residue-leaving init kinds, and `declarator_is_dead_marked` blocks
/// single-use inlining INTO a dead declarator's init. This is the
/// declarator-side twin of the extracts-nothing `debug_assert` at the
/// class removal site, guarding the one direction a future pass could
/// silently break: rewriting a candidate's init, between the stale
/// collection and this pass's removal, into a shape that still carries a
/// dead-region reference.
pub fn debug_assert_no_dead_references(
    expr: &Expression<'_>,
    scoping: &Scoping,
    dead_symbols: &BitSet<'_>,
) {
    struct Checker<'b, 'c> {
        scoping: &'b Scoping,
        dead_symbols: &'b BitSet<'c>,
    }
    impl<'a> Visit<'a> for Checker<'_, '_> {
        fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
            if let Some(reference_id) = it.reference_id.get()
                && let Some(symbol_id) = self.scoping.get_reference(reference_id).symbol_id()
            {
                debug_assert!(
                    !self.dead_symbols.contains(symbol_id.index()),
                    "residue of a dead-marked declarator references dead-marked symbol `{}`",
                    self.scoping.symbol_name(symbol_id)
                );
            }
        }
    }
    Checker { scoping, dead_symbols }.visit_expression(expr);
}
