//! Expression parser and evaluator
//!
//! This module handles parsing and evaluation of Player expressions:
//! - Expression syntax: `@[expr]@`
//! - Binding syntax: `{{path}}`
//! - Function calls: `funcName(arg1, arg2)`
//! - Operators: arithmetic, comparison, logical
//! - Ternary: `condition ? then : else`

pub mod ast;
pub mod evaluator;
pub mod functions;
pub mod lexer;
pub mod manifest;
pub mod parser;

pub use ast::{BinaryOp, Expr, UnaryOp};
pub use evaluator::{Evaluator, EvaluatorCallbacks};
pub use functions::FunctionRegistry;
pub use lexer::{Lexer, Token};
pub use manifest::{
    ArgumentDefinition, ArgumentType, ComplexType, ExpressionManifest, FunctionDefinition,
    ObjectProperty, PrimitiveType,
};
pub use parser::Parser;
