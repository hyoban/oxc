// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/clone_in.rs`.

#![allow(unused_imports, unused_variables, clippy::default_trait_access, clippy::inline_always)]

use std::cell::Cell;

use oxc_allocator::{Allocator, CloneIn};

use crate::ast::comment::*;
use crate::ast::js::*;
use crate::ast::jsx::*;
use crate::ast::literal::*;
use crate::ast::ts::*;

impl<'new_alloc> CloneIn<'new_alloc> for Program<'_> {
    type Cloned = Program<'new_alloc>;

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
        Program {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            source_type: CloneIn::clone_in_impl(&self.source_type, allocator, with_semantic_ids),
            source_text: CloneIn::clone_in_impl(&self.source_text, allocator, with_semantic_ids),
            comments: CloneIn::clone_in_impl(&self.comments, allocator, with_semantic_ids),
            hashbang: CloneIn::clone_in_impl(&self.hashbang, allocator, with_semantic_ids),
            directives: CloneIn::clone_in_impl(&self.directives, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Expression<'_> {
    type Cloned = Expression<'new_alloc>;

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
            Self::BooleanLiteral(it) => {
                Expression::BooleanLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::NullLiteral(it) => {
                Expression::NullLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::NumericLiteral(it) => {
                Expression::NumericLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::BigIntLiteral(it) => {
                Expression::BigIntLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::RegExpLiteral(it) => {
                Expression::RegExpLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::StringLiteral(it) => {
                Expression::StringLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TemplateLiteral(it) => Expression::TemplateLiteral(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::Identifier(it) => {
                Expression::Identifier(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::MetaProperty(it) => {
                Expression::MetaProperty(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Super(it) => {
                Expression::Super(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ArrayExpression(it) => Expression::ArrayExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ArrowFunctionExpression(it) => Expression::ArrowFunctionExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::AssignmentExpression(it) => Expression::AssignmentExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::AwaitExpression(it) => Expression::AwaitExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::BinaryExpression(it) => Expression::BinaryExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::CallExpression(it) => {
                Expression::CallExpression(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ChainExpression(it) => Expression::ChainExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ClassExpression(it) => Expression::ClassExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ConditionalExpression(it) => Expression::ConditionalExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::FunctionExpression(it) => Expression::FunctionExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ImportExpression(it) => Expression::ImportExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::LogicalExpression(it) => Expression::LogicalExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::NewExpression(it) => {
                Expression::NewExpression(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ObjectExpression(it) => Expression::ObjectExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ParenthesizedExpression(it) => Expression::ParenthesizedExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::SequenceExpression(it) => Expression::SequenceExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TaggedTemplateExpression(it) => Expression::TaggedTemplateExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ThisExpression(it) => {
                Expression::ThisExpression(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::UnaryExpression(it) => Expression::UnaryExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::UpdateExpression(it) => Expression::UpdateExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::YieldExpression(it) => Expression::YieldExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::PrivateInExpression(it) => Expression::PrivateInExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::JSXElement(it) => {
                Expression::JSXElement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::JSXFragment(it) => {
                Expression::JSXFragment(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSAsExpression(it) => {
                Expression::TSAsExpression(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSSatisfiesExpression(it) => Expression::TSSatisfiesExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSTypeAssertion(it) => Expression::TSTypeAssertion(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSNonNullExpression(it) => Expression::TSNonNullExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSInstantiationExpression(it) => Expression::TSInstantiationExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::V8IntrinsicExpression(it) => Expression::V8IntrinsicExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => Expression::from(CloneIn::clone_in_impl(
                self.to_member_expression(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IdentifierName<'_> {
    type Cloned = IdentifierName<'new_alloc>;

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
        IdentifierName {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IdentifierReference<'_> {
    type Cloned = IdentifierReference<'new_alloc>;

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
        IdentifierReference {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            reference_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.reference_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingIdentifier<'_> {
    type Cloned = BindingIdentifier<'new_alloc>;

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
        BindingIdentifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            symbol_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.symbol_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LabelIdentifier<'_> {
    type Cloned = LabelIdentifier<'new_alloc>;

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
        LabelIdentifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ThisExpression {
    type Cloned = ThisExpression;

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
        ThisExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayExpression<'_> {
    type Cloned = ArrayExpression<'new_alloc>;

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
        ArrayExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            elements: CloneIn::clone_in_impl(&self.elements, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayExpressionElement<'_> {
    type Cloned = ArrayExpressionElement<'new_alloc>;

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
            Self::SpreadElement(it) => ArrayExpressionElement::SpreadElement(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::Elision(it) => ArrayExpressionElement::Elision(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::MetaProperty(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ArrayExpressionElement::from(
                CloneIn::clone_in_impl(self.to_expression(), allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Elision {
    type Cloned = Elision;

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
        Elision {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectExpression<'_> {
    type Cloned = ObjectExpression<'new_alloc>;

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
        ObjectExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            properties: CloneIn::clone_in_impl(&self.properties, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectPropertyKind<'_> {
    type Cloned = ObjectPropertyKind<'new_alloc>;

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
            Self::ObjectProperty(it) => ObjectPropertyKind::ObjectProperty(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::SpreadProperty(it) => ObjectPropertyKind::SpreadProperty(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectProperty<'_> {
    type Cloned = ObjectProperty<'new_alloc>;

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
        ObjectProperty {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            method: CloneIn::clone_in_impl(&self.method, allocator, with_semantic_ids),
            shorthand: CloneIn::clone_in_impl(&self.shorthand, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PropertyKey<'_> {
    type Cloned = PropertyKey<'new_alloc>;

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
            Self::StaticIdentifier(it) => PropertyKey::StaticIdentifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::PrivateIdentifier(it) => PropertyKey::PrivateIdentifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::MetaProperty(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => PropertyKey::from(CloneIn::clone_in_impl(
                self.to_expression(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PropertyKind {
    type Cloned = PropertyKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for TemplateLiteral<'_> {
    type Cloned = TemplateLiteral<'new_alloc>;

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
        TemplateLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            quasis: CloneIn::clone_in_impl(&self.quasis, allocator, with_semantic_ids),
            expressions: CloneIn::clone_in_impl(&self.expressions, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TaggedTemplateExpression<'_> {
    type Cloned = TaggedTemplateExpression<'new_alloc>;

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
        TaggedTemplateExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            tag: CloneIn::clone_in_impl(&self.tag, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
            quasi: CloneIn::clone_in_impl(&self.quasi, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TemplateElement<'_> {
    type Cloned = TemplateElement<'new_alloc>;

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
        TemplateElement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            tail: CloneIn::clone_in_impl(&self.tail, allocator, with_semantic_ids),
            lone_surrogates: CloneIn::clone_in_impl(
                &self.lone_surrogates,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TemplateElementValue<'_> {
    type Cloned = TemplateElementValue<'new_alloc>;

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
        TemplateElementValue {
            raw: CloneIn::clone_in_impl(&self.raw, allocator, with_semantic_ids),
            cooked: CloneIn::clone_in_impl(&self.cooked, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MemberExpression<'_> {
    type Cloned = MemberExpression<'new_alloc>;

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
            Self::ComputedMemberExpression(it) => MemberExpression::ComputedMemberExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::StaticMemberExpression(it) => MemberExpression::StaticMemberExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::PrivateFieldExpression(it) => MemberExpression::PrivateFieldExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ComputedMemberExpression<'_> {
    type Cloned = ComputedMemberExpression<'new_alloc>;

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
        ComputedMemberExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            object: CloneIn::clone_in_impl(&self.object, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for StaticMemberExpression<'_> {
    type Cloned = StaticMemberExpression<'new_alloc>;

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
        StaticMemberExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            object: CloneIn::clone_in_impl(&self.object, allocator, with_semantic_ids),
            property: CloneIn::clone_in_impl(&self.property, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PrivateFieldExpression<'_> {
    type Cloned = PrivateFieldExpression<'new_alloc>;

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
        PrivateFieldExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            object: CloneIn::clone_in_impl(&self.object, allocator, with_semantic_ids),
            field: CloneIn::clone_in_impl(&self.field, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CallExpression<'_> {
    type Cloned = CallExpression<'new_alloc>;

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
        CallExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            callee: CloneIn::clone_in_impl(&self.callee, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
            arguments: CloneIn::clone_in_impl(&self.arguments, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            pure: CloneIn::clone_in_impl(&self.pure, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NewExpression<'_> {
    type Cloned = NewExpression<'new_alloc>;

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
        NewExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            callee: CloneIn::clone_in_impl(&self.callee, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
            arguments: CloneIn::clone_in_impl(&self.arguments, allocator, with_semantic_ids),
            pure: CloneIn::clone_in_impl(&self.pure, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MetaProperty<'_> {
    type Cloned = MetaProperty<'new_alloc>;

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
        MetaProperty {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            meta: CloneIn::clone_in_impl(&self.meta, allocator, with_semantic_ids),
            property: CloneIn::clone_in_impl(&self.property, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SpreadElement<'_> {
    type Cloned = SpreadElement<'new_alloc>;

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
        SpreadElement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Argument<'_> {
    type Cloned = Argument<'new_alloc>;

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
            Self::SpreadElement(it) => {
                Argument::SpreadElement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::MetaProperty(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => Argument::from(CloneIn::clone_in_impl(
                self.to_expression(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UpdateExpression<'_> {
    type Cloned = UpdateExpression<'new_alloc>;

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
        UpdateExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            operator: CloneIn::clone_in_impl(&self.operator, allocator, with_semantic_ids),
            prefix: CloneIn::clone_in_impl(&self.prefix, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UnaryExpression<'_> {
    type Cloned = UnaryExpression<'new_alloc>;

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
        UnaryExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            operator: CloneIn::clone_in_impl(&self.operator, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BinaryExpression<'_> {
    type Cloned = BinaryExpression<'new_alloc>;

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
        BinaryExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            operator: CloneIn::clone_in_impl(&self.operator, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PrivateInExpression<'_> {
    type Cloned = PrivateInExpression<'new_alloc>;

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
        PrivateInExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LogicalExpression<'_> {
    type Cloned = LogicalExpression<'new_alloc>;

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
        LogicalExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            operator: CloneIn::clone_in_impl(&self.operator, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ConditionalExpression<'_> {
    type Cloned = ConditionalExpression<'new_alloc>;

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
        ConditionalExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            test: CloneIn::clone_in_impl(&self.test, allocator, with_semantic_ids),
            consequent: CloneIn::clone_in_impl(&self.consequent, allocator, with_semantic_ids),
            alternate: CloneIn::clone_in_impl(&self.alternate, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentExpression<'_> {
    type Cloned = AssignmentExpression<'new_alloc>;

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
        AssignmentExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            operator: CloneIn::clone_in_impl(&self.operator, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTarget<'_> {
    type Cloned = AssignmentTarget<'new_alloc>;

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
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => AssignmentTarget::from(CloneIn::clone_in_impl(
                self.to_simple_assignment_target(),
                allocator,
                with_semantic_ids,
            )),
            Self::ArrayAssignmentTarget(_) | Self::ObjectAssignmentTarget(_) => {
                AssignmentTarget::from(CloneIn::clone_in_impl(
                    self.to_assignment_target_pattern(),
                    allocator,
                    with_semantic_ids,
                ))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SimpleAssignmentTarget<'_> {
    type Cloned = SimpleAssignmentTarget<'new_alloc>;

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
            Self::AssignmentTargetIdentifier(it) => {
                SimpleAssignmentTarget::AssignmentTargetIdentifier(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
            Self::TSAsExpression(it) => SimpleAssignmentTarget::TSAsExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSSatisfiesExpression(it) => SimpleAssignmentTarget::TSSatisfiesExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSNonNullExpression(it) => SimpleAssignmentTarget::TSNonNullExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSTypeAssertion(it) => SimpleAssignmentTarget::TSTypeAssertion(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => SimpleAssignmentTarget::from(
                CloneIn::clone_in_impl(self.to_member_expression(), allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetPattern<'_> {
    type Cloned = AssignmentTargetPattern<'new_alloc>;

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
            Self::ArrayAssignmentTarget(it) => AssignmentTargetPattern::ArrayAssignmentTarget(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ObjectAssignmentTarget(it) => AssignmentTargetPattern::ObjectAssignmentTarget(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayAssignmentTarget<'_> {
    type Cloned = ArrayAssignmentTarget<'new_alloc>;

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
        ArrayAssignmentTarget {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            elements: CloneIn::clone_in_impl(&self.elements, allocator, with_semantic_ids),
            rest: CloneIn::clone_in_impl(&self.rest, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectAssignmentTarget<'_> {
    type Cloned = ObjectAssignmentTarget<'new_alloc>;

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
        ObjectAssignmentTarget {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            properties: CloneIn::clone_in_impl(&self.properties, allocator, with_semantic_ids),
            rest: CloneIn::clone_in_impl(&self.rest, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetRest<'_> {
    type Cloned = AssignmentTargetRest<'new_alloc>;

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
        AssignmentTargetRest {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            target: CloneIn::clone_in_impl(&self.target, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetMaybeDefault<'_> {
    type Cloned = AssignmentTargetMaybeDefault<'new_alloc>;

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
            Self::AssignmentTargetWithDefault(it) => {
                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => AssignmentTargetMaybeDefault::from(
                CloneIn::clone_in_impl(self.to_assignment_target(), allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetWithDefault<'_> {
    type Cloned = AssignmentTargetWithDefault<'new_alloc>;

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
        AssignmentTargetWithDefault {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            binding: CloneIn::clone_in_impl(&self.binding, allocator, with_semantic_ids),
            init: CloneIn::clone_in_impl(&self.init, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetProperty<'_> {
    type Cloned = AssignmentTargetProperty<'new_alloc>;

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
            Self::AssignmentTargetPropertyIdentifier(it) => {
                AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(
                    CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
                )
            }
            Self::AssignmentTargetPropertyProperty(it) => {
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetPropertyIdentifier<'_> {
    type Cloned = AssignmentTargetPropertyIdentifier<'new_alloc>;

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
        AssignmentTargetPropertyIdentifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            binding: CloneIn::clone_in_impl(&self.binding, allocator, with_semantic_ids),
            init: CloneIn::clone_in_impl(&self.init, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetPropertyProperty<'_> {
    type Cloned = AssignmentTargetPropertyProperty<'new_alloc>;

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
        AssignmentTargetPropertyProperty {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            binding: CloneIn::clone_in_impl(&self.binding, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SequenceExpression<'_> {
    type Cloned = SequenceExpression<'new_alloc>;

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
        SequenceExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expressions: CloneIn::clone_in_impl(&self.expressions, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Super {
    type Cloned = Super;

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
        Super {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AwaitExpression<'_> {
    type Cloned = AwaitExpression<'new_alloc>;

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
        AwaitExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ChainExpression<'_> {
    type Cloned = ChainExpression<'new_alloc>;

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
        ChainExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ChainElement<'_> {
    type Cloned = ChainElement<'new_alloc>;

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
            Self::CallExpression(it) => ChainElement::CallExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSNonNullExpression(it) => ChainElement::TSNonNullExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ChainElement::from(CloneIn::clone_in_impl(
                self.to_member_expression(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ParenthesizedExpression<'_> {
    type Cloned = ParenthesizedExpression<'new_alloc>;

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
        ParenthesizedExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Statement<'_> {
    type Cloned = Statement<'new_alloc>;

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
            Self::BlockStatement(it) => {
                Statement::BlockStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::BreakStatement(it) => {
                Statement::BreakStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ContinueStatement(it) => Statement::ContinueStatement(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::DebuggerStatement(it) => Statement::DebuggerStatement(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::DoWhileStatement(it) => Statement::DoWhileStatement(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::EmptyStatement(it) => {
                Statement::EmptyStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ExpressionStatement(it) => Statement::ExpressionStatement(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ForInStatement(it) => {
                Statement::ForInStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ForOfStatement(it) => {
                Statement::ForOfStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ForStatement(it) => {
                Statement::ForStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::IfStatement(it) => {
                Statement::IfStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::LabeledStatement(it) => Statement::LabeledStatement(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ReturnStatement(it) => {
                Statement::ReturnStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::SwitchStatement(it) => {
                Statement::SwitchStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ThrowStatement(it) => {
                Statement::ThrowStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TryStatement(it) => {
                Statement::TryStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::WhileStatement(it) => {
                Statement::WhileStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::WithStatement(it) => {
                Statement::WithStatement(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::VariableDeclaration(_)
            | Self::FunctionDeclaration(_)
            | Self::ClassDeclaration(_)
            | Self::TSTypeAliasDeclaration(_)
            | Self::TSInterfaceDeclaration(_)
            | Self::TSEnumDeclaration(_)
            | Self::TSModuleDeclaration(_)
            | Self::TSGlobalDeclaration(_)
            | Self::TSImportEqualsDeclaration(_) => Statement::from(CloneIn::clone_in_impl(
                self.to_declaration(),
                allocator,
                with_semantic_ids,
            )),
            Self::ImportDeclaration(_)
            | Self::ExportAllDeclaration(_)
            | Self::ExportDefaultDeclaration(_)
            | Self::ExportNamedDeclaration(_)
            | Self::TSExportAssignment(_)
            | Self::TSNamespaceExportDeclaration(_) => Statement::from(CloneIn::clone_in_impl(
                self.to_module_declaration(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Directive<'_> {
    type Cloned = Directive<'new_alloc>;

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
        Directive {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            directive: CloneIn::clone_in_impl(&self.directive, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Hashbang<'_> {
    type Cloned = Hashbang<'new_alloc>;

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
        Hashbang {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BlockStatement<'_> {
    type Cloned = BlockStatement<'new_alloc>;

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
        BlockStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Declaration<'_> {
    type Cloned = Declaration<'new_alloc>;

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
            Self::VariableDeclaration(it) => Declaration::VariableDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::FunctionDeclaration(it) => Declaration::FunctionDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ClassDeclaration(it) => Declaration::ClassDeclaration(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSTypeAliasDeclaration(it) => Declaration::TSTypeAliasDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSInterfaceDeclaration(it) => Declaration::TSInterfaceDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSEnumDeclaration(it) => Declaration::TSEnumDeclaration(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSModuleDeclaration(it) => Declaration::TSModuleDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSGlobalDeclaration(it) => Declaration::TSGlobalDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSImportEqualsDeclaration(it) => Declaration::TSImportEqualsDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for VariableDeclaration<'_> {
    type Cloned = VariableDeclaration<'new_alloc>;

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
        VariableDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            declarations: CloneIn::clone_in_impl(&self.declarations, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for VariableDeclarationKind {
    type Cloned = VariableDeclarationKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for VariableDeclarator<'_> {
    type Cloned = VariableDeclarator<'new_alloc>;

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
        VariableDeclarator {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            init: CloneIn::clone_in_impl(&self.init, allocator, with_semantic_ids),
            definite: CloneIn::clone_in_impl(&self.definite, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for EmptyStatement {
    type Cloned = EmptyStatement;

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
        EmptyStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExpressionStatement<'_> {
    type Cloned = ExpressionStatement<'new_alloc>;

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
        ExpressionStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IfStatement<'_> {
    type Cloned = IfStatement<'new_alloc>;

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
        IfStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            test: CloneIn::clone_in_impl(&self.test, allocator, with_semantic_ids),
            consequent: CloneIn::clone_in_impl(&self.consequent, allocator, with_semantic_ids),
            alternate: CloneIn::clone_in_impl(&self.alternate, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for DoWhileStatement<'_> {
    type Cloned = DoWhileStatement<'new_alloc>;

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
        DoWhileStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            test: CloneIn::clone_in_impl(&self.test, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WhileStatement<'_> {
    type Cloned = WhileStatement<'new_alloc>;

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
        WhileStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            test: CloneIn::clone_in_impl(&self.test, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForStatement<'_> {
    type Cloned = ForStatement<'new_alloc>;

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
        ForStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            init: CloneIn::clone_in_impl(&self.init, allocator, with_semantic_ids),
            test: CloneIn::clone_in_impl(&self.test, allocator, with_semantic_ids),
            update: CloneIn::clone_in_impl(&self.update, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForStatementInit<'_> {
    type Cloned = ForStatementInit<'new_alloc>;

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
            Self::VariableDeclaration(it) => ForStatementInit::VariableDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::MetaProperty(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ForStatementInit::from(CloneIn::clone_in_impl(
                self.to_expression(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForInStatement<'_> {
    type Cloned = ForInStatement<'new_alloc>;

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
        ForInStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForStatementLeft<'_> {
    type Cloned = ForStatementLeft<'new_alloc>;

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
            Self::VariableDeclaration(it) => ForStatementLeft::VariableDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => ForStatementLeft::from(CloneIn::clone_in_impl(
                self.to_assignment_target(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForOfStatement<'_> {
    type Cloned = ForOfStatement<'new_alloc>;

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
        ForOfStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#await: CloneIn::clone_in_impl(&self.r#await, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ContinueStatement<'_> {
    type Cloned = ContinueStatement<'new_alloc>;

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
        ContinueStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            label: CloneIn::clone_in_impl(&self.label, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BreakStatement<'_> {
    type Cloned = BreakStatement<'new_alloc>;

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
        BreakStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            label: CloneIn::clone_in_impl(&self.label, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ReturnStatement<'_> {
    type Cloned = ReturnStatement<'new_alloc>;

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
        ReturnStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WithStatement<'_> {
    type Cloned = WithStatement<'new_alloc>;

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
        WithStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            object: CloneIn::clone_in_impl(&self.object, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SwitchStatement<'_> {
    type Cloned = SwitchStatement<'new_alloc>;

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
        SwitchStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            discriminant: CloneIn::clone_in_impl(&self.discriminant, allocator, with_semantic_ids),
            cases: CloneIn::clone_in_impl(&self.cases, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SwitchCase<'_> {
    type Cloned = SwitchCase<'new_alloc>;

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
        SwitchCase {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            test: CloneIn::clone_in_impl(&self.test, allocator, with_semantic_ids),
            consequent: CloneIn::clone_in_impl(&self.consequent, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LabeledStatement<'_> {
    type Cloned = LabeledStatement<'new_alloc>;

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
        LabeledStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            label: CloneIn::clone_in_impl(&self.label, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ThrowStatement<'_> {
    type Cloned = ThrowStatement<'new_alloc>;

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
        ThrowStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TryStatement<'_> {
    type Cloned = TryStatement<'new_alloc>;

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
        TryStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            block: CloneIn::clone_in_impl(&self.block, allocator, with_semantic_ids),
            handler: CloneIn::clone_in_impl(&self.handler, allocator, with_semantic_ids),
            finalizer: CloneIn::clone_in_impl(&self.finalizer, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CatchClause<'_> {
    type Cloned = CatchClause<'new_alloc>;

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
        CatchClause {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            param: CloneIn::clone_in_impl(&self.param, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CatchParameter<'_> {
    type Cloned = CatchParameter<'new_alloc>;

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
        CatchParameter {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            pattern: CloneIn::clone_in_impl(&self.pattern, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for DebuggerStatement {
    type Cloned = DebuggerStatement;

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
        DebuggerStatement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingPattern<'_> {
    type Cloned = BindingPattern<'new_alloc>;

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
            Self::BindingIdentifier(it) => BindingPattern::BindingIdentifier(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ObjectPattern(it) => BindingPattern::ObjectPattern(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ArrayPattern(it) => BindingPattern::ArrayPattern(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::AssignmentPattern(it) => BindingPattern::AssignmentPattern(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentPattern<'_> {
    type Cloned = AssignmentPattern<'new_alloc>;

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
        AssignmentPattern {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectPattern<'_> {
    type Cloned = ObjectPattern<'new_alloc>;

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
        ObjectPattern {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            properties: CloneIn::clone_in_impl(&self.properties, allocator, with_semantic_ids),
            rest: CloneIn::clone_in_impl(&self.rest, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingProperty<'_> {
    type Cloned = BindingProperty<'new_alloc>;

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
        BindingProperty {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            shorthand: CloneIn::clone_in_impl(&self.shorthand, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayPattern<'_> {
    type Cloned = ArrayPattern<'new_alloc>;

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
        ArrayPattern {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            elements: CloneIn::clone_in_impl(&self.elements, allocator, with_semantic_ids),
            rest: CloneIn::clone_in_impl(&self.rest, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingRestElement<'_> {
    type Cloned = BindingRestElement<'new_alloc>;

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
        BindingRestElement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Function<'_> {
    type Cloned = Function<'new_alloc>;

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
        Function {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#type: CloneIn::clone_in_impl(&self.r#type, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            generator: CloneIn::clone_in_impl(&self.generator, allocator, with_semantic_ids),
            r#async: CloneIn::clone_in_impl(&self.r#async, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            this_param: CloneIn::clone_in_impl(&self.this_param, allocator, with_semantic_ids),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            pure: CloneIn::clone_in_impl(&self.pure, allocator, with_semantic_ids),
            pife: CloneIn::clone_in_impl(&self.pife, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FunctionType {
    type Cloned = FunctionType;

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

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameters<'_> {
    type Cloned = FormalParameters<'new_alloc>;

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
        FormalParameters {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            items: CloneIn::clone_in_impl(&self.items, allocator, with_semantic_ids),
            rest: CloneIn::clone_in_impl(&self.rest, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameter<'_> {
    type Cloned = FormalParameter<'new_alloc>;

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
        FormalParameter {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            decorators: CloneIn::clone_in_impl(&self.decorators, allocator, with_semantic_ids),
            pattern: CloneIn::clone_in_impl(&self.pattern, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            initializer: CloneIn::clone_in_impl(&self.initializer, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            accessibility: CloneIn::clone_in_impl(
                &self.accessibility,
                allocator,
                with_semantic_ids,
            ),
            readonly: CloneIn::clone_in_impl(&self.readonly, allocator, with_semantic_ids),
            r#override: CloneIn::clone_in_impl(&self.r#override, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameterKind {
    type Cloned = FormalParameterKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameterRest<'_> {
    type Cloned = FormalParameterRest<'new_alloc>;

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
        FormalParameterRest {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            decorators: CloneIn::clone_in_impl(&self.decorators, allocator, with_semantic_ids),
            rest: CloneIn::clone_in_impl(&self.rest, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FunctionBody<'_> {
    type Cloned = FunctionBody<'new_alloc>;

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
        FunctionBody {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            directives: CloneIn::clone_in_impl(&self.directives, allocator, with_semantic_ids),
            statements: CloneIn::clone_in_impl(&self.statements, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrowFunctionExpression<'_> {
    type Cloned = ArrowFunctionExpression<'new_alloc>;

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
        ArrowFunctionExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            r#async: CloneIn::clone_in_impl(&self.r#async, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            pure: CloneIn::clone_in_impl(&self.pure, allocator, with_semantic_ids),
            pife: CloneIn::clone_in_impl(&self.pife, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for YieldExpression<'_> {
    type Cloned = YieldExpression<'new_alloc>;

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
        YieldExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            delegate: CloneIn::clone_in_impl(&self.delegate, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Class<'_> {
    type Cloned = Class<'new_alloc>;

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
        Class {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#type: CloneIn::clone_in_impl(&self.r#type, allocator, with_semantic_ids),
            decorators: CloneIn::clone_in_impl(&self.decorators, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            super_class: CloneIn::clone_in_impl(&self.super_class, allocator, with_semantic_ids),
            super_type_arguments: CloneIn::clone_in_impl(
                &self.super_type_arguments,
                allocator,
                with_semantic_ids,
            ),
            implements: CloneIn::clone_in_impl(&self.implements, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            r#abstract: CloneIn::clone_in_impl(&self.r#abstract, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassType {
    type Cloned = ClassType;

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

impl<'new_alloc> CloneIn<'new_alloc> for ClassBody<'_> {
    type Cloned = ClassBody<'new_alloc>;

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
        ClassBody {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassElement<'_> {
    type Cloned = ClassElement<'new_alloc>;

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
            Self::StaticBlock(it) => {
                ClassElement::StaticBlock(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::MethodDefinition(it) => ClassElement::MethodDefinition(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::PropertyDefinition(it) => ClassElement::PropertyDefinition(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::AccessorProperty(it) => ClassElement::AccessorProperty(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSIndexSignature(it) => ClassElement::TSIndexSignature(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MethodDefinition<'_> {
    type Cloned = MethodDefinition<'new_alloc>;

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
        MethodDefinition {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#type: CloneIn::clone_in_impl(&self.r#type, allocator, with_semantic_ids),
            decorators: CloneIn::clone_in_impl(&self.decorators, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
            r#static: CloneIn::clone_in_impl(&self.r#static, allocator, with_semantic_ids),
            r#override: CloneIn::clone_in_impl(&self.r#override, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            accessibility: CloneIn::clone_in_impl(
                &self.accessibility,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MethodDefinitionType {
    type Cloned = MethodDefinitionType;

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

impl<'new_alloc> CloneIn<'new_alloc> for PropertyDefinition<'_> {
    type Cloned = PropertyDefinition<'new_alloc>;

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
        PropertyDefinition {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#type: CloneIn::clone_in_impl(&self.r#type, allocator, with_semantic_ids),
            decorators: CloneIn::clone_in_impl(&self.decorators, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
            r#static: CloneIn::clone_in_impl(&self.r#static, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            r#override: CloneIn::clone_in_impl(&self.r#override, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            definite: CloneIn::clone_in_impl(&self.definite, allocator, with_semantic_ids),
            readonly: CloneIn::clone_in_impl(&self.readonly, allocator, with_semantic_ids),
            accessibility: CloneIn::clone_in_impl(
                &self.accessibility,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PropertyDefinitionType {
    type Cloned = PropertyDefinitionType;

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

impl<'new_alloc> CloneIn<'new_alloc> for MethodDefinitionKind {
    type Cloned = MethodDefinitionKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for PrivateIdentifier<'_> {
    type Cloned = PrivateIdentifier<'new_alloc>;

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
        PrivateIdentifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for StaticBlock<'_> {
    type Cloned = StaticBlock<'new_alloc>;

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
        StaticBlock {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ModuleDeclaration<'_> {
    type Cloned = ModuleDeclaration<'new_alloc>;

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
            Self::ImportDeclaration(it) => ModuleDeclaration::ImportDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ExportAllDeclaration(it) => ModuleDeclaration::ExportAllDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ExportDefaultDeclaration(it) => ModuleDeclaration::ExportDefaultDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ExportNamedDeclaration(it) => ModuleDeclaration::ExportNamedDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSExportAssignment(it) => ModuleDeclaration::TSExportAssignment(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSNamespaceExportDeclaration(it) => {
                ModuleDeclaration::TSNamespaceExportDeclaration(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AccessorPropertyType {
    type Cloned = AccessorPropertyType;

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

impl<'new_alloc> CloneIn<'new_alloc> for AccessorProperty<'_> {
    type Cloned = AccessorProperty<'new_alloc>;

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
        AccessorProperty {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#type: CloneIn::clone_in_impl(&self.r#type, allocator, with_semantic_ids),
            decorators: CloneIn::clone_in_impl(&self.decorators, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
            r#static: CloneIn::clone_in_impl(&self.r#static, allocator, with_semantic_ids),
            r#override: CloneIn::clone_in_impl(&self.r#override, allocator, with_semantic_ids),
            definite: CloneIn::clone_in_impl(&self.definite, allocator, with_semantic_ids),
            accessibility: CloneIn::clone_in_impl(
                &self.accessibility,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportExpression<'_> {
    type Cloned = ImportExpression<'new_alloc>;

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
        ImportExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            source: CloneIn::clone_in_impl(&self.source, allocator, with_semantic_ids),
            options: CloneIn::clone_in_impl(&self.options, allocator, with_semantic_ids),
            phase: CloneIn::clone_in_impl(&self.phase, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportDeclaration<'_> {
    type Cloned = ImportDeclaration<'new_alloc>;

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
        ImportDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            specifiers: CloneIn::clone_in_impl(&self.specifiers, allocator, with_semantic_ids),
            source: CloneIn::clone_in_impl(&self.source, allocator, with_semantic_ids),
            phase: CloneIn::clone_in_impl(&self.phase, allocator, with_semantic_ids),
            with_clause: CloneIn::clone_in_impl(&self.with_clause, allocator, with_semantic_ids),
            import_kind: CloneIn::clone_in_impl(&self.import_kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportPhase {
    type Cloned = ImportPhase;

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

impl<'new_alloc> CloneIn<'new_alloc> for ImportDeclarationSpecifier<'_> {
    type Cloned = ImportDeclarationSpecifier<'new_alloc>;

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
            Self::ImportSpecifier(it) => ImportDeclarationSpecifier::ImportSpecifier(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ImportDefaultSpecifier(it) => ImportDeclarationSpecifier::ImportDefaultSpecifier(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ImportNamespaceSpecifier(it) => {
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportSpecifier<'_> {
    type Cloned = ImportSpecifier<'new_alloc>;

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
        ImportSpecifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            imported: CloneIn::clone_in_impl(&self.imported, allocator, with_semantic_ids),
            local: CloneIn::clone_in_impl(&self.local, allocator, with_semantic_ids),
            import_kind: CloneIn::clone_in_impl(&self.import_kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportDefaultSpecifier<'_> {
    type Cloned = ImportDefaultSpecifier<'new_alloc>;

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
        ImportDefaultSpecifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            local: CloneIn::clone_in_impl(&self.local, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportNamespaceSpecifier<'_> {
    type Cloned = ImportNamespaceSpecifier<'new_alloc>;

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
        ImportNamespaceSpecifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            local: CloneIn::clone_in_impl(&self.local, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WithClause<'_> {
    type Cloned = WithClause<'new_alloc>;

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
        WithClause {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            keyword: CloneIn::clone_in_impl(&self.keyword, allocator, with_semantic_ids),
            with_entries: CloneIn::clone_in_impl(&self.with_entries, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WithClauseKeyword {
    type Cloned = WithClauseKeyword;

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

impl<'new_alloc> CloneIn<'new_alloc> for ImportAttribute<'_> {
    type Cloned = ImportAttribute<'new_alloc>;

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
        ImportAttribute {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportAttributeKey<'_> {
    type Cloned = ImportAttributeKey<'new_alloc>;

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
            Self::Identifier(it) => ImportAttributeKey::Identifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::StringLiteral(it) => ImportAttributeKey::StringLiteral(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportNamedDeclaration<'_> {
    type Cloned = ExportNamedDeclaration<'new_alloc>;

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
        ExportNamedDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            declaration: CloneIn::clone_in_impl(&self.declaration, allocator, with_semantic_ids),
            specifiers: CloneIn::clone_in_impl(&self.specifiers, allocator, with_semantic_ids),
            source: CloneIn::clone_in_impl(&self.source, allocator, with_semantic_ids),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, allocator, with_semantic_ids),
            with_clause: CloneIn::clone_in_impl(&self.with_clause, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportDefaultDeclaration<'_> {
    type Cloned = ExportDefaultDeclaration<'new_alloc>;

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
        ExportDefaultDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            declaration: CloneIn::clone_in_impl(&self.declaration, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportAllDeclaration<'_> {
    type Cloned = ExportAllDeclaration<'new_alloc>;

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
        ExportAllDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            exported: CloneIn::clone_in_impl(&self.exported, allocator, with_semantic_ids),
            source: CloneIn::clone_in_impl(&self.source, allocator, with_semantic_ids),
            with_clause: CloneIn::clone_in_impl(&self.with_clause, allocator, with_semantic_ids),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportSpecifier<'_> {
    type Cloned = ExportSpecifier<'new_alloc>;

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
        ExportSpecifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            local: CloneIn::clone_in_impl(&self.local, allocator, with_semantic_ids),
            exported: CloneIn::clone_in_impl(&self.exported, allocator, with_semantic_ids),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportDefaultDeclarationKind<'_> {
    type Cloned = ExportDefaultDeclarationKind<'new_alloc>;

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
            Self::FunctionDeclaration(it) => ExportDefaultDeclarationKind::FunctionDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ClassDeclaration(it) => ExportDefaultDeclarationKind::ClassDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSInterfaceDeclaration(it) => {
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::MetaProperty(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ExportDefaultDeclarationKind::from(
                CloneIn::clone_in_impl(self.to_expression(), allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ModuleExportName<'_> {
    type Cloned = ModuleExportName<'new_alloc>;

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
            Self::IdentifierName(it) => ModuleExportName::IdentifierName(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::IdentifierReference(it) => ModuleExportName::IdentifierReference(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::StringLiteral(it) => ModuleExportName::StringLiteral(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for V8IntrinsicExpression<'_> {
    type Cloned = V8IntrinsicExpression<'new_alloc>;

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
        V8IntrinsicExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            arguments: CloneIn::clone_in_impl(&self.arguments, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BooleanLiteral {
    type Cloned = BooleanLiteral;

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
        BooleanLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NullLiteral {
    type Cloned = NullLiteral;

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
        NullLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NumericLiteral<'_> {
    type Cloned = NumericLiteral<'new_alloc>;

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
        NumericLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            raw: CloneIn::clone_in_impl(&self.raw, allocator, with_semantic_ids),
            base: CloneIn::clone_in_impl(&self.base, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for StringLiteral<'_> {
    type Cloned = StringLiteral<'new_alloc>;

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
        StringLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            raw: CloneIn::clone_in_impl(&self.raw, allocator, with_semantic_ids),
            lone_surrogates: CloneIn::clone_in_impl(
                &self.lone_surrogates,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BigIntLiteral<'_> {
    type Cloned = BigIntLiteral<'new_alloc>;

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
        BigIntLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            raw: CloneIn::clone_in_impl(&self.raw, allocator, with_semantic_ids),
            base: CloneIn::clone_in_impl(&self.base, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExpLiteral<'_> {
    type Cloned = RegExpLiteral<'new_alloc>;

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
        RegExpLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            regex: CloneIn::clone_in_impl(&self.regex, allocator, with_semantic_ids),
            raw: CloneIn::clone_in_impl(&self.raw, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExp<'_> {
    type Cloned = RegExp<'new_alloc>;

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
        RegExp {
            pattern: CloneIn::clone_in_impl(&self.pattern, allocator, with_semantic_ids),
            flags: CloneIn::clone_in_impl(&self.flags, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExpPattern<'_> {
    type Cloned = RegExpPattern<'new_alloc>;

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
        RegExpPattern {
            text: CloneIn::clone_in_impl(&self.text, allocator, with_semantic_ids),
            pattern: CloneIn::clone_in_impl(&self.pattern, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXElement<'_> {
    type Cloned = JSXElement<'new_alloc>;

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
        JSXElement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            opening_element: CloneIn::clone_in_impl(
                &self.opening_element,
                allocator,
                with_semantic_ids,
            ),
            children: CloneIn::clone_in_impl(&self.children, allocator, with_semantic_ids),
            closing_element: CloneIn::clone_in_impl(
                &self.closing_element,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXOpeningElement<'_> {
    type Cloned = JSXOpeningElement<'new_alloc>;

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
        JSXOpeningElement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
            attributes: CloneIn::clone_in_impl(&self.attributes, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXClosingElement<'_> {
    type Cloned = JSXClosingElement<'new_alloc>;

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
        JSXClosingElement {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXFragment<'_> {
    type Cloned = JSXFragment<'new_alloc>;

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
        JSXFragment {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            opening_fragment: CloneIn::clone_in_impl(
                &self.opening_fragment,
                allocator,
                with_semantic_ids,
            ),
            children: CloneIn::clone_in_impl(&self.children, allocator, with_semantic_ids),
            closing_fragment: CloneIn::clone_in_impl(
                &self.closing_fragment,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXOpeningFragment {
    type Cloned = JSXOpeningFragment;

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
        JSXOpeningFragment {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXClosingFragment {
    type Cloned = JSXClosingFragment;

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
        JSXClosingFragment {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXElementName<'_> {
    type Cloned = JSXElementName<'new_alloc>;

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
            Self::Identifier(it) => {
                JSXElementName::Identifier(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::IdentifierReference(it) => JSXElementName::IdentifierReference(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::NamespacedName(it) => JSXElementName::NamespacedName(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::MemberExpression(it) => JSXElementName::MemberExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ThisExpression(it) => JSXElementName::ThisExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXNamespacedName<'_> {
    type Cloned = JSXNamespacedName<'new_alloc>;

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
        JSXNamespacedName {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            namespace: CloneIn::clone_in_impl(&self.namespace, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXMemberExpression<'_> {
    type Cloned = JSXMemberExpression<'new_alloc>;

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
        JSXMemberExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            object: CloneIn::clone_in_impl(&self.object, allocator, with_semantic_ids),
            property: CloneIn::clone_in_impl(&self.property, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXMemberExpressionObject<'_> {
    type Cloned = JSXMemberExpressionObject<'new_alloc>;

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
            Self::IdentifierReference(it) => JSXMemberExpressionObject::IdentifierReference(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::MemberExpression(it) => JSXMemberExpressionObject::MemberExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::ThisExpression(it) => JSXMemberExpressionObject::ThisExpression(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXExpressionContainer<'_> {
    type Cloned = JSXExpressionContainer<'new_alloc>;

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
        JSXExpressionContainer {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXExpression<'_> {
    type Cloned = JSXExpression<'new_alloc>;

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
            Self::EmptyExpression(it) => JSXExpression::EmptyExpression(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::MetaProperty(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => JSXExpression::from(CloneIn::clone_in_impl(
                self.to_expression(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXEmptyExpression {
    type Cloned = JSXEmptyExpression;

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
        JSXEmptyExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttributeItem<'_> {
    type Cloned = JSXAttributeItem<'new_alloc>;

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
            Self::Attribute(it) => JSXAttributeItem::Attribute(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::SpreadAttribute(it) => JSXAttributeItem::SpreadAttribute(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttribute<'_> {
    type Cloned = JSXAttribute<'new_alloc>;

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
        JSXAttribute {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXSpreadAttribute<'_> {
    type Cloned = JSXSpreadAttribute<'new_alloc>;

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
        JSXSpreadAttribute {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            argument: CloneIn::clone_in_impl(&self.argument, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttributeName<'_> {
    type Cloned = JSXAttributeName<'new_alloc>;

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
            Self::Identifier(it) => JSXAttributeName::Identifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::NamespacedName(it) => JSXAttributeName::NamespacedName(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttributeValue<'_> {
    type Cloned = JSXAttributeValue<'new_alloc>;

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
            Self::StringLiteral(it) => JSXAttributeValue::StringLiteral(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ExpressionContainer(it) => JSXAttributeValue::ExpressionContainer(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::Element(it) => {
                JSXAttributeValue::Element(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Fragment(it) => JSXAttributeValue::Fragment(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXIdentifier<'_> {
    type Cloned = JSXIdentifier<'new_alloc>;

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
        JSXIdentifier {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXChild<'_> {
    type Cloned = JSXChild<'new_alloc>;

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
            Self::Text(it) => {
                JSXChild::Text(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Element(it) => {
                JSXChild::Element(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::Fragment(it) => {
                JSXChild::Fragment(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ExpressionContainer(it) => JSXChild::ExpressionContainer(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::Spread(it) => {
                JSXChild::Spread(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXSpreadChild<'_> {
    type Cloned = JSXSpreadChild<'new_alloc>;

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
        JSXSpreadChild {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXText<'_> {
    type Cloned = JSXText<'new_alloc>;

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
        JSXText {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            value: CloneIn::clone_in_impl(&self.value, allocator, with_semantic_ids),
            raw: CloneIn::clone_in_impl(&self.raw, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSThisParameter<'_> {
    type Cloned = TSThisParameter<'new_alloc>;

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
        TSThisParameter {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            this_span: CloneIn::clone_in_impl(&self.this_span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumDeclaration<'_> {
    type Cloned = TSEnumDeclaration<'new_alloc>;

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
        TSEnumDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            r#const: CloneIn::clone_in_impl(&self.r#const, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumBody<'_> {
    type Cloned = TSEnumBody<'new_alloc>;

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
        TSEnumBody {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            members: CloneIn::clone_in_impl(&self.members, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumMember<'_> {
    type Cloned = TSEnumMember<'new_alloc>;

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
        TSEnumMember {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            initializer: CloneIn::clone_in_impl(&self.initializer, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumMemberName<'_> {
    type Cloned = TSEnumMemberName<'new_alloc>;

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
            Self::Identifier(it) => TSEnumMemberName::Identifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::String(it) => {
                TSEnumMemberName::String(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ComputedString(it) => TSEnumMemberName::ComputedString(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::ComputedTemplateString(it) => TSEnumMemberName::ComputedTemplateString(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeAnnotation<'_> {
    type Cloned = TSTypeAnnotation<'new_alloc>;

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
        TSTypeAnnotation {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSLiteralType<'_> {
    type Cloned = TSLiteralType<'new_alloc>;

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
        TSLiteralType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            literal: CloneIn::clone_in_impl(&self.literal, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSLiteral<'_> {
    type Cloned = TSLiteral<'new_alloc>;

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
            Self::BooleanLiteral(it) => {
                TSLiteral::BooleanLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::NumericLiteral(it) => {
                TSLiteral::NumericLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::BigIntLiteral(it) => {
                TSLiteral::BigIntLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::StringLiteral(it) => {
                TSLiteral::StringLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TemplateLiteral(it) => {
                TSLiteral::TemplateLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::UnaryExpression(it) => {
                TSLiteral::UnaryExpression(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSType<'_> {
    type Cloned = TSType<'new_alloc>;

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
            Self::TSAnyKeyword(it) => {
                TSType::TSAnyKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSBigIntKeyword(it) => {
                TSType::TSBigIntKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSBooleanKeyword(it) => {
                TSType::TSBooleanKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSIntrinsicKeyword(it) => {
                TSType::TSIntrinsicKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSNeverKeyword(it) => {
                TSType::TSNeverKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSNullKeyword(it) => {
                TSType::TSNullKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSNumberKeyword(it) => {
                TSType::TSNumberKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSObjectKeyword(it) => {
                TSType::TSObjectKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSStringKeyword(it) => {
                TSType::TSStringKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSSymbolKeyword(it) => {
                TSType::TSSymbolKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSUndefinedKeyword(it) => {
                TSType::TSUndefinedKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSUnknownKeyword(it) => {
                TSType::TSUnknownKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSVoidKeyword(it) => {
                TSType::TSVoidKeyword(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSArrayType(it) => {
                TSType::TSArrayType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSConditionalType(it) => {
                TSType::TSConditionalType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSConstructorType(it) => {
                TSType::TSConstructorType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSFunctionType(it) => {
                TSType::TSFunctionType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSImportType(it) => {
                TSType::TSImportType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSIndexedAccessType(it) => TSType::TSIndexedAccessType(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSInferType(it) => {
                TSType::TSInferType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSIntersectionType(it) => {
                TSType::TSIntersectionType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSLiteralType(it) => {
                TSType::TSLiteralType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSMappedType(it) => {
                TSType::TSMappedType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSNamedTupleMember(it) => {
                TSType::TSNamedTupleMember(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTemplateLiteralType(it) => TSType::TSTemplateLiteralType(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSThisType(it) => {
                TSType::TSThisType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTupleType(it) => {
                TSType::TSTupleType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTypeLiteral(it) => {
                TSType::TSTypeLiteral(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTypeOperatorType(it) => {
                TSType::TSTypeOperatorType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTypePredicate(it) => {
                TSType::TSTypePredicate(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTypeQuery(it) => {
                TSType::TSTypeQuery(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSTypeReference(it) => {
                TSType::TSTypeReference(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSUnionType(it) => {
                TSType::TSUnionType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSParenthesizedType(it) => TSType::TSParenthesizedType(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::JSDocNullableType(it) => {
                TSType::JSDocNullableType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::JSDocNonNullableType(it) => TSType::JSDocNonNullableType(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::JSDocUnknownType(it) => {
                TSType::JSDocUnknownType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSConditionalType<'_> {
    type Cloned = TSConditionalType<'new_alloc>;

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
        TSConditionalType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            check_type: CloneIn::clone_in_impl(&self.check_type, allocator, with_semantic_ids),
            extends_type: CloneIn::clone_in_impl(&self.extends_type, allocator, with_semantic_ids),
            true_type: CloneIn::clone_in_impl(&self.true_type, allocator, with_semantic_ids),
            false_type: CloneIn::clone_in_impl(&self.false_type, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSUnionType<'_> {
    type Cloned = TSUnionType<'new_alloc>;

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
        TSUnionType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            types: CloneIn::clone_in_impl(&self.types, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIntersectionType<'_> {
    type Cloned = TSIntersectionType<'new_alloc>;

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
        TSIntersectionType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            types: CloneIn::clone_in_impl(&self.types, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSParenthesizedType<'_> {
    type Cloned = TSParenthesizedType<'new_alloc>;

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
        TSParenthesizedType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeOperator<'_> {
    type Cloned = TSTypeOperator<'new_alloc>;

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
        TSTypeOperator {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            operator: CloneIn::clone_in_impl(&self.operator, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeOperatorOperator {
    type Cloned = TSTypeOperatorOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSArrayType<'_> {
    type Cloned = TSArrayType<'new_alloc>;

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
        TSArrayType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            element_type: CloneIn::clone_in_impl(&self.element_type, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIndexedAccessType<'_> {
    type Cloned = TSIndexedAccessType<'new_alloc>;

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
        TSIndexedAccessType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            object_type: CloneIn::clone_in_impl(&self.object_type, allocator, with_semantic_ids),
            index_type: CloneIn::clone_in_impl(&self.index_type, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTupleType<'_> {
    type Cloned = TSTupleType<'new_alloc>;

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
        TSTupleType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            element_types: CloneIn::clone_in_impl(
                &self.element_types,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNamedTupleMember<'_> {
    type Cloned = TSNamedTupleMember<'new_alloc>;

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
        TSNamedTupleMember {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            label: CloneIn::clone_in_impl(&self.label, allocator, with_semantic_ids),
            element_type: CloneIn::clone_in_impl(&self.element_type, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSOptionalType<'_> {
    type Cloned = TSOptionalType<'new_alloc>;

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
        TSOptionalType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSRestType<'_> {
    type Cloned = TSRestType<'new_alloc>;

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
        TSRestType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTupleElement<'_> {
    type Cloned = TSTupleElement<'new_alloc>;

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
            Self::TSOptionalType(it) => TSTupleElement::TSOptionalType(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSRestType(it) => {
                TSTupleElement::TSRestType(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::TSAnyKeyword(_)
            | Self::TSBigIntKeyword(_)
            | Self::TSBooleanKeyword(_)
            | Self::TSIntrinsicKeyword(_)
            | Self::TSNeverKeyword(_)
            | Self::TSNullKeyword(_)
            | Self::TSNumberKeyword(_)
            | Self::TSObjectKeyword(_)
            | Self::TSStringKeyword(_)
            | Self::TSSymbolKeyword(_)
            | Self::TSUndefinedKeyword(_)
            | Self::TSUnknownKeyword(_)
            | Self::TSVoidKeyword(_)
            | Self::TSArrayType(_)
            | Self::TSConditionalType(_)
            | Self::TSConstructorType(_)
            | Self::TSFunctionType(_)
            | Self::TSImportType(_)
            | Self::TSIndexedAccessType(_)
            | Self::TSInferType(_)
            | Self::TSIntersectionType(_)
            | Self::TSLiteralType(_)
            | Self::TSMappedType(_)
            | Self::TSNamedTupleMember(_)
            | Self::TSTemplateLiteralType(_)
            | Self::TSThisType(_)
            | Self::TSTupleType(_)
            | Self::TSTypeLiteral(_)
            | Self::TSTypeOperatorType(_)
            | Self::TSTypePredicate(_)
            | Self::TSTypeQuery(_)
            | Self::TSTypeReference(_)
            | Self::TSUnionType(_)
            | Self::TSParenthesizedType(_)
            | Self::JSDocNullableType(_)
            | Self::JSDocNonNullableType(_)
            | Self::JSDocUnknownType(_) => TSTupleElement::from(CloneIn::clone_in_impl(
                self.to_ts_type(),
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSAnyKeyword {
    type Cloned = TSAnyKeyword;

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
        TSAnyKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSStringKeyword {
    type Cloned = TSStringKeyword;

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
        TSStringKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSBooleanKeyword {
    type Cloned = TSBooleanKeyword;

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
        TSBooleanKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNumberKeyword {
    type Cloned = TSNumberKeyword;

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
        TSNumberKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNeverKeyword {
    type Cloned = TSNeverKeyword;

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
        TSNeverKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIntrinsicKeyword {
    type Cloned = TSIntrinsicKeyword;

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
        TSIntrinsicKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSUnknownKeyword {
    type Cloned = TSUnknownKeyword;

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
        TSUnknownKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNullKeyword {
    type Cloned = TSNullKeyword;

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
        TSNullKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSUndefinedKeyword {
    type Cloned = TSUndefinedKeyword;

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
        TSUndefinedKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSVoidKeyword {
    type Cloned = TSVoidKeyword;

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
        TSVoidKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSSymbolKeyword {
    type Cloned = TSSymbolKeyword;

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
        TSSymbolKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSThisType {
    type Cloned = TSThisType;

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
        TSThisType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSObjectKeyword {
    type Cloned = TSObjectKeyword;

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
        TSObjectKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSBigIntKeyword {
    type Cloned = TSBigIntKeyword;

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
        TSBigIntKeyword {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeReference<'_> {
    type Cloned = TSTypeReference<'new_alloc>;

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
        TSTypeReference {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_name: CloneIn::clone_in_impl(&self.type_name, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeName<'_> {
    type Cloned = TSTypeName<'new_alloc>;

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
            Self::IdentifierReference(it) => TSTypeName::IdentifierReference(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::QualifiedName(it) => {
                TSTypeName::QualifiedName(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
            Self::ThisExpression(it) => {
                TSTypeName::ThisExpression(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSQualifiedName<'_> {
    type Cloned = TSQualifiedName<'new_alloc>;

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
        TSQualifiedName {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeParameterInstantiation<'_> {
    type Cloned = TSTypeParameterInstantiation<'new_alloc>;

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
        TSTypeParameterInstantiation {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeParameter<'_> {
    type Cloned = TSTypeParameter<'new_alloc>;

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
        TSTypeParameter {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            constraint: CloneIn::clone_in_impl(&self.constraint, allocator, with_semantic_ids),
            default: CloneIn::clone_in_impl(&self.default, allocator, with_semantic_ids),
            r#in: CloneIn::clone_in_impl(&self.r#in, allocator, with_semantic_ids),
            out: CloneIn::clone_in_impl(&self.out, allocator, with_semantic_ids),
            r#const: CloneIn::clone_in_impl(&self.r#const, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeParameterDeclaration<'_> {
    type Cloned = TSTypeParameterDeclaration<'new_alloc>;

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
        TSTypeParameterDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeAliasDeclaration<'_> {
    type Cloned = TSTypeAliasDeclaration<'new_alloc>;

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
        TSTypeAliasDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSAccessibility {
    type Cloned = TSAccessibility;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSClassImplements<'_> {
    type Cloned = TSClassImplements<'new_alloc>;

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
        TSClassImplements {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInterfaceDeclaration<'_> {
    type Cloned = TSInterfaceDeclaration<'new_alloc>;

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
        TSInterfaceDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            extends: CloneIn::clone_in_impl(&self.extends, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInterfaceBody<'_> {
    type Cloned = TSInterfaceBody<'new_alloc>;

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
        TSInterfaceBody {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSPropertySignature<'_> {
    type Cloned = TSPropertySignature<'new_alloc>;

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
        TSPropertySignature {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            readonly: CloneIn::clone_in_impl(&self.readonly, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSSignature<'_> {
    type Cloned = TSSignature<'new_alloc>;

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
            Self::TSIndexSignature(it) => TSSignature::TSIndexSignature(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::TSPropertySignature(it) => TSSignature::TSPropertySignature(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSCallSignatureDeclaration(it) => TSSignature::TSCallSignatureDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSConstructSignatureDeclaration(it) => {
                TSSignature::TSConstructSignatureDeclaration(CloneIn::clone_in_impl(
                    it,
                    allocator,
                    with_semantic_ids,
                ))
            }
            Self::TSMethodSignature(it) => TSSignature::TSMethodSignature(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIndexSignature<'_> {
    type Cloned = TSIndexSignature<'new_alloc>;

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
        TSIndexSignature {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            parameters: CloneIn::clone_in_impl(&self.parameters, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            readonly: CloneIn::clone_in_impl(&self.readonly, allocator, with_semantic_ids),
            r#static: CloneIn::clone_in_impl(&self.r#static, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSCallSignatureDeclaration<'_> {
    type Cloned = TSCallSignatureDeclaration<'new_alloc>;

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
        TSCallSignatureDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            this_param: CloneIn::clone_in_impl(&self.this_param, allocator, with_semantic_ids),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSMethodSignatureKind {
    type Cloned = TSMethodSignatureKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSMethodSignature<'_> {
    type Cloned = TSMethodSignature<'new_alloc>;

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
        TSMethodSignature {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            computed: CloneIn::clone_in_impl(&self.computed, allocator, with_semantic_ids),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            this_param: CloneIn::clone_in_impl(&self.this_param, allocator, with_semantic_ids),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSConstructSignatureDeclaration<'_> {
    type Cloned = TSConstructSignatureDeclaration<'new_alloc>;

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
        TSConstructSignatureDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIndexSignatureName<'_> {
    type Cloned = TSIndexSignatureName<'new_alloc>;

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
        TSIndexSignatureName {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            name: CloneIn::clone_in_impl(&self.name, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInterfaceHeritage<'_> {
    type Cloned = TSInterfaceHeritage<'new_alloc>;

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
        TSInterfaceHeritage {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypePredicate<'_> {
    type Cloned = TSTypePredicate<'new_alloc>;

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
        TSTypePredicate {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            parameter_name: CloneIn::clone_in_impl(
                &self.parameter_name,
                allocator,
                with_semantic_ids,
            ),
            asserts: CloneIn::clone_in_impl(&self.asserts, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypePredicateName<'_> {
    type Cloned = TSTypePredicateName<'new_alloc>;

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
            Self::Identifier(it) => TSTypePredicateName::Identifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::This(it) => {
                TSTypePredicateName::This(CloneIn::clone_in_impl(it, allocator, with_semantic_ids))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleDeclaration<'_> {
    type Cloned = TSModuleDeclaration<'new_alloc>;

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
        TSModuleDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleDeclarationKind {
    type Cloned = TSModuleDeclarationKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleDeclarationName<'_> {
    type Cloned = TSModuleDeclarationName<'new_alloc>;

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
            Self::Identifier(it) => TSModuleDeclarationName::Identifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::StringLiteral(it) => TSModuleDeclarationName::StringLiteral(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleDeclarationBody<'_> {
    type Cloned = TSModuleDeclarationBody<'new_alloc>;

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
            Self::TSModuleDeclaration(it) => TSModuleDeclarationBody::TSModuleDeclaration(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::TSModuleBlock(it) => TSModuleDeclarationBody::TSModuleBlock(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSGlobalDeclaration<'_> {
    type Cloned = TSGlobalDeclaration<'new_alloc>;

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
        TSGlobalDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            global_span: CloneIn::clone_in_impl(&self.global_span, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
            declare: CloneIn::clone_in_impl(&self.declare, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleBlock<'_> {
    type Cloned = TSModuleBlock<'new_alloc>;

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
        TSModuleBlock {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            directives: CloneIn::clone_in_impl(&self.directives, allocator, with_semantic_ids),
            body: CloneIn::clone_in_impl(&self.body, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeLiteral<'_> {
    type Cloned = TSTypeLiteral<'new_alloc>;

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
        TSTypeLiteral {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            members: CloneIn::clone_in_impl(&self.members, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInferType<'_> {
    type Cloned = TSInferType<'new_alloc>;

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
        TSInferType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_parameter: CloneIn::clone_in_impl(
                &self.type_parameter,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQuery<'_> {
    type Cloned = TSTypeQuery<'new_alloc>;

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
        TSTypeQuery {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expr_name: CloneIn::clone_in_impl(&self.expr_name, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQueryExprName<'_> {
    type Cloned = TSTypeQueryExprName<'new_alloc>;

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
            Self::TSImportType(it) => TSTypeQueryExprName::TSImportType(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::IdentifierReference(_) | Self::QualifiedName(_) | Self::ThisExpression(_) => {
                TSTypeQueryExprName::from(CloneIn::clone_in_impl(
                    self.to_ts_type_name(),
                    allocator,
                    with_semantic_ids,
                ))
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportType<'_> {
    type Cloned = TSImportType<'new_alloc>;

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
        TSImportType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            source: CloneIn::clone_in_impl(&self.source, allocator, with_semantic_ids),
            options: CloneIn::clone_in_impl(&self.options, allocator, with_semantic_ids),
            qualifier: CloneIn::clone_in_impl(&self.qualifier, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportTypeQualifier<'_> {
    type Cloned = TSImportTypeQualifier<'new_alloc>;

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
            Self::Identifier(it) => TSImportTypeQualifier::Identifier(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
            Self::QualifiedName(it) => TSImportTypeQualifier::QualifiedName(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportTypeQualifiedName<'_> {
    type Cloned = TSImportTypeQualifiedName<'new_alloc>;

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
        TSImportTypeQualifiedName {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            left: CloneIn::clone_in_impl(&self.left, allocator, with_semantic_ids),
            right: CloneIn::clone_in_impl(&self.right, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSFunctionType<'_> {
    type Cloned = TSFunctionType<'new_alloc>;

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
        TSFunctionType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            this_param: CloneIn::clone_in_impl(&self.this_param, allocator, with_semantic_ids),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSConstructorType<'_> {
    type Cloned = TSConstructorType<'new_alloc>;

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
        TSConstructorType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            r#abstract: CloneIn::clone_in_impl(&self.r#abstract, allocator, with_semantic_ids),
            type_parameters: CloneIn::clone_in_impl(
                &self.type_parameters,
                allocator,
                with_semantic_ids,
            ),
            params: CloneIn::clone_in_impl(&self.params, allocator, with_semantic_ids),
            return_type: CloneIn::clone_in_impl(&self.return_type, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSMappedType<'_> {
    type Cloned = TSMappedType<'new_alloc>;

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
        TSMappedType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            key: CloneIn::clone_in_impl(&self.key, allocator, with_semantic_ids),
            constraint: CloneIn::clone_in_impl(&self.constraint, allocator, with_semantic_ids),
            name_type: CloneIn::clone_in_impl(&self.name_type, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            optional: CloneIn::clone_in_impl(&self.optional, allocator, with_semantic_ids),
            readonly: CloneIn::clone_in_impl(&self.readonly, allocator, with_semantic_ids),
            scope_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.scope_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSMappedTypeModifierOperator {
    type Cloned = TSMappedTypeModifierOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSTemplateLiteralType<'_> {
    type Cloned = TSTemplateLiteralType<'new_alloc>;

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
        TSTemplateLiteralType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            quasis: CloneIn::clone_in_impl(&self.quasis, allocator, with_semantic_ids),
            types: CloneIn::clone_in_impl(&self.types, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSAsExpression<'_> {
    type Cloned = TSAsExpression<'new_alloc>;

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
        TSAsExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSSatisfiesExpression<'_> {
    type Cloned = TSSatisfiesExpression<'new_alloc>;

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
        TSSatisfiesExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeAssertion<'_> {
    type Cloned = TSTypeAssertion<'new_alloc>;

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
        TSTypeAssertion {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportEqualsDeclaration<'_> {
    type Cloned = TSImportEqualsDeclaration<'new_alloc>;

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
        TSImportEqualsDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
            module_reference: CloneIn::clone_in_impl(
                &self.module_reference,
                allocator,
                with_semantic_ids,
            ),
            import_kind: CloneIn::clone_in_impl(&self.import_kind, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleReference<'_> {
    type Cloned = TSModuleReference<'new_alloc>;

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
            Self::ExternalModuleReference(it) => TSModuleReference::ExternalModuleReference(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::IdentifierReference(it) => TSModuleReference::IdentifierReference(
                CloneIn::clone_in_impl(it, allocator, with_semantic_ids),
            ),
            Self::QualifiedName(it) => TSModuleReference::QualifiedName(CloneIn::clone_in_impl(
                it,
                allocator,
                with_semantic_ids,
            )),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSExternalModuleReference<'_> {
    type Cloned = TSExternalModuleReference<'new_alloc>;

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
        TSExternalModuleReference {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNonNullExpression<'_> {
    type Cloned = TSNonNullExpression<'new_alloc>;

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
        TSNonNullExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Decorator<'_> {
    type Cloned = Decorator<'new_alloc>;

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
        Decorator {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSExportAssignment<'_> {
    type Cloned = TSExportAssignment<'new_alloc>;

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
        TSExportAssignment {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNamespaceExportDeclaration<'_> {
    type Cloned = TSNamespaceExportDeclaration<'new_alloc>;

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
        TSNamespaceExportDeclaration {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            id: CloneIn::clone_in_impl(&self.id, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInstantiationExpression<'_> {
    type Cloned = TSInstantiationExpression<'new_alloc>;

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
        TSInstantiationExpression {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            expression: CloneIn::clone_in_impl(&self.expression, allocator, with_semantic_ids),
            type_arguments: CloneIn::clone_in_impl(
                &self.type_arguments,
                allocator,
                with_semantic_ids,
            ),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportOrExportKind {
    type Cloned = ImportOrExportKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for JSDocNullableType<'_> {
    type Cloned = JSDocNullableType<'new_alloc>;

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
        JSDocNullableType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            postfix: CloneIn::clone_in_impl(&self.postfix, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSDocNonNullableType<'_> {
    type Cloned = JSDocNonNullableType<'new_alloc>;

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
        JSDocNonNullableType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            type_annotation: CloneIn::clone_in_impl(
                &self.type_annotation,
                allocator,
                with_semantic_ids,
            ),
            postfix: CloneIn::clone_in_impl(&self.postfix, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSDocUnknownType {
    type Cloned = JSDocUnknownType;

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
        JSDocUnknownType {
            node_id: if with_semantic_ids {
                CloneIn::clone_in_impl(&self.node_id, allocator, with_semantic_ids)
            } else {
                Default::default()
            },
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CommentKind {
    type Cloned = CommentKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for CommentPosition {
    type Cloned = CommentPosition;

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

impl<'new_alloc> CloneIn<'new_alloc> for CommentContent {
    type Cloned = CommentContent;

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

impl<'new_alloc> CloneIn<'new_alloc> for Comment {
    type Cloned = Comment;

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
        Comment {
            span: CloneIn::clone_in_impl(&self.span, allocator, with_semantic_ids),
            attached_to: CloneIn::clone_in_impl(&self.attached_to, allocator, with_semantic_ids),
            kind: CloneIn::clone_in_impl(&self.kind, allocator, with_semantic_ids),
            position: CloneIn::clone_in_impl(&self.position, allocator, with_semantic_ids),
            newlines: CloneIn::clone_in_impl(&self.newlines, allocator, with_semantic_ids),
            content: CloneIn::clone_in_impl(&self.content, allocator, with_semantic_ids),
        }
    }
}
