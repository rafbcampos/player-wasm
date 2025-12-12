//! Expression evaluator

use super::ast::{BinaryOp, Expr, UnaryOp};
use super::functions::{is_truthy, value_to_string, FunctionRegistry};
use super::parser::Parser;
use crate::data::DataModel;
use crate::error::{PlayerError, PlayerResult};
use crate::types::binding::BindingPath;
use crate::types::JsonValue;

/// Callback trait for host-provided functionality
pub trait EvaluatorCallbacks {
    /// Call a host-registered expression function
    fn call_function(&self, name: &str, args: &[JsonValue]) -> PlayerResult<JsonValue>;
}

/// No-op callbacks for testing
pub struct NoOpCallbacks;

impl EvaluatorCallbacks for NoOpCallbacks {
    fn call_function(&self, name: &str, _args: &[JsonValue]) -> PlayerResult<JsonValue> {
        Err(PlayerError::UnknownFunctionError {
            name: name.to_string(),
        })
    }
}

/// Expression evaluator
pub struct Evaluator<'a> {
    data: &'a DataModel,
    functions: &'a FunctionRegistry,
    callbacks: &'a dyn EvaluatorCallbacks,
}

impl<'a> Evaluator<'a> {
    /// Create a new evaluator
    pub fn new(
        data: &'a DataModel,
        functions: &'a FunctionRegistry,
        callbacks: &'a dyn EvaluatorCallbacks,
    ) -> Self {
        Self {
            data,
            functions,
            callbacks,
        }
    }

    /// Evaluate an expression string (with @[...]@ delimiters)
    pub fn evaluate_string(&self, expr_str: &str) -> PlayerResult<JsonValue> {
        let trimmed = expr_str.trim();

        // Check if it's an expression
        if trimmed.starts_with("@[") && trimmed.ends_with("]@") {
            let mut parser = Parser::new(trimmed);
            let expr = parser.parse_expression()?;
            return self.evaluate(&expr);
        }

        // Check if it's a binding
        if trimmed.starts_with("{{") && trimmed.ends_with("}}") {
            let mut parser = Parser::new(trimmed);
            let binding = parser.parse_binding()?;
            let path = self.resolve_binding_path(&binding)?;
            return self.data.get(&path);
        }

        // It's a literal string
        Ok(JsonValue::String(expr_str.to_string()))
    }

    /// Evaluate an AST expression
    pub fn evaluate(&self, expr: &Expr) -> PlayerResult<JsonValue> {
        match expr {
            Expr::Null => Ok(JsonValue::Null),
            Expr::Bool(b) => Ok(JsonValue::Bool(*b)),
            Expr::Number(n) => Ok(number_to_json(*n)),
            Expr::String(s) => Ok(JsonValue::String(s.clone())),

            Expr::Binding(path) => {
                let resolved = self.resolve_binding_path(path)?;
                self.data.get(&resolved)
            }

            Expr::Binary { op, left, right } => {
                let left_val = self.evaluate(left)?;
                let right_val = self.evaluate(right)?;
                self.evaluate_binary(*op, left_val, right_val)
            }

            Expr::Unary { op, operand } => {
                let val = self.evaluate(operand)?;
                self.evaluate_unary(*op, val)
            }

            Expr::Conditional {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond = self.evaluate(condition)?;
                if is_truthy(&cond) {
                    self.evaluate(then_branch)
                } else {
                    self.evaluate(else_branch)
                }
            }

            Expr::Call { name, args } => {
                let evaluated_args: Vec<JsonValue> = args
                    .iter()
                    .map(|a| self.evaluate(a))
                    .collect::<PlayerResult<_>>()?;

                self.call_function(name, evaluated_args)
            }

            Expr::Array(items) => {
                let evaluated: Vec<JsonValue> = items
                    .iter()
                    .map(|i| self.evaluate(i))
                    .collect::<PlayerResult<_>>()?;
                Ok(JsonValue::Array(evaluated))
            }

            Expr::Object(entries) => {
                let mut map = serde_json::Map::new();
                for (key, value) in entries {
                    map.insert(key.clone(), self.evaluate(value)?);
                }
                Ok(JsonValue::Object(map))
            }

            Expr::Member { object, property } => {
                let obj = self.evaluate(object)?;
                Ok(obj.get(property).cloned().unwrap_or(JsonValue::Null))
            }

            Expr::Index { object, index } => {
                let obj = self.evaluate(object)?;
                let idx = self.evaluate(index)?;

                match (&obj, &idx) {
                    (JsonValue::Array(arr), JsonValue::Number(n)) => {
                        let i = n.as_u64().unwrap_or(0) as usize;
                        Ok(arr.get(i).cloned().unwrap_or(JsonValue::Null))
                    }
                    (JsonValue::Object(map), JsonValue::String(key)) => {
                        Ok(map.get(key).cloned().unwrap_or(JsonValue::Null))
                    }
                    _ => Ok(JsonValue::Null),
                }
            }

            Expr::Assignment { binding, value } => {
                let resolved = self.resolve_binding_path(binding)?;
                let val = self.evaluate(value)?;
                self.data.set(&resolved, val.clone())?;
                Ok(val)
            }
        }
    }

    /// Resolve a binding path to a string path, handling nested bindings and expressions
    fn resolve_binding_path(&self, path: &BindingPath) -> PlayerResult<String> {
        use crate::types::binding::BindingSegment;

        let mut resolved = String::new();

        for (i, segment) in path.segments.iter().enumerate() {
            if i > 0 && !matches!(segment, BindingSegment::Index(_)) {
                resolved.push('.');
            }

            match segment {
                BindingSegment::Property(name) => {
                    resolved.push_str(name);
                }
                BindingSegment::Index(idx) => {
                    resolved.push('[');
                    resolved.push_str(&idx.to_string());
                    resolved.push(']');
                }
                BindingSegment::Query { key, value } => {
                    resolved.push('[');
                    resolved.push_str(key);
                    resolved.push('=');

                    use crate::types::binding::QueryValue;
                    match value {
                        QueryValue::Literal(v) => {
                            resolved.push('"');
                            resolved.push_str(v);
                            resolved.push('"');
                        }
                        QueryValue::Binding(segments) => {
                            let inner_path = BindingPath::from_segments(segments.clone());
                            let inner_resolved = self.resolve_binding_path(&inner_path)?;
                            let inner_value = self.data.get(&inner_resolved)?;
                            resolved.push('"');
                            resolved.push_str(&value_to_string(&inner_value));
                            resolved.push('"');
                        }
                    }

                    resolved.push(']');
                }
                BindingSegment::Nested(segments) => {
                    let inner_path = BindingPath::from_segments(segments.clone());
                    let inner_resolved = self.resolve_binding_path(&inner_path)?;
                    let inner_value = self.data.get(&inner_resolved)?;
                    resolved.push_str(&value_to_string(&inner_value));
                }
                BindingSegment::Expression(expr_str) => {
                    let value = self.evaluate_string(&format!("@[{}]@", expr_str))?;
                    resolved.push_str(&value_to_string(&value));
                }
            }
        }

        Ok(resolved)
    }

    fn evaluate_binary(
        &self,
        op: BinaryOp,
        left: JsonValue,
        right: JsonValue,
    ) -> PlayerResult<JsonValue> {
        match op {
            BinaryOp::Add => self.add(left, right),
            BinaryOp::Sub => self.sub(left, right),
            BinaryOp::Mul => self.mul(left, right),
            BinaryOp::Div => self.div(left, right),
            BinaryOp::Mod => self.modulo(left, right),
            BinaryOp::Lt => Ok(JsonValue::Bool(self.compare(&left, &right) == Some(std::cmp::Ordering::Less))),
            BinaryOp::LtEq => Ok(JsonValue::Bool(
                matches!(self.compare(&left, &right), Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal))
            )),
            BinaryOp::Gt => Ok(JsonValue::Bool(self.compare(&left, &right) == Some(std::cmp::Ordering::Greater))),
            BinaryOp::GtEq => Ok(JsonValue::Bool(
                matches!(self.compare(&left, &right), Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal))
            )),
            BinaryOp::Eq => Ok(JsonValue::Bool(self.loose_equals(&left, &right))),
            BinaryOp::NotEq => Ok(JsonValue::Bool(!self.loose_equals(&left, &right))),
            BinaryOp::StrictEq => Ok(JsonValue::Bool(left == right)),
            BinaryOp::StrictNotEq => Ok(JsonValue::Bool(left != right)),
            BinaryOp::And => {
                if !is_truthy(&left) {
                    Ok(left)
                } else {
                    Ok(right)
                }
            }
            BinaryOp::Or => {
                if is_truthy(&left) {
                    Ok(left)
                } else {
                    Ok(right)
                }
            }
            BinaryOp::NullishCoalesce => {
                if left.is_null() {
                    Ok(right)
                } else {
                    Ok(left)
                }
            }
        }
    }

    fn evaluate_unary(&self, op: UnaryOp, operand: JsonValue) -> PlayerResult<JsonValue> {
        match op {
            UnaryOp::Not => Ok(JsonValue::Bool(!is_truthy(&operand))),
            UnaryOp::Neg => {
                let n = operand.as_f64().unwrap_or(f64::NAN);
                Ok(number_to_json(-n))
            }
            UnaryOp::TypeOf => {
                let type_str = match operand {
                    JsonValue::Null => "null",
                    JsonValue::Bool(_) => "boolean",
                    JsonValue::Number(_) => "number",
                    JsonValue::String(_) => "string",
                    JsonValue::Array(_) => "object",
                    JsonValue::Object(_) => "object",
                };
                Ok(JsonValue::String(type_str.to_string()))
            }
        }
    }

    fn call_function(&self, name: &str, args: Vec<JsonValue>) -> PlayerResult<JsonValue> {
        // Check built-in functions first
        if self.functions.get_builtin(name).is_some() {
            return self.functions.call_builtin(name, args);
        }

        // Check custom functions
        if self.functions.is_custom(name) {
            return self.callbacks.call_function(name, &args);
        }

        Err(PlayerError::UnknownFunctionError {
            name: name.to_string(),
        })
    }

    // Arithmetic helpers

    fn add(&self, left: JsonValue, right: JsonValue) -> PlayerResult<JsonValue> {
        // String concatenation
        if left.is_string() || right.is_string() {
            let result = format!("{}{}", value_to_string(&left), value_to_string(&right));
            return Ok(JsonValue::String(result));
        }

        // Numeric addition
        let l = left.as_f64().unwrap_or(f64::NAN);
        let r = right.as_f64().unwrap_or(f64::NAN);
        Ok(number_to_json(l + r))
    }

    fn sub(&self, left: JsonValue, right: JsonValue) -> PlayerResult<JsonValue> {
        let l = left.as_f64().unwrap_or(f64::NAN);
        let r = right.as_f64().unwrap_or(f64::NAN);
        Ok(number_to_json(l - r))
    }

    fn mul(&self, left: JsonValue, right: JsonValue) -> PlayerResult<JsonValue> {
        let l = left.as_f64().unwrap_or(f64::NAN);
        let r = right.as_f64().unwrap_or(f64::NAN);
        Ok(number_to_json(l * r))
    }

    fn div(&self, left: JsonValue, right: JsonValue) -> PlayerResult<JsonValue> {
        let l = left.as_f64().unwrap_or(f64::NAN);
        let r = right.as_f64().unwrap_or(f64::NAN);

        if r == 0.0 {
            return Err(PlayerError::DivisionByZero);
        }

        Ok(number_to_json(l / r))
    }

    fn modulo(&self, left: JsonValue, right: JsonValue) -> PlayerResult<JsonValue> {
        let l = left.as_f64().unwrap_or(f64::NAN);
        let r = right.as_f64().unwrap_or(f64::NAN);

        if r == 0.0 {
            return Err(PlayerError::DivisionByZero);
        }

        Ok(number_to_json(l % r))
    }

    fn compare(&self, left: &JsonValue, right: &JsonValue) -> Option<std::cmp::Ordering> {
        match (left, right) {
            (JsonValue::Number(l), JsonValue::Number(r)) => {
                let l = l.as_f64()?;
                let r = r.as_f64()?;
                l.partial_cmp(&r)
            }
            (JsonValue::String(l), JsonValue::String(r)) => Some(l.cmp(r)),
            _ => {
                // Try to convert to numbers
                let l = left.as_f64().or_else(|| {
                    left.as_str().and_then(|s| s.parse().ok())
                })?;
                let r = right.as_f64().or_else(|| {
                    right.as_str().and_then(|s| s.parse().ok())
                })?;
                l.partial_cmp(&r)
            }
        }
    }

    fn loose_equals(&self, left: &JsonValue, right: &JsonValue) -> bool {
        // Same type: use strict equality
        if std::mem::discriminant(left) == std::mem::discriminant(right) {
            return left == right;
        }

        // Null/undefined are equal to each other
        if left.is_null() && right.is_null() {
            return true;
        }

        // Number/String comparison
        match (left, right) {
            (JsonValue::Number(_), JsonValue::String(s))
            | (JsonValue::String(s), JsonValue::Number(_)) => {
                if let Ok(n) = s.parse::<f64>() {
                    let other = if left.is_number() {
                        left.as_f64().unwrap_or(f64::NAN)
                    } else {
                        right.as_f64().unwrap_or(f64::NAN)
                    };
                    return (n - other).abs() < f64::EPSILON;
                }
                false
            }
            _ => false,
        }
    }
}

/// Convert a f64 to a JSON number, preserving integer representation when possible
fn number_to_json(n: f64) -> JsonValue {
    // Check if the number is a whole number and fits in i64
    if n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        JsonValue::Number(serde_json::Number::from(n as i64))
    } else {
        JsonValue::Number(serde_json::Number::from_f64(n).unwrap_or_else(|| serde_json::Number::from(0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn setup_evaluator() -> (DataModel, FunctionRegistry) {
        let model = DataModel::new(None);
        model.initialize(json!({
            "name": "Alice",
            "age": 30,
            "items": ["a", "b", "c"],
            "nested": {
                "value": 42
            }
        }));

        let functions = FunctionRegistry::new();
        (model, functions)
    }

    #[test]
    fn test_evaluate_literals() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(eval.evaluate_string("@[42]@").unwrap(), json!(42));
        assert_eq!(eval.evaluate_string("@[true]@").unwrap(), json!(true));
        assert_eq!(
            eval.evaluate_string(r#"@["hello"]@"#).unwrap(),
            json!("hello")
        );
        assert_eq!(eval.evaluate_string("@[null]@").unwrap(), json!(null));
    }

    #[test]
    fn test_evaluate_binding() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(eval.evaluate_string("{{name}}").unwrap(), json!("Alice"));
        assert_eq!(eval.evaluate_string("{{age}}").unwrap(), json!(30));
        assert_eq!(
            eval.evaluate_string("{{nested.value}}").unwrap(),
            json!(42)
        );
    }

    #[test]
    fn test_evaluate_arithmetic() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(eval.evaluate_string("@[1 + 2]@").unwrap(), json!(3));
        assert_eq!(eval.evaluate_string("@[10 - 4]@").unwrap(), json!(6));
        assert_eq!(eval.evaluate_string("@[3 * 4]@").unwrap(), json!(12));
        assert_eq!(eval.evaluate_string("@[10 / 2]@").unwrap(), json!(5));
        assert_eq!(eval.evaluate_string("@[7 % 3]@").unwrap(), json!(1));
    }

    #[test]
    fn test_evaluate_comparison() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(eval.evaluate_string("@[1 < 2]@").unwrap(), json!(true));
        assert_eq!(eval.evaluate_string("@[2 <= 2]@").unwrap(), json!(true));
        assert_eq!(eval.evaluate_string("@[3 > 2]@").unwrap(), json!(true));
        assert_eq!(eval.evaluate_string("@[2 >= 2]@").unwrap(), json!(true));
    }

    #[test]
    fn test_evaluate_equality() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(eval.evaluate_string("@[1 == 1]@").unwrap(), json!(true));
        assert_eq!(eval.evaluate_string("@[1 != 2]@").unwrap(), json!(true));
        assert_eq!(
            eval.evaluate_string(r#"@["1" == 1]@"#).unwrap(),
            json!(true)
        ); // loose equality
    }

    #[test]
    fn test_evaluate_ternary() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(
            eval.evaluate_string("@[true ? 1 : 2]@").unwrap(),
            json!(1)
        );
        assert_eq!(
            eval.evaluate_string("@[false ? 1 : 2]@").unwrap(),
            json!(2)
        );
    }

    #[test]
    fn test_evaluate_function_call() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(
            eval.evaluate_string("@[sum(1, 2, 3)]@").unwrap(),
            json!(6)
        );
        assert_eq!(
            eval.evaluate_string(r#"@[concat("a", "b", "c")]@"#).unwrap(),
            json!("abc")
        );
    }

    #[test]
    fn test_evaluate_binding_in_expression() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(
            eval.evaluate_string("@[{{age}} + 10]@").unwrap(),
            json!(40)
        );
    }

    #[test]
    fn test_string_concatenation() {
        let (model, functions) = setup_evaluator();
        let callbacks = NoOpCallbacks;
        let eval = Evaluator::new(&model, &functions, &callbacks);

        assert_eq!(
            eval.evaluate_string(r#"@["Hello, " + {{name}}]@"#).unwrap(),
            json!("Hello, Alice")
        );
    }
}
