//! Reactive data model with subscriptions
//!
//! This module provides a reactive data store that supports:
//! - JSON data storage and retrieval via binding paths
//! - Subscription-based change notifications
//! - Query-based array access
//! - Schema-aware default values

pub mod model;
pub mod resolver;
pub mod store;

pub use model::DataModel;
pub use resolver::BindingResolver;
pub use store::{DataChange, DataStore, SubscriptionId};
