//! Core type definitions for Player content
//!
//! This module contains all the types that represent Player JSON content,
//! including flows, assets, navigation, schema, templates, and switches.

// Allow missing docs on enum variant fields - the variant doc is sufficient
#![allow(missing_docs)]

pub mod binding;
pub mod flow;
pub mod navigation;
pub mod schema;
pub mod template;

pub use binding::{Binding, BindingLike};
pub use flow::{Asset, AssetWrapper, AssetWrapperOrSwitch, Flow, View};
pub use navigation::{
    ActionState, AsyncActionState, EndState, ExternalState, FlowState, Navigation,
    NavigationFlow, NavigationFlowState, ViewState,
};
pub use schema::{DataType, Formatting, Schema, SchemaNode, Validation};
pub use template::{DynamicSwitch, StaticSwitch, Switch, SwitchCase, Template};

/// A JSON value type alias for convenience
pub type JsonValue = serde_json::Value;

/// Expression can be a single string or an array of strings
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Expression {
    /// A single expression string
    Single(String),
    /// Multiple expression strings
    Multiple(Vec<String>),
}

impl Expression {
    /// Get all expressions as a slice
    pub fn as_slice(&self) -> Vec<&str> {
        match self {
            Expression::Single(s) => vec![s.as_str()],
            Expression::Multiple(v) => v.iter().map(|s| s.as_str()).collect(),
        }
    }

    /// Check if this is an expression reference (starts with @[ and ends with ]@)
    pub fn is_expression_ref(s: &str) -> bool {
        s.starts_with("@[") && s.ends_with("]@")
    }
}

impl Default for Expression {
    fn default() -> Self {
        Expression::Single(String::new())
    }
}

impl From<String> for Expression {
    fn from(s: String) -> Self {
        Expression::Single(s)
    }
}

impl From<&str> for Expression {
    fn from(s: &str) -> Self {
        Expression::Single(s.to_string())
    }
}

impl From<Vec<String>> for Expression {
    fn from(v: Vec<String>) -> Self {
        Expression::Multiple(v)
    }
}

/// An expression object with the exp property and optional extras
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ExpressionObject {
    /// The expression content
    pub exp: Expression,
    /// Additional properties
    #[serde(flatten)]
    pub extra: serde_json::Map<String, JsonValue>,
}

/// Expression value that can be a string, array, or object with exp property
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ExpressionValue {
    /// Direct expression
    Expression(Expression),
    /// Expression object with extra properties
    Object(ExpressionObject),
}

impl ExpressionValue {
    /// Get the expressions to evaluate
    pub fn expressions(&self) -> Vec<&str> {
        match self {
            ExpressionValue::Expression(e) => e.as_slice(),
            ExpressionValue::Object(o) => o.exp.as_slice(),
        }
    }
}

impl Default for ExpressionValue {
    fn default() -> Self {
        ExpressionValue::Expression(Expression::default())
    }
}

impl From<Expression> for ExpressionValue {
    fn from(e: Expression) -> Self {
        ExpressionValue::Expression(e)
    }
}

impl From<String> for ExpressionValue {
    fn from(s: String) -> Self {
        ExpressionValue::Expression(Expression::Single(s))
    }
}

impl From<&str> for ExpressionValue {
    fn from(s: &str) -> Self {
        ExpressionValue::Expression(Expression::Single(s.to_string()))
    }
}
