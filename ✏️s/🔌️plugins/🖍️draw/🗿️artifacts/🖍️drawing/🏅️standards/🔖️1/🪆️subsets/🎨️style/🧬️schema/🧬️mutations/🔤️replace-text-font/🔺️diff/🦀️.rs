//! 🔺️ Sparse diff builder for `ReplaceTextFont`.
use semio_s_artifact_draw_drawing_diff::{diff_set_text_font, DrawingDiff};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode};

pub fn diff(payload: &super::mutation::ReplaceTextFont, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
    let target = [payload.layer_id.to_string_owner()];
    let text = match find_drawing_layer(base, &payload.layer_id) {
        Some(DrawingLayerNode::Text(text)) => text,
        Some(_) => return protocol::MutationOutcome::error("mutation.target-mismatch", "The target layer is not a text layer", target),
        None => return protocol::MutationOutcome::error("mutation.target-missing", "The target text layer does not exist", target),
    };
    if text.font == payload.font {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" font is unchanged.", payload.layer_id));
    }
    if payload.font.as_ref().is_some_and(|font| !font.valid()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A text font needs a family", target);
    }
    protocol::MutationOutcome::new(diff_set_text_font(&payload.layer_id, &payload.font))
}
