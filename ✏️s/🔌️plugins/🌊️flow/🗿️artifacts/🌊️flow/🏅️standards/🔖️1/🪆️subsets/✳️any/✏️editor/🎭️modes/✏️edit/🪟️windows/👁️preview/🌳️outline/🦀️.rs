//! 🌳️ The keyboard outline of the drawing nodes visible in the Flow preview.
use super::{flow_graph_node_target_id, FLOW_INTERACTION_GRAPH, FLOW_PREVIEW_NODE_GRANULARITY};
use semio_framework_pack_json::{Object, Value};

/// ♿️ Names each visible pick target once, using the same node selection as the graph.
pub fn preview_outline(layers: &[Value], names: &[(String, String)], selected: &[String], locale: semio_plugin::Locale) -> Option<Value> {
    preview_outline_targets(layers.iter().filter_map(|layer| layer.get("pickId").and_then(Value::as_str)), names, selected, locale)
}

/// 🌍️ Builds the same outline from the retained world objects and drawing planes actually emitted.
pub fn world_preview_outline(instances_json: &str, planes_json: Option<&str>, names: &[(String, String)], selected: &[String], locale: semio_plugin::Locale) -> Option<Value> {
    let instances = semio_framework_pack_json::parse(instances_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or(Value::Null);
    let planes = planes_json.and_then(|json| semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).unwrap_or(Value::Null);
    let targets = instances.as_array().into_iter().flatten().chain(planes.as_array().into_iter().flatten()).filter_map(|item| item.get("interactionId").and_then(Value::as_str));
    preview_outline_targets(targets, names, selected, locale)
}

fn preview_outline_targets<'a>(targets: impl Iterator<Item = &'a str>, names: &[(String, String)], selected: &[String], locale: semio_plugin::Locale) -> Option<Value> {
    let targets: std::collections::BTreeSet<&str> = targets.collect();
    let selected: std::collections::BTreeSet<&str> = selected.iter().map(String::as_str).collect();
    let mut seen = std::collections::BTreeSet::new();
    let rows: Vec<Value> = names.iter().filter_map(|(id, label)| {
        let target = flow_graph_node_target_id(id);
        if !targets.contains(target.as_str()) || !seen.insert(target.clone()) { return None; }
        let row: Object = [("id".into(), target.into()), ("label".into(), label.clone().into()), ("selected".into(), selected.contains(id.as_str()).into())].into_iter().collect();
        Some(Value::Object(row))
    }).collect();
    if rows.is_empty() { return None; }
    let count = rows.iter().filter(|row| row.get("selected").and_then(Value::as_bool) == Some(true)).count();
    let page: Object = [("domainId".into(), FLOW_INTERACTION_GRAPH.into()), ("granularity".into(), FLOW_PREVIEW_NODE_GRANULARITY.into()), ("keep".into(), Value::Array(Vec::new())), ("anchor".into(), "".into()), ("step".into(), Value::from(0.0))].into_iter().collect();
    let outline: Object = [
        ("label".into(), semio_plugin::surface_name(locale, "Drawing preview objects", "Objekte der Zeichnungsvorschau").into()),
        ("hint".into(), semio_plugin::surface_name(locale, "Use arrow keys to navigate, Space to toggle selection, and Enter to select.", "Mit den Pfeiltasten navigieren, mit der Leertaste die Auswahl umschalten und mit Enter auswählen.").into()),
        ("domainId".into(), FLOW_INTERACTION_GRAPH.into()), ("granularity".into(), FLOW_PREVIEW_NODE_GRANULARITY.into()),
        ("total".into(), Value::from(rows.len() as f64)), ("offset".into(), Value::from(0.0)), ("rows".into(), Value::Array(rows)),
        ("before".into(), Value::Null), ("after".into(), Value::Null),
        ("summary".into(), format!("{} {}", count, semio_plugin::surface_name(locale, "selected", "ausgewählt")).into()), ("page".into(), Value::Object(page)),
    ].into_iter().collect();
    Some(Value::Object(outline))
}

#[cfg(test)]
#[path = "🧪️.rs"]
mod tests;
