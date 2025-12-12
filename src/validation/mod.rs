//! Validation engine
//!
//! This module provides schema-based validation with support for:
//! - Multiple triggers (load, change, navigation)
//! - Severity levels (error, warning)
//! - Display targets (field, section, page)
//! - Blocking behavior

pub mod engine;
pub mod validators;

pub use engine::{ValidationCallbacks, ValidationEngine, ValidationResult};
pub use validators::ValidatorRegistry;
