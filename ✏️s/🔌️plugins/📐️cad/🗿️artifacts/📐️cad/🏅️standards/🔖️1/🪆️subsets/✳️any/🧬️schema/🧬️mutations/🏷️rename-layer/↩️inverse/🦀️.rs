//! ↩️ Inverse for `RenameLayer` — recovers the pre-mutation value from `base`.
use super::RenameLayer;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::rename_layer::RenameLayer>>(payload: &RenameLayer, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.layers.iter().find(|layer| layer.id == payload.layer_id).map(|layer| vec![Op::from(RenameLayer { layer_id: payload.layer_id.clone(), new_name: layer.name.clone() })]).unwrap_or_default())
}
//#endregion 🔖️Inverse
