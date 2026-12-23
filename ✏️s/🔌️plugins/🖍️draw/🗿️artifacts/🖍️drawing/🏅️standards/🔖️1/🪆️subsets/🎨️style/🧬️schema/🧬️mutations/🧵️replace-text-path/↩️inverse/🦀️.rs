//! ↩️ Inverse for `ReplaceTextPath` — the OLD path binding captured from BASE.

use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::replace_text_path::mutation::ReplaceTextPath>>(payload: &super::mutation::ReplaceTextPath, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match find_drawing_layer(base, &payload.layer_id) {
        Some(DrawingLayerNode::Text(text)) => vec![super::mutation::replace_text_path(payload.layer_id.clone(), text.path.clone())],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
