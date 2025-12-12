//! Error types for the Player engine
//!
//! This module defines all error types that can occur during Player operation,
//! including parsing, binding resolution, expression evaluation, navigation,
//! and validation errors.

// Allow missing docs on enum variant fields - the variant doc is sufficient
#![allow(missing_docs)]

use thiserror::Error;

/// The main error type for all Player operations
#[derive(Error, Debug, Clone)]
pub enum PlayerError {
    // ============ Parsing Errors ============
    /// Failed to parse the flow JSON structure
    #[error("Failed to parse flow JSON: {message}")]
    FlowParseError {
        message: String,
        #[source]
        source: Option<Box<PlayerError>>,
    },

    /// Failed to parse an expression
    #[error("Failed to parse expression '{expression}': {message}")]
    ExpressionParseError {
        expression: String,
        message: String,
        position: Option<usize>,
    },

    /// Failed to parse a binding path
    #[error("Failed to parse binding '{binding}': {message}")]
    BindingParseError { binding: String, message: String },

    // ============ Binding Resolution Errors ============
    /// Binding path could not be resolved in the data model
    #[error("Binding '{binding}' could not be resolved: {reason}")]
    BindingResolutionError { binding: String, reason: String },

    /// Query in binding path matched no items
    #[error("Query '{query}' in binding '{binding}' matched no items")]
    QueryNoMatchError { binding: String, query: String },

    /// Index out of bounds in array access
    #[error("Index {index} out of bounds for binding '{binding}' (length: {length})")]
    IndexOutOfBoundsError {
        binding: String,
        index: usize,
        length: usize,
    },

    // ============ Expression Evaluation Errors ============
    /// Unknown function called in expression
    #[error("Unknown function '{name}' in expression")]
    UnknownFunctionError { name: String },

    /// Function called with wrong number of arguments
    #[error("Function '{name}' expects {expected} argument(s), got {got}")]
    FunctionArityError {
        name: String,
        expected: String,
        got: usize,
    },

    /// Type error during expression evaluation
    #[error("Type error in expression: {message}")]
    ExpressionTypeError { message: String },

    /// Division by zero
    #[error("Division by zero in expression")]
    DivisionByZero,

    /// Expression evaluation failed
    #[error("Expression evaluation failed: {message}")]
    ExpressionEvaluationError { message: String },

    // ============ Navigation Errors ============
    /// Navigation flow not found
    #[error("Navigation flow '{flow_id}' not found")]
    FlowNotFoundError { flow_id: String },

    /// Navigation state not found in flow
    #[error("State '{state_id}' not found in flow '{flow_id}'")]
    StateNotFoundError { flow_id: String, state_id: String },

    /// No transition exists from current state
    #[error("No transition '{transition}' from state '{state_id}'")]
    TransitionNotFoundError { state_id: String, transition: String },

    /// Invalid state type encountered
    #[error("Invalid state type '{state_type}' for state '{state_id}'")]
    InvalidStateTypeError { state_id: String, state_type: String },

    /// Navigation transition blocked (e.g., by validation)
    #[error("Cannot transition: {reason}")]
    TransitionBlockedError { reason: String },

    /// Player not started
    #[error("Player not started - call start() first")]
    PlayerNotStartedError,

    /// Player already completed
    #[error("Player already completed")]
    PlayerCompletedError,

    // ============ Validation Errors ============
    /// Validation failed with blocking errors
    #[error("Validation failed with {count} blocking error(s)")]
    ValidationBlockedError {
        count: usize,
        errors: Vec<ValidationError>,
    },

    // ============ Schema Errors ============
    /// Schema type not found
    #[error("Schema type '{type_name}' not found")]
    SchemaTypeNotFoundError { type_name: String },

    // ============ View Errors ============
    /// View not found
    #[error("View '{view_id}' not found")]
    ViewNotFoundError { view_id: String },

    /// Template expansion failed
    #[error("Template expansion failed for binding '{binding}': {reason}")]
    TemplateExpansionError { binding: String, reason: String },

    /// Switch evaluation failed
    #[error("Switch evaluation failed: {reason}")]
    SwitchEvaluationError { reason: String },

    // ============ Host Callback Errors ============
    /// External state handler failed
    #[error("External handler for '{ref_id}' failed: {message}")]
    ExternalHandlerError { ref_id: String, message: String },

    /// Host callback failed
    #[error("Host callback '{callback}' failed: {message}")]
    HostCallbackError { callback: String, message: String },

    // ============ Internal Errors ============
    /// Internal error (should not happen)
    #[error("Internal error: {message}")]
    InternalError { message: String },
}

/// A validation error with full context
#[derive(Debug, Clone)]
pub struct ValidationError {
    /// The binding path that failed validation
    pub binding: String,
    /// The validator type that generated this error
    pub validator_type: String,
    /// Human-readable error message
    pub message: String,
    /// Error severity level
    pub severity: ValidationSeverity,
    /// Where to display this error
    pub display_target: DisplayTarget,
    /// Whether this error blocks navigation
    pub blocking: bool,
}

/// Validation severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationSeverity {
    /// Blocking error that prevents navigation
    Error,
    /// Non-blocking warning for user awareness
    Warning,
}

/// Where validation messages should be displayed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisplayTarget {
    /// Display at page level (global)
    Page,
    /// Display at section level
    Section,
    /// Display at field level (default)
    #[default]
    Field,
}

/// Error code for categorization (matches WIT enum)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// JSON or expression parsing errors
    ParseError,
    /// Binding resolution errors
    BindingError,
    /// Expression evaluation errors
    ExpressionError,
    /// Navigation/flow errors
    NavigationError,
    /// Validation errors
    ValidationError,
    /// Type-related errors
    TypeError,
    /// External handler errors
    ExternalError,
    /// Host callback errors
    HostError,
    /// Internal/unexpected errors
    InternalError,
}

impl PlayerError {
    /// Get the error code for this error
    pub fn error_code(&self) -> ErrorCode {
        match self {
            Self::FlowParseError { .. }
            | Self::ExpressionParseError { .. }
            | Self::BindingParseError { .. } => ErrorCode::ParseError,

            Self::BindingResolutionError { .. }
            | Self::QueryNoMatchError { .. }
            | Self::IndexOutOfBoundsError { .. } => ErrorCode::BindingError,

            Self::UnknownFunctionError { .. }
            | Self::FunctionArityError { .. }
            | Self::ExpressionTypeError { .. }
            | Self::DivisionByZero
            | Self::ExpressionEvaluationError { .. } => ErrorCode::ExpressionError,

            Self::FlowNotFoundError { .. }
            | Self::StateNotFoundError { .. }
            | Self::TransitionNotFoundError { .. }
            | Self::InvalidStateTypeError { .. }
            | Self::TransitionBlockedError { .. }
            | Self::PlayerNotStartedError
            | Self::PlayerCompletedError => ErrorCode::NavigationError,

            Self::ValidationBlockedError { .. } => ErrorCode::ValidationError,

            Self::SchemaTypeNotFoundError { .. } => ErrorCode::TypeError,

            Self::ExternalHandlerError { .. } => ErrorCode::ExternalError,

            Self::HostCallbackError { .. } => ErrorCode::HostError,

            Self::ViewNotFoundError { .. }
            | Self::TemplateExpansionError { .. }
            | Self::SwitchEvaluationError { .. }
            | Self::InternalError { .. } => ErrorCode::InternalError,
        }
    }

    /// Create a flow parse error from a serde_json error
    pub fn from_json_error(err: serde_json::Error) -> Self {
        Self::FlowParseError {
            message: err.to_string(),
            source: None,
        }
    }
}

/// Result type alias for Player operations
pub type PlayerResult<T> = Result<T, PlayerError>;

impl From<serde_json::Error> for PlayerError {
    fn from(err: serde_json::Error) -> Self {
        Self::from_json_error(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_codes() {
        let parse_err = PlayerError::FlowParseError {
            message: "test".to_string(),
            source: None,
        };
        assert_eq!(parse_err.error_code(), ErrorCode::ParseError);

        let binding_err = PlayerError::BindingResolutionError {
            binding: "foo.bar".to_string(),
            reason: "not found".to_string(),
        };
        assert_eq!(binding_err.error_code(), ErrorCode::BindingError);

        let nav_err = PlayerError::FlowNotFoundError {
            flow_id: "FLOW_1".to_string(),
        };
        assert_eq!(nav_err.error_code(), ErrorCode::NavigationError);
    }

    #[test]
    fn test_error_display() {
        let err = PlayerError::ExpressionParseError {
            expression: "@[foo()]@".to_string(),
            message: "unexpected token".to_string(),
            position: Some(5),
        };
        assert!(err.to_string().contains("foo()"));
        assert!(err.to_string().contains("unexpected token"));
    }
}
