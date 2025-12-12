//! Navigation state machine types
//!
//! Navigation defines the flow of states in a Player experience.
//! It consists of flows with states that can be VIEW, ACTION, END, etc.

// Allow missing docs on enum variant fields - parent module handles this
#![allow(missing_docs)]

use super::{ExpressionValue, JsonValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The top-level navigation object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Navigation {
    /// The name of the first flow to start
    #[serde(rename = "BEGIN")]
    pub begin: String,

    /// All flows, keyed by flow ID
    #[serde(flatten)]
    pub flows: HashMap<String, NavigationFlowOrRef>,
}

/// Either a flow definition or a reference to another flow
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NavigationFlowOrRef {
    /// Reference to another flow by name
    Ref(String),
    /// Inline flow definition
    Flow(NavigationFlow),
}

/// A navigation flow containing states
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationFlow {
    /// The first state to enter
    #[serde(rename = "startState")]
    pub start_state: String,

    /// Expression to run when flow starts
    #[serde(rename = "onStart", default, skip_serializing_if = "Option::is_none")]
    pub on_start: Option<ExpressionValue>,

    /// Expression to run when flow ends
    #[serde(rename = "onEnd", default, skip_serializing_if = "Option::is_none")]
    pub on_end: Option<ExpressionValue>,

    /// All states in this flow, keyed by state ID
    #[serde(flatten)]
    pub states: HashMap<String, NavigationFlowState>,
}

/// A state within a navigation flow
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NavigationFlowState {
    /// VIEW state displays a view and waits for user interaction
    View(ViewState),
    /// ACTION state evaluates an expression and transitions based on result
    Action(ActionState),
    /// ASYNC_ACTION state can await async operations
    #[serde(rename = "ASYNC_ACTION")]
    AsyncAction(AsyncActionState),
    /// EXTERNAL state delegates to host for handling
    External(ExternalState),
    /// FLOW state enters a nested flow
    Flow(FlowState),
    /// END state terminates the flow with an outcome
    End(EndState),
}

impl NavigationFlowState {
    /// Get the state type as a string
    pub fn state_type(&self) -> &'static str {
        match self {
            Self::View(_) => "VIEW",
            Self::Action(_) => "ACTION",
            Self::AsyncAction(_) => "ASYNC_ACTION",
            Self::External(_) => "EXTERNAL",
            Self::Flow(_) => "FLOW",
            Self::End(_) => "END",
        }
    }

    /// Get transitions if this state has them
    pub fn transitions(&self) -> Option<&HashMap<String, String>> {
        match self {
            Self::View(s) => Some(&s.transitions),
            Self::Action(s) => Some(&s.transitions),
            Self::AsyncAction(s) => Some(&s.transitions),
            Self::External(s) => Some(&s.transitions),
            Self::Flow(s) => Some(&s.transitions),
            Self::End(_) => None,
        }
    }

    /// Get onStart hook if present
    pub fn on_start(&self) -> Option<&ExpressionValue> {
        match self {
            Self::View(s) => s.on_start.as_ref(),
            Self::Action(s) => s.on_start.as_ref(),
            Self::AsyncAction(s) => s.on_start.as_ref(),
            Self::External(s) => s.on_start.as_ref(),
            Self::Flow(s) => s.on_start.as_ref(),
            Self::End(_) => None,
        }
    }

    /// Get onEnd hook if present
    pub fn on_end(&self) -> Option<&ExpressionValue> {
        match self {
            Self::View(s) => s.on_end.as_ref(),
            Self::Action(s) => s.on_end.as_ref(),
            Self::AsyncAction(s) => s.on_end.as_ref(),
            Self::External(s) => s.on_end.as_ref(),
            Self::Flow(s) => s.on_end.as_ref(),
            Self::End(_) => None,
        }
    }
}

/// Transition mapping from action name to next state
pub type Transitions = HashMap<String, String>;

/// VIEW state displays a view and waits for user interaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewState {
    /// Reference to a view ID
    #[serde(rename = "ref")]
    pub view_ref: String,

    /// Available transitions
    #[serde(default)]
    pub transitions: Transitions,

    /// Expression to run when entering this state
    #[serde(rename = "onStart", default, skip_serializing_if = "Option::is_none")]
    pub on_start: Option<ExpressionValue>,

    /// Expression to run when leaving this state
    #[serde(rename = "onEnd", default, skip_serializing_if = "Option::is_none")]
    pub on_end: Option<ExpressionValue>,

    /// View attributes/meta-properties
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, JsonValue>>,

    /// Additional properties
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

/// ACTION state evaluates an expression and auto-transitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionState {
    /// Expression to evaluate (result determines transition)
    pub exp: ExpressionValue,

    /// Available transitions
    #[serde(default)]
    pub transitions: Transitions,

    /// Expression to run when entering this state
    #[serde(rename = "onStart", default, skip_serializing_if = "Option::is_none")]
    pub on_start: Option<ExpressionValue>,

    /// Expression to run when leaving this state
    #[serde(rename = "onEnd", default, skip_serializing_if = "Option::is_none")]
    pub on_end: Option<ExpressionValue>,
}

/// ASYNC_ACTION state can await async operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncActionState {
    /// Expression to evaluate
    pub exp: ExpressionValue,

    /// Available transitions
    #[serde(default)]
    pub transitions: Transitions,

    /// Expression to run when entering this state
    #[serde(rename = "onStart", default, skip_serializing_if = "Option::is_none")]
    pub on_start: Option<ExpressionValue>,

    /// Expression to run when leaving this state
    #[serde(rename = "onEnd", default, skip_serializing_if = "Option::is_none")]
    pub on_end: Option<ExpressionValue>,
}

/// EXTERNAL state delegates handling to the host
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalState {
    /// Reference identifier for the external handler
    #[serde(rename = "ref")]
    pub external_ref: String,

    /// Available transitions
    #[serde(default)]
    pub transitions: Transitions,

    /// Expression to run when entering this state
    #[serde(rename = "onStart", default, skip_serializing_if = "Option::is_none")]
    pub on_start: Option<ExpressionValue>,

    /// Expression to run when leaving this state
    #[serde(rename = "onEnd", default, skip_serializing_if = "Option::is_none")]
    pub on_end: Option<ExpressionValue>,

    /// Additional properties passed to external handler
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

/// FLOW state enters a nested flow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowState {
    /// Reference to a flow ID
    #[serde(rename = "ref")]
    pub flow_ref: String,

    /// Available transitions (outcome -> next state)
    #[serde(default)]
    pub transitions: Transitions,

    /// Expression to run when entering this state
    #[serde(rename = "onStart", default, skip_serializing_if = "Option::is_none")]
    pub on_start: Option<ExpressionValue>,

    /// Expression to run when leaving this state
    #[serde(rename = "onEnd", default, skip_serializing_if = "Option::is_none")]
    pub on_end: Option<ExpressionValue>,
}

/// END state terminates the flow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndState {
    /// The outcome name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,

    /// Additional properties
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

/// State type enumeration for WIT interface
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateType {
    View,
    Action,
    AsyncAction,
    External,
    Flow,
    End,
}

impl From<&NavigationFlowState> for StateType {
    fn from(state: &NavigationFlowState) -> Self {
        match state {
            NavigationFlowState::View(_) => StateType::View,
            NavigationFlowState::Action(_) => StateType::Action,
            NavigationFlowState::AsyncAction(_) => StateType::AsyncAction,
            NavigationFlowState::External(_) => StateType::External,
            NavigationFlowState::Flow(_) => StateType::Flow,
            NavigationFlowState::End(_) => StateType::End,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_navigation() {
        let json = r#"{
            "BEGIN": "FLOW_1",
            "FLOW_1": {
                "startState": "VIEW_1",
                "onStart": "@[console.log('Flow started')]@",
                "VIEW_1": {
                    "state_type": "VIEW",
                    "ref": "view-1",
                    "transitions": {
                        "next": "ACTION_1",
                        "prev": "END_Back"
                    }
                },
                "ACTION_1": {
                    "state_type": "ACTION",
                    "exp": "@[validate()]@",
                    "transitions": {
                        "true": "END_Done",
                        "false": "VIEW_1"
                    }
                },
                "END_Done": {
                    "state_type": "END",
                    "outcome": "done"
                },
                "END_Back": {
                    "state_type": "END",
                    "outcome": "back"
                }
            }
        }"#;

        let nav: Navigation = serde_json::from_str(json).expect("Failed to parse navigation");
        assert_eq!(nav.begin, "FLOW_1");

        if let NavigationFlowOrRef::Flow(flow) = nav.flows.get("FLOW_1").unwrap() {
            assert_eq!(flow.start_state, "VIEW_1");
            assert!(flow.on_start.is_some());

            let view_state = flow.states.get("VIEW_1").unwrap();
            assert_eq!(view_state.state_type(), "VIEW");

            if let NavigationFlowState::View(vs) = view_state {
                assert_eq!(vs.view_ref, "view-1");
                assert_eq!(vs.transitions.get("next"), Some(&"ACTION_1".to_string()));
            }

            let end_state = flow.states.get("END_Done").unwrap();
            if let NavigationFlowState::End(es) = end_state {
                assert_eq!(es.outcome, Some("done".to_string()));
            }
        } else {
            panic!("Expected Flow, got Ref");
        }
    }

    #[test]
    fn test_parse_external_state() {
        let json = r#"{
            "state_type": "EXTERNAL",
            "ref": "external-handler",
            "transitions": {
                "success": "END_Done",
                "error": "VIEW_Error"
            },
            "customData": "some value"
        }"#;

        let state: NavigationFlowState =
            serde_json::from_str(json).expect("Failed to parse external state");
        if let NavigationFlowState::External(es) = state {
            assert_eq!(es.external_ref, "external-handler");
            assert!(es.extra.contains_key("customData"));
        } else {
            panic!("Expected External state");
        }
    }

    #[test]
    fn test_parse_async_action_state() {
        let json = r#"{
            "state_type": "ASYNC_ACTION",
            "exp": "@[fetchData()]@",
            "transitions": {
                "success": "VIEW_2",
                "error": "VIEW_Error"
            }
        }"#;

        let state: NavigationFlowState =
            serde_json::from_str(json).expect("Failed to parse async action state");
        assert_eq!(state.state_type(), "ASYNC_ACTION");
    }
}
