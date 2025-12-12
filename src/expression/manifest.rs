//! Expression function manifest for typed function registration
//!
//! This module provides a manifest system for registering expression functions
//! with typed arguments, enabling validation at parse time or runtime.

use crate::error::{PlayerError, PlayerResult};
use crate::types::JsonValue;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Primitive types supported in function arguments
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrimitiveType {
    /// String type
    String,
    /// Integer type (whole numbers)
    Integer,
    /// Number type (floating point)
    Number,
    /// Boolean type
    Boolean,
    /// Null type
    Null,
    /// Any type (accepts anything)
    Any,
}

/// Complex type definitions for structured data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ComplexType {
    /// Array of a specific element type
    Array {
        /// Element type
        element: Box<ArgumentType>,
    },
    /// Object with typed properties
    Object {
        /// Property definitions
        properties: HashMap<String, ObjectProperty>,
        /// Whether additional properties are allowed
        #[serde(default)]
        additional_properties: bool,
    },
    /// Union of multiple types (value can be any of these)
    Union {
        /// Possible types
        types: Vec<ArgumentType>,
    },
    /// Record type (object with string keys and uniform value type)
    Record {
        /// Value type for all entries
        value: Box<ArgumentType>,
    },
    /// Tuple type (fixed-length array with specific types per position)
    Tuple {
        /// Types for each position
        elements: Vec<ArgumentType>,
    },
}

/// A property in an object type definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectProperty {
    /// Property type
    #[serde(rename = "type")]
    pub property_type: ArgumentType,
    /// Whether this property is required
    #[serde(default = "default_true")]
    pub required: bool,
    /// Description of the property
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

fn default_true() -> bool {
    true
}

/// Type definition for a function argument
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentType {
    /// Primitive type
    Primitive(PrimitiveType),
    /// Complex type (array, object, union, etc.)
    Complex(ComplexType),
}

impl ArgumentType {
    /// Create a string type
    pub fn string() -> Self {
        ArgumentType::Primitive(PrimitiveType::String)
    }

    /// Create an integer type
    pub fn integer() -> Self {
        ArgumentType::Primitive(PrimitiveType::Integer)
    }

    /// Create a number type
    pub fn number() -> Self {
        ArgumentType::Primitive(PrimitiveType::Number)
    }

    /// Create a boolean type
    pub fn boolean() -> Self {
        ArgumentType::Primitive(PrimitiveType::Boolean)
    }

    /// Create an any type
    pub fn any() -> Self {
        ArgumentType::Primitive(PrimitiveType::Any)
    }

    /// Create an array type
    pub fn array(element: ArgumentType) -> Self {
        ArgumentType::Complex(ComplexType::Array {
            element: Box::new(element),
        })
    }

    /// Create an object type
    pub fn object(properties: HashMap<String, ObjectProperty>) -> Self {
        ArgumentType::Complex(ComplexType::Object {
            properties,
            additional_properties: false,
        })
    }

    /// Create a union type
    pub fn union(types: Vec<ArgumentType>) -> Self {
        ArgumentType::Complex(ComplexType::Union { types })
    }

    /// Check if a value matches this type
    pub fn matches(&self, value: &JsonValue) -> bool {
        match self {
            ArgumentType::Primitive(p) => match p {
                PrimitiveType::String => value.is_string(),
                PrimitiveType::Integer => {
                    value.as_f64().is_some_and(|n| n.fract() == 0.0)
                }
                PrimitiveType::Number => value.is_number(),
                PrimitiveType::Boolean => value.is_boolean(),
                PrimitiveType::Null => value.is_null(),
                PrimitiveType::Any => true,
            },
            ArgumentType::Complex(c) => match c {
                ComplexType::Array { element } => {
                    if let Some(arr) = value.as_array() {
                        arr.iter().all(|v| element.matches(v))
                    } else {
                        false
                    }
                }
                ComplexType::Object {
                    properties,
                    additional_properties,
                } => {
                    if let Some(obj) = value.as_object() {
                        // Check required properties exist and types match
                        for (key, prop) in properties {
                            if let Some(v) = obj.get(key) {
                                if !prop.property_type.matches(v) {
                                    return false;
                                }
                            } else if prop.required {
                                return false;
                            }
                        }
                        // Check for unknown properties if additional_properties is false
                        if !additional_properties {
                            for key in obj.keys() {
                                if !properties.contains_key(key) {
                                    return false;
                                }
                            }
                        }
                        true
                    } else {
                        false
                    }
                }
                ComplexType::Union { types } => types.iter().any(|t| t.matches(value)),
                ComplexType::Record { value: val_type } => {
                    if let Some(obj) = value.as_object() {
                        obj.values().all(|v| val_type.matches(v))
                    } else {
                        false
                    }
                }
                ComplexType::Tuple { elements } => {
                    if let Some(arr) = value.as_array() {
                        arr.len() == elements.len()
                            && arr.iter().zip(elements).all(|(v, t)| t.matches(v))
                    } else {
                        false
                    }
                }
            },
        }
    }

    /// Get a human-readable type name
    pub fn type_name(&self) -> String {
        match self {
            ArgumentType::Primitive(p) => match p {
                PrimitiveType::String => "string".to_string(),
                PrimitiveType::Integer => "integer".to_string(),
                PrimitiveType::Number => "number".to_string(),
                PrimitiveType::Boolean => "boolean".to_string(),
                PrimitiveType::Null => "null".to_string(),
                PrimitiveType::Any => "any".to_string(),
            },
            ArgumentType::Complex(c) => match c {
                ComplexType::Array { element } => format!("{}[]", element.type_name()),
                ComplexType::Object { .. } => "object".to_string(),
                ComplexType::Union { types } => {
                    types.iter().map(|t| t.type_name()).collect::<Vec<_>>().join(" | ")
                }
                ComplexType::Record { value } => format!("Record<string, {}>", value.type_name()),
                ComplexType::Tuple { elements } => {
                    let inner = elements.iter().map(|t| t.type_name()).collect::<Vec<_>>().join(", ");
                    format!("[{}]", inner)
                }
            },
        }
    }
}

/// Definition of a function argument
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArgumentDefinition {
    /// Argument name
    pub name: String,
    /// Argument type
    #[serde(rename = "type")]
    pub arg_type: ArgumentType,
    /// Whether this argument is optional
    #[serde(default)]
    pub optional: bool,
    /// Default value for optional arguments
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<JsonValue>,
    /// Description of the argument
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl ArgumentDefinition {
    /// Create a required argument
    pub fn required(name: impl Into<String>, arg_type: ArgumentType) -> Self {
        Self {
            name: name.into(),
            arg_type,
            optional: false,
            default: None,
            description: None,
        }
    }

    /// Create an optional argument
    pub fn optional(name: impl Into<String>, arg_type: ArgumentType) -> Self {
        Self {
            name: name.into(),
            arg_type,
            optional: true,
            default: None,
            description: None,
        }
    }

    /// Create an optional argument with a default value
    pub fn optional_with_default(
        name: impl Into<String>,
        arg_type: ArgumentType,
        default: JsonValue,
    ) -> Self {
        Self {
            name: name.into(),
            arg_type,
            optional: true,
            default: Some(default),
            description: None,
        }
    }

    /// Add a description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Definition of a function's return type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReturnDefinition {
    /// Return type
    #[serde(rename = "type")]
    pub return_type: ArgumentType,
    /// Description of the return value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A function definition in the manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDefinition {
    /// Function name
    pub name: String,
    /// Function arguments
    #[serde(default)]
    pub args: Vec<ArgumentDefinition>,
    /// Whether the function accepts variadic arguments
    #[serde(default)]
    pub variadic: bool,
    /// Type of variadic arguments (if variadic is true)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variadic_type: Option<ArgumentType>,
    /// Return type
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returns: Option<ReturnDefinition>,
    /// Function description
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether this is a built-in function
    #[serde(default)]
    pub builtin: bool,
}

impl FunctionDefinition {
    /// Create a new function definition
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            args: Vec::new(),
            variadic: false,
            variadic_type: None,
            returns: None,
            description: None,
            builtin: false,
        }
    }

    /// Add an argument
    pub fn arg(mut self, arg: ArgumentDefinition) -> Self {
        self.args.push(arg);
        self
    }

    /// Make the function variadic with a specific type
    pub fn variadic_args(mut self, arg_type: ArgumentType) -> Self {
        self.variadic = true;
        self.variadic_type = Some(arg_type);
        self
    }

    /// Set the return type
    pub fn returns(mut self, return_type: ArgumentType) -> Self {
        self.returns = Some(ReturnDefinition {
            return_type,
            description: None,
        });
        self
    }

    /// Add a description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Mark as built-in
    pub fn builtin(mut self) -> Self {
        self.builtin = true;
        self
    }

    /// Validate arguments against this definition
    pub fn validate_args(&self, args: &[JsonValue]) -> PlayerResult<()> {
        // Count required args
        let required_count = self.args.iter().filter(|a| !a.optional).count();
        let max_count = if self.variadic {
            usize::MAX
        } else {
            self.args.len()
        };

        // Check arg count
        if args.len() < required_count {
            return Err(PlayerError::FunctionArityError {
                name: self.name.clone(),
                expected: if required_count == self.args.len() {
                    format!("{}", required_count)
                } else {
                    format!("{}-{}", required_count, self.args.len())
                },
                got: args.len(),
            });
        }

        if !self.variadic && args.len() > max_count {
            return Err(PlayerError::FunctionArityError {
                name: self.name.clone(),
                expected: format!("at most {}", max_count),
                got: args.len(),
            });
        }

        // Validate each provided argument's type
        for (i, arg) in args.iter().enumerate() {
            let expected_type = if i < self.args.len() {
                &self.args[i].arg_type
            } else if let Some(ref var_type) = self.variadic_type {
                var_type
            } else {
                continue; // variadic with no specific type
            };

            if !expected_type.matches(arg) {
                return Err(PlayerError::ExpressionTypeError {
                    message: format!(
                        "Function '{}' argument {} expected {}, got {}",
                        self.name,
                        i + 1,
                        expected_type.type_name(),
                        json_type_name(arg)
                    ),
                });
            }
        }

        Ok(())
    }
}

/// Get the type name of a JSON value
fn json_type_name(value: &JsonValue) -> &'static str {
    match value {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "boolean",
        JsonValue::Number(n) => {
            if n.as_f64().is_some_and(|f| f.fract() == 0.0) {
                "integer"
            } else {
                "number"
            }
        }
        JsonValue::String(_) => "string",
        JsonValue::Array(_) => "array",
        JsonValue::Object(_) => "object",
    }
}

/// The expression function manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExpressionManifest {
    /// Registered function definitions
    #[serde(default)]
    pub functions: HashMap<String, FunctionDefinition>,
}

impl ExpressionManifest {
    /// Create a new empty manifest
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
        }
    }

    /// Create a manifest with built-in function definitions
    pub fn with_builtins() -> Self {
        let mut manifest = Self::new();
        manifest.register_builtins();
        manifest
    }

    /// Register built-in function definitions
    pub fn register_builtins(&mut self) {
        // conditional(condition, then, else)
        self.register(
            FunctionDefinition::new("conditional")
                .arg(ArgumentDefinition::required("condition", ArgumentType::any()))
                .arg(ArgumentDefinition::required("then", ArgumentType::any()))
                .arg(ArgumentDefinition::required("else", ArgumentType::any()))
                .returns(ArgumentType::any())
                .with_description("Returns 'then' if condition is truthy, otherwise 'else'")
                .builtin(),
        );

        // sum(...numbers)
        self.register(
            FunctionDefinition::new("sum")
                .variadic_args(ArgumentType::union(vec![
                    ArgumentType::number(),
                    ArgumentType::array(ArgumentType::number()),
                ]))
                .returns(ArgumentType::number())
                .with_description("Sum of all numeric arguments")
                .builtin(),
        );

        // concat(...strings)
        self.register(
            FunctionDefinition::new("concat")
                .variadic_args(ArgumentType::any())
                .returns(ArgumentType::string())
                .with_description("Concatenate values as strings")
                .builtin(),
        );

        // size(value)
        self.register(
            FunctionDefinition::new("size")
                .arg(ArgumentDefinition::required(
                    "value",
                    ArgumentType::union(vec![
                        ArgumentType::string(),
                        ArgumentType::array(ArgumentType::any()),
                        ArgumentType::Complex(ComplexType::Record {
                            value: Box::new(ArgumentType::any()),
                        }),
                    ]),
                ))
                .returns(ArgumentType::integer())
                .with_description("Get length of string, array, or object")
                .builtin(),
        );

        // isEmpty(value)
        self.register(
            FunctionDefinition::new("isEmpty")
                .arg(ArgumentDefinition::required("value", ArgumentType::any()))
                .returns(ArgumentType::boolean())
                .with_description("Check if value is null, empty string, empty array, or empty object")
                .builtin(),
        );

        // contains(haystack, needle)
        self.register(
            FunctionDefinition::new("contains")
                .arg(ArgumentDefinition::required(
                    "haystack",
                    ArgumentType::union(vec![
                        ArgumentType::string(),
                        ArgumentType::array(ArgumentType::any()),
                    ]),
                ))
                .arg(ArgumentDefinition::required("needle", ArgumentType::any()))
                .returns(ArgumentType::boolean())
                .with_description("Check if haystack contains needle")
                .builtin(),
        );

        // trim(string)
        self.register(
            FunctionDefinition::new("trim")
                .arg(ArgumentDefinition::required("value", ArgumentType::string()))
                .returns(ArgumentType::string())
                .with_description("Remove leading and trailing whitespace")
                .builtin(),
        );

        // upperCase(string)
        self.register(
            FunctionDefinition::new("upperCase")
                .arg(ArgumentDefinition::required("value", ArgumentType::string()))
                .returns(ArgumentType::string())
                .with_description("Convert string to uppercase")
                .builtin(),
        );

        // lowerCase(string)
        self.register(
            FunctionDefinition::new("lowerCase")
                .arg(ArgumentDefinition::required("value", ArgumentType::string()))
                .returns(ArgumentType::string())
                .with_description("Convert string to lowercase")
                .builtin(),
        );

        // replace(string, from, to)
        self.register(
            FunctionDefinition::new("replace")
                .arg(ArgumentDefinition::required("value", ArgumentType::string()))
                .arg(ArgumentDefinition::required("from", ArgumentType::string()))
                .arg(ArgumentDefinition::required("to", ArgumentType::string()))
                .returns(ArgumentType::string())
                .with_description("Replace all occurrences of 'from' with 'to'")
                .builtin(),
        );

        // round(number)
        self.register(
            FunctionDefinition::new("round")
                .arg(ArgumentDefinition::required("value", ArgumentType::number()))
                .returns(ArgumentType::integer())
                .with_description("Round to nearest integer")
                .builtin(),
        );

        // floor(number)
        self.register(
            FunctionDefinition::new("floor")
                .arg(ArgumentDefinition::required("value", ArgumentType::number()))
                .returns(ArgumentType::integer())
                .with_description("Round down to integer")
                .builtin(),
        );

        // ceil(number)
        self.register(
            FunctionDefinition::new("ceil")
                .arg(ArgumentDefinition::required("value", ArgumentType::number()))
                .returns(ArgumentType::integer())
                .with_description("Round up to integer")
                .builtin(),
        );

        // abs(number)
        self.register(
            FunctionDefinition::new("abs")
                .arg(ArgumentDefinition::required("value", ArgumentType::number()))
                .returns(ArgumentType::number())
                .with_description("Absolute value")
                .builtin(),
        );

        // min(...numbers)
        self.register(
            FunctionDefinition::new("min")
                .variadic_args(ArgumentType::number())
                .returns(ArgumentType::number())
                .with_description("Minimum of all arguments")
                .builtin(),
        );

        // max(...numbers)
        self.register(
            FunctionDefinition::new("max")
                .variadic_args(ArgumentType::number())
                .returns(ArgumentType::number())
                .with_description("Maximum of all arguments")
                .builtin(),
        );

        // String(value)
        self.register(
            FunctionDefinition::new("String")
                .arg(ArgumentDefinition::required("value", ArgumentType::any()))
                .returns(ArgumentType::string())
                .with_description("Convert value to string")
                .builtin(),
        );

        // Number(value)
        self.register(
            FunctionDefinition::new("Number")
                .arg(ArgumentDefinition::required("value", ArgumentType::any()))
                .returns(ArgumentType::number())
                .with_description("Convert value to number")
                .builtin(),
        );

        // Boolean(value)
        self.register(
            FunctionDefinition::new("Boolean")
                .arg(ArgumentDefinition::required("value", ArgumentType::any()))
                .returns(ArgumentType::boolean())
                .with_description("Convert value to boolean")
                .builtin(),
        );

        // isNull(value)
        self.register(
            FunctionDefinition::new("isNull")
                .arg(ArgumentDefinition::required("value", ArgumentType::any()))
                .returns(ArgumentType::boolean())
                .with_description("Check if value is null")
                .builtin(),
        );

        // isDefined(value)
        self.register(
            FunctionDefinition::new("isDefined")
                .arg(ArgumentDefinition::required("value", ArgumentType::any()))
                .returns(ArgumentType::boolean())
                .with_description("Check if value is not null/undefined")
                .builtin(),
        );
    }

    /// Register a function definition
    pub fn register(&mut self, definition: FunctionDefinition) {
        self.functions.insert(definition.name.clone(), definition);
    }

    /// Get a function definition
    pub fn get(&self, name: &str) -> Option<&FunctionDefinition> {
        self.functions.get(name)
    }

    /// Check if a function is registered
    pub fn is_registered(&self, name: &str) -> bool {
        self.functions.contains_key(name)
    }

    /// Validate a function call
    pub fn validate_call(&self, name: &str, args: &[JsonValue]) -> PlayerResult<()> {
        if let Some(def) = self.get(name) {
            def.validate_args(args)
        } else {
            Err(PlayerError::UnknownFunctionError {
                name: name.to_string(),
            })
        }
    }

    /// Export the manifest to JSON
    pub fn to_json(&self) -> PlayerResult<String> {
        serde_json::to_string_pretty(self).map_err(|e| PlayerError::InternalError {
            message: format!("Failed to serialize manifest: {}", e),
        })
    }

    /// Import a manifest from JSON
    pub fn from_json(json: &str) -> PlayerResult<Self> {
        serde_json::from_str(json).map_err(|e| PlayerError::FlowParseError {
            message: format!("Failed to parse manifest: {}", e),
            source: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_primitive_type_matching() {
        assert!(ArgumentType::string().matches(&json!("hello")));
        assert!(!ArgumentType::string().matches(&json!(123)));

        assert!(ArgumentType::number().matches(&json!(123)));
        assert!(ArgumentType::number().matches(&json!(12.5)));
        assert!(!ArgumentType::number().matches(&json!("123")));

        assert!(ArgumentType::integer().matches(&json!(123)));
        assert!(!ArgumentType::integer().matches(&json!(12.5)));

        assert!(ArgumentType::boolean().matches(&json!(true)));
        assert!(!ArgumentType::boolean().matches(&json!("true")));

        assert!(ArgumentType::any().matches(&json!(null)));
        assert!(ArgumentType::any().matches(&json!("anything")));
    }

    #[test]
    fn test_array_type_matching() {
        let arr_num = ArgumentType::array(ArgumentType::number());

        assert!(arr_num.matches(&json!([1, 2, 3])));
        assert!(arr_num.matches(&json!([])));
        assert!(!arr_num.matches(&json!([1, "two", 3])));
        assert!(!arr_num.matches(&json!("not array")));
    }

    #[test]
    fn test_object_type_matching() {
        let mut props = HashMap::new();
        props.insert(
            "name".to_string(),
            ObjectProperty {
                property_type: ArgumentType::string(),
                required: true,
                description: None,
            },
        );
        props.insert(
            "age".to_string(),
            ObjectProperty {
                property_type: ArgumentType::integer(),
                required: false,
                description: None,
            },
        );

        let obj_type = ArgumentType::object(props);

        assert!(obj_type.matches(&json!({"name": "Alice"})));
        assert!(obj_type.matches(&json!({"name": "Bob", "age": 30})));
        assert!(!obj_type.matches(&json!({"age": 30}))); // missing required name
        assert!(!obj_type.matches(&json!({"name": "Alice", "extra": "field"}))); // additional property
    }

    #[test]
    fn test_union_type_matching() {
        let str_or_num = ArgumentType::union(vec![ArgumentType::string(), ArgumentType::number()]);

        assert!(str_or_num.matches(&json!("hello")));
        assert!(str_or_num.matches(&json!(123)));
        assert!(!str_or_num.matches(&json!(true)));
    }

    #[test]
    fn test_function_validation() {
        let def = FunctionDefinition::new("test")
            .arg(ArgumentDefinition::required("a", ArgumentType::string()))
            .arg(ArgumentDefinition::required("b", ArgumentType::number()));

        // Valid call
        assert!(def.validate_args(&[json!("hello"), json!(42)]).is_ok());

        // Wrong types
        assert!(def.validate_args(&[json!(123), json!(42)]).is_err());

        // Missing args
        assert!(def.validate_args(&[json!("hello")]).is_err());

        // Too many args
        assert!(def.validate_args(&[json!("hello"), json!(42), json!("extra")]).is_err());
    }

    #[test]
    fn test_variadic_function() {
        let def = FunctionDefinition::new("sum").variadic_args(ArgumentType::number());

        assert!(def.validate_args(&[]).is_ok());
        assert!(def.validate_args(&[json!(1)]).is_ok());
        assert!(def.validate_args(&[json!(1), json!(2), json!(3)]).is_ok());
        assert!(def.validate_args(&[json!(1), json!("two")]).is_err());
    }

    #[test]
    fn test_manifest_serialization() {
        let mut manifest = ExpressionManifest::new();
        manifest.register(
            FunctionDefinition::new("greet")
                .arg(ArgumentDefinition::required("name", ArgumentType::string()))
                .returns(ArgumentType::string())
                .with_description("Returns a greeting"),
        );

        let json = manifest.to_json().unwrap();
        let restored = ExpressionManifest::from_json(&json).unwrap();

        assert!(restored.is_registered("greet"));
        let def = restored.get("greet").unwrap();
        assert_eq!(def.args.len(), 1);
        assert_eq!(def.args[0].name, "name");
    }

    #[test]
    fn test_builtin_manifest() {
        let manifest = ExpressionManifest::with_builtins();

        assert!(manifest.is_registered("sum"));
        assert!(manifest.is_registered("concat"));
        assert!(manifest.is_registered("isEmpty"));

        // Validate built-in function calls
        assert!(manifest.validate_call("isEmpty", &[json!("")]).is_ok());
        assert!(manifest.validate_call("sum", &[json!(1), json!(2)]).is_ok());
    }
}
