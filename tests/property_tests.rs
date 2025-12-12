//! Property-based tests for the Player WASM library
//!
//! These tests use proptest to verify properties that should hold
//! for all valid inputs, catching edge cases that unit tests might miss.

use player_wasm::data::DataModel;
use player_wasm::expression::{Evaluator, EvaluatorCallbacks, FunctionRegistry};
use player_wasm::error::PlayerResult;
use player_wasm::types::JsonValue;
use proptest::prelude::*;
use serde_json::json;

// =============================================================================
// Test Callbacks
// =============================================================================

struct NoOpCallbacks;

impl EvaluatorCallbacks for NoOpCallbacks {
    fn call_function(&self, _name: &str, _args: &[JsonValue]) -> PlayerResult<JsonValue> {
        Ok(JsonValue::Null)
    }
}

// =============================================================================
// Expression Parser Property Tests
// =============================================================================

proptest! {
    /// Property: Integer literals should parse and evaluate to the same integer
    #[test]
    fn prop_integer_roundtrip(n in -1000000i64..1000000i64) {
        let expr = format!("@[{}]@", n);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr);
        prop_assert!(result.is_ok(), "Failed to evaluate: {:?}", result);

        let value = result.unwrap();
        prop_assert_eq!(value.as_i64(), Some(n));
    }

    /// Property: Floating point literals should parse and evaluate within precision
    #[test]
    fn prop_float_roundtrip(n in -1000.0f64..1000.0f64) {
        // Skip NaN and infinities
        prop_assume!(n.is_finite());

        let expr = format!("@[{}]@", n);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr);
        prop_assert!(result.is_ok(), "Failed to evaluate: {:?}", result);

        let value = result.unwrap();
        if let Some(parsed) = value.as_f64() {
            // Allow for floating point precision differences
            let diff = (parsed - n).abs();
            prop_assert!(diff < 0.0001, "Float precision error: {} vs {}", n, parsed);
        }
    }

    /// Property: Simple string literals should roundtrip correctly
    #[test]
    fn prop_string_literal_roundtrip(s in "[a-zA-Z0-9 ]{0,50}") {
        let expr = format!("@['{}']@", s);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr);
        prop_assert!(result.is_ok(), "Failed to evaluate: {:?}", result);

        let value = result.unwrap();
        prop_assert_eq!(value.as_str(), Some(s.as_str()));
    }

    /// Property: Boolean literals should parse correctly
    #[test]
    fn prop_boolean_roundtrip(b in proptest::bool::ANY) {
        let expr = format!("@[{}]@", b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr);
        prop_assert!(result.is_ok(), "Failed to evaluate: {:?}", result);

        let value = result.unwrap();
        prop_assert_eq!(value.as_bool(), Some(b));
    }

    /// Property: Addition is commutative for integers
    #[test]
    fn prop_addition_commutative(a in -1000i64..1000i64, b in -1000i64..1000i64) {
        let expr1 = format!("@[{} + {}]@", a, b);
        let expr2 = format!("@[{} + {}]@", b, a);

        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result1 = evaluator.evaluate_string(&expr1).unwrap();
        let result2 = evaluator.evaluate_string(&expr2).unwrap();

        prop_assert_eq!(result1, result2);
    }

    /// Property: Multiplication is commutative for integers
    #[test]
    fn prop_multiplication_commutative(a in -100i64..100i64, b in -100i64..100i64) {
        let expr1 = format!("@[{} * {}]@", a, b);
        let expr2 = format!("@[{} * {}]@", b, a);

        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result1 = evaluator.evaluate_string(&expr1).unwrap();
        let result2 = evaluator.evaluate_string(&expr2).unwrap();

        prop_assert_eq!(result1, result2);
    }

    /// Property: Comparison operators are consistent
    #[test]
    fn prop_comparison_consistency(a in -1000i64..1000i64, b in -1000i64..1000i64) {
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let lt = evaluator.evaluate_string(&format!("@[{} < {}]@", a, b)).unwrap();
        let gt = evaluator.evaluate_string(&format!("@[{} > {}]@", a, b)).unwrap();
        let eq = evaluator.evaluate_string(&format!("@[{} == {}]@", a, b)).unwrap();

        // Exactly one of <, >, == should be true
        let lt_bool = lt.as_bool().unwrap_or(false);
        let gt_bool = gt.as_bool().unwrap_or(false);
        let eq_bool = eq.as_bool().unwrap_or(false);

        let count = [lt_bool, gt_bool, eq_bool].iter().filter(|&&x| x).count();
        prop_assert_eq!(count, 1, "Exactly one comparison should be true for {} and {}", a, b);
    }

    /// Property: Negation is its own inverse for booleans
    #[test]
    fn prop_double_negation(b in proptest::bool::ANY) {
        let expr = format!("@[!!{}]@", b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_bool(), Some(b));
    }

    /// Property: Ternary with true condition returns then branch
    #[test]
    fn prop_ternary_true_branch(a in -100i64..100i64, b in -100i64..100i64) {
        let expr = format!("@[true ? {} : {}]@", a, b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_i64(), Some(a));
    }

    /// Property: Ternary with false condition returns else branch
    #[test]
    fn prop_ternary_false_branch(a in -100i64..100i64, b in -100i64..100i64) {
        let expr = format!("@[false ? {} : {}]@", a, b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_i64(), Some(b));
    }

    /// Property: Nullish coalescing returns non-null value
    #[test]
    fn prop_nullish_coalescing_non_null(n in -100i64..100i64) {
        let expr = format!("@[{} ?? 999]@", n);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_i64(), Some(n));
    }

    /// Property: Nullish coalescing returns fallback for null
    #[test]
    fn prop_nullish_coalescing_null_fallback(n in -100i64..100i64) {
        let expr = format!("@[null ?? {}]@", n);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_i64(), Some(n));
    }
}

// =============================================================================
// Binding Path Property Tests
// =============================================================================

proptest! {
    /// Property: Simple binding paths should resolve correctly
    #[test]
    fn prop_simple_binding_path(key in "[a-z]{1,10}", value in -1000i64..1000i64) {
        let data = DataModel::new(None);
        let mut obj = serde_json::Map::new();
        obj.insert(key.clone(), json!(value));
        data.initialize(JsonValue::Object(obj));

        let result = data.get(&key);
        prop_assert!(result.is_ok());
        prop_assert_eq!(result.unwrap().as_i64(), Some(value));
    }

    /// Property: Nested binding paths should resolve correctly
    #[test]
    fn prop_nested_binding_path(
        key1 in "[a-z]{1,5}",
        key2 in "[a-z]{1,5}",
        value in -1000i64..1000i64
    ) {
        let data = DataModel::new(None);
        data.initialize(json!({
            key1.clone(): {
                key2.clone(): value
            }
        }));

        let path = format!("{}.{}", key1, key2);
        let result = data.get(&path);
        prop_assert!(result.is_ok());
        prop_assert_eq!(result.unwrap().as_i64(), Some(value));
    }

    /// Property: Array index access should work correctly
    #[test]
    fn prop_array_index_access(index in 0usize..10usize) {
        let data = DataModel::new(None);
        let arr: Vec<i64> = (0..10).collect();
        data.initialize(json!({"items": arr}));

        let path = format!("items[{}]", index);
        let result = data.get(&path);
        prop_assert!(result.is_ok());
        prop_assert_eq!(result.unwrap().as_i64(), Some(index as i64));
    }

    /// Property: Setting and getting should roundtrip
    #[test]
    fn prop_set_get_roundtrip(key in "[a-z]{1,10}", value in -1000i64..1000i64) {
        let data = DataModel::new(None);
        data.initialize(json!({}));

        data.set(&key, json!(value)).unwrap();
        let result = data.get(&key);

        prop_assert!(result.is_ok());
        prop_assert_eq!(result.unwrap().as_i64(), Some(value));
    }
}

// =============================================================================
// Numeric Precision Property Tests
// =============================================================================

proptest! {
    /// Property: Division should maintain reasonable precision
    #[test]
    fn prop_division_precision(
        a in 1i64..1000i64,
        b in 1i64..100i64
    ) {
        let expr = format!("@[{} / {}]@", a, b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        let expected = (a as f64) / (b as f64);

        if let Some(actual) = result.as_f64() {
            let diff = (actual - expected).abs();
            prop_assert!(diff < 0.0001, "Division precision error: expected {}, got {}", expected, actual);
        }
    }

    /// Property: Modulo should give correct remainder
    #[test]
    fn prop_modulo_correctness(a in 0i64..1000i64, b in 1i64..100i64) {
        let expr = format!("@[{} % {}]@", a, b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        let expected = a % b;

        prop_assert_eq!(result.as_i64(), Some(expected));
    }

    /// Property: sum() function should be accurate for multiple integers
    #[test]
    fn prop_sum_function_accuracy(
        a in -100i64..100i64,
        b in -100i64..100i64,
        c in -100i64..100i64
    ) {
        let expr = format!("@[sum({}, {}, {})]@", a, b, c);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        let expected = a + b + c;

        prop_assert_eq!(result.as_i64(), Some(expected));
    }
}

// =============================================================================
// String Function Property Tests
// =============================================================================

proptest! {
    /// Property: concat() should produce correct length
    #[test]
    fn prop_concat_length(
        s1 in "[a-z]{0,20}",
        s2 in "[a-z]{0,20}",
        s3 in "[a-z]{0,20}"
    ) {
        let expr = format!("@[concat('{}', '{}', '{}')]@", s1, s2, s3);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        let expected_len = s1.len() + s2.len() + s3.len();

        if let Some(s) = result.as_str() {
            prop_assert_eq!(s.len(), expected_len);
        }
    }

    /// Property: size() should return correct string length
    #[test]
    fn prop_size_string(s in "[a-z]{0,100}") {
        let data = DataModel::new(None);
        data.initialize(json!({"str": s.clone()}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[size({{str}})]@").unwrap();
        prop_assert_eq!(result.as_u64(), Some(s.len() as u64));
    }

    /// Property: size() should return correct array length
    #[test]
    fn prop_size_array(len in 0usize..50usize) {
        let arr: Vec<i64> = (0..len as i64).collect();
        let data = DataModel::new(None);
        data.initialize(json!({"arr": arr}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[size({{arr}})]@").unwrap();
        prop_assert_eq!(result.as_u64(), Some(len as u64));
    }

    /// Property: trim() should not change already trimmed strings
    #[test]
    fn prop_trim_idempotent(s in "[a-z]{0,50}") {
        let data = DataModel::new(None);
        data.initialize(json!({"str": s.clone()}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[trim({{str}})]@").unwrap();
        prop_assert_eq!(result.as_str(), Some(s.as_str()));
    }

    /// Property: upperCase() should produce uppercase output
    #[test]
    fn prop_uppercase_all_caps(s in "[a-z]{1,20}") {
        let data = DataModel::new(None);
        data.initialize(json!({"str": s.clone()}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[upperCase({{str}})]@").unwrap();
        if let Some(upper) = result.as_str() {
            prop_assert!(upper.chars().all(|c| c.is_uppercase()), "Expected all uppercase: {}", upper);
        }
    }

    /// Property: lowerCase() should produce lowercase output
    #[test]
    fn prop_lowercase_all_lower(s in "[A-Z]{1,20}") {
        let data = DataModel::new(None);
        data.initialize(json!({"str": s.clone()}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[lowerCase({{str}})]@").unwrap();
        if let Some(lower) = result.as_str() {
            prop_assert!(lower.chars().all(|c| c.is_lowercase()), "Expected all lowercase: {}", lower);
        }
    }
}

// =============================================================================
// Boolean Logic Property Tests
// =============================================================================

proptest! {
    /// Property: AND truth table
    #[test]
    fn prop_and_truth_table(a in proptest::bool::ANY, b in proptest::bool::ANY) {
        let expr = format!("@[{} && {}]@", a, b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_bool(), Some(a && b));
    }

    /// Property: OR truth table
    #[test]
    fn prop_or_truth_table(a in proptest::bool::ANY, b in proptest::bool::ANY) {
        let expr = format!("@[{} || {}]@", a, b);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_bool(), Some(a || b));
    }

    /// Property: De Morgan's Law - !(a && b) == (!a || !b)
    #[test]
    fn prop_de_morgan_and(a in proptest::bool::ANY, b in proptest::bool::ANY) {
        let expr1 = format!("@[!({} && {})]@", a, b);
        let expr2 = format!("@[!{} || !{}]@", a, b);

        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result1 = evaluator.evaluate_string(&expr1).unwrap();
        let result2 = evaluator.evaluate_string(&expr2).unwrap();

        prop_assert_eq!(result1, result2);
    }

    /// Property: De Morgan's Law - !(a || b) == (!a && !b)
    #[test]
    fn prop_de_morgan_or(a in proptest::bool::ANY, b in proptest::bool::ANY) {
        let expr1 = format!("@[!({} || {})]@", a, b);
        let expr2 = format!("@[!{} && !{}]@", a, b);

        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result1 = evaluator.evaluate_string(&expr1).unwrap();
        let result2 = evaluator.evaluate_string(&expr2).unwrap();

        prop_assert_eq!(result1, result2);
    }
}

// =============================================================================
// Equality Property Tests
// =============================================================================

proptest! {
    /// Property: Equality is reflexive
    #[test]
    fn prop_equality_reflexive(n in -1000i64..1000i64) {
        let expr = format!("@[{} == {}]@", n, n);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_bool(), Some(true));
    }

    /// Property: Inequality is correct
    #[test]
    fn prop_inequality(a in -1000i64..1000i64, b in -1000i64..1000i64) {
        let eq_expr = format!("@[{} == {}]@", a, b);
        let ne_expr = format!("@[{} != {}]@", a, b);

        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let eq_result = evaluator.evaluate_string(&eq_expr).unwrap();
        let ne_result = evaluator.evaluate_string(&ne_expr).unwrap();

        // != should be the opposite of ==
        prop_assert_eq!(eq_result.as_bool(), Some(a == b));
        prop_assert_eq!(ne_result.as_bool(), Some(a != b));
    }

    /// Property: Strict equality works for same types
    #[test]
    fn prop_strict_equality(n in -1000i64..1000i64) {
        let expr = format!("@[{} === {}]@", n, n);
        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string(&expr).unwrap();
        prop_assert_eq!(result.as_bool(), Some(true));
    }
}

// =============================================================================
// Conditional Function Property Tests
// =============================================================================

proptest! {
    /// Property: conditional() function matches ternary
    #[test]
    fn prop_conditional_matches_ternary(
        cond in proptest::bool::ANY,
        then_val in -100i64..100i64,
        else_val in -100i64..100i64
    ) {
        let ternary_expr = format!("@[{} ? {} : {}]@", cond, then_val, else_val);
        let func_expr = format!("@[conditional({}, {}, {})]@", cond, then_val, else_val);

        let data = DataModel::new(None);
        data.initialize(json!({}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let ternary_result = evaluator.evaluate_string(&ternary_expr).unwrap();
        let func_result = evaluator.evaluate_string(&func_expr).unwrap();

        prop_assert_eq!(ternary_result, func_result);
    }
}

// =============================================================================
// isEmpty Function Property Tests
// =============================================================================

proptest! {
    /// Property: Non-empty strings are not empty
    #[test]
    fn prop_is_empty_non_empty_string(s in "[a-z]{1,20}") {
        let data = DataModel::new(None);
        data.initialize(json!({"str": s}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[isEmpty({{str}})]@").unwrap();
        prop_assert_eq!(result.as_bool(), Some(false));
    }

    /// Property: Non-empty arrays are not empty
    #[test]
    fn prop_is_empty_non_empty_array(len in 1usize..20usize) {
        let arr: Vec<i64> = (0..len as i64).collect();
        let data = DataModel::new(None);
        data.initialize(json!({"arr": arr}));
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;
        let evaluator = Evaluator::new(&data, &functions, &callbacks);

        let result = evaluator.evaluate_string("@[isEmpty({{arr}})]@").unwrap();
        prop_assert_eq!(result.as_bool(), Some(false));
    }
}
