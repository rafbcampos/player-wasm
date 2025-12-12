//! High-level data model wrapper with schema integration

use super::store::{DataChange, DataStore, SubscriptionId};
use crate::error::PlayerResult;
use crate::types::{JsonValue, Schema};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// High-level data model with schema support
pub struct DataModel {
    store: Rc<RefCell<DataStore>>,
    schema: Option<Schema>,
    defaults_applied: RefCell<HashSet<String>>,
}

impl DataModel {
    /// Create a new data model
    pub fn new(schema: Option<Schema>) -> Self {
        Self {
            store: Rc::new(RefCell::new(DataStore::new())),
            schema,
            defaults_applied: RefCell::new(HashSet::new()),
        }
    }

    /// Initialize with data
    pub fn initialize(&self, data: JsonValue) {
        self.store.borrow_mut().initialize(data);
        self.defaults_applied.borrow_mut().clear();
    }

    /// Get a value, applying defaults from schema if needed
    pub fn get(&self, binding: &str) -> PlayerResult<JsonValue> {
        let result = self.store.borrow().get(binding);

        match result {
            Ok(value) if value.is_null() => {
                // Try to apply default from schema
                if let Some(default) = self.get_schema_default(binding) {
                    // Apply the default value
                    if !self.defaults_applied.borrow().contains(binding) {
                        self.defaults_applied
                            .borrow_mut()
                            .insert(binding.to_string());
                        // Note: We don't persist the default, just return it
                    }
                    Ok(default)
                } else {
                    Ok(JsonValue::Null)
                }
            }
            other => other,
        }
    }

    /// Get raw value without applying defaults
    pub fn get_raw(&self, binding: &str) -> PlayerResult<JsonValue> {
        self.store.borrow().get(binding)
    }

    /// Set a value
    pub fn set(&self, binding: &str, value: JsonValue) -> PlayerResult<()> {
        self.store.borrow_mut().set(binding, value)
    }

    /// Delete a value
    pub fn delete(&self, binding: &str) -> PlayerResult<()> {
        self.store.borrow_mut().delete(binding)
    }

    /// Subscribe to changes
    pub fn subscribe(&self, binding: &str) -> SubscriptionId {
        self.store.borrow_mut().subscribe(binding)
    }

    /// Unsubscribe
    pub fn unsubscribe(&self, id: SubscriptionId) {
        self.store.borrow_mut().unsubscribe(id);
    }

    /// Drain pending changes
    pub fn drain_changes(&self) -> Vec<DataChange> {
        self.store.borrow_mut().drain_changes()
    }

    /// Get affected subscriptions for a binding change
    pub fn get_affected_subscriptions(&self, binding: &str) -> Vec<SubscriptionId> {
        self.store.borrow().get_affected_subscriptions(binding)
    }

    /// Get the root data
    pub fn root(&self) -> JsonValue {
        self.store.borrow().root().clone()
    }

    /// Get schema default for a binding
    fn get_schema_default(&self, binding: &str) -> Option<JsonValue> {
        self.schema
            .as_ref()?
            .get_data_type(binding)?
            .default
            .clone()
    }

    /// Get the schema
    pub fn schema(&self) -> Option<&Schema> {
        self.schema.as_ref()
    }

    /// Clone the store reference (for sharing)
    pub fn clone_store(&self) -> Rc<RefCell<DataStore>> {
        Rc::clone(&self.store)
    }
}

impl Clone for DataModel {
    fn clone(&self) -> Self {
        Self {
            store: Rc::clone(&self.store),
            schema: self.schema.clone(),
            defaults_applied: RefCell::new(self.defaults_applied.borrow().clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_data_model_basic() {
        let model = DataModel::new(None);
        model.initialize(json!({"name": "Alice"}));

        assert_eq!(model.get("name").unwrap(), json!("Alice"));

        model.set("age", json!(30)).unwrap();
        assert_eq!(model.get("age").unwrap(), json!(30));

        model.delete("age").unwrap();
        assert_eq!(model.get("age").unwrap(), json!(null));
    }

    #[test]
    fn test_subscriptions() {
        let model = DataModel::new(None);
        model.initialize(json!({}));

        let sub = model.subscribe("count");
        model.set("count", json!(1)).unwrap();

        let changes = model.drain_changes();
        assert_eq!(changes.len(), 1);

        let affected = model.get_affected_subscriptions("count");
        assert!(affected.contains(&sub));

        model.unsubscribe(sub);
    }
}
