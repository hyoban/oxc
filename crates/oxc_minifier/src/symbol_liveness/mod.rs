//! Whole-program symbol liveness for unused-declaration removal (#13105).
//!
//! `Scoping::symbol_is_unused` is reference-count based; a reference cycle
//! keeps every member's count above zero forever, so `function c() { d() }
//! function d() { c() }` survives even though no live code can reach it.
//! This module computes reachability instead. Three rules generate
//! everything in this file — hold these, and read the rest as their
//! application to specific constructs:
//!
//! 1. **A reference either EXECUTES or sits inside a REMOVABLE
//!    declaration.** Executing references are roots. References inside a
//!    candidate declaration's deferred region (function body, class body,
//!    droppable initializer) are edges `(owner -> target)` that count only
//!    if the owner is live. Propagating from the roots reaches exactly the
//!    live set; a dead cycle is simply never reached — there is no cycle
//!    detection anywhere.
//! 2. **If removal cannot fully delete a site, its symbols must count as
//!    live** (force-root). Deadness is consumed per SYMBOL but removal
//!    happens per SITE — and `var`s redeclare — so one undeletable site
//!    must protect every site of the symbol.
//! 3. **The tree mutates under the analysis**, so re-collect every pass,
//!    and force-root whatever an in-pass collection provably could not
//!    have seen.
//!
//! ## Rule 1 applied: candidacy and the gate-mirror invariant
//!
//! Candidacy must be a SUBSET of what the removal sites in
//! `remove_unused_declaration.rs` delete cleanly, with zero residue: a dead
//! cycle is removed whole in one pass, and a blocked member would leave
//! references to deleted peers (ReferenceError). The definitions are shared
//! structurally so the two sides cannot drift:
//!
//! - global gates: `can_remove_unused_declarators` delegates to
//!   [`analysis_enabled`] — the one definition of `unused != Keep` plus the
//!   root `ScopeFlags::DirectEval` skip (the flag propagates to the root
//!   from any direct eval, subsuming per-site checks);
//! - declarator inits must drop whole:
//!   [`PeepholeOptimizations::expr_has_specialized_unused_handler`] kinds
//!   can leave residue and are excluded ([`init_fully_removable`]);
//! - classes need [`PeepholeOptimizations::classify_class_removability`]
//!   to say `RemovesClean` — the same classifier `remove_unused_class`
//!   itself uses;
//! - side-effect judgments here use [`LivenessCtx`] — strictly LESS
//!   information than the peephole `TraverseCtx` (no tracked constants),
//!   so "pure here" implies "pure at the removal site".
//!
//! Non-candidacy is self-correcting: no region opens, so the declaration's
//! interior references record as roots — the conservative direction.
//!
//! ## Rule 2 applied: position failures force-root, shape failures do not
//!
//! Position gates (each prevents a reviewed wrong-code repro):
//!
//! | gate | what it prevents |
//! |---|---|
//! | export-wrapped declarations | `export var f;` carries no reference, yet importers observe the binding — a removable sibling site would strip the initializer |
//! | script-mode ROOT-scope bindings | a block `var` hoists its BINDING to the root (cross-script observable) wherever its statement sits |
//! | for-in/of head declarators | no removal site handles them at all; the head would survive with dangling init references |
//! | Annex B block functions (unhoisted) | the binder hoists only the FIRST same-named sloppy block function; a later duplicate's runtime var-alias re-assignment is invisible to reference resolution |
//! | `using` declarators | removal always bails on them |
//!
//! SHAPE failures (residue-leaving init kinds, destructuring,
//! `Extracts`/`Keep` classes) must NOT force-root: such a site either keeps
//! its declaration or leaves residue whose references were recorded as
//! roots (`function f() { f() } var f = [g()];` still strips the function
//! site and leaves live `g();`).
//!
//! ## Rule 3 applied: cadence and the force-root log
//!
//! `Normalize` seeds the first set — source-level cycles are removable in
//! pass 1, before the loop's rewrites can spoil their candidate shape.
//! Every peephole pass then re-collects while it mutates, and every flush
//! ([`propagate_collected`]) publishes a fresh set, so the set a pass
//! consumes is always exactly one pass stale. Freshness is load-bearing:
//! rewrites EXPOSE cycles mid-loop (a call dropped once its callee is
//! proven pure, a folded define-replacement branch), and every cheaper
//! cadence was built and falsified — a standalone walk per pass cost
//! +15-22% wall; lazy/fixed-point-tail consumption lost output (exposed
//! cycles perish); one-shot and two-shot variants failed monitor-oxc's
//! idempotency gate on real npm packages (js_of_ocaml bundles), because
//! any fixed number of early collections stays one rewrite behind. A
//! record-time edge filter was also net-negative; junk edges are dropped
//! post-collection instead.
//!
//! In-pass collection can diverge from a settled-tree walk in exactly two
//! dangerous directions — both could publish a live-referenced symbol as
//! dead, and both are logged into [`LivenessCollect::force_root_log`] and
//! force-rooted at the flush: a bound reference MINTED behind the traversal
//! cursor (each minting pass logs at its call site — the typeof rewrite in
//! `substitute_alternate_syntax` is the only minter today, and the debug
//! ground-truth validator flags an unlogged mint anywhere in the corpus),
//! and a declarator init REWRITTEN by single-use substitution after its
//! enter hook classified the site (the moved-in init may no longer drop
//! whole). All other divergences are toward-live and self-correct one pass
//! later.
//!
//! ## The oracle
//!
//! In debug builds every flushed set is validated against an INDEPENDENT
//! re-derivation on the settled tree (`validate.rs`), so the whole test and
//! conformance corpus doubles as a differ between the in-pass collection
//! and ground truth. Read that file to CHECK this one, not to understand
//! it.
//!
//! ## Allocation discipline
//!
//! Everything sized by the program lives in the arena, like
//! `PassDirty::dead_refs`. References are filtered at record time on
//! candidate-kind `SymbolFlags` — a coarse filter: parameters share
//! `FunctionScopedVariable` with `var`, so inside a candidate region most
//! local references DO earn an edge (the measured 77-84% junk share),
//! dropped post-collection at the flush retain. Roots are deduplicated at
//! record time by marking them live immediately, and the edge "graph" is a
//! flat list sorted by source symbol, range-scanned via `partition_point`
//! — no per-candidate allocations. The in-pass collection buffers are
//! `clear()`-reused across passes, keeping system allocations untouched.

use oxc_allocator::{Allocator, BitSet, GetAllocator, Vec as ArenaVec};
use oxc_ast::ast::*;
use oxc_ecmascript::{
    BoundNames, GlobalContext,
    side_effects::{
        MayHaveSideEffects, MayHaveSideEffectsContext, PropertyReadSideEffects, is_pure_function,
    },
};
use oxc_semantic::{IsGlobalReference, Scoping};
use oxc_syntax::symbol::{SymbolFlags, SymbolId};

use crate::{
    CompressOptions, CompressOptionsUnused, TraverseCtx,
    generated::ancestor::Ancestor,
    peephole::{ClassRemovability, PeepholeOptimizations},
};

#[cfg(debug_assertions)]
mod validate;
#[cfg(debug_assertions)]
pub use validate::{compute_dead_symbols, debug_assert_no_dead_references};

// ========================================================================
// Shared predicates: the gate definitions (rules 1 and 2)
// ========================================================================

/// Symbol kinds a liveness candidate can have: function/class declarations
/// and `var`/`let`/`const` bindings (`SymbolFlags::Variable`). A necessary
/// (not sufficient) condition for candidacy.
const CANDIDATE_KINDS: SymbolFlags =
    SymbolFlags::Variable.union(SymbolFlags::Class).union(SymbolFlags::Function);

/// Side-effect context for use outside the peephole traversal. Mirrors the
/// `TraverseCtx` impls in `traverse_context/ecma_context.rs`, minus the
/// tracked-constant lookups (the trait defaults are strictly more
/// conservative).
struct LivenessCtx<'b> {
    scoping: &'b Scoping,
    options: &'b CompressOptions,
}

impl<'a> GlobalContext<'a> for LivenessCtx<'_> {
    fn is_global_reference(&self, ident: &IdentifierReference<'a>) -> bool {
        ident.is_global_reference(self.scoping)
    }
}

impl MayHaveSideEffectsContext<'_> for LivenessCtx<'_> {
    fn annotations(&self) -> bool {
        self.options.treeshake.annotations
    }

    fn manual_pure_functions(&self, callee: &Expression) -> bool {
        is_pure_function(callee, &self.options.treeshake.manual_pure_functions)
    }

    fn property_read_side_effects(&self) -> PropertyReadSideEffects {
        self.options.treeshake.property_read_side_effects
    }

    fn property_write_side_effects(&self) -> bool {
        self.options.treeshake.property_write_side_effects
    }

    fn unknown_global_side_effects(&self) -> bool {
        self.options.treeshake.unknown_global_side_effects
    }
}

/// In script mode a binding that lives in the ROOT scope is observable
/// by other scripts (global object property / global lexical binding)
/// no matter where its declaration statement sits: a block `var` hoists
/// its BINDING to the root while its statement stays at removable block
/// depth.
pub fn symbol_is_script_global(scoping: &Scoping, is_script: bool, symbol_id: SymbolId) -> bool {
    is_script && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id()
}

/// Annex B.3.3: in sloppy code, a plain block-level function declaration
/// also creates a runtime var-alias binding in the enclosing var scope.
/// The binder models that alias by MOVING the first same-named
/// function's binding into the var scope (accurate — references resolve
/// to it); a plain function whose binding still sits in a sloppy non-var
/// scope is a later duplicate (or a blocked hoist), whose runtime
/// re-assignment of the alias is invisible to reference resolution — no
/// such declaration is a safe candidate. Applies to sloppy non-script
/// code too (`.cjs`), so this checks strictness, not `is_script`.
///
/// The count-based removal arm shares this gate: a later duplicate
/// without a self-reference has ZERO resolved references (outer calls all
/// resolve to the first hoisted duplicate), yet its alias re-assignment
/// is what later calls observe.
pub fn is_unmodeled_annex_b_alias(
    scoping: &Scoping,
    func: &Function<'_>,
    symbol_id: SymbolId,
) -> bool {
    // Annex B.3.3 covers plain functions only; async/generator block
    // functions are purely lexical and accurately modeled.
    if func.r#async || func.generator {
        return false;
    }
    let flags = scoping.scope_flags(scoping.symbol_scope_id(symbol_id));
    !flags.is_var() && !flags.is_strict_mode()
}

/// Init shapes `remove_unused_expression` fully drops when pure. Kinds
/// with specialized handlers can leave residue (a surviving expression
/// whose references would dangle once the cycle is removed), so they are
/// not candidates.
///
/// Reads of resolved identifiers count as pure here (the `oxc_ecmascript`
/// side-effect model). For declarator inits that is exact on contract
/// inputs: reading a hoisted-but-unassigned `var` yields `undefined`
/// silently, and TDZ reads are excluded by `docs/ASSUMPTIONS.md` ("No TDZ
/// Violation") — so a dead cycle whose only behavior is a guaranteed TDZ
/// throw (`const a = b; const b = () => a();`) is removed, as terser does,
/// and as the count-based path already does for the acyclic twin
/// (`var f = g; let g = 1;`). Class heritage cannot lean on that argument
/// — `extends` an `undefined`-valued `var` throws TypeError on LEGAL input
/// — hence its stricter `heritage_may_be_uninitialized` gate.
fn init_fully_removable(init: Option<&Expression<'_>>, ctx: &LivenessCtx<'_>) -> bool {
    match init {
        None | Some(Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)) => {
            true
        }
        Some(e) => {
            !PeepholeOptimizations::expr_has_specialized_unused_handler(e)
                && !e.may_have_side_effects(ctx)
        }
    }
}

/// Whether the analysis is enabled for this program state. The single
/// definition of the global gates: `can_remove_unused_declarators` (the
/// removal sites' guard) delegates here, so candidacy and removal cannot
/// drift. Any direct eval flags the root via ancestor propagation — see
/// `refresh_direct_eval_flags`.
pub fn analysis_enabled(scoping: &Scoping, options: &CompressOptions) -> bool {
    options.unused != CompressOptionsUnused::Keep
        && !scoping.root_scope_flags().contains_direct_eval()
}

// ========================================================================
// Propagation: worklist over the flat edge list (rule 1)
// ========================================================================

/// Worklist propagation shared by the standalone walk and the in-pass
/// collection. The flat edge list sorted by source symbol is the adjacency
/// "map": a live symbol's targets are one `partition_point` range scan away.
/// Roots are already marked live (record-time dedup); marking non-candidate
/// targets live is harmless — only candidates are consulted for deadness.
fn propagate(
    candidates: &BitSet<'_>,
    live: &mut BitSet<'_>,
    worklist: &mut ArenaVec<'_, SymbolId>,
    edges: &mut ArenaVec<'_, (SymbolId, SymbolId)>,
) {
    edges.sort_unstable_by_key(|&(from, _)| from.index());
    while let Some(symbol_id) = worklist.pop() {
        // Only candidates have outgoing edges by construction.
        if !candidates.contains(symbol_id.index()) {
            continue;
        }
        let start = edges.partition_point(|&(from, _)| from.index() < symbol_id.index());
        for i in start..edges.len() {
            let (from, target) = edges[i];
            if from != symbol_id {
                break;
            }
            if !live.contains(target.index()) {
                live.set_bit(target.index());
                worklist.push(target);
            }
        }
    }
}

// ========================================================================
// Collection: rides Normalize and every peephole pass (rule 3)
// ========================================================================

/// Per-pass in-traversal liveness collection: the peephole `Traverse` hooks
/// record candidates, roots, and edges as the pass visits each node, so no
/// standalone walk is needed to refresh the dead set. All buffers are
/// `clear()`-reused across passes.
pub struct LivenessCollect<'a> {
    /// Collection is running this pass. Set at `enter_program` from
    /// [`analysis_enabled`]; stable for the whole pass, so every hook's
    /// enter/exit pair is balanced.
    active: bool,
    /// Candidates admitted this pass (per-site gates at enter time, on the
    /// pre-fold shape — folds only purify, so this under-approves relative
    /// to the settled tree: the sound direction, self-correcting next pass).
    candidates: BitSet<'a>,
    /// Marked at record time for roots, during propagation for edge targets.
    live: BitSet<'a>,
    /// Deduplicated roots; doubles as the propagation worklist.
    roots: ArenaVec<'a, SymbolId>,
    /// `(innermost enclosing candidate, referenced candidate-kind symbol)`.
    edges: ArenaVec<'a, (SymbolId, SymbolId)>,
    /// Saved `current_candidate` values; one frame per declaration node
    /// (function/class/declarator), pushed at enter, popped at exit.
    frames: ArenaVec<'a, Option<SymbolId>>,
    /// Innermost candidate whose deferred region the traversal is inside.
    current_candidate: Option<SymbolId>,
    /// Scratch for the next dead set; swapped with
    /// `MinifierState::dead_symbols` at flush.
    dead_next: BitSet<'a>,
    /// Symbols this pass's collection may have under-observed, force-rooted
    /// at the flush. Two producers, both rewrites the collection cannot see
    /// because it observes nodes at their visit moment: a bound reference
    /// minted behind the traversal cursor (each minting pass logs at its
    /// call site — `substitute_alternate_syntax`'s typeof rewrite is the
    /// only one today, and the debug ground-truth validator flags an
    /// unlogged mint across the whole corpus), and a declarator init
    /// rewritten by single-use substitution after its enter hook classified
    /// the site (`log_substituted_declarator` in `minimize_statements`) —
    /// the new init shape may no longer drop whole, so the flushed
    /// candidacy would be stale in the dangerous direction. Cleared every
    /// pass.
    force_root_log: ArenaVec<'a, SymbolId>,
}

impl<'a> LivenessCollect<'a> {
    /// Everything starts zero-capacity (like `MinifierState::dead_symbols`):
    /// the first ACTIVE `reset_for_pass` sizes the bitsets, so a compile with
    /// the analysis off (`unused: Keep`, root direct eval) never allocates.
    pub fn new(allocator: &'a Allocator) -> Self {
        Self {
            active: false,
            candidates: BitSet::new_in(0, allocator),
            live: BitSet::new_in(0, allocator),
            roots: ArenaVec::new_in(&allocator),
            edges: ArenaVec::new_in(&allocator),
            frames: ArenaVec::new_in(&allocator),
            current_candidate: None,
            dead_next: BitSet::new_in(0, allocator),
            force_root_log: ArenaVec::new_in(&allocator),
        }
    }

    fn reset_for_pass(&mut self, active: bool, symbols_len: usize, allocator: &'a Allocator) {
        self.active = active;
        self.current_candidate = None;
        self.frames.clear();
        // A pass observes rewrites made DURING it; anything already in the
        // log predates this pass's traversal, which will visit those
        // references as part of the tree. Cleared even when inactive so the
        // log stays bounded with the analysis off.
        self.force_root_log.clear();
        if !active {
            return;
        }
        self.roots.clear();
        self.edges.clear();
        // Symbols minted mid-pass are past these capacities and read as
        // live everywhere (the `PassDirty::dead_refs` convention); their
        // declarations enter the analysis next pass.
        for bits in [&mut self.candidates, &mut self.live, &mut self.dead_next] {
            if bits.capacity() == symbols_len {
                bits.clear();
            } else {
                *bits = BitSet::new_in(symbols_len, allocator);
            }
        }
    }

    /// Force-root `symbol_id` at this pass's flush; see the
    /// `force_root_log` field doc.
    pub fn log_force_root(&mut self, symbol_id: SymbolId) {
        self.force_root_log.push(symbol_id);
    }

    /// Mark a symbol live and enqueue it for propagation; deduplicated at
    /// record time.
    fn mark_live_root(&mut self, symbol_id: SymbolId) {
        let index = symbol_id.index();
        if index < self.live.capacity() && !self.live.has_bit(index) {
            self.live.set_bit(index);
            self.roots.push(symbol_id);
        }
    }

    /// Admit a candidacy-eligible declaration; refuses mid-pass-minted
    /// symbols (past capacity — they read as live and retry next pass).
    fn admit_candidate(&mut self, symbol_id: SymbolId) -> bool {
        let index = symbol_id.index();
        if index < self.candidates.capacity() {
            self.candidates.set_bit(index);
            true
        } else {
            false
        }
    }

    fn push_region(&mut self, candidate: Option<SymbolId>) {
        self.frames.push(self.current_candidate);
        if candidate.is_some() {
            self.current_candidate = candidate;
        }
    }

    fn pop_region(&mut self) {
        debug_assert!(!self.frames.is_empty(), "unbalanced liveness region frames");
        self.current_candidate = self.frames.pop().unwrap_or(None);
    }

    /// Shared tail of the `collect_enter_*` declaration hooks: apply the
    /// position-failure force-root, admit the candidate (refusing mid-pass
    /// mints), and open the region frame. Which of the two a declaration
    /// gets — force-root for POSITION failures, plain skip for SHAPE
    /// failures — is decided by the callers (see the module doc).
    fn enter_region(&mut self, force_root: Option<SymbolId>, candidate: Option<SymbolId>) {
        if let Some(symbol_id) = force_root {
            self.mark_live_root(symbol_id);
        }
        let candidate = candidate.filter(|&symbol_id| self.admit_candidate(symbol_id));
        self.push_region(candidate);
    }
}

/// `Traverse::enter_program` body for both collecting traversals —
/// `Normalize` (whose collection produces the initial dead set for pass 1)
/// and every peephole pass: reset the collection for the pass.
pub fn begin_pass(ctx: &mut TraverseCtx<'_>) {
    let allocator = ctx.allocator();
    let TraverseCtx { state, scoping, .. } = ctx;
    let enabled = analysis_enabled(scoping.scoping(), &state.options);
    let symbols_len = scoping.scoping().symbols_len();
    state.liveness.reset_for_pass(enabled, symbols_len, allocator);
}

/// `Traverse::enter_identifier_reference` body. Runs for every
/// `IdentifierReference` (including assignment targets), so the inactive
/// path is one load and branch.
pub fn collect_identifier_reference<'a>(
    ident: &IdentifierReference<'a>,
    ctx: &mut TraverseCtx<'a>,
) {
    let TraverseCtx { state, scoping, .. } = ctx;
    let lv = &mut state.liveness;
    if !lv.active {
        return;
    }
    let scoping = scoping.scoping();
    let Some(reference_id) = ident.reference_id.get() else { return };
    let Some(symbol_id) = scoping.get_reference(reference_id).symbol_id() else { return };
    // Kind-based edge-vs-root: a reference to a candidate-kind target inside
    // a deferred region is an edge whether or not the target is admitted
    // this pass — its candidacy bit lands via its own declaration hook in
    // the same pass, so a newly-eligible dead symbol is found at this very
    // flush. The kind test excludes non-candidate kinds (imports) from any
    // storage; parameters are NOT excluded — they share
    // `FunctionScopedVariable` with `var`, so their references earn edges
    // like other gate-failing locals and are dropped post-collection,
    // before the sort.
    if !scoping.symbol_flags(symbol_id).intersects(CANDIDATE_KINDS) {
        return;
    }
    match lv.current_candidate {
        None => lv.mark_live_root(symbol_id),
        Some(from) => lv.edges.push((from, symbol_id)),
    }
}

fn parent_is_export(parent: Ancestor<'_, '_>) -> bool {
    matches!(
        parent,
        Ancestor::ExportNamedDeclarationDeclaration(_)
            | Ancestor::ExportDefaultDeclarationDeclaration(_)
    )
}

/// Position gates shared by function and class declarations: export-wrapped
/// site, removal site at the script root (the hooks fire before the
/// declaration's own scope is entered, so `keep_top_level_var_in_script_mode`
/// evaluates the identical visitation scope the removal site sees), or a
/// script-global binding. Position failures force-root (see the module doc).
fn declaration_position_fails(ctx: &TraverseCtx<'_>, symbol_id: SymbolId) -> bool {
    parent_is_export(ctx.parent())
        || PeepholeOptimizations::keep_top_level_var_in_script_mode(ctx)
        || symbol_is_script_global(ctx.scoping(), ctx.state.source_type.is_script(), symbol_id)
}

/// `Traverse::enter_function` body: decide candidacy at the same position
/// the removal site evaluates (the hook fires before the function's scope is
/// entered, so `current_scope_id` is the containing scope — identical to the
/// `exit_statement` frame that runs `remove_unused_function_declaration`).
pub fn collect_enter_function<'a>(func: &Function<'a>, ctx: &mut TraverseCtx<'a>) {
    if !ctx.state.liveness.active {
        return;
    }
    let mut candidate = None;
    let mut force_root = None;
    if func.is_declaration()
        && let Some(symbol_id) = func.id.as_ref().and_then(|id| id.symbol_id.get())
    {
        if declaration_position_fails(ctx, symbol_id)
            || is_unmodeled_annex_b_alias(ctx.scoping(), func, symbol_id)
        {
            force_root = Some(symbol_id);
        } else {
            candidate = Some(symbol_id);
        }
    }
    ctx.state.liveness.enter_region(force_root, candidate);
}

/// `Traverse::enter_class` body; see [`collect_enter_function`].
pub fn collect_enter_class<'a>(class: &Class<'a>, ctx: &mut TraverseCtx<'a>) {
    if !ctx.state.liveness.active {
        return;
    }
    let mut candidate = None;
    let mut force_root = None;
    if class.is_declaration()
        && let Some(symbol_id) = class.id.as_ref().and_then(|id| id.symbol_id.get())
    {
        if declaration_position_fails(ctx, symbol_id) {
            force_root = Some(symbol_id);
        } else {
            let scoping = ctx.scoping();
            if matches!(
                PeepholeOptimizations::classify_class_removability(
                    class,
                    &LivenessCtx { scoping, options: &ctx.state.options },
                    scoping,
                ),
                ClassRemovability::RemovesClean
            ) {
                // Shape failures (`Keep` / `Extracts`) do NOT force-root:
                // the class survives whole, or its extraction's references
                // were never deferred (non-candidates attribute outward).
                candidate = Some(symbol_id);
            }
        }
    }
    ctx.state.liveness.enter_region(force_root, candidate);
}

/// `Traverse::enter_variable_declarator` body. Position gates come from
/// ancestry, which matches the removal sites exactly: the for-init retain
/// runs at the scope containing the `for` statement (the walk has already
/// entered the for's own scope here), and for-in/of heads have no removal
/// site at all.
pub fn collect_enter_variable_declarator<'a>(
    decl: &VariableDeclarator<'a>,
    ctx: &mut TraverseCtx<'a>,
) {
    if !ctx.state.liveness.active {
        return;
    }
    let grandparent = ctx.ancestor(1);
    let in_export = matches!(grandparent, Ancestor::ExportNamedDeclarationDeclaration(_));
    let in_for_head =
        matches!(grandparent, Ancestor::ForInStatementLeft(_) | Ancestor::ForOfStatementLeft(_));
    let scoping = ctx.scoping();
    let is_script = ctx.state.source_type.is_script();
    let position_fail = in_export
        || in_for_head
        || decl.kind.is_using()
        // Lazy tail: modules (the common bundler input) and already-failed
        // gates never pay the scope lookups.
        || (is_script
            && PeepholeOptimizations::statement_scope_keeps_top_level_var(ctx, {
                // The for-init removal site (`handle_for_statement`'s
                // retain) runs at the scope containing the `for` statement
                // — one above this visit, since the walk has already
                // entered the for's own scope.
                if matches!(grandparent, Ancestor::ForStatementInit(_)) {
                    scoping
                        .scope_parent_id(ctx.current_scope_id())
                        .unwrap_or_else(|| ctx.current_scope_id())
                } else {
                    ctx.current_scope_id()
                }
            }));
    let mut candidate = None;
    let mut force_root = None;
    if !position_fail
        && let BindingPattern::BindingIdentifier(id) = &decl.id
        && let Some(symbol_id) = id.symbol_id.get()
    {
        if symbol_is_script_global(scoping, is_script, symbol_id) {
            force_root = Some(symbol_id);
        } else if init_fully_removable(
            decl.init.as_ref(),
            &LivenessCtx { scoping, options: &ctx.state.options },
        ) {
            candidate = Some(symbol_id);
        }
    }
    let lv = &mut ctx.state.liveness;
    if position_fail {
        // Position-ineligible site: force-root every symbol it binds (see
        // the module doc). Shape failures land in the arm above and
        // deliberately do not force-root.
        decl.id.bound_names(&mut |ident| {
            if let Some(symbol_id) = ident.symbol_id.get() {
                lv.mark_live_root(symbol_id);
            }
        });
    }
    lv.enter_region(force_root, candidate);
}

/// `Traverse::exit_function` / `exit_class` / `exit_variable_declarator`
/// body: close the region opened by the matching enter hook.
pub fn collect_exit_region(ctx: &mut TraverseCtx<'_>) {
    let lv = &mut ctx.state.liveness;
    if lv.active {
        lv.pop_region();
    }
}

/// Consume the pass's collection: force-root symbols that received freshly
/// minted references (the one toward-dead divergence of in-pass collection),
/// propagate liveness, refresh `MinifierState::dead_symbols`, and report
/// whether the driver must run another pass: a NEW dead symbol appeared,
/// and its removal must be consumed with the same one-pass freshness as
/// everything else. Convergence is bounded by dead-set growth alone — dead
/// bits only ever come from the symbol table, and a quiet re-run of an
/// unchanged tree finds no new ones.
///
/// Must run after `flush_pass_dirty` so the debug ground-truth walk sees
/// post-flush scoping.
pub fn propagate_collected<'a>(
    #[cfg_attr(not(debug_assertions), expect(unused_variables))] program: &Program<'a>,
    ctx: &mut TraverseCtx<'a>,
) -> bool {
    // `allocator` and `options` feed only the debug ground-truth walk below.
    #[cfg_attr(not(debug_assertions), expect(unused_variables))]
    let allocator = ctx.allocator();
    let TraverseCtx { state, scoping, .. } = ctx;
    #[cfg_attr(not(debug_assertions), expect(unused_variables))]
    let crate::state::MinifierState { liveness, dead_symbols, options, .. } = state;
    let lv = liveness;
    if !lv.active {
        return false;
    }
    debug_assert!(lv.frames.is_empty(), "unbalanced liveness region frames at flush");

    // References minted behind the traversal cursor were never visited by
    // the collection, and substitution destinations had their init rewritten
    // after their site was classified; both must stay live this flush (see
    // the `force_root_log` field doc).
    while let Some(symbol_id) = lv.force_root_log.pop() {
        lv.mark_live_root(symbol_id);
    }

    // No candidates admitted ⇒ no edges (an edge needs an enclosing
    // candidate region) and no dead set: skip the worklist drain and the
    // set scan (mirrors `compute_dead_symbols`' early-out). The swap still
    // runs so a stale dead set from the previous pass clears.
    if lv.candidates.is_empty() {
        std::mem::swap(dead_symbols, &mut lv.dead_next);
        return false;
    }

    // Candidacy is fully known post-collection, so drop the (measured
    // 77-84%) edges whose targets can never be dead before they hit the
    // sort. A removed edge's only effect was a live mark on a
    // non-candidate, which nothing consults.
    {
        let LivenessCollect { edges, candidates, .. } = lv;
        edges.retain(|&(_, target)| candidates.contains(target.index()));
    }

    propagate(&lv.candidates, &mut lv.live, &mut lv.roots, &mut lv.edges);

    for candidate in lv.candidates.ones() {
        if !lv.live.contains(candidate) {
            lv.dead_next.set_bit(candidate);
        }
    }

    // Per-bit scan; a word-level set-difference helper would make this
    // O(words) — a possible `oxc_allocator` follow-up. Until then, gate the
    // common terminal-pass case (empty dead set).
    let found_new_dead =
        !lv.dead_next.is_empty() && lv.dead_next.ones().any(|bit| !dead_symbols.contains(bit));

    // Ground-truth net: everything the in-pass collection calls dead must be
    // dead per a standalone walk of the settled tree — for symbols whose
    // declarations still exist (a declaration removed this pass legitimately
    // lingers in the stale set for one flush, with nothing left to remove).
    // Runs only when the set is non-empty (the subset check is vacuous
    // otherwise), so the whole test and conformance corpus doubles as a
    // collection-vs-truth differ at zero release cost.
    #[cfg(debug_assertions)]
    if !lv.dead_next.is_empty() {
        let (walk_dead, walk_candidates) =
            compute_dead_symbols(program, scoping.scoping(), options, allocator);
        for bit in lv.dead_next.ones() {
            assert!(
                !walk_candidates.contains(bit) || walk_dead.contains(bit),
                "in-pass liveness collection marked symbol {bit} dead but the ground-truth walk \
                 sees it live",
            );
        }
    }

    std::mem::swap(dead_symbols, &mut lv.dead_next);
    found_new_dead
}
