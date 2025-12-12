//! Validation engine

// Allow missing docs on struct fields
#![allow(missing_docs)]

use super::validators::ValidatorRegistry;
use crate::data::DataModel;
use crate::error::{DisplayTarget, PlayerResult, ValidationSeverity};
use crate::types::schema::{Schema, Validation};
use crate::types::JsonValue;
use std::collections::{HashMap, HashSet};

/// Result of a validation check
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub binding: String,
    pub validator_type: String,
    pub severity: ValidationSeverity,
    pub message: String,
    pub display_target: DisplayTarget,
    pub blocking: bool,
}

/// Callback trait for host-provided validation
pub trait ValidationCallbacks {
    /// Call a custom validator
    fn call_validator(
        &self,
        name: &str,
        value: &JsonValue,
        options: &Validation::Reference,
    ) -> PlayerResult<Vec<ValidationResult>>;
}

/// No-op validation callbacks
pub struct NoOpValidationCallbacks;

impl ValidationCallbacks for NoOpValidationCallbacks {
    fn call_validator(
        &self,
        _name: &str,
        _value: &JsonValue,
        _options: &Validation::Reference,
    ) -> PlayerResult<Vec<ValidationResult>> {
        Ok(Vec::new())
    }
}

/// Validation engine
pub struct ValidationEngine {
    validators: ValidatorRegistry,
    tracked_bindings: HashSet<String>,
    results: HashMap<String, Vec<ValidationResult>>,
    triggered_once: HashSet<String>,
}

impl ValidationEngine {
    /// Create a new validation engine
    pub fn new() -> Self {
        Self {
            validators: ValidatorRegistry::new(),
            tracked_bindings: HashSet::new(),
            results: HashMap::new(),
            triggered_once: HashSet::new(),
        }
    }

    /// Register a custom validator
    pub fn register_validator(&mut self, name: String) {
        self.validators.register_custom(name);
    }

    /// Track a binding for validation
    pub fn track_binding(&mut self, binding: &str) {
        self.tracked_bindings.insert(binding.to_string());
    }

    /// Untrack a binding
    pub fn untrack_binding(&mut self, binding: &str) {
        self.tracked_bindings.remove(binding);
        self.results.remove(binding);
    }

    /// Validate a specific binding
    pub fn validate_binding<C: ValidationCallbacks>(
        &mut self,
        binding: &str,
        data: &DataModel,
        schema: Option<&Schema>,
        callbacks: &C,
        trigger: Validation::Trigger,
    ) -> PlayerResult<Vec<ValidationResult>> {
        let value = data.get(binding).unwrap_or(JsonValue::Null);

        // Get validations from schema
        let validations = schema
            .and_then(|s| s.get_data_type(binding))
            .and_then(|dt| dt.validation.as_ref());

        let mut results = Vec::new();

        if let Some(validations) = validations {
            for validation_ref in validations {
                // Check if this validation should run for the given trigger
                if !self.should_run_validation(validation_ref, trigger) {
                    continue;
                }

                let validator_results =
                    self.run_validator(binding, &value, validation_ref, callbacks)?;
                results.extend(validator_results);
            }
        }

        // Store results
        self.results.insert(binding.to_string(), results.clone());
        self.tracked_bindings.insert(binding.to_string());

        Ok(results)
    }

    /// Validate all tracked bindings
    pub fn validate_all<C: ValidationCallbacks>(
        &mut self,
        data: &DataModel,
        schema: Option<&Schema>,
        callbacks: &C,
        trigger: Validation::Trigger,
    ) -> PlayerResult<Vec<ValidationResult>> {
        let bindings: Vec<String> = self.tracked_bindings.iter().cloned().collect();
        let mut all_results = Vec::new();

        for binding in bindings {
            let results = self.validate_binding(&binding, data, schema, callbacks, trigger)?;
            all_results.extend(results);
        }

        Ok(all_results)
    }

    /// Get all validation results
    pub fn get_all_results(&self) -> Vec<ValidationResult> {
        self.results.values().flatten().cloned().collect()
    }

    /// Get results for a specific binding
    pub fn get_results_for_binding(&self, binding: &str) -> Vec<ValidationResult> {
        self.results.get(binding).cloned().unwrap_or_default()
    }

    /// Check if there are blocking errors
    pub fn has_blocking_errors(&self) -> bool {
        self.results.values().flatten().any(|r| {
            r.severity == ValidationSeverity::Error && r.blocking
        })
    }

    /// Get blocking errors
    pub fn get_blocking_errors(&self) -> Vec<ValidationResult> {
        self.results
            .values()
            .flatten()
            .filter(|r| r.severity == ValidationSeverity::Error && r.blocking)
            .cloned()
            .collect()
    }

    /// Clear all results
    pub fn clear(&mut self) {
        self.results.clear();
    }

    // Private methods

    fn should_run_validation(
        &self,
        validation: &Validation::Reference,
        trigger: Validation::Trigger,
    ) -> bool {
        match &validation.trigger {
            Some(t) => *t == trigger,
            None => true, // Run on all triggers if not specified
        }
    }

    fn run_validator<C: ValidationCallbacks>(
        &mut self,
        binding: &str,
        value: &JsonValue,
        validation_ref: &Validation::Reference,
        callbacks: &C,
    ) -> PlayerResult<Vec<ValidationResult>> {
        let validator_type = &validation_ref.validator_type;

        // Check for built-in validator
        if let Some(validator) = self.validators.get(validator_type) {
            let output = validator.validate(value, validation_ref)?;

            if !output.is_valid {
                let message = output
                    .message
                    .or_else(|| validation_ref.message.clone())
                    .unwrap_or_else(|| "Validation failed".to_string());

                let severity = validation_ref
                    .severity
                    .unwrap_or(Validation::Severity::Error);

                let display_target = validation_ref
                    .display_target
                    .unwrap_or(Validation::DisplayTarget::Field);

                let key = format!("{}:{}", binding, validator_type);
                let was_triggered = self.triggered_once.contains(&key);

                let blocking = match &validation_ref.blocking {
                    Some(Validation::Blocking::Bool(b)) => *b,
                    Some(Validation::Blocking::Once) => !was_triggered,
                    None => severity == Validation::Severity::Error,
                };

                self.triggered_once.insert(key);

                return Ok(vec![ValidationResult {
                    binding: binding.to_string(),
                    validator_type: validator_type.clone(),
                    severity: match severity {
                        Validation::Severity::Error => ValidationSeverity::Error,
                        Validation::Severity::Warning => ValidationSeverity::Warning,
                    },
                    message,
                    display_target: match display_target {
                        Validation::DisplayTarget::Page => DisplayTarget::Page,
                        Validation::DisplayTarget::Section => DisplayTarget::Section,
                        Validation::DisplayTarget::Field => DisplayTarget::Field,
                    },
                    blocking,
                }]);
            }

            return Ok(Vec::new());
        }

        // Check for custom validator
        if self.validators.is_custom(validator_type) {
            return callbacks.call_validator(validator_type, value, validation_ref);
        }

        // Unknown validator - skip
        Ok(Vec::new())
    }
}

impl Default for ValidationEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_validation_engine() {
        let mut engine = ValidationEngine::new();
        let model = DataModel::new(None);
        model.initialize(json!({
            "name": "",
            "age": 150
        }));

        let schema: Schema = serde_json::from_value(json!({
            "ROOT": {
                "name": {
                    "type": "StringType",
                    "validation": [
                        {"type": "required"}
                    ]
                },
                "age": {
                    "type": "IntegerType",
                    "validation": [
                        {"type": "range", "min": 0, "max": 120, "severity": "warning"}
                    ]
                }
            }
        }))
        .unwrap();

        let callbacks = NoOpValidationCallbacks;

        let results = engine
            .validate_binding(
                "name",
                &model,
                Some(&schema),
                &callbacks,
                Validation::Trigger::Navigation,
            )
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].severity, ValidationSeverity::Error);

        let results = engine
            .validate_binding(
                "age",
                &model,
                Some(&schema),
                &callbacks,
                Validation::Trigger::Navigation,
            )
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].severity, ValidationSeverity::Warning);
    }

    #[test]
    fn test_has_blocking_errors() {
        let mut engine = ValidationEngine::new();
        let model = DataModel::new(None);
        model.initialize(json!({"name": ""}));

        let schema: Schema = serde_json::from_value(json!({
            "ROOT": {
                "name": {
                    "type": "StringType",
                    "validation": [{"type": "required"}]
                }
            }
        }))
        .unwrap();

        let callbacks = NoOpValidationCallbacks;

        engine
            .validate_binding(
                "name",
                &model,
                Some(&schema),
                &callbacks,
                Validation::Trigger::Navigation,
            )
            .unwrap();

        assert!(engine.has_blocking_errors());
    }
}
