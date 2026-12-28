//! ↩️ Inverse for `ReplaceTextFont`: the font the text named before.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode};

pub fn inverse<Op: From<crate::replace_text_font::mutation::ReplaceTextFont>>(payload: &super::mutation::ReplaceTextFont, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match find_drawing_layer(base, &payload.layer_id) {
        Some(DrawingLayerNode::Text(text)) => vec![super::mutation::replace_text_font(payload.layer_id.clone(), text.font.clone())],
        _ => Vec::new(),
    })
}
