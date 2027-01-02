//! ↩️ Captures the original Boolean operand order.
use semio_s_artifact_draw_drawing_model::{find_drawing_layer,DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
/// ↩️ Builds the inverse from the pre-mutation snapshot.
pub fn inverse<Op:From<super::mutation::ReplaceBooleanOperands>>(payload:&super::mutation::ReplaceBooleanOperands,base:&DrawingSnapshot)->Result<Vec<Op>,semio_framework_value::ValueError>{
    Ok(match find_drawing_layer(base,&payload.layer_id){Some(DrawingLayerNode::Boolean(boolean))=>vec![super::mutation::replace_boolean_operands(payload.layer_id.clone(),boolean.children.clone())],_=>Vec::new()})
}
