//! Binding path resolution utilities

use crate::error::{PlayerError, PlayerResult};
use crate::types::binding::{BindingPath, BindingSegment, QueryValue};

/// Binding resolver for parsing and resolving binding paths
pub struct BindingResolver;

impl BindingResolver {
    /// Parse a binding string into a BindingPath
    pub fn parse(binding: &str) -> PlayerResult<BindingPath> {
        let mut segments = Vec::new();
        let mut chars = binding.chars().peekable();
        let mut current = String::new();
        let mut in_bracket = false;
        let mut bracket_depth = 0;

        while let Some(c) = chars.next() {
            match c {
                '.' if !in_bracket => {
                    if !current.is_empty() {
                        segments.push(BindingSegment::Property(std::mem::take(&mut current)));
                    }
                }
                '[' if !in_bracket => {
                    if !current.is_empty() {
                        segments.push(BindingSegment::Property(std::mem::take(&mut current)));
                    }
                    in_bracket = true;
                    bracket_depth = 1;
                }
                '[' if in_bracket => {
                    bracket_depth += 1;
                    current.push(c);
                }
                ']' if in_bracket => {
                    bracket_depth -= 1;
                    if bracket_depth == 0 {
                        in_bracket = false;
                        let segment = Self::parse_bracket_content(&current)?;
                        segments.push(segment);
                        current.clear();
                    } else {
                        current.push(c);
                    }
                }
                '{' if chars.peek() == Some(&'{') => {
                    // Start of nested binding
                    chars.next(); // consume second {
                    let nested = Self::extract_nested_binding(&mut chars)?;
                    if !current.is_empty() {
                        segments.push(BindingSegment::Property(std::mem::take(&mut current)));
                    }
                    let nested_path = Self::parse(&nested)?;
                    segments.push(BindingSegment::Nested(nested_path.segments));
                }
                '`' => {
                    // Start of expression segment
                    if !current.is_empty() {
                        segments.push(BindingSegment::Property(std::mem::take(&mut current)));
                    }
                    let expr = Self::extract_until(&mut chars, '`')?;
                    segments.push(BindingSegment::Expression(expr));
                }
                _ => {
                    current.push(c);
                }
            }
        }

        if !current.is_empty() {
            segments.push(BindingSegment::Property(current));
        }

        Ok(BindingPath::from_segments(segments))
    }

    fn parse_bracket_content(content: &str) -> PlayerResult<BindingSegment> {
        let trimmed = content.trim();

        // Check for index
        if let Ok(idx) = trimmed.parse::<usize>() {
            return Ok(BindingSegment::Index(idx));
        }

        // Check for query (key=value or key="value")
        if let Some((key, value)) = trimmed.split_once('=') {
            let key = key.trim().to_string();
            let value_str = value.trim();

            // Check if value is a binding reference
            if value_str.starts_with("{{") && value_str.ends_with("}}") {
                let binding = &value_str[2..value_str.len() - 2];
                let path = Self::parse(binding)?;
                return Ok(BindingSegment::Query {
                    key,
                    value: QueryValue::Binding(path.segments),
                });
            }

            // Strip quotes if present
            let value = value_str
                .trim_matches('"')
                .trim_matches('\'')
                .to_string();

            return Ok(BindingSegment::Query {
                key,
                value: QueryValue::Literal(value),
            });
        }

        // Check for nested binding
        if trimmed.starts_with("{{") && trimmed.ends_with("}}") {
            let binding = &trimmed[2..trimmed.len() - 2];
            let path = Self::parse(binding)?;
            return Ok(BindingSegment::Nested(path.segments));
        }

        // Treat as property name
        Ok(BindingSegment::Property(trimmed.to_string()))
    }

    fn extract_nested_binding(
        chars: &mut std::iter::Peekable<std::str::Chars>,
    ) -> PlayerResult<String> {
        let mut result = String::new();
        let mut depth = 1;

        while let Some(c) = chars.next() {
            if c == '{' && chars.peek() == Some(&'{') {
                chars.next();
                depth += 1;
                result.push_str("{{");
            } else if c == '}' && chars.peek() == Some(&'}') {
                chars.next();
                depth -= 1;
                if depth == 0 {
                    return Ok(result);
                }
                result.push_str("}}");
            } else {
                result.push(c);
            }
        }

        Err(PlayerError::BindingParseError {
            binding: result,
            message: "Unclosed nested binding".to_string(),
        })
    }

    fn extract_until(
        chars: &mut std::iter::Peekable<std::str::Chars>,
        delimiter: char,
    ) -> PlayerResult<String> {
        let mut result = String::new();

        for c in chars.by_ref() {
            if c == delimiter {
                return Ok(result);
            }
            result.push(c);
        }

        Err(PlayerError::BindingParseError {
            binding: result,
            message: format!("Expected '{}'", delimiter),
        })
    }

    /// Check if a string contains binding references
    pub fn contains_binding(s: &str) -> bool {
        s.contains("{{") && s.contains("}}")
    }

    /// Check if a string is entirely a binding reference
    pub fn is_binding_ref(s: &str) -> bool {
        let trimmed = s.trim();
        trimmed.starts_with("{{")
            && trimmed.ends_with("}}")
            && trimmed.matches("{{").count() == 1
            && trimmed.matches("}}").count() == 1
    }

    /// Extract the binding path from a reference string
    pub fn extract_binding_ref(s: &str) -> Option<&str> {
        if Self::is_binding_ref(s) {
            let trimmed = s.trim();
            Some(&trimmed[2..trimmed.len() - 2])
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_path() {
        let path = BindingResolver::parse("foo.bar.baz").unwrap();
        assert_eq!(path.segments.len(), 3);
        assert!(matches!(&path.segments[0], BindingSegment::Property(s) if s == "foo"));
        assert!(matches!(&path.segments[1], BindingSegment::Property(s) if s == "bar"));
        assert!(matches!(&path.segments[2], BindingSegment::Property(s) if s == "baz"));
    }

    #[test]
    fn test_parse_array_index() {
        let path = BindingResolver::parse("items[0]").unwrap();
        assert_eq!(path.segments.len(), 2);
        assert!(matches!(&path.segments[0], BindingSegment::Property(s) if s == "items"));
        assert!(matches!(&path.segments[1], BindingSegment::Index(0)));
    }

    #[test]
    fn test_parse_query() {
        let path = BindingResolver::parse(r#"users[id="123"]"#).unwrap();
        assert_eq!(path.segments.len(), 2);
        assert!(matches!(
            &path.segments[1],
            BindingSegment::Query { key, value: QueryValue::Literal(v) }
            if key == "id" && v == "123"
        ));
    }

    #[test]
    fn test_parse_complex_path() {
        // data, users, [0], addresses, [type="home"], city = 6 segments
        let path = BindingResolver::parse(r#"data.users[0].addresses[type="home"].city"#).unwrap();
        assert_eq!(path.segments.len(), 6);
    }

    #[test]
    fn test_is_binding_ref() {
        assert!(BindingResolver::is_binding_ref("{{foo.bar}}"));
        assert!(!BindingResolver::is_binding_ref("foo.bar"));
        assert!(!BindingResolver::is_binding_ref("{{foo}} {{bar}}"));
    }

    #[test]
    fn test_extract_binding_ref() {
        assert_eq!(
            BindingResolver::extract_binding_ref("{{foo.bar}}"),
            Some("foo.bar")
        );
        assert_eq!(BindingResolver::extract_binding_ref("foo.bar"), None);
    }
}
