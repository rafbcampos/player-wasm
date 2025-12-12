//! Flow and Asset type definitions
//!
//! A Flow is the top-level JSON payload that contains views, schema, data,
//! and navigation. Assets are the smallest units of UI interaction.

use super::{DynamicSwitch, JsonValue, Navigation, Schema, StaticSwitch, Template};
use crate::types::schema::Validation;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The top-level Flow JSON payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    /// Unique identifier for the flow
    pub id: String,

    /// List of views that can be displayed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub views: Option<Vec<View>>,

    /// Schema definitions for data types and validation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<Schema>,

    /// Initial data for the flow
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<JsonValue>,

    /// Navigation state machine
    pub navigation: Navigation,

    /// Additional properties (forward compatibility)
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

/// A View is an Asset with optional cross-field validations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    /// Unique identifier for the view
    pub id: String,

    /// The asset type
    #[serde(rename = "type")]
    pub asset_type: String,

    /// Cross-field validations for this view
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation: Option<Vec<Validation::CrossfieldReference>>,

    /// All other asset properties
    #[serde(flatten)]
    pub properties: HashMap<String, JsonValue>,
}

/// An Asset is the smallest unit of UI interaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    /// Unique identifier within the view
    pub id: String,

    /// Asset type determines rendering behavior
    #[serde(rename = "type")]
    pub asset_type: String,

    /// All other properties
    #[serde(flatten)]
    pub properties: HashMap<String, JsonValue>,
}

impl Asset {
    /// Get a property value
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        self.properties.get(key)
    }

    /// Get a property as a string
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.properties.get(key).and_then(|v| v.as_str())
    }

    /// Check if asset has a binding property
    pub fn binding(&self) -> Option<&str> {
        self.get_str("binding")
    }
}

/// An object containing an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetWrapper {
    /// The wrapped asset
    pub asset: Asset,

    /// Additional properties
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

/// An asset wrapper that can be an asset, static switch, or dynamic switch
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AssetWrapperOrSwitch {
    /// Direct asset wrapper
    Asset(AssetWrapper),
    /// Static switch (evaluated once)
    StaticSwitch(StaticSwitchWrapper),
    /// Dynamic switch (re-evaluated on data change)
    DynamicSwitch(DynamicSwitchWrapper),
}

/// Wrapper for a static switch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticSwitchWrapper {
    /// The static switch cases
    #[serde(rename = "staticSwitch")]
    pub static_switch: StaticSwitch,

    /// Additional properties
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

/// Wrapper for a dynamic switch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicSwitchWrapper {
    /// The dynamic switch cases
    #[serde(rename = "dynamicSwitch")]
    pub dynamic_switch: DynamicSwitch,

    /// Additional properties
    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

impl AssetWrapperOrSwitch {
    /// Check if this is an asset wrapper
    pub fn is_asset(&self) -> bool {
        matches!(self, Self::Asset(_))
    }

    /// Check if this is a static switch
    pub fn is_static_switch(&self) -> bool {
        matches!(self, Self::StaticSwitch(_))
    }

    /// Check if this is a dynamic switch
    pub fn is_dynamic_switch(&self) -> bool {
        matches!(self, Self::DynamicSwitch(_))
    }

    /// Get as asset wrapper if applicable
    pub fn as_asset(&self) -> Option<&AssetWrapper> {
        match self {
            Self::Asset(a) => Some(a),
            _ => None,
        }
    }
}

/// Object that can contain templates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Templatable {
    /// Templates to expand
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Vec<Template>>,

    /// Other properties
    #[serde(flatten)]
    pub properties: HashMap<String, JsonValue>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_flow() {
        let json = r#"{
            "id": "test-flow",
            "navigation": {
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
            }
        }"#;

        let flow: Flow = serde_json::from_str(json).expect("Failed to parse flow");
        assert_eq!(flow.id, "test-flow");
        assert!(flow.views.is_none());
        assert!(flow.schema.is_none());
    }

    #[test]
    fn test_parse_asset() {
        let json = r#"{
            "id": "text-1",
            "type": "text",
            "value": "Hello, World!",
            "binding": "foo.bar"
        }"#;

        let asset: Asset = serde_json::from_str(json).expect("Failed to parse asset");
        assert_eq!(asset.id, "text-1");
        assert_eq!(asset.asset_type, "text");
        assert_eq!(asset.get_str("value"), Some("Hello, World!"));
        assert_eq!(asset.binding(), Some("foo.bar"));
    }

    #[test]
    fn test_parse_view() {
        let json = r#"{
            "id": "view-1",
            "type": "collection",
            "values": [
                {
                    "asset": {
                        "id": "input-1",
                        "type": "input",
                        "binding": "name"
                    }
                }
            ]
        }"#;

        let view: View = serde_json::from_str(json).expect("Failed to parse view");
        assert_eq!(view.id, "view-1");
        assert_eq!(view.asset_type, "collection");
        assert!(view.properties.contains_key("values"));
    }
}
