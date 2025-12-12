//! Navigation state machine
//!
//! This module implements the finite state machine that drives
//! Player navigation through flows and states.

pub mod fsm;
pub mod states;

pub use fsm::{NavigationFSM, StateInfo};
pub use states::StateType;
