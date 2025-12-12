//! Template and Switch types
//!
//! Templates enable data-driven generation of assets from arrays.
//! Switches provide conditional asset selection based on expressions.

// Allow missing docs on enum variant fields - parent module handles this
#![allow(missing_docs)]

use super::{Asset, Expression, JsonValue};
use serde::{Deserialize, Serialize};

/// A template for generating assets from data arrays
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    /// Binding path to the data array
    pub data: String,

    /// Template value to repeat for each array item
    pub value: JsonValue,

    /// Whether to recompute when data changes
    #[serde(default)]
    pub dynamic: bool,

    /// Property name to store the output
    pub output: String,

    /// Where to place generated items relative to existing items
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<TemplatePlacement>,
}

/// Template placement strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TemplatePlacement {
    /// Add items before existing items
    Prepend,
    /// Add items after existing items (default)
    #[default]
    Append,
}

/// A single case in a switch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchCase {
    /// The asset to use if this case matches
    pub asset: Asset,

    /// Expression to evaluate, or `true` for default case
    #[serde(rename = "case")]
    pub condition: SwitchCondition,
}

/// Switch case condition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SwitchCondition {
    /// Always true (default case)
    Default(bool),
    /// Expression to evaluate
    Expression(Expression),
}

impl SwitchCondition {
    /// Check if this is a default case
    pub fn is_default(&self) -> bool {
        matches!(self, SwitchCondition::Default(true))
    }

    /// Get the expression if this is an expression condition
    pub fn as_expression(&self) -> Option<&Expression> {
        match self {
            SwitchCondition::Expression(e) => Some(e),
            _ => None,
        }
    }
}

/// A switch is a list of cases
pub type Switch = Vec<SwitchCase>;

/// Static switch - evaluated once on first render
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticSwitch {
    /// The switch cases
    #[serde(rename = "staticSwitch")]
    pub cases: Switch,
}

/// Dynamic switch - re-evaluated when data changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicSwitch {
    /// The switch cases
    #[serde(rename = "dynamicSwitch")]
    pub cases: Switch,
}

/// Either a static or dynamic switch
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AssetSwitch {
    Static(StaticSwitch),
    Dynamic(DynamicSwitch),
}

impl AssetSwitch {
    /// Get the switch cases
    pub fn cases(&self) -> &Switch {
        match self {
            AssetSwitch::Static(s) => &s.cases,
            AssetSwitch::Dynamic(d) => &d.cases,
        }
    }

    /// Check if this is a dynamic switch
    pub fn is_dynamic(&self) -> bool {
        matches!(self, AssetSwitch::Dynamic(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_template() {
        let json = r#"{
            "data": "items",
            "value": {
                "asset": {
                    "id": "item-_index_",
                    "type": "text",
                    "value": "{{items._index_.name}}"
                }
            },
            "output": "values",
            "dynamic": true
        }"#;

        let template: Template = serde_json::from_str(json).expect("Failed to parse template");
        assert_eq!(template.data, "items");
        assert_eq!(template.output, "values");
        assert!(template.dynamic);
    }

    #[test]
    fn test_parse_switch_case() {
        let json = r#"{
            "case": "@[{{user.role}} == 'admin']@",
            "asset": {
                "id": "admin-view",
                "type": "admin-panel"
            }
        }"#;

        let case: SwitchCase = serde_json::from_str(json).expect("Failed to parse switch case");
        assert_eq!(case.asset.id, "admin-view");
        assert!(!case.condition.is_default());
    }

    #[test]
    fn test_parse_default_case() {
        let json = r#"{
            "case": true,
            "asset": {
                "id": "default-view",
                "type": "user-panel"
            }
        }"#;

        let case: SwitchCase = serde_json::from_str(json).expect("Failed to parse default case");
        assert!(case.condition.is_default());
    }

    #[test]
    fn test_parse_static_switch() {
        let json = r#"[
            {
                "case": "@[{{user.type}} == 'premium']@",
                "asset": {
                    "id": "premium",
                    "type": "premium-view"
                }
            },
            {
                "case": true,
                "asset": {
                    "id": "standard",
                    "type": "standard-view"
                }
            }
        ]"#;

        let switch: Switch = serde_json::from_str(json).expect("Failed to parse switch");
        assert_eq!(switch.len(), 2);
        assert!(!switch[0].condition.is_default());
        assert!(switch[1].condition.is_default());
    }

    #[test]
    fn test_template_placement() {
        assert_eq!(
            serde_json::from_str::<TemplatePlacement>(r#""prepend""#).unwrap(),
            TemplatePlacement::Prepend
        );
        assert_eq!(
            serde_json::from_str::<TemplatePlacement>(r#""append""#).unwrap(),
            TemplatePlacement::Append
        );
    }
}
