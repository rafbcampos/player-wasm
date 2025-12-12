//! Binding path types and utilities
//!
//! Bindings are paths into the data model using dot notation and bracket syntax.
//! Examples:
//! - `foo.bar` - simple property access
//! - `foo[0]` - array index access
//! - `foo[id="123"]` - query-based array access
//! - `foo.{{bar}}` - nested binding (path from another binding)

// Allow missing docs on enum variant fields - parent module handles this
#![allow(missing_docs)]

use serde::{Deserialize, Serialize};

/// A binding path string (e.g., "foo.bar.baz")
pub type Binding = String;

/// Trait for types that can be converted to/from binding strings
pub trait BindingLike {
    /// Check if a string is a binding reference (wrapped in {{ }})
    fn is_binding_ref(s: &str) -> bool {
        s.starts_with("{{") && s.ends_with("}}")
    }

    /// Extract the binding path from a reference string
    fn extract_binding(s: &str) -> Option<&str> {
        if Self::is_binding_ref(s) {
            Some(&s[2..s.len() - 2])
        } else {
            None
        }
    }

    /// Wrap a binding path in reference syntax
    fn to_binding_ref(binding: &str) -> String {
        format!("{{{{{}}}}}", binding)
    }
}

impl BindingLike for str {}

/// A segment of a parsed binding path
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BindingSegment {
    /// Property access: `foo`
    Property(String),
    /// Array index: `[0]`
    Index(usize),
    /// Query: `[key="value"]` or `[key=value]`
    Query { key: String, value: QueryValue },
    /// Nested binding: `{{other.path}}`
    Nested(Vec<BindingSegment>),
    /// Backtick expression: `` `expression` ``
    Expression(String),
}

/// Value in a query segment
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryValue {
    /// Literal string value
    Literal(String),
    /// Reference to another binding
    Binding(Vec<BindingSegment>),
}

/// A parsed binding path
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BindingPath {
    pub segments: Vec<BindingSegment>,
}

impl BindingPath {
    /// Create a new empty binding path
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
        }
    }

    /// Create a binding path from segments
    pub fn from_segments(segments: Vec<BindingSegment>) -> Self {
        Self { segments }
    }

    /// Check if this path is empty
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Get the number of segments
    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// Get the first segment
    pub fn first(&self) -> Option<&BindingSegment> {
        self.segments.first()
    }

    /// Get the last segment
    pub fn last(&self) -> Option<&BindingSegment> {
        self.segments.last()
    }

    /// Get a sub-path starting from index
    pub fn subpath(&self, from: usize) -> Self {
        Self {
            segments: self.segments[from..].to_vec(),
        }
    }

    /// Append a segment
    pub fn push(&mut self, segment: BindingSegment) {
        self.segments.push(segment);
    }

    /// Convert back to a string representation
    pub fn to_string_path(&self) -> String {
        let mut result = String::new();
        for (i, segment) in self.segments.iter().enumerate() {
            match segment {
                BindingSegment::Property(name) => {
                    if i > 0 {
                        result.push('.');
                    }
                    result.push_str(name);
                }
                BindingSegment::Index(idx) => {
                    result.push('[');
                    result.push_str(&idx.to_string());
                    result.push(']');
                }
                BindingSegment::Query { key, value } => {
                    result.push('[');
                    result.push_str(key);
                    result.push('=');
                    match value {
                        QueryValue::Literal(v) => {
                            result.push('"');
                            result.push_str(v);
                            result.push('"');
                        }
                        QueryValue::Binding(segments) => {
                            result.push_str("{{");
                            result.push_str(
                                &BindingPath::from_segments(segments.clone()).to_string_path(),
                            );
                            result.push_str("}}");
                        }
                    }
                    result.push(']');
                }
                BindingSegment::Nested(segments) => {
                    result.push_str("{{");
                    result.push_str(&BindingPath::from_segments(segments.clone()).to_string_path());
                    result.push_str("}}");
                }
                BindingSegment::Expression(expr) => {
                    result.push('`');
                    result.push_str(expr);
                    result.push('`');
                }
            }
        }
        result
    }
}

impl std::fmt::Display for BindingPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binding_ref_detection() {
        assert!(<str as BindingLike>::is_binding_ref("{{foo.bar}}"));
        assert!(!<str as BindingLike>::is_binding_ref("foo.bar"));
        assert!(!<str as BindingLike>::is_binding_ref("{{foo.bar}"));
        assert!(!<str as BindingLike>::is_binding_ref("{foo.bar}}"));
    }

    #[test]
    fn test_extract_binding() {
        assert_eq!(
            <str as BindingLike>::extract_binding("{{foo.bar}}"),
            Some("foo.bar")
        );
        assert_eq!(<str as BindingLike>::extract_binding("foo.bar"), None);
    }

    #[test]
    fn test_to_binding_ref() {
        assert_eq!(
            <str as BindingLike>::to_binding_ref("foo.bar"),
            "{{foo.bar}}"
        );
    }

    #[test]
    fn test_binding_path_to_string() {
        let path = BindingPath::from_segments(vec![
            BindingSegment::Property("foo".to_string()),
            BindingSegment::Property("bar".to_string()),
            BindingSegment::Index(0),
        ]);
        assert_eq!(path.to_string_path(), "foo.bar[0]");
    }
}
