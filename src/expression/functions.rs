//! Built-in expression functions

use crate::error::{PlayerError, PlayerResult};
use crate::types::JsonValue;
use std::collections::HashMap;

/// Convert a f64 to a JSON number, preserving integer representation when possible
fn number_to_json(n: f64) -> JsonValue {
    if n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        JsonValue::Number(serde_json::Number::from(n as i64))
    } else {
        JsonValue::Number(serde_json::Number::from_f64(n).unwrap_or_else(|| serde_json::Number::from(0)))
    }
}

/// A built-in function implementation
pub trait BuiltinFunction: Send + Sync {
    /// Function name
    fn name(&self) -> &'static str;

    /// Minimum required arguments
    fn min_args(&self) -> usize;

    /// Maximum arguments (None = variadic)
    fn max_args(&self) -> Option<usize>;

    /// Execute the function
    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue>;
}

/// Registry of expression functions
pub struct FunctionRegistry {
    builtins: HashMap<String, Box<dyn BuiltinFunction>>,
    custom: std::collections::HashSet<String>,
}

impl FunctionRegistry {
    /// Create a new registry with built-in functions
    pub fn new() -> Self {
        let mut registry = Self {
            builtins: HashMap::new(),
            custom: std::collections::HashSet::new(),
        };

        // Register built-in functions
        registry.register_builtin(Box::new(Conditional));
        registry.register_builtin(Box::new(Sum));
        registry.register_builtin(Box::new(Concat));
        registry.register_builtin(Box::new(Size));
        registry.register_builtin(Box::new(IsEmpty));
        registry.register_builtin(Box::new(Contains));
        registry.register_builtin(Box::new(ContainsAny));
        registry.register_builtin(Box::new(Trim));
        registry.register_builtin(Box::new(UpperCase));
        registry.register_builtin(Box::new(LowerCase));
        registry.register_builtin(Box::new(Replace));
        registry.register_builtin(Box::new(Round));
        registry.register_builtin(Box::new(Floor));
        registry.register_builtin(Box::new(Ceil));
        registry.register_builtin(Box::new(Abs));
        registry.register_builtin(Box::new(Min));
        registry.register_builtin(Box::new(Max));
        registry.register_builtin(Box::new(ToString));
        registry.register_builtin(Box::new(ToNumber));
        registry.register_builtin(Box::new(ToBoolean));
        registry.register_builtin(Box::new(IsNull));
        registry.register_builtin(Box::new(IsUndefined));
        registry.register_builtin(Box::new(IsDefined));

        registry
    }

    /// Register a built-in function
    pub fn register_builtin(&mut self, func: Box<dyn BuiltinFunction>) {
        self.builtins.insert(func.name().to_string(), func);
    }

    /// Register a custom function (implemented by host)
    pub fn register_custom(&mut self, name: String) {
        self.custom.insert(name);
    }

    /// Get a built-in function
    pub fn get_builtin(&self, name: &str) -> Option<&dyn BuiltinFunction> {
        self.builtins.get(name).map(|b| b.as_ref())
    }

    /// Check if a function is registered
    pub fn is_registered(&self, name: &str) -> bool {
        self.builtins.contains_key(name) || self.custom.contains(name)
    }

    /// Check if a function is custom (requires host callback)
    pub fn is_custom(&self, name: &str) -> bool {
        self.custom.contains(name)
    }

    /// Call a built-in function
    pub fn call_builtin(&self, name: &str, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let func = self.builtins.get(name).ok_or_else(|| {
            PlayerError::UnknownFunctionError {
                name: name.to_string(),
            }
        })?;

        // Check arity
        if args.len() < func.min_args() {
            return Err(PlayerError::FunctionArityError {
                name: name.to_string(),
                expected: format!("at least {}", func.min_args()),
                got: args.len(),
            });
        }

        if let Some(max) = func.max_args()
            && args.len() > max {
                return Err(PlayerError::FunctionArityError {
                    name: name.to_string(),
                    expected: format!("at most {}", max),
                    got: args.len(),
                });
            }

        func.call(args)
    }
}

impl Default for FunctionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ============ Built-in Function Implementations ============

struct Conditional;
impl BuiltinFunction for Conditional {
    fn name(&self) -> &'static str {
        "conditional"
    }
    fn min_args(&self) -> usize {
        3
    }
    fn max_args(&self) -> Option<usize> {
        Some(3)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let condition = is_truthy(&args[0]);
        Ok(if condition {
            args[1].clone()
        } else {
            args[2].clone()
        })
    }
}

struct Sum;
impl BuiltinFunction for Sum {
    fn name(&self) -> &'static str {
        "sum"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        None
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let mut total = 0.0;

        for arg in args {
            match arg {
                JsonValue::Number(n) => {
                    total += n.as_f64().unwrap_or(0.0);
                }
                JsonValue::Array(arr) => {
                    for item in arr {
                        if let Some(n) = item.as_f64() {
                            total += n;
                        }
                    }
                }
                _ => {}
            }
        }

        Ok(number_to_json(total))
    }
}

struct Concat;
impl BuiltinFunction for Concat {
    fn name(&self) -> &'static str {
        "concat"
    }
    fn min_args(&self) -> usize {
        0
    }
    fn max_args(&self) -> Option<usize> {
        None
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let mut result = String::new();

        for arg in args {
            result.push_str(&value_to_string(&arg));
        }

        Ok(JsonValue::String(result))
    }
}

struct Size;
impl BuiltinFunction for Size {
    fn name(&self) -> &'static str {
        "size"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let size = match &args[0] {
            JsonValue::String(s) => s.len(),
            JsonValue::Array(arr) => arr.len(),
            JsonValue::Object(obj) => obj.len(),
            _ => 0,
        };

        Ok(JsonValue::Number(size.into()))
    }
}

struct IsEmpty;
impl BuiltinFunction for IsEmpty {
    fn name(&self) -> &'static str {
        "isEmpty"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let empty = match &args[0] {
            JsonValue::Null => true,
            JsonValue::String(s) => s.is_empty(),
            JsonValue::Array(arr) => arr.is_empty(),
            JsonValue::Object(obj) => obj.is_empty(),
            _ => false,
        };

        Ok(JsonValue::Bool(empty))
    }
}

struct Contains;
impl BuiltinFunction for Contains {
    fn name(&self) -> &'static str {
        "contains"
    }
    fn min_args(&self) -> usize {
        2
    }
    fn max_args(&self) -> Option<usize> {
        Some(2)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let result = match (&args[0], &args[1]) {
            (JsonValue::String(haystack), JsonValue::String(needle)) => haystack.contains(needle),
            (JsonValue::Array(arr), needle) => arr.contains(needle),
            _ => false,
        };

        Ok(JsonValue::Bool(result))
    }
}

struct ContainsAny;
impl BuiltinFunction for ContainsAny {
    fn name(&self) -> &'static str {
        "containsAny"
    }
    fn min_args(&self) -> usize {
        2
    }
    fn max_args(&self) -> Option<usize> {
        Some(2)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let result = match (&args[0], &args[1]) {
            (JsonValue::Array(arr), JsonValue::Array(needles)) => {
                needles.iter().any(|n| arr.contains(n))
            }
            _ => false,
        };

        Ok(JsonValue::Bool(result))
    }
}

struct Trim;
impl BuiltinFunction for Trim {
    fn name(&self) -> &'static str {
        "trim"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let s = value_to_string(&args[0]);
        Ok(JsonValue::String(s.trim().to_string()))
    }
}

struct UpperCase;
impl BuiltinFunction for UpperCase {
    fn name(&self) -> &'static str {
        "upperCase"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let s = value_to_string(&args[0]);
        Ok(JsonValue::String(s.to_uppercase()))
    }
}

struct LowerCase;
impl BuiltinFunction for LowerCase {
    fn name(&self) -> &'static str {
        "lowerCase"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let s = value_to_string(&args[0]);
        Ok(JsonValue::String(s.to_lowercase()))
    }
}

struct Replace;
impl BuiltinFunction for Replace {
    fn name(&self) -> &'static str {
        "replace"
    }
    fn min_args(&self) -> usize {
        3
    }
    fn max_args(&self) -> Option<usize> {
        Some(3)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let s = value_to_string(&args[0]);
        let from = value_to_string(&args[1]);
        let to = value_to_string(&args[2]);

        Ok(JsonValue::String(s.replace(&from, &to)))
    }
}

struct Round;
impl BuiltinFunction for Round {
    fn name(&self) -> &'static str {
        "round"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let n = args[0].as_f64().unwrap_or(0.0);
        Ok(number_to_json(n.round()))
    }
}

struct Floor;
impl BuiltinFunction for Floor {
    fn name(&self) -> &'static str {
        "floor"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let n = args[0].as_f64().unwrap_or(0.0);
        Ok(number_to_json(n.floor()))
    }
}

struct Ceil;
impl BuiltinFunction for Ceil {
    fn name(&self) -> &'static str {
        "ceil"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let n = args[0].as_f64().unwrap_or(0.0);
        Ok(number_to_json(n.ceil()))
    }
}

struct Abs;
impl BuiltinFunction for Abs {
    fn name(&self) -> &'static str {
        "abs"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let n = args[0].as_f64().unwrap_or(0.0);
        Ok(number_to_json(n.abs()))
    }
}

struct Min;
impl BuiltinFunction for Min {
    fn name(&self) -> &'static str {
        "min"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        None
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let mut min = f64::INFINITY;

        for arg in args {
            if let Some(n) = arg.as_f64() {
                min = min.min(n);
            }
        }

        Ok(number_to_json(min))
    }
}

struct Max;
impl BuiltinFunction for Max {
    fn name(&self) -> &'static str {
        "max"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        None
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let mut max = f64::NEG_INFINITY;

        for arg in args {
            if let Some(n) = arg.as_f64() {
                max = max.max(n);
            }
        }

        Ok(number_to_json(max))
    }
}

struct ToString;
impl BuiltinFunction for ToString {
    fn name(&self) -> &'static str {
        "String"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        Ok(JsonValue::String(value_to_string(&args[0])))
    }
}

struct ToNumber;
impl BuiltinFunction for ToNumber {
    fn name(&self) -> &'static str {
        "Number"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        let n = match &args[0] {
            JsonValue::Number(n) => n.as_f64().unwrap_or(0.0),
            JsonValue::String(s) => s.parse().unwrap_or(f64::NAN),
            JsonValue::Bool(true) => 1.0,
            JsonValue::Bool(false) => 0.0,
            JsonValue::Null => 0.0,
            _ => f64::NAN,
        };

        Ok(number_to_json(n))
    }
}

struct ToBoolean;
impl BuiltinFunction for ToBoolean {
    fn name(&self) -> &'static str {
        "Boolean"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        Ok(JsonValue::Bool(is_truthy(&args[0])))
    }
}

struct IsNull;
impl BuiltinFunction for IsNull {
    fn name(&self) -> &'static str {
        "isNull"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        Ok(JsonValue::Bool(args[0].is_null()))
    }
}

struct IsUndefined;
impl BuiltinFunction for IsUndefined {
    fn name(&self) -> &'static str {
        "isUndefined"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        // In our model, undefined and null are the same
        Ok(JsonValue::Bool(args[0].is_null()))
    }
}

struct IsDefined;
impl BuiltinFunction for IsDefined {
    fn name(&self) -> &'static str {
        "isDefined"
    }
    fn min_args(&self) -> usize {
        1
    }
    fn max_args(&self) -> Option<usize> {
        Some(1)
    }

    fn call(&self, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        Ok(JsonValue::Bool(!args[0].is_null()))
    }
}

// ============ Helper Functions ============

/// Check if a value is truthy
pub fn is_truthy(value: &JsonValue) -> bool {
    match value {
        JsonValue::Null => false,
        JsonValue::Bool(b) => *b,
        JsonValue::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        JsonValue::String(s) => !s.is_empty(),
        JsonValue::Array(_) | JsonValue::Object(_) => true,
    }
}

/// Convert a value to a string
pub fn value_to_string(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::String(s) => s.clone(),
        JsonValue::Array(_) | JsonValue::Object(_) => {
            serde_json::to_string(value).unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_conditional() {
        let registry = FunctionRegistry::new();

        let result = registry
            .call_builtin("conditional", vec![json!(true), json!("yes"), json!("no")])
            .unwrap();
        assert_eq!(result, json!("yes"));

        let result = registry
            .call_builtin("conditional", vec![json!(false), json!("yes"), json!("no")])
            .unwrap();
        assert_eq!(result, json!("no"));
    }

    #[test]
    fn test_sum() {
        let registry = FunctionRegistry::new();

        let result = registry
            .call_builtin("sum", vec![json!(1), json!(2), json!(3)])
            .unwrap();
        assert_eq!(result.as_f64().unwrap(), 6.0);

        let result = registry
            .call_builtin("sum", vec![json!([1, 2, 3])])
            .unwrap();
        assert_eq!(result.as_f64().unwrap(), 6.0);
    }

    #[test]
    fn test_concat() {
        let registry = FunctionRegistry::new();

        let result = registry
            .call_builtin("concat", vec![json!("hello"), json!(" "), json!("world")])
            .unwrap();
        assert_eq!(result, json!("hello world"));
    }

    #[test]
    fn test_size() {
        let registry = FunctionRegistry::new();

        assert_eq!(
            registry
                .call_builtin("size", vec![json!("hello")])
                .unwrap(),
            json!(5)
        );
        assert_eq!(
            registry
                .call_builtin("size", vec![json!([1, 2, 3])])
                .unwrap(),
            json!(3)
        );
    }

    #[test]
    fn test_is_truthy() {
        assert!(!is_truthy(&json!(null)));
        assert!(!is_truthy(&json!(false)));
        assert!(is_truthy(&json!(true)));
        assert!(!is_truthy(&json!(0)));
        assert!(is_truthy(&json!(1)));
        assert!(!is_truthy(&json!("")));
        assert!(is_truthy(&json!("hello")));
        assert!(is_truthy(&json!([])));
        assert!(is_truthy(&json!({})));
    }

    #[test]
    fn test_custom_function() {
        let mut registry = FunctionRegistry::new();
        registry.register_custom("myCustomFunc".to_string());

        assert!(registry.is_registered("myCustomFunc"));
        assert!(registry.is_custom("myCustomFunc"));
        assert!(!registry.is_custom("sum")); // built-in, not custom
    }
}
