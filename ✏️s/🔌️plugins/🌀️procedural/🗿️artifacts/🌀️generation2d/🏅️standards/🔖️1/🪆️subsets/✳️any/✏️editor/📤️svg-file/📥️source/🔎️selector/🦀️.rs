//! 🔎️ The drawings the committed evaluation delivers into output widgets, in wire order and list order, each once,
//! however deeply delivered lists and dictionaries nest them.

use semio_framework_artifact_flow_flow::{FlowHostSnapshot, Widget};
use semio_os_flow::neural::{Dictionary, EvalChannels, Value};

/// 📏️ Deepest dictionary nesting searched.
const MAXIMUM_DEPTH: usize = 32;

/// ▶️ Appends the drawing handles one wire delivers; a wire that does not feed an output widget delivers none.
pub fn delivered_drawing_handles(snapshot: &FlowHostSnapshot, channels: &EvalChannels, wire: usize, handles: &mut Vec<String>) -> Result<(), &'static str> {
    let Some(wire) = snapshot.synapses.get(wire) else { return Ok(()) };
    if !snapshot.widgets.iter().any(|widget| matches!(widget, Widget::OutputPreview { id, .. } | Widget::OutputExport { id, .. } if *id == wire.to)) {
        return Ok(());
    }
    let Some(node) = channels.outputs.get(wire.from.as_str()) else { return Ok(()) };
    if wire.from_port.is_empty() {
        return collect(node, 0, handles);
    }
    match node.get(&wire.from_port) {
        Some(Value::Dictionary(delivered)) => collect(delivered, 0, handles),
        _ => Ok(()),
    }
}

fn collect(dictionary: &Dictionary, depth: usize, handles: &mut Vec<String>) -> Result<(), &'static str> {
    if depth > MAXIMUM_DEPTH {
        return Err("the delivered drawings nest too deeply / die gelieferten Zeichnungen sind zu tief verschachtelt");
    }
    if dictionary.schema() == Some("draw.drawing") {
        if let Some(handle) = dictionary.get("handle").and_then(Value::as_atom).and_then(|atom| atom.as_str()) {
            if !handles.iter().any(|held| held == handle) {
                handles.push(handle.to_string());
            }
        }
    }
    let mut children: Vec<(&String, &Dictionary)> = dictionary.iter().filter_map(|(key, value)| match value {
        Value::Dictionary(child) => Some((key, child)),
        Value::Atom(_) => None,
    }).collect();
    children.sort_by_key(|(key, _)| (key.parse::<usize>().ok(), key.as_str()));
    for (_, child) in children {
        collect(child, depth + 1, handles)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
