//! # Player WASM
//!
//! A high-performance WebAssembly Player UI engine written in Rust.
//!
//! This library provides a WASM-compatible implementation of a state machine-driven
//! navigation system with reactive data binding, expression evaluation, and validation.
//!
//! ## Features
//!
//! - **State Machine Navigation**: Flow-based navigation with VIEW, ACTION, EXTERNAL,
//!   ASYNC_ACTION, FLOW, and END states
//! - **Reactive Data Model**: JSON-based data store with subscriptions and change tracking
//! - **Expression Engine**: Full expression parsing and evaluation with binding resolution
//! - **Validation System**: Schema-based validation with built-in and custom validators
//! - **View Resolution**: Dynamic view rendering with binding interpolation and template expansion
//!
//! ## Architecture
//!
//! The library is organized into several modules:
//!
//! - [`types`] - Core type definitions for Player content (Flow, Asset, Navigation, etc.)
//! - [`error`] - Error types and handling
//! - [`expression`] - Expression parser and evaluator
//! - [`data`] - Reactive data model with subscriptions
//! - [`navigation`] - Navigation state machine
//! - [`validation`] - Schema-based validation engine
//! - [`view`] - View resolution (templates, switches, bindings)
//!
//! ## Quick Start
//!
//! ```rust
//! use player_wasm::player::{Player, NoOpPlayerCallbacks, PlayerState};
//! use serde_json::json;
//!
//! // Create a player with no-op callbacks
//! let mut player = Player::new(NoOpPlayerCallbacks);
//!
//! // Define a simple flow
//! let flow_json = r#"{
//!     "id": "example",
//!     "data": { "name": "" },
//!     "navigation": {
//!         "BEGIN": "FLOW_1",
//!         "FLOW_1": {
//!             "startState": "VIEW_1",
//!             "VIEW_1": {
//!                 "state_type": "VIEW",
//!                 "ref": "view",
//!                 "transitions": { "next": "END_Done" }
//!             },
//!             "END_Done": { "state_type": "END", "outcome": "done" }
//!         }
//!     },
//!     "views": [{ "id": "view", "type": "input" }]
//! }"#;
//!
//! // Start the player
//! player.start(flow_json).expect("Failed to start");
//! assert_eq!(player.state(), PlayerState::InProgress);
//!
//! // Interact with data
//! player.set_data("name", json!("Alice")).unwrap();
//!
//! // Transition to completion
//! player.transition("next").unwrap();
//! assert_eq!(player.state(), PlayerState::Completed);
//! ```
//!
//! ## Expression Syntax
//!
//! Expressions are wrapped in `@[...]@` delimiters:
//!
//! ```text
//! @[{{count}} + 1]@              // Arithmetic with binding
//! @[{{isValid}} ? 'Yes' : 'No']@ // Ternary conditional
//! @[sum(1, 2, 3)]@               // Function call
//! ```
//!
//! ## Binding Syntax
//!
//! Data bindings use `{{...}}` syntax:
//!
//! ```text
//! {{user.name}}            // Simple path
//! {{items[0].value}}       // Array index
//! {{users[id="123"].name}} // Query syntax
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]
#![allow(clippy::module_inception)]

pub mod error;
pub mod types;

pub mod data;
pub mod expression;
pub mod navigation;
pub mod player;
pub mod validation;
pub mod view;

#[cfg(target_arch = "wasm32")]
mod component;

// Re-export commonly used types
pub use error::{PlayerError, PlayerResult};
pub use player::{Player, PlayerCallbacks, PlayerState};
pub use types::{Asset, Expression, Flow, JsonValue, Navigation, Schema, View};
