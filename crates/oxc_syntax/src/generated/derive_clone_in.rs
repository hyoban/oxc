// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/clone_in.rs`.

#![allow(unused_imports, unused_variables, clippy::default_trait_access, clippy::inline_always)]

use std::cell::Cell;

use oxc_allocator::{Allocator, CloneIn};

use crate::number::*;
use crate::operator::*;

impl<'new_alloc> CloneIn<'new_alloc> for NumberBase {
    type Cloned = NumberBase;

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

impl<'new_alloc> CloneIn<'new_alloc> for BigintBase {
    type Cloned = BigintBase;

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

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentOperator {
    type Cloned = AssignmentOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for BinaryOperator {
    type Cloned = BinaryOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for LogicalOperator {
    type Cloned = LogicalOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for UnaryOperator {
    type Cloned = UnaryOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for UpdateOperator {
    type Cloned = UpdateOperator;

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
