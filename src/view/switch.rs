//! Switch evaluation

use crate::data::DataModel;
use crate::error::{PlayerError, PlayerResult};
use crate::expression::{Evaluator, EvaluatorCallbacks, FunctionRegistry};
use crate::types::template::{Switch, SwitchCondition};
use crate::types::JsonValue;

/// Evaluate a switch and return the matching asset
pub fn evaluate_switch<C: EvaluatorCallbacks>(
    cases: &Switch,
    data: &DataModel,
    functions: &FunctionRegistry,
    callbacks: &C,
) -> PlayerResult<Option<JsonValue>> {
    let evaluator = Evaluator::new(data, functions, callbacks);

    for case in cases {
        let matches = match &case.condition {
            SwitchCondition::Default(true) => true,
            SwitchCondition::Default(false) => false,
            SwitchCondition::Expression(expr) => {
                // Evaluate each expression string
                let mut result = false;
                for expr_str in expr.as_slice() {
                    let value = evaluator.evaluate_string(expr_str)?;
                    result = crate::expression::functions::is_truthy(&value);
                }
                result
            }
        };

        if matches {
            return Ok(Some(serde_json::to_value(&case.asset).map_err(|e| {
                PlayerError::SwitchEvaluationError {
                    reason: e.to_string(),
                }
            })?));
        }
    }

    Ok(None)
}

/// Resolve a switch in a JSON object (in-place)
pub fn resolve_switch_in_object<C: EvaluatorCallbacks>(
    obj: &mut serde_json::Map<String, JsonValue>,
    data: &DataModel,
    functions: &FunctionRegistry,
    callbacks: &C,
) -> PlayerResult<Option<JsonValue>> {
    // Check for staticSwitch or dynamicSwitch
    let cases = if let Some(static_switch) = obj.remove("staticSwitch") {
        Some((static_switch, false))
    } else { obj.remove("dynamicSwitch").map(|dynamic_switch| (dynamic_switch, true)) };

    if let Some((cases_value, _is_dynamic)) = cases {
        let cases: Switch = serde_json::from_value(cases_value).map_err(|e| {
            PlayerError::SwitchEvaluationError {
                reason: format!("Invalid switch cases: {}", e),
            }
        })?;

        return evaluate_switch(&cases, data, functions, callbacks);
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expression::evaluator::NoOpCallbacks;
    use serde_json::json;

    #[test]
    fn test_evaluate_switch_with_match() {
        let model = DataModel::new(None);
        model.initialize(json!({"role": "admin"}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;

        let cases: Switch = serde_json::from_value(json!([
            {
                "case": "@[{{role}} == 'admin']@",
                "asset": {"id": "admin-view", "type": "admin"}
            },
            {
                "case": true,
                "asset": {"id": "default-view", "type": "default"}
            }
        ]))
        .unwrap();

        let result = evaluate_switch(&cases, &model, &functions, &callbacks).unwrap();

        assert!(result.is_some());
        let asset = result.unwrap();
        assert_eq!(asset["id"], "admin-view");
    }

    #[test]
    fn test_evaluate_switch_default() {
        let model = DataModel::new(None);
        model.initialize(json!({"role": "user"}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;

        let cases: Switch = serde_json::from_value(json!([
            {
                "case": "@[{{role}} == 'admin']@",
                "asset": {"id": "admin-view", "type": "admin"}
            },
            {
                "case": true,
                "asset": {"id": "default-view", "type": "default"}
            }
        ]))
        .unwrap();

        let result = evaluate_switch(&cases, &model, &functions, &callbacks).unwrap();

        assert!(result.is_some());
        let asset = result.unwrap();
        assert_eq!(asset["id"], "default-view");
    }

    #[test]
    fn test_evaluate_switch_no_match() {
        let model = DataModel::new(None);
        model.initialize(json!({"role": "guest"}));

        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;

        let cases: Switch = serde_json::from_value(json!([
            {
                "case": "@[{{role}} == 'admin']@",
                "asset": {"id": "admin-view", "type": "admin"}
            },
            {
                "case": "@[{{role}} == 'user']@",
                "asset": {"id": "user-view", "type": "user"}
            }
        ]))
        .unwrap();

        let result = evaluate_switch(&cases, &model, &functions, &callbacks).unwrap();

        assert!(result.is_none());
    }
}
