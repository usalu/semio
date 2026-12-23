//! 🎯️ Which layers a whole-selection verb reaches: every visible, unlocked top-level layer.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use std::collections::BTreeSet;

/// 🫳️ Whether `layer` or one of its descendants is named by `selected`.
fn holds(layer: &DrawingLayerNode, selected: &BTreeSet<&str>) -> bool {
    let mut stack = vec![layer];
    while let Some(layer) = stack.pop() {
        if selected.contains(layer_base(layer).id.to_string_owner().as_str()) { return true; }
        if let DrawingLayerNode::Group(group) = layer { stack.extend(group.children.iter()); }
    }
    false
}

/// ✅️ The select-all set in paint order; a group stands for its children.
pub fn select_all(document: &DrawingSnapshot) -> Vec<String> {
    document.layers.iter().map(layer_base).filter(|base| base.visible && !base.locked).map(|base| base.id.to_string_owner()).collect()
}

/// 🔁️ The select-all set without every layer the selection already touches.
pub fn invert(document: &DrawingSnapshot, selected: &[String]) -> Vec<String> {
    let selected = selected.iter().map(String::as_str).collect::<BTreeSet<_>>();
    document.layers.iter().filter(|layer| {
        let base = layer_base(layer);
        base.visible && !base.locked && !holds(layer, &selected)
    }).map(|layer| layer_base(layer).id.to_string_owner()).collect()
}
