//! Template expansion

use crate::data::DataModel;
use crate::error::{PlayerError, PlayerResult};
use crate::types::template::{Template, TemplatePlacement};
use crate::types::JsonValue;

/// Expand a template
pub fn expand_template(
    template: &Template,
    data: &DataModel,
    index_placeholder: &str,
) -> PlayerResult<Vec<JsonValue>> {
    // Get the data array
    let data_array = data.get(&template.data)?;
    let items = data_array.as_array().ok_or_else(|| {
        PlayerError::TemplateExpansionError {
            binding: template.data.clone(),
            reason: "Template data is not an array".to_string(),
        }
    })?;

    let mut expanded = Vec::with_capacity(items.len());

    for (index, _item) in items.iter().enumerate() {
        // Clone the template value and replace index placeholder
        let mut value = template.value.clone();
        replace_index_placeholder(&mut value, index_placeholder, index);
        expanded.push(value);
    }

    Ok(expanded)
}

/// Replace index placeholder in a JSON value
fn replace_index_placeholder(value: &mut JsonValue, placeholder: &str, index: usize) {
    match value {
        JsonValue::String(s) => {
            *s = s.replace(placeholder, &index.to_string());
        }
        JsonValue::Array(arr) => {
            for item in arr {
                replace_index_placeholder(item, placeholder, index);
            }
        }
        JsonValue::Object(obj) => {
            for (_, v) in obj.iter_mut() {
                replace_index_placeholder(v, placeholder, index);
            }
        }
        _ => {}
    }
}

/// Apply template expansion to an object
pub fn apply_template_expansion(
    obj: &mut serde_json::Map<String, JsonValue>,
    data: &DataModel,
) -> PlayerResult<()> {
    // Check for template property
    let templates = match obj.remove("template") {
        Some(JsonValue::Array(arr)) => arr,
        Some(other) => vec![other],
        None => return Ok(()),
    };

    for template_value in templates {
        let template: Template = serde_json::from_value(template_value).map_err(|e| {
            PlayerError::TemplateExpansionError {
                binding: "unknown".to_string(),
                reason: format!("Invalid template: {}", e),
            }
        })?;

        let expanded = expand_template(&template, data, "_index_")?;
        let output_key = template.output.clone();

        // Get or create the output array
        let output = obj
            .entry(output_key)
            .or_insert_with(|| JsonValue::Array(Vec::new()));

        if let JsonValue::Array(output_arr) = output {
            match template.placement.unwrap_or_default() {
                TemplatePlacement::Append => {
                    output_arr.extend(expanded);
                }
                TemplatePlacement::Prepend => {
                    let mut new_arr = expanded;
                    new_arr.append(output_arr);
                    *output_arr = new_arr;
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_expand_template() {
        let model = DataModel::new(None);
        model.initialize(json!({
            "items": [
                {"id": "1", "name": "Item 1"},
                {"id": "2", "name": "Item 2"},
                {"id": "3", "name": "Item 3"}
            ]
        }));

        let template = Template {
            data: "items".to_string(),
            value: json!({
                "asset": {
                    "id": "item-_index_",
                    "type": "text",
                    "value": "{{items._index_.name}}"
                }
            }),
            dynamic: false,
            output: "values".to_string(),
            placement: None,
        };

        let expanded = expand_template(&template, &model, "_index_").unwrap();

        assert_eq!(expanded.len(), 3);
        assert_eq!(expanded[0]["asset"]["id"], "item-0");
        assert_eq!(expanded[1]["asset"]["id"], "item-1");
        assert_eq!(expanded[2]["asset"]["id"], "item-2");
    }

    #[test]
    fn test_apply_template_expansion() {
        let model = DataModel::new(None);
        model.initialize(json!({
            "items": ["a", "b", "c"]
        }));

        let mut obj: serde_json::Map<String, JsonValue> = serde_json::from_value(json!({
            "id": "collection",
            "type": "collection",
            "template": [{
                "data": "items",
                "value": {"asset": {"id": "item-_index_", "type": "text"}},
                "output": "values"
            }]
        }))
        .unwrap();

        apply_template_expansion(&mut obj, &model).unwrap();

        assert!(obj.contains_key("values"));
        let values = obj["values"].as_array().unwrap();
        assert_eq!(values.len(), 3);
    }
}
