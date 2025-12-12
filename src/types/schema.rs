//! Schema types for data type definitions and validation
//!
//! The schema defines the structure and constraints of the data model,
//! including data types, validation rules, and formatting.

// Allow missing docs on enum variant fields - parent module handles this
#![allow(missing_docs)]

use super::JsonValue;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The schema object defining data types
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Schema {
    /// The root data type definition
    #[serde(rename = "ROOT", default, skip_serializing_if = "Option::is_none")]
    pub root: Option<SchemaNode>,

    /// Additional type definitions
    #[serde(flatten)]
    pub types: HashMap<String, SchemaNode>,
}

impl Schema {
    /// Get a schema node by path
    pub fn get_node(&self, path: &str) -> Option<&SchemaNode> {
        // Start with ROOT if it exists
        let root = self.root.as_ref()?;

        if path.is_empty() {
            return Some(root);
        }

        // Navigate through the path
        let segments: Vec<&str> = path.split('.').collect();
        let mut current = root;

        for segment in segments {
            current = current.properties.get(segment)?;
        }

        Some(current)
    }

    /// Get the data type for a binding path
    pub fn get_data_type(&self, path: &str) -> Option<&DataType> {
        self.get_node(path).and_then(|n| n.data_type.as_ref())
    }
}

/// A node in the schema tree - can be either a data type definition or a container with child properties
#[derive(Debug, Clone, Default)]
pub struct SchemaNode {
    /// The data type definition (if this is a leaf node with a type)
    pub data_type: Option<DataType>,

    /// Child properties (nested schema nodes)
    pub properties: HashMap<String, SchemaNode>,
}

impl<'de> Deserialize<'de> for SchemaNode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;

        let obj = value
            .as_object()
            .ok_or_else(|| serde::de::Error::custom("Expected object"))?;

        // Check if this object has a "type" or "validation" field - if so, it's a DataType definition
        // A DataType can have validation without an explicit type field
        if obj.contains_key("type") || obj.contains_key("validation") || obj.contains_key("format")
        {
            let data_type: DataType =
                serde_json::from_value(value).map_err(serde::de::Error::custom)?;
            return Ok(SchemaNode {
                data_type: Some(data_type),
                properties: HashMap::new(),
            });
        }

        // Otherwise, it's a container with child properties
        let mut properties = HashMap::new();
        for (key, val) in obj {
            let child: SchemaNode =
                serde_json::from_value(val.clone()).map_err(serde::de::Error::custom)?;
            properties.insert(key.clone(), child);
        }

        Ok(SchemaNode {
            data_type: None,
            properties,
        })
    }
}

impl Serialize for SchemaNode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;

        if let Some(ref data_type) = self.data_type {
            data_type.serialize(serializer)
        } else {
            let mut map = serializer.serialize_map(Some(self.properties.len()))?;
            for (k, v) in &self.properties {
                map.serialize_entry(k, v)?;
            }
            map.end()
        }
    }
}

/// Data type definition with validation and formatting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataType {
    /// Base type reference (e.g., "StringType", "IntegerType")
    /// Optional - a DataType can have just validation without an explicit type
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub type_ref: Option<String>,

    /// Validation rules
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation: Option<Vec<Validation::Reference>>,

    /// Formatting specification
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Formatting::Reference>,

    /// Default value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<JsonValue>,

    /// Whether this is a record type
    #[serde(rename = "isRecord", default, skip_serializing_if = "Option::is_none")]
    pub is_record: Option<bool>,

    /// Whether this is an array type
    #[serde(rename = "isArray", default, skip_serializing_if = "Option::is_none")]
    pub is_array: Option<bool>,

    /// Additional type options
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

impl DataType {
    /// Check if this is a record type
    pub fn is_record(&self) -> bool {
        self.is_record.unwrap_or(false)
    }

    /// Check if this is an array type
    pub fn is_array(&self) -> bool {
        self.is_array.unwrap_or(false)
    }
}

/// Formatting namespace (PascalCase to match TypeScript type naming convention)
#[allow(non_snake_case)]
pub mod Formatting {
    use super::*;

    /// A reference to a formatter
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Reference {
        /// Formatter type name
        #[serde(rename = "type")]
        pub formatter_type: String,

        /// Additional formatter options
        #[serde(flatten)]
        pub options: HashMap<String, JsonValue>,
    }
}

/// Validation namespace (PascalCase to match TypeScript type naming convention)
#[allow(non_snake_case)]
pub mod Validation {
    use super::*;

    /// Validation severity
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Severity {
        #[default]
        Error,
        Warning,
    }

    /// When to trigger validation
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Trigger {
        /// Validate on navigation attempt
        #[default]
        Navigation,
        /// Validate on data change
        Change,
        /// Validate on first load
        Load,
    }

    /// Where to display validation messages
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum DisplayTarget {
        /// Display at page level
        Page,
        /// Display at section level
        Section,
        /// Display at field level (default)
        #[default]
        Field,
    }

    /// Blocking behavior for validation
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(untagged)]
    pub enum Blocking {
        /// Boolean blocking
        Bool(bool),
        /// Block only once
        Once,
    }

    impl Default for Blocking {
        fn default() -> Self {
            Blocking::Bool(true)
        }
    }

    impl Blocking {
        /// Check if this is blocking for the given state
        pub fn is_blocking(&self, was_triggered_before: bool) -> bool {
            match self {
                Blocking::Bool(b) => *b,
                Blocking::Once => !was_triggered_before,
            }
        }
    }

    /// A reference to a validation rule
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Reference {
        /// Validator type name
        #[serde(rename = "type")]
        pub validator_type: String,

        /// Custom error message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub message: Option<String>,

        /// Severity override
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub severity: Option<Severity>,

        /// When to run this validation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub trigger: Option<Trigger>,

        /// Whether to validate formatted or deformatted value
        #[serde(rename = "dataTarget", default, skip_serializing_if = "Option::is_none")]
        pub data_target: Option<String>,

        /// Where to display the error
        #[serde(
            rename = "displayTarget",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        pub display_target: Option<DisplayTarget>,

        /// Whether this validation blocks navigation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub blocking: Option<Blocking>,

        /// Additional validator options
        #[serde(flatten)]
        pub options: HashMap<String, JsonValue>,
    }

    /// Cross-field validation reference (used in views)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CrossfieldReference {
        /// Validator type name
        #[serde(rename = "type")]
        pub validator_type: String,

        /// Binding to validate
        #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
        pub binding_ref: Option<String>,

        /// Custom error message
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub message: Option<String>,

        /// Severity override
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub severity: Option<Severity>,

        /// When to run this validation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub trigger: Option<Trigger>,

        /// Where to display the error
        #[serde(
            rename = "displayTarget",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        pub display_target: Option<DisplayTarget>,

        /// Whether this validation blocks navigation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub blocking: Option<Blocking>,

        /// Additional validator options
        #[serde(flatten)]
        pub options: HashMap<String, JsonValue>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_schema() {
        let json = r#"{
            "ROOT": {
                "user": {
                    "name": {
                        "type": "StringType",
                        "validation": [
                            {
                                "type": "required",
                                "message": "Name is required"
                            },
                            {
                                "type": "length",
                                "min": 2,
                                "max": 50
                            }
                        ]
                    },
                    "age": {
                        "type": "IntegerType",
                        "validation": [
                            {
                                "type": "range",
                                "min": 0,
                                "max": 150,
                                "severity": "warning"
                            }
                        ],
                        "default": 18
                    }
                }
            }
        }"#;

        let schema: Schema = serde_json::from_str(json).expect("Failed to parse schema");
        assert!(schema.root.is_some());
    }

    #[test]
    fn test_parse_validation_reference() {
        let json = r#"{
            "type": "required",
            "message": "This field is required",
            "severity": "error",
            "trigger": "navigation",
            "displayTarget": "field",
            "blocking": true
        }"#;

        let validation: Validation::Reference =
            serde_json::from_str(json).expect("Failed to parse validation");
        assert_eq!(validation.validator_type, "required");
        assert_eq!(validation.message, Some("This field is required".to_string()));
        assert_eq!(validation.severity, Some(Validation::Severity::Error));
        assert_eq!(validation.trigger, Some(Validation::Trigger::Navigation));
    }

    #[test]
    fn test_parse_formatting_reference() {
        let json = r#"{
            "type": "date",
            "pattern": "MM/DD/YYYY"
        }"#;

        let format: Formatting::Reference =
            serde_json::from_str(json).expect("Failed to parse formatting");
        assert_eq!(format.formatter_type, "date");
        assert!(format.options.contains_key("pattern"));
    }

    #[test]
    fn test_blocking_behavior() {
        assert!(Validation::Blocking::Bool(true).is_blocking(false));
        assert!(Validation::Blocking::Bool(true).is_blocking(true));
        assert!(!Validation::Blocking::Bool(false).is_blocking(false));

        assert!(Validation::Blocking::Once.is_blocking(false));
        assert!(!Validation::Blocking::Once.is_blocking(true));
    }
}
