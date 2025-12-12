//! Player orchestrator - main entry point for the Player WASM library
//!
//! The Player orchestrates all components:
//! - Data model management
//! - Navigation state machine
//! - Expression evaluation
//! - Validation engine
//! - View resolution

use crate::data::DataModel;
use crate::error::{PlayerError, PlayerResult};
use crate::expression::{Evaluator, EvaluatorCallbacks, FunctionRegistry};
use crate::navigation::{NavigationFSM, StateInfo, StateType};
use crate::types::flow::Flow;
use crate::types::JsonValue;
use crate::validation::{ValidationCallbacks, ValidationEngine, ValidationResult};
use crate::view::ViewResolver;
use std::collections::HashSet;

/// Player state enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerState {
    /// Player not started
    #[default]
    NotStarted,
    /// Player is active and processing
    InProgress,
    /// Player has completed
    Completed,
    /// Player encountered an error
    Errored,
}

/// Combined callbacks for host interactions
pub trait PlayerCallbacks: EvaluatorCallbacks + ValidationCallbacks {
    /// Called when the player state changes
    fn on_state_change(&self, info: &StateInfo);

    /// Called when data changes
    fn on_data_change(&self, binding: &str, old_value: &JsonValue, new_value: &JsonValue);

    /// Called when validation results change
    fn on_validation_change(&self, results: &[ValidationResult]);

    /// Called when a flow starts
    fn on_flow_start(&self, flow_id: &str);

    /// Called when a flow ends
    fn on_flow_end(&self, flow_id: &str, outcome: Option<&str>);

    /// Called when an error occurs
    fn on_error(&self, error: &PlayerError);

    /// Render an asset to JSON (for platform-specific rendering)
    fn render_asset(&self, asset_json: &str) -> Result<String, String>;
}

/// No-op implementation of PlayerCallbacks for testing
pub struct NoOpPlayerCallbacks;

impl EvaluatorCallbacks for NoOpPlayerCallbacks {
    fn call_function(&self, _name: &str, _args: &[JsonValue]) -> PlayerResult<JsonValue> {
        Err(PlayerError::UnknownFunctionError {
            name: "unknown".to_string(),
        })
    }
}

impl ValidationCallbacks for NoOpPlayerCallbacks {
    fn call_validator(
        &self,
        _name: &str,
        _value: &JsonValue,
        _options: &crate::types::schema::Validation::Reference,
    ) -> PlayerResult<Vec<ValidationResult>> {
        Ok(Vec::new())
    }
}

impl PlayerCallbacks for NoOpPlayerCallbacks {
    fn on_state_change(&self, _info: &StateInfo) {}
    fn on_data_change(&self, _binding: &str, _old_value: &JsonValue, _new_value: &JsonValue) {}
    fn on_validation_change(&self, _results: &[ValidationResult]) {}
    fn on_flow_start(&self, _flow_id: &str) {}
    fn on_flow_end(&self, _flow_id: &str, _outcome: Option<&str>) {}
    fn on_error(&self, _error: &PlayerError) {}
    fn render_asset(&self, asset_json: &str) -> Result<String, String> {
        Ok(asset_json.to_string())
    }
}

/// The main Player struct
pub struct Player<C: PlayerCallbacks> {
    /// Current player state
    state: PlayerState,

    /// Data model
    data: DataModel,

    /// Function registry
    functions: FunctionRegistry,

    /// Navigation FSM
    navigation: Option<NavigationFSM>,

    /// Validation engine
    validation: ValidationEngine,

    /// The loaded flow
    flow: Option<Flow>,

    /// Host callbacks
    callbacks: C,

    /// Current state info
    current_state: Option<StateInfo>,

    /// Final outcome
    final_outcome: Option<String>,

    /// Custom formatter names (host-implemented)
    formatters: HashSet<String>,
}

impl<C: PlayerCallbacks> Player<C> {
    /// Create a new Player instance
    pub fn new(callbacks: C) -> Self {
        Self {
            state: PlayerState::NotStarted,
            data: DataModel::new(None),
            functions: FunctionRegistry::new(),
            navigation: None,
            validation: ValidationEngine::new(),
            flow: None,
            callbacks,
            current_state: None,
            final_outcome: None,
            formatters: HashSet::new(),
        }
    }

    /// Get the current player state
    pub fn state(&self) -> PlayerState {
        self.state
    }

    /// Get the current state info
    pub fn current_state_info(&self) -> Option<&StateInfo> {
        self.current_state.as_ref()
    }

    /// Get the final outcome (if completed)
    pub fn outcome(&self) -> Option<&str> {
        self.final_outcome.as_deref()
    }

    /// Register a custom expression function
    pub fn register_function(&mut self, name: &str) {
        self.functions.register_custom(name.to_string());
    }

    /// Register a custom validator
    pub fn register_validator(&mut self, name: &str) {
        self.validation.register_validator(name.to_string());
    }

    /// Register a custom formatter (host must implement it)
    pub fn register_formatter(&mut self, name: &str) {
        self.formatters.insert(name.to_string());
    }

    /// Check if a formatter is registered
    pub fn is_formatter_registered(&self, name: &str) -> bool {
        self.formatters.contains(name)
    }

    /// Start the player with a flow JSON string
    pub fn start(&mut self, flow_json: &str) -> PlayerResult<()> {
        // Parse the flow
        let flow: Flow = serde_json::from_str(flow_json).map_err(|e| PlayerError::FlowParseError {
            message: e.to_string(),
            source: None,
        })?;

        self.start_with_flow(flow)
    }

    /// Start the player with a parsed flow
    pub fn start_with_flow(&mut self, flow: Flow) -> PlayerResult<()> {
        // Initialize data model
        if let Some(ref data) = flow.data {
            self.data.initialize(data.clone());
        } else {
            self.data.initialize(JsonValue::Object(serde_json::Map::new()));
        }

        // Store schema if present
        if let Some(ref schema) = flow.schema {
            self.data = DataModel::new(Some(schema.clone()));
            if let Some(ref data) = flow.data {
                self.data.initialize(data.clone());
            }
        }

        // Initialize navigation
        let mut fsm = NavigationFSM::new(flow.navigation.clone());

        // Start the navigation
        let state_info = fsm.start(&self.data, &self.functions, &self.callbacks)?;

        // Notify callbacks
        self.callbacks.on_flow_start(&state_info.flow_id);
        self.callbacks.on_state_change(&state_info);

        // Check if flow completed during start (e.g., ACTION states auto-transitioning to END)
        if fsm.is_complete() {
            self.state = PlayerState::Completed;
            self.final_outcome = fsm.outcome().map(|s| s.to_string());

            if let Some(ref outcome) = self.final_outcome {
                self.callbacks.on_flow_end(&state_info.flow_id, Some(outcome));
            } else {
                self.callbacks.on_flow_end(&state_info.flow_id, None);
            }
        } else {
            self.state = PlayerState::InProgress;
        }

        self.current_state = Some(state_info);
        self.navigation = Some(fsm);
        self.flow = Some(flow);

        Ok(())
    }

    /// Get data at a binding path
    pub fn get_data(&self, binding: &str) -> PlayerResult<JsonValue> {
        self.data.get(binding)
    }

    /// Set data at a binding path
    pub fn set_data(&mut self, binding: &str, value: JsonValue) -> PlayerResult<()> {
        let old_value = self.data.get(binding).unwrap_or(JsonValue::Null);
        self.data.set(binding, value.clone())?;

        // Notify callback
        self.callbacks.on_data_change(binding, &old_value, &value);

        // Process pending data changes and trigger validations
        self.process_data_changes()?;

        Ok(())
    }

    /// Delete data at a binding path
    pub fn delete_data(&mut self, binding: &str) -> PlayerResult<()> {
        let old_value = self.data.get(binding).unwrap_or(JsonValue::Null);
        self.data.delete(binding)?;

        // Notify callback
        self.callbacks.on_data_change(binding, &old_value, &JsonValue::Null);

        Ok(())
    }

    /// Perform a navigation transition
    pub fn transition(&mut self, action: &str) -> PlayerResult<()> {
        if self.state != PlayerState::InProgress {
            return Err(PlayerError::TransitionBlockedError {
                reason: "Player is not in progress".to_string(),
            });
        }

        let nav = self.navigation.as_mut().ok_or_else(|| {
            PlayerError::TransitionBlockedError {
                reason: "No navigation available".to_string(),
            }
        })?;

        // Run navigation validations
        let schema = self.flow.as_ref().and_then(|f| f.schema.as_ref());
        let validation_results = self.validation.validate_all(
            &self.data,
            schema,
            &self.callbacks,
            crate::types::schema::Validation::Trigger::Navigation,
        )?;

        // Check for blocking errors
        if self.validation.has_blocking_errors() {
            self.callbacks.on_validation_change(&validation_results);
            return Err(PlayerError::TransitionBlockedError {
                reason: "Validation errors block navigation".to_string(),
            });
        }

        // Perform the transition
        let state_info = nav.transition(action, &self.data, &self.functions, &self.callbacks)?;

        // Handle completion
        if nav.is_complete() {
            self.state = PlayerState::Completed;
            self.final_outcome = nav.outcome().map(|s| s.to_string());

            if let Some(ref outcome) = self.final_outcome {
                self.callbacks.on_flow_end(&state_info.flow_id, Some(outcome));
            } else {
                self.callbacks.on_flow_end(&state_info.flow_id, None);
            }
        }

        // Notify state change
        self.callbacks.on_state_change(&state_info);
        self.current_state = Some(state_info);

        Ok(())
    }

    /// Get the current view (resolved)
    pub fn current_view(&self) -> PlayerResult<Option<JsonValue>> {
        let state_info = match &self.current_state {
            Some(info) => info,
            None => return Ok(None),
        };

        // Only VIEW states have views
        if state_info.state_type != StateType::View {
            return Ok(None);
        }

        let view_ref = match &state_info.view_ref {
            Some(r) => r,
            None => return Ok(None),
        };

        // Get the view from the flow
        let flow = self.flow.as_ref().ok_or_else(|| {
            PlayerError::InternalError {
                message: "No flow loaded".to_string(),
            }
        })?;

        let views = flow.views.as_ref().ok_or_else(|| {
            PlayerError::ViewNotFoundError {
                view_id: view_ref.clone(),
            }
        })?;

        let view = views.iter().find(|v| v.id == *view_ref).ok_or_else(|| {
            PlayerError::ViewNotFoundError {
                view_id: view_ref.clone(),
            }
        })?;

        // Resolve the view
        let resolver = ViewResolver::new(&self.data, &self.functions, &self.callbacks);
        let resolved = resolver.resolve(&serde_json::to_value(view).map_err(|e| {
            PlayerError::InternalError {
                message: e.to_string(),
            }
        })?)?;

        Ok(Some(resolved))
    }

    /// Subscribe to data changes at a binding path
    pub fn subscribe(&mut self, binding: &str) -> u64 {
        self.data.subscribe(binding)
    }

    /// Unsubscribe from data changes
    pub fn unsubscribe(&mut self, subscription_id: u64) {
        self.data.unsubscribe(subscription_id);
    }

    /// Get validation results for a specific binding
    pub fn get_validations(&self, binding: Option<&str>) -> Vec<ValidationResult> {
        match binding {
            Some(b) => self.validation.get_results_for_binding(b),
            None => self.validation.get_all_results(),
        }
    }

    /// Validate a specific binding
    pub fn validate(&mut self, binding: &str) -> PlayerResult<Vec<ValidationResult>> {
        let schema = self.flow.as_ref().and_then(|f| f.schema.as_ref());
        self.validation.validate_binding(
            binding,
            &self.data,
            schema,
            &self.callbacks,
            crate::types::schema::Validation::Trigger::Change,
        )
    }

    // Private helper methods

    fn process_data_changes(&mut self) -> PlayerResult<()> {
        // Drain pending changes
        let changes = self.data.drain_changes();

        // Trigger validations for changed bindings
        let schema = self.flow.as_ref().and_then(|f| f.schema.as_ref());
        for change in &changes {
            self.validation.validate_binding(
                &change.binding,
                &self.data,
                schema,
                &self.callbacks,
                crate::types::schema::Validation::Trigger::Change,
            )?;
        }

        // Always notify validation changes so UI can clear resolved errors
        if !changes.is_empty() {
            let all_results = self.validation.get_all_results();
            self.callbacks.on_validation_change(&all_results);
        }

        Ok(())
    }

    /// Evaluate an expression string using the current data model
    pub fn evaluate_expression(&self, expression: &str) -> PlayerResult<JsonValue> {
        let evaluator = Evaluator::new(&self.data, &self.functions, &self.callbacks);
        evaluator.evaluate_string(expression)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_player_creation() {
        let player = Player::new(NoOpPlayerCallbacks);
        assert_eq!(player.state(), PlayerState::NotStarted);
    }

    #[test]
    fn test_player_start() {
        let mut player = Player::new(NoOpPlayerCallbacks);

        let flow_json = r#"{
            "id": "test-flow",
            "data": {"name": "Alice"},
            "navigation": {
                "BEGIN": "FLOW_1",
                "FLOW_1": {
                    "startState": "VIEW_1",
                    "VIEW_1": {
                        "state_type": "VIEW",
                        "ref": "main-view",
                        "transitions": {
                            "next": "END_Done"
                        }
                    },
                    "END_Done": {
                        "state_type": "END",
                        "outcome": "done"
                    }
                }
            },
            "views": [{
                "id": "main-view",
                "type": "info",
                "title": "Hello"
            }]
        }"#;

        let result = player.start(flow_json);
        assert!(result.is_ok(), "Failed to start: {:?}", result.err());
        assert_eq!(player.state(), PlayerState::InProgress);
    }

    #[test]
    fn test_player_data_operations() {
        let mut player = Player::new(NoOpPlayerCallbacks);

        let flow_json = r#"{
            "id": "test-flow",
            "data": {"count": 0},
            "navigation": {
                "BEGIN": "FLOW_1",
                "FLOW_1": {
                    "startState": "VIEW_1",
                    "VIEW_1": {
                        "state_type": "VIEW",
                        "ref": "view",
                        "transitions": {}
                    }
                }
            },
            "views": [{"id": "view", "type": "info"}]
        }"#;

        player.start(flow_json).unwrap();

        assert_eq!(player.get_data("count").unwrap(), json!(0));

        player.set_data("count", json!(5)).unwrap();
        assert_eq!(player.get_data("count").unwrap(), json!(5));
    }
}
