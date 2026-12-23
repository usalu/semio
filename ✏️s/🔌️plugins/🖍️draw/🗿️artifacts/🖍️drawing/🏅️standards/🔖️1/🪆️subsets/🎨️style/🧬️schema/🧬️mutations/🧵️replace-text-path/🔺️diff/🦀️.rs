//! 🔺️ Sparse diff builder for `ReplaceTextPath`.
use semio_s_artifact_draw_drawing_diff::{diff_set_text_path, DrawingDiff};
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::mutation::ReplaceTextPath, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
    let target = [payload.layer_id.to_string_owner()];
    let text = match find_drawing_layer(base, &payload.layer_id) {
        Some(DrawingLayerNode::Text(text)) => text,
        Some(_) => return protocol::MutationOutcome::error("mutation.target-mismatch", "The target layer is not a text layer", target),
        None => return protocol::MutationOutcome::error("mutation.target-missing", "The target text layer does not exist", target),
    };
    if text.path == payload.path {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" path is unchanged.", payload.layer_id));
    }
    if let Some(path) = &payload.path {
        if !path.valid() {
            return protocol::MutationOutcome::fatal("mutation.invariant", "Text path needs a target layer and an admitted start offset", target);
        }
        if !matches!(find_drawing_layer(base, &path.layer_id), Some(DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_))) {
            return protocol::MutationOutcome::error("mutation.target-mismatch", "Text can only follow an existing path or shape layer", [path.layer_id.to_string_owner()]);
        }
    }
    protocol::MutationOutcome::new(diff_set_text_path(&payload.layer_id, &payload.path))
}
//#endregion 🔖️Diff
