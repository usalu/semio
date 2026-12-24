//! ↩️ Inverse for `ReorderLayer` — recovers the pre-mutation value from `base`.
use super::ReorderLayer;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::reorder_layer::ReorderLayer>>(payload: &ReorderLayer, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.layers.iter().position(|layer| layer.id == payload.layer_id).map(|index| vec![Op::from(ReorderLayer { layer_id: payload.layer_id.clone(), new_index: u32::try_from(index).unwrap_or(u32::MAX) })]).unwrap_or_default())
}
//#endregion 🔖️Inverse
