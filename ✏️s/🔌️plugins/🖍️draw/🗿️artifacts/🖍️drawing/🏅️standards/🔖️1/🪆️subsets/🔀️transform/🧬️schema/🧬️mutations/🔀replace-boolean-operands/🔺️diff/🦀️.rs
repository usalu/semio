//! 🔺️ Validated ordered Boolean operand patch.
use semio_s_artifact_draw_drawing_diff::{diff_set_boolean_operands,DrawingDiff};
use semio_s_artifact_draw_drawing_model::{find_drawing_layer,layer_id,DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 🔎️ Rejects missing dependencies and paths back to the edited Boolean layer.
pub fn diff(payload:&super::mutation::ReplaceBooleanOperands,base:&DrawingSnapshot)->protocol::MutationOutcome<DrawingDiff>{
    let target=[payload.layer_id.to_string_owner()];
    let boolean=match find_drawing_layer(base,&payload.layer_id){Some(DrawingLayerNode::Boolean(value))=>value,Some(_)=>return protocol::MutationOutcome::error("mutation.target-mismatch","The target layer is not Boolean",target),None=>return protocol::MutationOutcome::error("mutation.target-missing","The target Boolean layer does not exist",target)};
    if boolean.children==payload.operands{return protocol::MutationOutcome::empty().warning("mutation.no-op","Boolean operands are unchanged");}
    let mut pending:Vec<String>=payload.operands.iter().map(|id|id.to_string_owner()).collect();
    let mut seen=std::collections::BTreeSet::new();
    while let Some(id)=pending.pop(){
        if id==payload.layer_id.to_string_owner(){return protocol::MutationOutcome::error("mutation.invariant","Boolean and group dependencies must not contain cycles",target);}
        if !seen.insert(id.clone()){continue;}
        match find_drawing_layer(base,&id){
            Some(DrawingLayerNode::Group(group))=>pending.extend(group.children.iter().map(|child|layer_id(child).to_string_owner())),
            Some(DrawingLayerNode::Boolean(boolean))=>pending.extend(boolean.children.iter().map(|child|child.to_string_owner())),
            Some(_)=>{},
            None=>return protocol::MutationOutcome::error("mutation.target-missing","Boolean operand does not exist",[id]),
        }
    }
    protocol::MutationOutcome::new(diff_set_boolean_operands(&payload.layer_id,&payload.operands))
}
