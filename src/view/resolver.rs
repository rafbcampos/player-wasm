//! View resolver - resolves bindings, expressions, templates, and switches

use super::switch::resolve_switch_in_object;
use super::template::apply_template_expansion;
use crate::data::DataModel;
use crate::error::PlayerResult;
use crate::expression::{Evaluator, EvaluatorCallbacks, FunctionRegistry};
use crate::types::JsonValue;

/// View resolver
pub struct ViewResolver<'a, C: EvaluatorCallbacks> {
    data: &'a DataModel,
    functions: &'a FunctionRegistry,
    callbacks: &'a C,
}

impl<'a, C: EvaluatorCallbacks> ViewResolver<'a, C> {
    /// Create a new view resolver
    pub fn new(data: &'a DataModel, functions: &'a FunctionRegistry, callbacks: &'a C) -> Self {
        Self {
            data,
            functions,
            callbacks,
        }
    }

    /// Resolve a view
    pub fn resolve(&self, view: &JsonValue) -> PlayerResult<JsonValue> {
        self.resolve_value(view)
    }

    fn resolve_value(&self, value: &JsonValue) -> PlayerResult<JsonValue> {
        match value {
            JsonValue::String(s) => self.resolve_string(s),
            JsonValue::Array(arr) => self.resolve_array(arr),
            JsonValue::Object(obj) => self.resolve_object(obj),
            other => Ok(other.clone()),
        }
    }

    fn resolve_string(&self, s: &str) -> PlayerResult<JsonValue> {
        let trimmed = s.trim();

        // Check if entire string is a binding reference
        if trimmed.starts_with("{{")
            && trimmed.ends_with("}}")
            && trimmed.matches("{{").count() == 1
        {
            let binding = &trimmed[2..trimmed.len() - 2];
            return self.data.get(binding);
        }

        // Check if entire string is an expression
        if trimmed.starts_with("@[") && trimmed.ends_with("]@") {
            let evaluator = Evaluator::new(self.data, self.functions, self.callbacks);
            return evaluator.evaluate_string(trimmed);
        }

        // Handle embedded bindings and expressions
        if s.contains("{{") || s.contains("@[") {
            let resolved = self.resolve_interpolation(s)?;
            return Ok(JsonValue::String(resolved));
        }

        Ok(JsonValue::String(s.to_string()))
    }

    fn resolve_interpolation(&self, s: &str) -> PlayerResult<String> {
        let mut result = String::new();
        let mut chars = s.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '{' && chars.peek() == Some(&'{') {
                chars.next(); // consume second {

                // Extract binding
                let mut binding = String::new();
                let mut depth = 1;
                while let Some(c) = chars.next() {
                    if c == '{' && chars.peek() == Some(&'{') {
                        chars.next();
                        depth += 1;
                        binding.push_str("{{");
                    } else if c == '}' && chars.peek() == Some(&'}') {
                        chars.next();
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        binding.push_str("}}");
                    } else {
                        binding.push(c);
                    }
                }

                let value = self.data.get(&binding)?;
                result.push_str(&value_to_string(&value));
            } else if c == '@' && chars.peek() == Some(&'[') {
                chars.next(); // consume [

                // Extract expression
                let mut expr = String::new();
                let mut depth = 1;
                while let Some(c) = chars.next() {
                    if c == '@' && chars.peek() == Some(&'[') {
                        chars.next();
                        depth += 1;
                        expr.push_str("@[");
                    } else if c == ']' && chars.peek() == Some(&'@') {
                        chars.next();
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        expr.push_str("]@");
                    } else {
                        expr.push(c);
                    }
                }

                let evaluator = Evaluator::new(self.data, self.functions, self.callbacks);
                let value = evaluator.evaluate_string(&format!("@[{}]@", expr))?;
                result.push_str(&value_to_string(&value));
            } else {
                result.push(c);
            }
        }

        Ok(result)
    }

    fn resolve_array(&self, arr: &[JsonValue]) -> PlayerResult<JsonValue> {
        let resolved: Vec<JsonValue> = arr
            .iter()
            .map(|v| self.resolve_value(v))
            .collect::<PlayerResult<_>>()?;
        Ok(JsonValue::Array(resolved))
    }

    fn resolve_object(&self, obj: &serde_json::Map<String, JsonValue>) -> PlayerResult<JsonValue> {
        let mut resolved = obj.clone();

        // Check for switch first
        if resolved.contains_key("staticSwitch") || resolved.contains_key("dynamicSwitch") {
            if let Some(asset) =
                resolve_switch_in_object(&mut resolved, self.data, self.functions, self.callbacks)?
            {
                return self.resolve_value(&asset);
            }
            return Ok(JsonValue::Null);
        }

        // Check for template
        if resolved.contains_key("template") {
            apply_template_expansion(&mut resolved, self.data)?;
        }

        // Resolve all values
        let mut final_obj = serde_json::Map::new();
        for (key, value) in resolved {
            final_obj.insert(key, self.resolve_value(&value)?);
        }

        Ok(JsonValue::Object(final_obj))
    }
}

fn value_to_string(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => String::new(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::String(s) => s.clone(),
        _ => serde_json::to_string(value).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expression::evaluator::NoOpCallbacks;
    use serde_json::json;

    #[test]
    fn test_resolve_binding() {
        let model = DataModel::new(None);
        model.initialize(json!({"name": "Alice", "age": 30}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let resolver = ViewResolver::new(&model, &functions, &callbacks);

        let view = json!({
            "id": "test",
            "type": "text",
            "value": "{{name}}",
            "label": "Age: {{age}}"
        });

        let resolved = resolver.resolve(&view).unwrap();

        assert_eq!(resolved["value"], json!("Alice"));
        assert_eq!(resolved["label"], json!("Age: 30"));
    }

    #[test]
    fn test_resolve_expression() {
        let model = DataModel::new(None);
        model.initialize(json!({"count": 5}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let resolver = ViewResolver::new(&model, &functions, &callbacks);

        let view = json!({
            "id": "test",
            "type": "text",
            "value": "@[{{count}} * 2]@"
        });

        let resolved = resolver.resolve(&view).unwrap();

        assert_eq!(resolved["value"], json!(10));
    }

    #[test]
    fn test_resolve_interpolation() {
        let model = DataModel::new(None);
        model.initialize(json!({"first": "John", "last": "Doe"}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let resolver = ViewResolver::new(&model, &functions, &callbacks);

        let view = json!({
            "id": "test",
            "type": "text",
            "value": "Hello, {{first}} {{last}}!"
        });

        let resolved = resolver.resolve(&view).unwrap();

        assert_eq!(resolved["value"], json!("Hello, John Doe!"));
    }

    #[test]
    fn test_resolve_static_switch() {
        let model = DataModel::new(None);
        model.initialize(json!({"type": "premium"}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let resolver = ViewResolver::new(&model, &functions, &callbacks);

        let view = json!({
            "staticSwitch": [
                {
                    "case": "@[{{type}} == 'premium']@",
                    "asset": {"id": "premium", "type": "premium-view"}
                },
                {
                    "case": true,
                    "asset": {"id": "default", "type": "default-view"}
                }
            ]
        });

        let resolved = resolver.resolve(&view).unwrap();

        assert_eq!(resolved["id"], json!("premium"));
        assert_eq!(resolved["type"], json!("premium-view"));
    }

    #[test]
    fn test_resolve_nested_array() {
        let model = DataModel::new(None);
        model.initialize(json!({"items": ["a", "b", "c"]}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let resolver = ViewResolver::new(&model, &functions, &callbacks);

        let view = json!({
            "id": "list",
            "type": "collection",
            "values": [
                {"asset": {"id": "item-0", "type": "text", "value": "{{items[0]}}"}},
                {"asset": {"id": "item-1", "type": "text", "value": "{{items[1]}}"}},
                {"asset": {"id": "item-2", "type": "text", "value": "{{items[2]}}"}}
            ]
        });

        let resolved = resolver.resolve(&view).unwrap();

        assert_eq!(resolved["values"][0]["asset"]["value"], json!("a"));
        assert_eq!(resolved["values"][1]["asset"]["value"], json!("b"));
        assert_eq!(resolved["values"][2]["asset"]["value"], json!("c"));
    }
}
