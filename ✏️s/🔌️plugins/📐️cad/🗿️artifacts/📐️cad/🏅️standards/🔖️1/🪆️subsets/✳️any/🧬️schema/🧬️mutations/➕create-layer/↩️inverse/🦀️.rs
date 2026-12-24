//! ↩️ Inverse for `CreateLayer` — always a `delete-layer` of the created id.
use super::CreateLayer;
use crate::delete_layer;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::delete_layer::DeleteLayer>>(payload: &CreateLayer, _base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(vec![Op::from(delete_layer::DeleteLayer { layer_id: payload.layer.id.clone() })])
}
//#endregion 🔖️Inverse
