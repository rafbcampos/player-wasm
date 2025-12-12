//! View resolution
//!
//! This module handles resolving views by:
//! - Expanding templates
//! - Evaluating switches
//! - Resolving bindings in asset properties
//! - Interpolating expressions in strings

pub mod resolver;
pub mod switch;
pub mod template;

pub use resolver::ViewResolver;
