//! Component Model bindings using wit-bindgen
//!
//! This module bridges the WIT interface definitions to the Rust implementation.

use crate::error::{
    DisplayTarget, PlayerError, ValidationSeverity as ErrorValidationSeverity,
};
use crate::expression::EvaluatorCallbacks;
use crate::navigation::{StateInfo as InternalStateInfo, StateType as InternalStateType};
use crate::player::{
    Player as InternalPlayer, PlayerCallbacks, PlayerState as InternalPlayerState,
};
use crate::types::schema::Validation as SchemaValidation;
use crate::types::JsonValue;
use crate::validation::{ValidationCallbacks, ValidationResult as InternalValidationResult};
use std::cell::RefCell;

wit_bindgen::generate!({
    world: "player-world",
    path: "wit",
    pub_export_macro: true,
});

use exports::player::core::player_interface::Guest as PlayerGuest;
use exports::player::core::player_interface::GuestPlayer;

// Callback implementation that calls host functions
struct WasmHostCallbacks;

impl EvaluatorCallbacks for WasmHostCallbacks {
    fn call_function(
        &self,
        name: &str,
        args: &[JsonValue],
    ) -> crate::error::PlayerResult<JsonValue> {
        let args_json = serde_json::to_string(args).map_err(|e| PlayerError::InternalError {
            message: e.to_string(),
        })?;

        match player::core::host_callbacks::call_expression_function(name, &args_json) {
            Ok(result_json) => serde_json::from_str(&result_json).map_err(|e| {
                PlayerError::InternalError {
                    message: format!("Failed to parse function result: {}", e),
                }
            }),
            Err(err) => Err(PlayerError::HostCallbackError {
                callback: format!("function:{}", name),
                message: err,
            }),
        }
    }
}

impl ValidationCallbacks for WasmHostCallbacks {
    fn call_validator(
        &self,
        name: &str,
        value: &JsonValue,
        options: &SchemaValidation::Reference,
    ) -> crate::error::PlayerResult<Vec<InternalValidationResult>> {
        let value_json = serde_json::to_string(value).map_err(|e| PlayerError::InternalError {
            message: e.to_string(),
        })?;
        let options_json =
            serde_json::to_string(options).map_err(|e| PlayerError::InternalError {
                message: e.to_string(),
            })?;

        match player::core::host_callbacks::call_validator(name, &value_json, &options_json) {
            Ok(results) => Ok(results
                .into_iter()
                .map(|r| InternalValidationResult {
                    binding: r.binding,
                    validator_type: r.validator_type,
                    severity: match r.severity {
                        player::core::types::ValidationSeverity::Error => {
                            ErrorValidationSeverity::Error
                        }
                        player::core::types::ValidationSeverity::Warning => {
                            ErrorValidationSeverity::Warning
                        }
                    },
                    message: r.message,
                    display_target: r.display_target.map_or(DisplayTarget::Field, |dt| match dt {
                        player::core::types::DisplayTarget::Page => DisplayTarget::Page,
                        player::core::types::DisplayTarget::Section => DisplayTarget::Section,
                        player::core::types::DisplayTarget::Field => DisplayTarget::Field,
                    }),
                    blocking: r.blocking,
                })
                .collect()),
            Err(err) => Err(PlayerError::HostCallbackError {
                callback: format!("validator:{}", name),
                message: err,
            }),
        }
    }
}

impl PlayerCallbacks for WasmHostCallbacks {
    fn on_state_change(&self, info: &InternalStateInfo) {
        player::core::host_callbacks::on_state_change(&state_info_to_wit(info));
    }

    fn on_data_change(&self, binding: &str, old_value: &JsonValue, new_value: &JsonValue) {
        let old_json = serde_json::to_string(old_value).unwrap_or_default();
        let new_json = serde_json::to_string(new_value).unwrap_or_default();
        player::core::host_callbacks::on_data_change(binding, &old_json, &new_json);
    }

    fn on_validation_change(&self, results: &[InternalValidationResult]) {
        let wit_results: Vec<player::core::types::ValidationResult> =
            results.iter().map(validation_result_to_wit).collect();
        player::core::host_callbacks::on_validation_change(&wit_results);
    }

    fn on_flow_start(&self, flow_id: &str) {
        player::core::host_callbacks::on_flow_start(flow_id);
    }

    fn on_flow_end(&self, flow_id: &str, outcome: Option<&str>) {
        player::core::host_callbacks::on_flow_end(flow_id, outcome);
    }

    fn on_error(&self, error: &PlayerError) {
        player::core::host_callbacks::on_error(&error_to_wit(error));
    }

    fn render_asset(&self, asset_json: &str) -> Result<String, String> {
        player::core::host_callbacks::render_asset(asset_json)
    }
}

// Conversion functions
fn state_type_to_wit(st: InternalStateType) -> player::core::types::StateType {
    match st {
        InternalStateType::View => player::core::types::StateType::View,
        InternalStateType::Action => player::core::types::StateType::Action,
        InternalStateType::AsyncAction => player::core::types::StateType::AsyncAction,
        InternalStateType::External => player::core::types::StateType::External,
        InternalStateType::Flow => player::core::types::StateType::Flow,
        InternalStateType::End => player::core::types::StateType::End,
    }
}

fn state_info_to_wit(info: &InternalStateInfo) -> player::core::types::StateInfo {
    player::core::types::StateInfo {
        flow_id: info.flow_id.clone(),
        state_id: info.state_id.clone(),
        state_type: state_type_to_wit(info.state_type),
        view_ref: info.view_ref.clone(),
    }
}

fn validation_result_to_wit(
    r: &InternalValidationResult,
) -> player::core::types::ValidationResult {
    player::core::types::ValidationResult {
        binding: r.binding.clone(),
        validator_type: r.validator_type.clone(),
        severity: match r.severity {
            ErrorValidationSeverity::Error => player::core::types::ValidationSeverity::Error,
            ErrorValidationSeverity::Warning => player::core::types::ValidationSeverity::Warning,
        },
        message: r.message.clone(),
        display_target: Some(match r.display_target {
            DisplayTarget::Page => player::core::types::DisplayTarget::Page,
            DisplayTarget::Section => player::core::types::DisplayTarget::Section,
            DisplayTarget::Field => player::core::types::DisplayTarget::Field,
        }),
        blocking: r.blocking,
    }
}

fn error_to_wit(error: &PlayerError) -> player::core::types::PlayerErrorInfo {
    let code = match error.error_code() {
        crate::error::ErrorCode::ParseError => player::core::types::ErrorCode::ParseError,
        crate::error::ErrorCode::BindingError => player::core::types::ErrorCode::BindingError,
        crate::error::ErrorCode::ExpressionError => player::core::types::ErrorCode::ExpressionError,
        crate::error::ErrorCode::NavigationError => player::core::types::ErrorCode::NavigationError,
        crate::error::ErrorCode::ValidationError => player::core::types::ErrorCode::ValidationError,
        crate::error::ErrorCode::TypeError => player::core::types::ErrorCode::TypeError,
        crate::error::ErrorCode::ExternalError => player::core::types::ErrorCode::ExternalError,
        crate::error::ErrorCode::HostError => player::core::types::ErrorCode::HostError,
        crate::error::ErrorCode::InternalError => player::core::types::ErrorCode::InternalError,
    };

    let (binding, expression, position) = match error {
        PlayerError::BindingParseError { binding, .. }
        | PlayerError::BindingResolutionError { binding, .. }
        | PlayerError::QueryNoMatchError { binding, .. }
        | PlayerError::IndexOutOfBoundsError { binding, .. }
        | PlayerError::TemplateExpansionError { binding, .. } => (Some(binding.clone()), None, None),

        PlayerError::ExpressionParseError {
            expression,
            position,
            ..
        } => (
            None,
            Some(expression.clone()),
            position.map(|p| p as u32),
        ),

        _ => (None, None, None),
    };

    player::core::types::PlayerErrorInfo {
        code,
        message: error.to_string(),
        context: None,
        binding,
        expression,
        position,
    }
}

fn player_state_to_wit(state: InternalPlayerState) -> player::core::types::PlayerState {
    match state {
        InternalPlayerState::NotStarted => player::core::types::PlayerState::NotStarted,
        InternalPlayerState::InProgress => player::core::types::PlayerState::InProgress,
        InternalPlayerState::Completed => player::core::types::PlayerState::Completed,
        InternalPlayerState::Errored => player::core::types::PlayerState::Error,
    }
}

// Resource implementation for Player using RefCell for interior mutability
// (WIT resource methods take &self, but we need mutation)
pub struct ComponentPlayer {
    inner: RefCell<InternalPlayer<WasmHostCallbacks>>,
}

impl GuestPlayer for ComponentPlayer {
    fn new() -> Self {
        Self {
            inner: RefCell::new(InternalPlayer::new(WasmHostCallbacks)),
        }
    }

    fn start(&self, flow_json: String) -> Result<(), player::core::types::PlayerErrorInfo> {
        self.inner
            .borrow_mut()
            .start(&flow_json)
            .map_err(|e| error_to_wit(&e))
    }

    fn state(&self) -> player::core::types::PlayerState {
        player_state_to_wit(self.inner.borrow().state())
    }

    fn current_view(&self) -> Option<String> {
        match self.inner.borrow().current_view() {
            Ok(Some(v)) => Some(serde_json::to_string(&v).unwrap_or_default()),
            Ok(None) => None,
            Err(e) => {
                player::core::host_callbacks::on_error(&error_to_wit(&e));
                None
            }
        }
    }

    fn current_state_info(&self) -> Option<player::core::types::StateInfo> {
        self.inner.borrow().current_state_info().map(state_info_to_wit)
    }

    fn get_data(&self, binding: String) -> Result<String, player::core::types::PlayerErrorInfo> {
        self.inner
            .borrow()
            .get_data(&binding)
            .map(|v| serde_json::to_string(&v).unwrap_or_default())
            .map_err(|e| error_to_wit(&e))
    }

    fn set_data(
        &self,
        binding: String,
        value_json: String,
    ) -> Result<(), player::core::types::PlayerErrorInfo> {
        let json_val: JsonValue = serde_json::from_str(&value_json).map_err(|e| {
            error_to_wit(&PlayerError::InternalError {
                message: format!("Invalid JSON: {}", e),
            })
        })?;
        self.inner
            .borrow_mut()
            .set_data(&binding, json_val)
            .map_err(|e| error_to_wit(&e))
    }

    fn delete_data(&self, binding: String) -> Result<(), player::core::types::PlayerErrorInfo> {
        self.inner
            .borrow_mut()
            .delete_data(&binding)
            .map_err(|e| error_to_wit(&e))
    }

    fn transition(&self, action: String) -> Result<(), player::core::types::PlayerErrorInfo> {
        self.inner
            .borrow_mut()
            .transition(&action)
            .map_err(|e| error_to_wit(&e))
    }

    fn get_validations(&self, binding: Option<String>) -> Vec<player::core::types::ValidationResult> {
        self.inner
            .borrow()
            .get_validations(binding.as_deref())
            .iter()
            .map(validation_result_to_wit)
            .collect()
    }

    fn validate(&self) -> Vec<player::core::types::ValidationResult> {
        let results = self.inner.borrow().get_validations(None);
        results.iter().map(validation_result_to_wit).collect()
    }

    fn flow_result(&self) -> Option<player::core::types::FlowResult> {
        let inner = self.inner.borrow();
        if inner.state() != InternalPlayerState::Completed {
            return None;
        }

        let data = inner.get_data("").ok().unwrap_or(JsonValue::Null);
        Some(player::core::types::FlowResult {
            outcome: inner.outcome().map(|s| s.to_string()),
            data_json: serde_json::to_string(&data).unwrap_or_default(),
        })
    }

    fn subscribe(&self, binding: String) -> u64 {
        self.inner.borrow_mut().subscribe(&binding)
    }

    fn unsubscribe(&self, subscription_id: u64) {
        self.inner.borrow_mut().unsubscribe(subscription_id);
    }

    fn register_function(&self, name: String) {
        self.inner.borrow_mut().register_function(&name);
    }

    fn register_validator(&self, name: String) {
        self.inner.borrow_mut().register_validator(&name);
    }

    fn register_formatter(&self, name: String) {
        self.inner.borrow_mut().register_formatter(&name);
    }

    fn evaluate_expression(
        &self,
        expression: String,
    ) -> Result<String, player::core::types::PlayerErrorInfo> {
        self.inner
            .borrow()
            .evaluate_expression(&expression)
            .map(|v| serde_json::to_string(&v).unwrap_or_default())
            .map_err(|e| error_to_wit(&e))
    }
}

// Export the component world implementation
struct Component;

impl PlayerGuest for Component {
    type Player = ComponentPlayer;
}

export!(Component);
