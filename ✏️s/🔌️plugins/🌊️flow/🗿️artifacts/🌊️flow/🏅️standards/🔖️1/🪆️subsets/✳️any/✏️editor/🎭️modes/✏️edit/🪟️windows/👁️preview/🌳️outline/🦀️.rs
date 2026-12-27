//! 🌳️ The keyboard outline of the drawing nodes visible in the Flow preview.
use super::{flow_graph_node_target_id, FLOW_INTERACTION_GRAPH, FLOW_PREVIEW_NODE_GRANULARITY};
use semio_framework_pack_json::{Object, Value};

const ROW_LIMIT: usize = 100;

/// ♿️ Names each visible pick target once, using the same node selection as the graph.
pub fn preview_outline(layers: &[Value], names: &[(String, String)], selected: &[String], paged: Option<(&str, u64)>, locale: semio_plugin::Locale) -> Option<Value> {
    preview_outline_targets(layers.iter().filter_map(|layer| layer.get("pickId").and_then(Value::as_str)), names, selected, paged, locale)
}

/// 🌍️ Builds an outline from the pick targets of the rendered objects.
pub(super) fn preview_outline_targets<'a>(targets: impl Iterator<Item = &'a str>, names: &[(String, String)], selected: &[String], paged: Option<(&str, u64)>, locale: semio_plugin::Locale) -> Option<Value> {
    let targets: std::collections::BTreeSet<&str> = targets.collect();
    let anchor_id = selected.first().map_or("", String::as_str);
    let selected: std::collections::BTreeSet<&str> = selected.iter().map(String::as_str).collect();
    let mut seen = std::collections::BTreeSet::new();
    let entries: Vec<_> = names.iter().filter_map(|(id, label)| {
        let target = flow_graph_node_target_id(id);
        if !targets.contains(target.as_str()) || !seen.insert(target.clone()) { return None; }
        Some((id, label, target))
    }).collect();
    if entries.is_empty() { return None; }
    let count = entries.iter().filter(|(id, _, _)| selected.contains(id.as_str())).count();
    let anchor = entries.iter().position(|(id, _, _)| selected.contains(id.as_str())).unwrap_or(0);
    let paged = paged.filter(|(held, _)| *held == anchor_id).map(|(_, offset)| usize::try_from(offset).unwrap_or(usize::MAX));
    let offset = paged.unwrap_or_else(|| anchor.saturating_sub(ROW_LIMIT / 2)).min(entries.len().saturating_sub(ROW_LIMIT));
    let end = offset.saturating_add(ROW_LIMIT).min(entries.len());
    let rows = entries[offset..end].iter().map(|(id, label, target)| {
        let row: Object = [("id".into(), target.clone().into()), ("label".into(), (*label).clone().into()), ("selected".into(), selected.contains(id.as_str()).into())].into_iter().collect();
        Value::Object(row)
    }).collect();
    let page: Object = [("action".into(), "setPreviewOutlinePage".into()), ("anchor".into(), anchor_id.into()), ("step".into(), Value::from((ROW_LIMIT / 2) as f64)), ("earlier".into(), semio_plugin::surface_name(locale, "Earlier", "Zurück").into()), ("later".into(), semio_plugin::surface_name(locale, "Later", "Weiter").into())].into_iter().collect();
    let outline: Object = [
        ("label".into(), semio_plugin::surface_name(locale, "Drawing preview objects", "Objekte der Zeichnungsvorschau").into()),
        ("hint".into(), semio_plugin::surface_name(locale, "Use arrow keys to navigate, Space to toggle selection, and Enter to select.", "Mit den Pfeiltasten navigieren, mit der Leertaste die Auswahl umschalten und mit Enter auswählen.").into()),
        ("domainId".into(), FLOW_INTERACTION_GRAPH.into()), ("granularity".into(), FLOW_PREVIEW_NODE_GRANULARITY.into()),
        ("total".into(), Value::from(entries.len() as f64)), ("offset".into(), Value::from(offset as f64)), ("rows".into(), Value::Array(rows)),
        ("before".into(), offset.checked_sub(1).map_or(Value::Null, |i| entries[i].2.clone().into())), ("after".into(), entries.get(end).map_or(Value::Null, |entry| entry.2.clone().into())),
        ("summary".into(), format!("{} {}", count, semio_plugin::surface_name(locale, "selected", "ausgewählt")).into()), ("page".into(), Value::Object(page)),
    ].into_iter().collect();
    Some(Value::Object(outline))
}

#[cfg(test)]
#[path = "🧪️.rs"]
mod tests;
