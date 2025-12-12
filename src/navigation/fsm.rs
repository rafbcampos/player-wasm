//! Navigation finite state machine implementation

// Allow missing docs on struct fields
#![allow(missing_docs)]

use super::states::StateType;
use crate::error::{PlayerError, PlayerResult};
use crate::expression::{Evaluator, EvaluatorCallbacks, FunctionRegistry};
use crate::data::DataModel;
use crate::types::navigation::{
    Navigation, NavigationFlow, NavigationFlowOrRef, NavigationFlowState,
};
use crate::types::JsonValue;

/// Current state information
#[derive(Debug, Clone)]
pub struct StateInfo {
    pub flow_id: String,
    pub state_id: String,
    pub state_type: StateType,
    pub view_ref: Option<String>,
    pub outcome: Option<String>,
}

/// Flow context for the stack
struct FlowContext {
    flow_id: String,
    flow: NavigationFlow,
}

/// State context
struct StateContext {
    state_id: String,
    state: NavigationFlowState,
}

/// Navigation finite state machine
pub struct NavigationFSM {
    navigation: Navigation,
    flow_stack: Vec<FlowContext>,
    current_state: Option<StateContext>,
    completed: bool,
    final_outcome: Option<String>,
}

impl NavigationFSM {
    /// Create a new FSM
    pub fn new(navigation: Navigation) -> Self {
        Self {
            navigation,
            flow_stack: Vec::new(),
            current_state: None,
            completed: false,
            final_outcome: None,
        }
    }

    /// Start the navigation
    pub fn start<C: EvaluatorCallbacks>(
        &mut self,
        data: &DataModel,
        functions: &FunctionRegistry,
        callbacks: &C,
    ) -> PlayerResult<StateInfo> {
        let begin_flow_id = self.navigation.begin.clone();
        self.enter_flow(&begin_flow_id, data, functions, callbacks)
    }

    /// Perform a transition
    pub fn transition<C: EvaluatorCallbacks>(
        &mut self,
        action: &str,
        data: &DataModel,
        functions: &FunctionRegistry,
        callbacks: &C,
    ) -> PlayerResult<StateInfo> {
        if self.completed {
            return Err(PlayerError::PlayerCompletedError);
        }

        let state_ctx = self.current_state.as_ref().ok_or(PlayerError::PlayerNotStartedError)?;

        // Get transitions
        let transitions = state_ctx.state.transitions().ok_or_else(|| {
            PlayerError::TransitionNotFoundError {
                state_id: state_ctx.state_id.clone(),
                transition: action.to_string(),
            }
        })?;

        // Find matching transition
        let next_state = transitions
            .get(action)
            .or_else(|| transitions.get("*"))
            .ok_or_else(|| PlayerError::TransitionNotFoundError {
                state_id: state_ctx.state_id.clone(),
                transition: action.to_string(),
            })?
            .clone();

        // Execute onEnd for current state
        if let Some(on_end) = state_ctx.state.on_end() {
            let evaluator = Evaluator::new(data, functions, callbacks);
            for expr in on_end.expressions() {
                evaluator.evaluate_string(expr)?;
            }
        }

        // Enter next state
        self.enter_state(&next_state, data, functions, callbacks)
    }

    /// Check if navigation is complete
    pub fn is_complete(&self) -> bool {
        self.completed
    }

    /// Get the final outcome
    pub fn outcome(&self) -> Option<&str> {
        self.final_outcome.as_deref()
    }

    /// Get current state info
    pub fn current_state_info(&self) -> Option<StateInfo> {
        let state_ctx = self.current_state.as_ref()?;
        let flow_ctx = self.flow_stack.last()?;

        Some(StateInfo {
            flow_id: flow_ctx.flow_id.clone(),
            state_id: state_ctx.state_id.clone(),
            state_type: StateType::from(&state_ctx.state),
            view_ref: self.get_view_ref(&state_ctx.state),
            outcome: None,
        })
    }

    /// Get current view reference if on a VIEW state
    pub fn current_view_ref(&self) -> Option<&str> {
        let state_ctx = self.current_state.as_ref()?;
        if let NavigationFlowState::View(vs) = &state_ctx.state {
            Some(&vs.view_ref)
        } else {
            None
        }
    }

    // Private methods

    fn enter_flow<C: EvaluatorCallbacks>(
        &mut self,
        flow_id: &str,
        data: &DataModel,
        functions: &FunctionRegistry,
        callbacks: &C,
    ) -> PlayerResult<StateInfo> {
        let flow = self.get_flow(flow_id)?;

        // Execute onStart
        if let Some(on_start) = &flow.on_start {
            let evaluator = Evaluator::new(data, functions, callbacks);
            for expr in on_start.expressions() {
                evaluator.evaluate_string(expr)?;
            }
        }

        let start_state = flow.start_state.clone();

        self.flow_stack.push(FlowContext {
            flow_id: flow_id.to_string(),
            flow: flow.clone(),
        });

        self.enter_state(&start_state, data, functions, callbacks)
    }

    fn enter_state<C: EvaluatorCallbacks>(
        &mut self,
        state_id: &str,
        data: &DataModel,
        functions: &FunctionRegistry,
        callbacks: &C,
    ) -> PlayerResult<StateInfo> {
        let flow_ctx = self.flow_stack.last().ok_or(PlayerError::InternalError {
            message: "No active flow".to_string(),
        })?;

        let state = flow_ctx
            .flow
            .states
            .get(state_id)
            .ok_or_else(|| PlayerError::StateNotFoundError {
                flow_id: flow_ctx.flow_id.clone(),
                state_id: state_id.to_string(),
            })?
            .clone();

        // Execute onStart for the state
        if let Some(on_start) = state.on_start() {
            let evaluator = Evaluator::new(data, functions, callbacks);
            for expr in on_start.expressions() {
                evaluator.evaluate_string(expr)?;
            }
        }

        self.current_state = Some(StateContext {
            state_id: state_id.to_string(),
            state: state.clone(),
        });

        // Process based on state type
        match &state {
            NavigationFlowState::View(_) => {
                // VIEW states wait for user interaction
                self.current_state_info().ok_or_else(|| PlayerError::InternalError {
                    message: "No current state after entering VIEW state".to_string(),
                })
            }
            NavigationFlowState::Action(action_state) => {
                // ACTION states evaluate expression and transition
                let evaluator = Evaluator::new(data, functions, callbacks);
                let mut result = JsonValue::Null;
                for expr in action_state.exp.expressions() {
                    result = evaluator.evaluate_string(expr)?;
                }
                let transition = self.value_to_transition(&result);
                self.transition(&transition, data, functions, callbacks)
            }
            NavigationFlowState::AsyncAction(_) => {
                // ASYNC_ACTION waits for async completion
                self.current_state_info().ok_or_else(|| PlayerError::InternalError {
                    message: "No current state after entering ASYNC_ACTION state".to_string(),
                })
            }
            NavigationFlowState::External(_) => {
                // EXTERNAL states wait for host
                self.current_state_info().ok_or_else(|| PlayerError::InternalError {
                    message: "No current state after entering EXTERNAL state".to_string(),
                })
            }
            NavigationFlowState::Flow(flow_state) => {
                // FLOW states enter nested flow
                self.enter_flow(&flow_state.flow_ref, data, functions, callbacks)
            }
            NavigationFlowState::End(end_state) => {
                // END states complete the flow
                self.exit_flow(end_state.outcome.clone(), data, functions, callbacks)
            }
        }
    }

    fn exit_flow<C: EvaluatorCallbacks>(
        &mut self,
        outcome: Option<String>,
        data: &DataModel,
        functions: &FunctionRegistry,
        callbacks: &C,
    ) -> PlayerResult<StateInfo> {
        let flow_ctx = self.flow_stack.pop().ok_or(PlayerError::InternalError {
            message: "No flow to exit".to_string(),
        })?;

        // Execute onEnd for the flow
        if let Some(on_end) = &flow_ctx.flow.on_end {
            let evaluator = Evaluator::new(data, functions, callbacks);
            for expr in on_end.expressions() {
                evaluator.evaluate_string(expr)?;
            }
        }

        // If there's a parent flow, use outcome as transition
        let next_state_to_enter = if !self.flow_stack.is_empty() {
            if let Some(state_ctx) = &self.current_state {
                if let NavigationFlowState::Flow(flow_state) = &state_ctx.state {
                    let transition = outcome.as_deref().unwrap_or("*");
                    flow_state
                        .transitions
                        .get(transition)
                        .or_else(|| flow_state.transitions.get("*"))
                        .cloned()
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        if let Some(next_state) = next_state_to_enter {
            return self.enter_state(&next_state, data, functions, callbacks);
        }

        // No parent flow - player complete
        self.completed = true;
        self.final_outcome = outcome.clone();
        self.current_state = None;

        Ok(StateInfo {
            flow_id: flow_ctx.flow_id,
            state_id: "END".to_string(),
            state_type: StateType::End,
            view_ref: None,
            outcome,
        })
    }

    fn get_flow(&self, flow_id: &str) -> PlayerResult<NavigationFlow> {
        match self.navigation.flows.get(flow_id) {
            Some(NavigationFlowOrRef::Flow(flow)) => Ok(flow.clone()),
            Some(NavigationFlowOrRef::Ref(ref_id)) => self.get_flow(ref_id),
            None => Err(PlayerError::FlowNotFoundError {
                flow_id: flow_id.to_string(),
            }),
        }
    }

    fn get_view_ref(&self, state: &NavigationFlowState) -> Option<String> {
        if let NavigationFlowState::View(vs) = state {
            Some(vs.view_ref.clone())
        } else {
            None
        }
    }

    fn value_to_transition(&self, value: &JsonValue) -> String {
        match value {
            JsonValue::String(s) => s.clone(),
            JsonValue::Bool(true) => "true".to_string(),
            JsonValue::Bool(false) => "false".to_string(),
            JsonValue::Number(n) => n.to_string(),
            JsonValue::Null => "null".to_string(),
            _ => "*".to_string(),
        }
    }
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
    use crate::expression::evaluator::NoOpCallbacks;
    use serde_json::json;

    fn create_simple_navigation() -> Navigation {
        serde_json::from_value(json!({
            "BEGIN": "FLOW_1",
            "FLOW_1": {
                "startState": "VIEW_1",
                "VIEW_1": {
                    "state_type": "VIEW",
                    "ref": "view-1",
                    "transitions": {
                        "next": "END_Done"
                    }
                },
                "END_Done": {
                    "state_type": "END",
                    "outcome": "done"
                }
            }
        }))
        .unwrap()
    }

    #[test]
    fn test_fsm_start() {
        let nav = create_simple_navigation();
        let mut fsm = NavigationFSM::new(nav);
        let data = DataModel::new(None);
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;

        let info = fsm.start(&data, &functions, &callbacks).unwrap();

        assert_eq!(info.flow_id, "FLOW_1");
        assert_eq!(info.state_id, "VIEW_1");
        assert_eq!(info.state_type, StateType::View);
        assert_eq!(info.view_ref, Some("view-1".to_string()));
        assert!(!fsm.is_complete());
    }

    #[test]
    fn test_fsm_transition_to_end() {
        let nav = create_simple_navigation();
        let mut fsm = NavigationFSM::new(nav);
        let data = DataModel::new(None);
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;

        fsm.start(&data, &functions, &callbacks).unwrap();
        let info = fsm.transition("next", &data, &functions, &callbacks).unwrap();

        assert_eq!(info.state_type, StateType::End);
        assert_eq!(info.outcome, Some("done".to_string()));
        assert!(fsm.is_complete());
    }

    #[test]
    fn test_fsm_action_state() {
        let nav: Navigation = serde_json::from_value(json!({
            "BEGIN": "FLOW_1",
            "FLOW_1": {
                "startState": "ACTION_1",
                "ACTION_1": {
                    "state_type": "ACTION",
                    "exp": "@[true]@",
                    "transitions": {
                        "true": "END_Done",
                        "false": "END_Fail"
                    }
                },
                "END_Done": {
                    "state_type": "END",
                    "outcome": "done"
                },
                "END_Fail": {
                    "state_type": "END",
                    "outcome": "fail"
                }
            }
        }))
        .unwrap();

        let mut fsm = NavigationFSM::new(nav);
        let data = DataModel::new(None);
        let functions = FunctionRegistry::new();
        let callbacks = NoOpCallbacks;

        let info = fsm.start(&data, &functions, &callbacks).unwrap();

        // Should auto-transition through ACTION to END
        assert_eq!(info.state_type, StateType::End);
        assert_eq!(info.outcome, Some("done".to_string()));
    }
}
