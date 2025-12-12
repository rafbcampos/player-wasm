//! Reactive data store with subscriptions

use crate::error::{PlayerError, PlayerResult};
use crate::types::JsonValue;
use std::collections::{HashMap, HashSet};

/// Subscription identifier
pub type SubscriptionId = u64;

/// Represents a change to a data value
#[derive(Debug, Clone)]
pub struct DataChange {
    /// The binding path that changed
    pub binding: String,
    /// The old value (before change)
    pub old_value: JsonValue,
    /// The new value (after change)
    pub new_value: JsonValue,
}

/// Internal subscription tracking
struct Subscription {
    #[allow(dead_code)]
    id: SubscriptionId, // Kept for potential future use (e.g., debugging)
    binding: String,
}

/// A reactive data store with subscription support
pub struct DataStore {
    /// The root data object
    data: JsonValue,
    /// Active subscriptions
    subscriptions: HashMap<SubscriptionId, Subscription>,
    /// Mapping from binding paths to subscription IDs
    path_subscriptions: HashMap<String, HashSet<SubscriptionId>>,
    /// Next subscription ID
    next_subscription_id: SubscriptionId,
    /// Pending change notifications
    pending_changes: Vec<DataChange>,
}

impl DataStore {
    /// Create a new empty data store
    pub fn new() -> Self {
        Self {
            data: JsonValue::Object(serde_json::Map::new()),
            subscriptions: HashMap::new(),
            path_subscriptions: HashMap::new(),
            next_subscription_id: 1,
            pending_changes: Vec::new(),
        }
    }

    /// Initialize the store with data
    pub fn initialize(&mut self, data: JsonValue) {
        self.data = data;
        self.pending_changes.clear();
    }

    /// Get the root data
    pub fn root(&self) -> &JsonValue {
        &self.data
    }

    /// Get a value at a binding path
    pub fn get(&self, binding: &str) -> PlayerResult<JsonValue> {
        if binding.is_empty() {
            return Ok(self.data.clone());
        }

        self.get_at_path(&self.data, binding)
    }

    /// Set a value at a binding path
    pub fn set(&mut self, binding: &str, value: JsonValue) -> PlayerResult<()> {
        let old_value = self.get(binding).unwrap_or(JsonValue::Null);

        if binding.is_empty() {
            self.data = value.clone();
        } else {
            self.set_at_path(binding, value.clone())?;
        }

        // Track the change
        self.pending_changes.push(DataChange {
            binding: binding.to_string(),
            old_value,
            new_value: value,
        });

        Ok(())
    }

    /// Delete a value at a binding path
    pub fn delete(&mut self, binding: &str) -> PlayerResult<()> {
        let old_value = self.get(binding).unwrap_or(JsonValue::Null);

        self.delete_at_path(binding)?;

        self.pending_changes.push(DataChange {
            binding: binding.to_string(),
            old_value,
            new_value: JsonValue::Null,
        });

        Ok(())
    }

    /// Subscribe to changes at a binding path
    pub fn subscribe(&mut self, binding: &str) -> SubscriptionId {
        let id = self.next_subscription_id;
        self.next_subscription_id += 1;

        let subscription = Subscription {
            id,
            binding: binding.to_string(),
        };

        self.subscriptions.insert(id, subscription);
        self.path_subscriptions
            .entry(binding.to_string())
            .or_default()
            .insert(id);

        id
    }

    /// Unsubscribe from changes
    pub fn unsubscribe(&mut self, id: SubscriptionId) {
        if let Some(subscription) = self.subscriptions.remove(&id)
            && let Some(subs) = self.path_subscriptions.get_mut(&subscription.binding) {
                subs.remove(&id);
                if subs.is_empty() {
                    self.path_subscriptions.remove(&subscription.binding);
                }
            }
    }

    /// Drain pending changes
    pub fn drain_changes(&mut self) -> Vec<DataChange> {
        std::mem::take(&mut self.pending_changes)
    }

    /// Get subscriptions affected by a binding change
    pub fn get_affected_subscriptions(&self, binding: &str) -> Vec<SubscriptionId> {
        let mut affected = HashSet::new();

        // Direct matches
        if let Some(subs) = self.path_subscriptions.get(binding) {
            affected.extend(subs.iter().copied());
        }

        // Parent paths (change to foo.bar affects subscribers to foo)
        let mut current = String::new();
        for segment in binding.split('.') {
            if !current.is_empty() {
                current.push('.');
            }
            current.push_str(segment);

            if let Some(subs) = self.path_subscriptions.get(&current) {
                affected.extend(subs.iter().copied());
            }
        }

        // Child paths (change to foo affects subscribers to foo.bar)
        let prefix = if binding.is_empty() {
            String::new()
        } else {
            format!("{}.", binding)
        };

        for (path, subs) in &self.path_subscriptions {
            if path.starts_with(&prefix) || (binding.is_empty() && !path.is_empty()) {
                affected.extend(subs.iter().copied());
            }
        }

        affected.into_iter().collect()
    }

    // Private helper methods

    fn get_at_path(&self, data: &JsonValue, binding: &str) -> PlayerResult<JsonValue> {
        let segments = self.parse_simple_path(binding)?;
        let mut current = data;

        for segment in segments {
            current = match segment {
                PathSegment::Property(ref name) => match current.get(name) {
                    Some(v) => v,
                    None => return Ok(JsonValue::Null), // Return null for missing properties
                },
                PathSegment::Index(idx) => {
                    let arr = current.as_array().ok_or_else(|| {
                        PlayerError::BindingResolutionError {
                            binding: binding.to_string(),
                            reason: "Expected array".to_string(),
                        }
                    })?;
                    arr.get(idx).ok_or_else(|| PlayerError::IndexOutOfBoundsError {
                        binding: binding.to_string(),
                        index: idx,
                        length: arr.len(),
                    })?
                }
                PathSegment::Query { ref key, ref value } => {
                    let arr = current.as_array().ok_or_else(|| {
                        PlayerError::BindingResolutionError {
                            binding: binding.to_string(),
                            reason: "Query on non-array".to_string(),
                        }
                    })?;
                    arr.iter()
                        .find(|item| {
                            item.get(key)
                                .and_then(|v| v.as_str())
                                .is_some_and(|v| v == value)
                        })
                        .ok_or_else(|| PlayerError::QueryNoMatchError {
                            binding: binding.to_string(),
                            query: format!("{}={}", key, value),
                        })?
                }
            };
        }

        Ok(current.clone())
    }

    fn set_at_path(&mut self, binding: &str, value: JsonValue) -> PlayerResult<()> {
        let segments = self.parse_simple_path(binding)?;
        if segments.is_empty() {
            return Ok(());
        }

        // Navigate to parent and set the value
        let mut current = &mut self.data;

        for (i, segment) in segments.iter().enumerate() {
            let is_last = i == segments.len() - 1;

            if is_last {
                // Set the value
                match segment {
                    PathSegment::Property(name) => {
                        if let Some(obj) = current.as_object_mut() {
                            obj.insert(name.clone(), value);
                            return Ok(());
                        }
                    }
                    PathSegment::Index(idx) => {
                        if let Some(arr) = current.as_array_mut()
                            && *idx < arr.len() {
                                arr[*idx] = value;
                                return Ok(());
                            }
                    }
                    PathSegment::Query { key, value: qval } => {
                        if let Some(arr) = current.as_array_mut() {
                            for item in arr.iter_mut() {
                                if item
                                    .get(key)
                                    .and_then(|v| v.as_str())
                                    .is_some_and(|v| v == qval)
                                {
                                    *item = value;
                                    return Ok(());
                                }
                            }
                        }
                    }
                }
            } else {
                // Navigate deeper, creating objects/arrays as needed
                current = match segment {
                    PathSegment::Property(name) => {
                        if !current.is_object() {
                            *current = JsonValue::Object(serde_json::Map::new());
                        }
                        let obj = current.as_object_mut().unwrap();
                        if !obj.contains_key(name) {
                            // Look ahead to determine type
                            let next_val = match &segments[i + 1] {
                                PathSegment::Index(_) | PathSegment::Query { .. } => {
                                    JsonValue::Array(Vec::new())
                                }
                                PathSegment::Property(_) => {
                                    JsonValue::Object(serde_json::Map::new())
                                }
                            };
                            obj.insert(name.clone(), next_val);
                        }
                        obj.get_mut(name).unwrap()
                    }
                    PathSegment::Index(idx) => {
                        let arr = current.as_array_mut().ok_or_else(|| {
                            PlayerError::BindingResolutionError {
                                binding: binding.to_string(),
                                reason: "Expected array".to_string(),
                            }
                        })?;
                        let len = arr.len();
                        arr.get_mut(*idx).ok_or_else(|| PlayerError::IndexOutOfBoundsError {
                            binding: binding.to_string(),
                            index: *idx,
                            length: len,
                        })?
                    }
                    PathSegment::Query { key, value: qval } => {
                        let arr = current.as_array_mut().ok_or_else(|| {
                            PlayerError::BindingResolutionError {
                                binding: binding.to_string(),
                                reason: "Query on non-array".to_string(),
                            }
                        })?;
                        arr.iter_mut()
                            .find(|item| {
                                item.get(key)
                                    .and_then(|v| v.as_str())
                                    .is_some_and(|v| v == qval)
                            })
                            .ok_or_else(|| PlayerError::QueryNoMatchError {
                                binding: binding.to_string(),
                                query: format!("{}={}", key, qval),
                            })?
                    }
                };
            }
        }

        Err(PlayerError::BindingResolutionError {
            binding: binding.to_string(),
            reason: "Failed to set value".to_string(),
        })
    }

    fn delete_at_path(&mut self, binding: &str) -> PlayerResult<()> {
        let segments = self.parse_simple_path(binding)?;
        if segments.is_empty() {
            self.data = JsonValue::Object(serde_json::Map::new());
            return Ok(());
        }

        // Navigate to parent
        let mut current = &mut self.data;
        let parent_segments = &segments[..segments.len() - 1];

        for segment in parent_segments {
            current = match segment {
                PathSegment::Property(name) => {
                    current.get_mut(name).ok_or_else(|| {
                        PlayerError::BindingResolutionError {
                            binding: binding.to_string(),
                            reason: format!("Property '{}' not found", name),
                        }
                    })?
                }
                PathSegment::Index(idx) => {
                    let arr = current.as_array_mut().ok_or_else(|| {
                        PlayerError::BindingResolutionError {
                            binding: binding.to_string(),
                            reason: "Expected array".to_string(),
                        }
                    })?;
                    let len = arr.len();
                    arr.get_mut(*idx).ok_or_else(|| PlayerError::IndexOutOfBoundsError {
                        binding: binding.to_string(),
                        index: *idx,
                        length: len,
                    })?
                }
                PathSegment::Query { key, value } => {
                    let arr = current.as_array_mut().ok_or_else(|| {
                        PlayerError::BindingResolutionError {
                            binding: binding.to_string(),
                            reason: "Query on non-array".to_string(),
                        }
                    })?;
                    arr.iter_mut()
                        .find(|item| {
                            item.get(key)
                                .and_then(|v| v.as_str())
                                .is_some_and(|v| v == value)
                        })
                        .ok_or_else(|| PlayerError::QueryNoMatchError {
                            binding: binding.to_string(),
                            query: format!("{}={}", key, value),
                        })?
                }
            };
        }

        // Delete the last segment
        match segments.last().unwrap() {
            PathSegment::Property(name) => {
                if let Some(obj) = current.as_object_mut() {
                    obj.remove(name);
                }
            }
            PathSegment::Index(idx) => {
                if let Some(arr) = current.as_array_mut()
                    && *idx < arr.len() {
                        arr.remove(*idx);
                    }
            }
            PathSegment::Query { key, value } => {
                if let Some(arr) = current.as_array_mut() {
                    arr.retain(|item| {
                        item
                            .get(key)
                            .and_then(|v| v.as_str()).is_none_or(|v| v != value)
                    });
                }
            }
        }

        Ok(())
    }

    fn parse_simple_path(&self, binding: &str) -> PlayerResult<Vec<PathSegment>> {
        let mut segments = Vec::new();
        let mut current = String::new();
        let chars = binding.chars();
        let mut in_bracket = false;

        for c in chars {
            match c {
                '.' if !in_bracket => {
                    if !current.is_empty() {
                        segments.push(PathSegment::Property(std::mem::take(&mut current)));
                    }
                }
                '[' => {
                    if !current.is_empty() {
                        segments.push(PathSegment::Property(std::mem::take(&mut current)));
                    }
                    in_bracket = true;
                }
                ']' => {
                    in_bracket = false;
                    let bracket_content = std::mem::take(&mut current);

                    // Check if it's an index or query
                    if let Ok(idx) = bracket_content.parse::<usize>() {
                        segments.push(PathSegment::Index(idx));
                    } else if let Some((key, value)) = bracket_content.split_once('=') {
                        let value = value.trim_matches('"').trim_matches('\'');
                        segments.push(PathSegment::Query {
                            key: key.to_string(),
                            value: value.to_string(),
                        });
                    } else {
                        // Treat as property name
                        segments.push(PathSegment::Property(bracket_content));
                    }
                }
                _ => {
                    current.push(c);
                }
            }
        }

        if !current.is_empty() {
            segments.push(PathSegment::Property(current));
        }

        Ok(segments)
    }
}

impl Default for DataStore {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
enum PathSegment {
    Property(String),
    Index(usize),
    Query { key: String, value: String },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_get_simple_path() {
        let mut store = DataStore::new();
        store.initialize(json!({
            "user": {
                "name": "Alice",
                "age": 30
            }
        }));

        assert_eq!(store.get("user.name").unwrap(), json!("Alice"));
        assert_eq!(store.get("user.age").unwrap(), json!(30));
    }

    #[test]
    fn test_get_array_index() {
        let mut store = DataStore::new();
        store.initialize(json!({
            "items": ["a", "b", "c"]
        }));

        assert_eq!(store.get("items[0]").unwrap(), json!("a"));
        assert_eq!(store.get("items[2]").unwrap(), json!("c"));
    }

    #[test]
    fn test_get_query() {
        let mut store = DataStore::new();
        store.initialize(json!({
            "users": [
                {"id": "1", "name": "Alice"},
                {"id": "2", "name": "Bob"}
            ]
        }));

        let result = store.get(r#"users[id="2"].name"#).unwrap();
        assert_eq!(result, json!("Bob"));
    }

    #[test]
    fn test_set_creates_path() {
        let mut store = DataStore::new();
        store.set("foo.bar.baz", json!("value")).unwrap();

        assert_eq!(store.get("foo.bar.baz").unwrap(), json!("value"));
    }

    #[test]
    fn test_subscriptions() {
        let mut store = DataStore::new();
        store.initialize(json!({"count": 0}));

        let sub_id = store.subscribe("count");
        store.set("count", json!(1)).unwrap();

        let changes = store.drain_changes();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].binding, "count");

        let affected = store.get_affected_subscriptions("count");
        assert!(affected.contains(&sub_id));

        store.unsubscribe(sub_id);
        let affected = store.get_affected_subscriptions("count");
        assert!(!affected.contains(&sub_id));
    }

    #[test]
    fn test_parent_subscriptions() {
        let mut store = DataStore::new();
        let sub_id = store.subscribe("user");

        // Change to user.name should affect subscriber to user
        let affected = store.get_affected_subscriptions("user.name");
        assert!(affected.contains(&sub_id));
    }
}
