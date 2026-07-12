// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/clone_in.rs`.

#![allow(unused_imports, unused_variables, clippy::default_trait_access, clippy::inline_always)]

use std::cell::Cell;

use oxc_allocator::{Allocator, CloneIn};

use crate::ast::*;

impl<'new_alloc> CloneIn<'new_alloc> for Pattern<'_> {
    type Cloned = Pattern<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Pattern {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Disjunction<'_> {
    type Cloned = Disjunction<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Disjunction {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Alternative<'_> {
    type Cloned = Alternative<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Alternative {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Term<'_> {
    type Cloned = Term<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        match self {
            Self::BoundaryAssertion(it) => {
                Term::BoundaryAssertion(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::LookAroundAssertion(it) => {
                Term::LookAroundAssertion(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Quantifier(it) => {
                Term::Quantifier(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Character(it) => {
                Term::Character(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Dot(it) => Term::Dot(CloneIn::clone_in_impl(it, allocator, with_semantic_ids)),
            Self::CharacterClassEscape(it) => {
                Term::CharacterClassEscape(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::UnicodePropertyEscape(it) => Term::UnicodePropertyEscape(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::CharacterClass(it) => {
                Term::CharacterClass(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::CapturingGroup(it) => {
                Term::CapturingGroup(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::IgnoreGroup(it) => {
                Term::IgnoreGroup(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::IndexedReference(it) => {
                Term::IndexedReference(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::NamedReference(it) => {
                Term::NamedReference(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BoundaryAssertion {
    type Cloned = BoundaryAssertion;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        BoundaryAssertion {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BoundaryAssertionKind {
    type Cloned = BoundaryAssertionKind;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    #[inline(always)]
    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        _with_semantic_ids: bool,
    ) -> Self::Cloned {
        *self
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LookAroundAssertion<'_> {
    type Cloned = LookAroundAssertion<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        LookAroundAssertion {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LookAroundAssertionKind {
    type Cloned = LookAroundAssertionKind;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    #[inline(always)]
    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        _with_semantic_ids: bool,
    ) -> Self::Cloned {
        *self
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Quantifier<'_> {
    type Cloned = Quantifier<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Quantifier {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            min: CloneIn::clone_in_impl(&self.min, allocator, with_semantic_ids),
            max: CloneIn::clone_in_impl(&self.max, allocator, with_semantic_ids),
            greedy: CloneIn::clone_in_impl(&self.greedy, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Character {
    type Cloned = Character;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Character {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterKind {
    type Cloned = CharacterKind;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    #[inline(always)]
    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        _with_semantic_ids: bool,
    ) -> Self::Cloned {
        *self
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassEscape {
    type Cloned = CharacterClassEscape;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        CharacterClassEscape {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassEscapeKind {
    type Cloned = CharacterClassEscapeKind;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    #[inline(always)]
    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        _with_semantic_ids: bool,
    ) -> Self::Cloned {
        *self
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UnicodePropertyEscape<'_> {
    type Cloned = UnicodePropertyEscape<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        UnicodePropertyEscape {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            negative: CloneIn::clone_in_impl(&self.negative, allocator, with_semantic_ids),
            strings: CloneIn::clone_in_impl(&self.strings, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Dot {
    type Cloned = Dot;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Dot { span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids) }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClass<'_> {
    type Cloned = CharacterClass<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        CharacterClass {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            negative: CloneIn::clone_in_impl(&self.negative, allocator, with_semantic_ids),
            strings: CloneIn::clone_in_impl(&self.strings, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassContentsKind {
    type Cloned = CharacterClassContentsKind;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    #[inline(always)]
    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        _with_semantic_ids: bool,
    ) -> Self::Cloned {
        *self
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassContents<'_> {
    type Cloned = CharacterClassContents<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        match self {
            Self::CharacterClassRange(it) => CharacterClassContents::CharacterClassRange(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::CharacterClassEscape(it) => CharacterClassContents::CharacterClassEscape(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::UnicodePropertyEscape(it) => CharacterClassContents::UnicodePropertyEscape(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::Character(it) => CharacterClassContents::Character(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::NestedCharacterClass(it) => CharacterClassContents::NestedCharacterClass(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ClassStringDisjunction(it) => CharacterClassContents::ClassStringDisjunction(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassRange {
    type Cloned = CharacterClassRange;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        CharacterClassRange {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            min: CloneIn::clone_in_impl(&self.min, allocator, with_semantic_ids),
            max: CloneIn::clone_in_impl(&self.max, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassStringDisjunction<'_> {
    type Cloned = ClassStringDisjunction<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        ClassStringDisjunction {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            strings: CloneIn::clone_in_impl(&self.strings, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassString<'_> {
    type Cloned = ClassString<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        ClassString {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            strings: CloneIn::clone_in_impl(&self.strings, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CapturingGroup<'_> {
    type Cloned = CapturingGroup<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        CapturingGroup {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IgnoreGroup<'_> {
    type Cloned = IgnoreGroup<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        IgnoreGroup {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            modifiers: CloneIn::clone_in_impl(&self.modifiers, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Modifiers {
    type Cloned = Modifiers;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        Modifiers {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            enabling: CloneIn::clone_in_impl(&self.enabling, allocator, with_semantic_ids),
            disabling: CloneIn::clone_in_impl(&self.disabling, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IndexedReference {
    type Cloned = IndexedReference;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        IndexedReference {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            index: CloneIn::clone_in_impl(&self.index, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NamedReference<'_> {
    type Cloned = NamedReference<'new_alloc>;

    #[inline]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, false)
    }

    #[inline]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(allocator, true)
    }

    fn clone_in_impl(
        &self,
        allocator: &'new_alloc Allocator,
        with_semantic_ids: bool,
    ) -> Self::Cloned {
        NamedReference {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}
