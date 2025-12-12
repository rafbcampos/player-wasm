//! Expression AST types
//!
//! Defines the Abstract Syntax Tree for Player expressions.

// Allow missing docs on enum variant fields - the variant doc is sufficient
#![allow(missing_docs)]

use crate::types::binding::BindingPath;

/// Expression AST node
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Null literal
    Null,
    /// Boolean literal
    Bool(bool),
    /// Number literal
    Number(f64),
    /// String literal
    String(String),
    /// Binding reference
    Binding(BindingPath),
    /// Binary operation
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// Unary operation
    Unary { op: UnaryOp, operand: Box<Expr> },
    /// Ternary conditional
    Conditional {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
    },
    /// Function call
    Call { name: String, args: Vec<Expr> },
    /// Array literal
    Array(Vec<Expr>),
    /// Object literal
    Object(Vec<(String, Expr)>),
    /// Property access
    Member { object: Box<Expr>, property: String },
    /// Computed property access
    Index { object: Box<Expr>, index: Box<Expr> },
    /// Assignment
    Assignment {
        binding: BindingPath,
        value: Box<Expr>,
    },
}

/// Binary operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// Addition `+`
    Add,
    /// Subtraction `-`
    Sub,
    /// Multiplication `*`
    Mul,
    /// Division `/`
    Div,
    /// Modulo `%`
    Mod,
    /// Less than `<`
    Lt,
    /// Less than or equal `<=`
    LtEq,
    /// Greater than `>`
    Gt,
    /// Greater than or equal `>=`
    GtEq,
    /// Loose equality `==`
    Eq,
    /// Loose inequality `!=`
    NotEq,
    /// Strict equality `===`
    StrictEq,
    /// Strict inequality `!==`
    StrictNotEq,
    /// Logical AND `&&`
    And,
    /// Logical OR `||`
    Or,
    /// Nullish coalescing `??`
    NullishCoalesce,
}

impl BinaryOp {
    /// Get operator precedence (higher = binds tighter)
    pub fn precedence(&self) -> u8 {
        match self {
            Self::Or => 1,
            Self::NullishCoalesce => 2,
            Self::And => 3,
            Self::Eq | Self::NotEq | Self::StrictEq | Self::StrictNotEq => 4,
            Self::Lt | Self::LtEq | Self::Gt | Self::GtEq => 5,
            Self::Add | Self::Sub => 6,
            Self::Mul | Self::Div | Self::Mod => 7,
        }
    }

    /// Check if operator is right-associative
    pub fn is_right_associative(&self) -> bool {
        matches!(self, Self::NullishCoalesce)
    }
}

/// Unary operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// Logical NOT
    Not,
    /// Numeric negation
    Neg,
    /// Typeof
    TypeOf,
}

impl Expr {
    /// Check if this expression is a literal
    pub fn is_literal(&self) -> bool {
        matches!(
            self,
            Expr::Null | Expr::Bool(_) | Expr::Number(_) | Expr::String(_)
        )
    }

    /// Check if this expression has side effects
    pub fn has_side_effects(&self) -> bool {
        match self {
            Expr::Call { .. } | Expr::Assignment { .. } => true,
            Expr::Binary { left, right, .. } => {
                left.has_side_effects() || right.has_side_effects()
            }
            Expr::Unary { operand, .. } => operand.has_side_effects(),
            Expr::Conditional {
                condition,
                then_branch,
                else_branch,
            } => {
                condition.has_side_effects()
                    || then_branch.has_side_effects()
                    || else_branch.has_side_effects()
            }
            Expr::Array(items) => items.iter().any(|e| e.has_side_effects()),
            Expr::Object(entries) => entries.iter().any(|(_, e)| e.has_side_effects()),
            Expr::Member { object, .. } => object.has_side_effects(),
            Expr::Index { object, index } => {
                object.has_side_effects() || index.has_side_effects()
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_op_precedence() {
        assert!(BinaryOp::Mul.precedence() > BinaryOp::Add.precedence());
        assert!(BinaryOp::Add.precedence() > BinaryOp::Lt.precedence());
        assert!(BinaryOp::Lt.precedence() > BinaryOp::Eq.precedence());
        assert!(BinaryOp::Eq.precedence() > BinaryOp::And.precedence());
        assert!(BinaryOp::And.precedence() > BinaryOp::Or.precedence());
    }

    #[test]
    fn test_is_literal() {
        assert!(Expr::Null.is_literal());
        assert!(Expr::Bool(true).is_literal());
        assert!(Expr::Number(42.0).is_literal());
        assert!(Expr::String("hello".to_string()).is_literal());
        assert!(!Expr::Array(vec![]).is_literal());
    }

    #[test]
    fn test_has_side_effects() {
        assert!(!Expr::Number(42.0).has_side_effects());
        assert!(Expr::Call {
            name: "foo".to_string(),
            args: vec![]
        }
        .has_side_effects());
    }
}
