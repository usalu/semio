//! 🧵️ Attach text to path and Detach: one selected text follows the one selected path or shape, or selected texts return to a straight line.
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::selection_actions::{attachable, detachable};
use semio_s_artifact_draw_drawing_model::text_path::{DrawingTextPath, DrawingTextPathSide};
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_style::replace_text_path::mutation::replace_text_path;

pub const OPERATIONS: [&str; 2] = ["attachTextToPath", "detachTextFromPath"];

/// 🧭️ The mutations of one of [`OPERATIONS`] on the selected layers.
pub fn plan(selected: &[&DrawingLayerNode], operation: &str) -> Result<Vec<DrawingMutation>, Fault> {
    if operation == "detachTextFromPath" {
        if !detachable(selected) { return Err(Fault::from("drawing.text.on-path")); }
        return Ok(selected.iter().filter(|layer| matches!(layer, DrawingLayerNode::Text(text) if text.path.is_some())).map(|layer| replace_text_path(layer_base(layer).id.clone(), None)).collect());
    }
    if !attachable(selected) { return Err(Fault::from("drawing.text.and-path")); }
    let text = selected.iter().find(|layer| matches!(layer, DrawingLayerNode::Text(_)));
    let guide = selected.iter().find(|layer| !matches!(layer, DrawingLayerNode::Text(_)));
    Ok(text.zip(guide).map(|(text, guide)| replace_text_path(layer_base(text).id.clone(), Some(DrawingTextPath { layer_id: layer_base(guide).id.clone(), start_offset: 0.0, side: DrawingTextPathSide::Left }))).into_iter().collect())
}
