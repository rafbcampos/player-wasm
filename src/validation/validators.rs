//! Built-in validators

// Allow missing docs on struct fields and methods
#![allow(missing_docs)]

use crate::error::{PlayerError, PlayerResult};
use crate::types::schema::Validation;
use crate::types::JsonValue;
use regex_lite::Regex;
use std::collections::HashMap;

/// Validation result from a validator
#[derive(Debug, Clone)]
pub struct ValidatorResult {
    pub is_valid: bool,
    pub message: Option<String>,
}

impl ValidatorResult {
    pub fn valid() -> Self {
        Self {
            is_valid: true,
            message: None,
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self {
            is_valid: false,
            message: Some(message.into()),
        }
    }
}

/// A validator implementation
pub trait Validator: Send + Sync {
    /// Validator type name
    fn name(&self) -> &'static str;

    /// Validate a value
    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult>;
}

/// Registry of validators
pub struct ValidatorRegistry {
    validators: HashMap<String, Box<dyn Validator>>,
    custom: std::collections::HashSet<String>,
}

impl ValidatorRegistry {
    /// Create a new registry with built-in validators
    pub fn new() -> Self {
        let mut registry = Self {
            validators: HashMap::new(),
            custom: std::collections::HashSet::new(),
        };

        // Register built-in validators
        registry.register(Box::new(RequiredValidator));
        registry.register(Box::new(LengthValidator));
        registry.register(Box::new(MinLengthValidator));
        registry.register(Box::new(MaxLengthValidator));
        registry.register(Box::new(PatternValidator));
        registry.register(Box::new(RangeValidator));
        registry.register(Box::new(MinValidator));
        registry.register(Box::new(MaxValidator));
        registry.register(Box::new(EmailValidator));

        registry
    }

    /// Register a validator
    pub fn register(&mut self, validator: Box<dyn Validator>) {
        self.validators.insert(validator.name().to_string(), validator);
    }

    /// Register a custom validator (host-implemented)
    pub fn register_custom(&mut self, name: String) {
        self.custom.insert(name);
    }

    /// Get a validator
    pub fn get(&self, name: &str) -> Option<&dyn Validator> {
        self.validators.get(name).map(|v| v.as_ref())
    }

    /// Check if a validator is registered
    pub fn is_registered(&self, name: &str) -> bool {
        self.validators.contains_key(name) || self.custom.contains(name)
    }

    /// Check if a validator is custom
    pub fn is_custom(&self, name: &str) -> bool {
        self.custom.contains(name)
    }
}

impl Default for ValidatorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ============ Built-in Validators ============

struct RequiredValidator;

impl Validator for RequiredValidator {
    fn name(&self) -> &'static str {
        "required"
    }

    fn validate(
        &self,
        value: &JsonValue,
        _options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let is_empty = match value {
            JsonValue::Null => true,
            JsonValue::String(s) => s.trim().is_empty(),
            JsonValue::Array(a) => a.is_empty(),
            _ => false,
        };

        if is_empty {
            Ok(ValidatorResult::invalid("This field is required"))
        } else {
            Ok(ValidatorResult::valid())
        }
    }
}

struct LengthValidator;

impl Validator for LengthValidator {
    fn name(&self) -> &'static str {
        "length"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let len = match value {
            JsonValue::String(s) => s.len(),
            JsonValue::Array(a) => a.len(),
            _ => return Ok(ValidatorResult::valid()),
        };

        let min = options
            .options
            .get("min")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let max = options
            .options
            .get("max")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);

        if let Some(min) = min
            && len < min {
                return Ok(ValidatorResult::invalid(format!(
                    "Must be at least {} characters",
                    min
                )));
            }

        if let Some(max) = max
            && len > max {
                return Ok(ValidatorResult::invalid(format!(
                    "Must be at most {} characters",
                    max
                )));
            }

        Ok(ValidatorResult::valid())
    }
}

struct MinLengthValidator;

impl Validator for MinLengthValidator {
    fn name(&self) -> &'static str {
        "minLength"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let len = match value {
            JsonValue::String(s) => s.len(),
            JsonValue::Array(a) => a.len(),
            _ => return Ok(ValidatorResult::valid()),
        };

        let min = options
            .options
            .get("value")
            .or_else(|| options.options.get("min"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;

        if len < min {
            Ok(ValidatorResult::invalid(format!(
                "Must be at least {} characters",
                min
            )))
        } else {
            Ok(ValidatorResult::valid())
        }
    }
}

struct MaxLengthValidator;

impl Validator for MaxLengthValidator {
    fn name(&self) -> &'static str {
        "maxLength"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let len = match value {
            JsonValue::String(s) => s.len(),
            JsonValue::Array(a) => a.len(),
            _ => return Ok(ValidatorResult::valid()),
        };

        let max = options
            .options
            .get("value")
            .or_else(|| options.options.get("max"))
            .and_then(|v| v.as_u64())
            .unwrap_or(usize::MAX as u64) as usize;

        if len > max {
            Ok(ValidatorResult::invalid(format!(
                "Must be at most {} characters",
                max
            )))
        } else {
            Ok(ValidatorResult::valid())
        }
    }
}

struct PatternValidator;

impl Validator for PatternValidator {
    fn name(&self) -> &'static str {
        "pattern"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let s = match value {
            JsonValue::String(s) => s,
            _ => return Ok(ValidatorResult::valid()),
        };

        // Empty strings pass pattern validation (use required validator for non-empty check)
        if s.is_empty() {
            return Ok(ValidatorResult::valid());
        }

        let pattern = options
            .options
            .get("pattern")
            .or_else(|| options.options.get("regex"))
            .and_then(|v| v.as_str());

        let Some(pattern) = pattern else {
            return Ok(ValidatorResult::valid());
        };

        // Empty pattern matches everything
        if pattern.is_empty() {
            return Ok(ValidatorResult::valid());
        }

        // Compile the regex pattern
        let regex = Regex::new(pattern).map_err(|e| PlayerError::InternalError {
            message: format!("Invalid regex pattern '{}': {}", pattern, e),
        })?;

        // Check if the value matches the pattern
        if regex.is_match(s) {
            Ok(ValidatorResult::valid())
        } else {
            let message = options
                .message
                .clone()
                .unwrap_or_else(|| format!("Value does not match pattern '{}'", pattern));
            Ok(ValidatorResult::invalid(message))
        }
    }
}

struct RangeValidator;

impl Validator for RangeValidator {
    fn name(&self) -> &'static str {
        "range"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let n = match value.as_f64() {
            Some(n) => n,
            None => return Ok(ValidatorResult::valid()),
        };

        let min = options.options.get("min").and_then(|v| v.as_f64());
        let max = options.options.get("max").and_then(|v| v.as_f64());

        if let Some(min) = min
            && n < min {
                return Ok(ValidatorResult::invalid(format!(
                    "Must be at least {}",
                    min
                )));
            }

        if let Some(max) = max
            && n > max {
                return Ok(ValidatorResult::invalid(format!(
                    "Must be at most {}",
                    max
                )));
            }

        Ok(ValidatorResult::valid())
    }
}

struct MinValidator;

impl Validator for MinValidator {
    fn name(&self) -> &'static str {
        "min"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let n = match value.as_f64() {
            Some(n) => n,
            None => return Ok(ValidatorResult::valid()),
        };

        let min = options
            .options
            .get("value")
            .or_else(|| options.options.get("min"))
            .and_then(|v| v.as_f64())
            .unwrap_or(f64::NEG_INFINITY);

        if n < min {
            Ok(ValidatorResult::invalid(format!(
                "Must be at least {}",
                min
            )))
        } else {
            Ok(ValidatorResult::valid())
        }
    }
}

struct MaxValidator;

impl Validator for MaxValidator {
    fn name(&self) -> &'static str {
        "max"
    }

    fn validate(
        &self,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let n = match value.as_f64() {
            Some(n) => n,
            None => return Ok(ValidatorResult::valid()),
        };

        let max = options
            .options
            .get("value")
            .or_else(|| options.options.get("max"))
            .and_then(|v| v.as_f64())
            .unwrap_or(f64::INFINITY);

        if n > max {
            Ok(ValidatorResult::invalid(format!("Must be at most {}", max)))
        } else {
            Ok(ValidatorResult::valid())
        }
    }
}

struct EmailValidator;

impl Validator for EmailValidator {
    fn name(&self) -> &'static str {
        "email"
    }

    fn validate(
        &self,
        value: &JsonValue,
        _options: &Validation::Reference,
    ) -> PlayerResult<ValidatorResult> {
        let s = match value {
            JsonValue::String(s) => s,
            _ => return Ok(ValidatorResult::valid()),
        };

        // Simple email validation
        if s.is_empty() {
            return Ok(ValidatorResult::valid());
        }

        // Split by @ and ensure there's exactly one @ with content on both sides
        let parts: Vec<&str> = s.split('@').collect();
        if parts.len() != 2 {
            return Ok(ValidatorResult::invalid("Invalid email address"));
        }

        let local = parts[0];
        let domain = parts[1];

        // Local part must not be empty
        if local.is_empty() {
            return Ok(ValidatorResult::invalid("Invalid email address"));
        }

        // Domain must have at least one dot and not be empty before/after dot
        let domain_parts: Vec<&str> = domain.split('.').collect();
        if domain_parts.len() < 2 || domain_parts.iter().any(|p| p.is_empty()) {
            return Ok(ValidatorResult::invalid("Invalid email address"));
        }

        Ok(ValidatorResult::valid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn make_options(opts: JsonValue) -> Validation::Reference {
        let options: HashMap<String, JsonValue> = opts
            .as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        Validation::Reference {
            validator_type: "test".to_string(),
            message: None,
            severity: None,
            trigger: None,
            data_target: None,
            display_target: None,
            blocking: None,
            options,
        }
    }

    #[test]
    fn test_required_validator() {
        let validator = RequiredValidator;
        let options = make_options(json!({}));

        assert!(!validator.validate(&json!(null), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!(""), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("   "), &options).unwrap().is_valid);
        assert!(validator.validate(&json!("hello"), &options).unwrap().is_valid);
        assert!(validator.validate(&json!(123), &options).unwrap().is_valid);
    }

    #[test]
    fn test_length_validator() {
        let validator = LengthValidator;

        let options = make_options(json!({"min": 2, "max": 5}));
        assert!(!validator.validate(&json!("a"), &options).unwrap().is_valid);
        assert!(validator.validate(&json!("ab"), &options).unwrap().is_valid);
        assert!(validator.validate(&json!("abc"), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("abcdef"), &options).unwrap().is_valid);
    }

    #[test]
    fn test_range_validator() {
        let validator = RangeValidator;

        let options = make_options(json!({"min": 0, "max": 100}));
        assert!(!validator.validate(&json!(-1), &options).unwrap().is_valid);
        assert!(validator.validate(&json!(0), &options).unwrap().is_valid);
        assert!(validator.validate(&json!(50), &options).unwrap().is_valid);
        assert!(validator.validate(&json!(100), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!(101), &options).unwrap().is_valid);
    }

    #[test]
    fn test_email_validator() {
        let validator = EmailValidator;
        let options = make_options(json!({}));

        assert!(validator.validate(&json!("test@example.com"), &options).unwrap().is_valid);
        assert!(validator.validate(&json!("user.name@domain.co.uk"), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("invalid"), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("invalid@"), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("@domain.com"), &options).unwrap().is_valid);
    }

    #[test]
    fn test_pattern_validator() {
        let validator = PatternValidator;

        // Test with a simple pattern
        let options = make_options(json!({"pattern": "^[a-z]+$"}));
        assert!(validator.validate(&json!("hello"), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("Hello"), &options).unwrap().is_valid);
        assert!(!validator.validate(&json!("hello123"), &options).unwrap().is_valid);

        // Test phone number pattern
        let phone_options = make_options(json!({"pattern": r"^\d{3}-\d{3}-\d{4}$"}));
        assert!(validator.validate(&json!("123-456-7890"), &phone_options).unwrap().is_valid);
        assert!(!validator.validate(&json!("1234567890"), &phone_options).unwrap().is_valid);

        // Test empty string passes (use required validator for non-empty)
        assert!(validator.validate(&json!(""), &options).unwrap().is_valid);

        // Test non-string values pass
        assert!(validator.validate(&json!(123), &options).unwrap().is_valid);
        assert!(validator.validate(&json!(null), &options).unwrap().is_valid);

        // Test with no pattern option passes
        let no_pattern = make_options(json!({}));
        assert!(validator.validate(&json!("anything"), &no_pattern).unwrap().is_valid);

        // Test with "regex" key (alternative to "pattern")
        let regex_options = make_options(json!({"regex": "^test$"}));
        assert!(validator.validate(&json!("test"), &regex_options).unwrap().is_valid);
        assert!(!validator.validate(&json!("testing"), &regex_options).unwrap().is_valid);
    }

    #[test]
    fn test_pattern_validator_invalid_regex() {
        let validator = PatternValidator;

        // Test with invalid regex pattern
        let options = make_options(json!({"pattern": "[invalid"}));
        let result = validator.validate(&json!("test"), &options);
        assert!(result.is_err());
    }
}
