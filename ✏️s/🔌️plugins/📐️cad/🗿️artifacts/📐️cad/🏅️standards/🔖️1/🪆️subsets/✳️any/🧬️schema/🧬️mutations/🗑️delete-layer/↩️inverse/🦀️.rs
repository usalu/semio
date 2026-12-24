//! ↩️ Inverse for `DeleteLayer` — re-creates the removed layer at its position.
use super::DeleteLayer;
use crate::create_layer;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::create_layer::CreateLayer>>(payload: &DeleteLayer, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.layers
        .iter()
        .position(|layer| layer.id == payload.layer_id)
        .map(|index| vec![Op::from(create_layer::CreateLayer { layer: base.layers[index].clone(), index: u32::try_from(index).ok() })])
        .unwrap_or_default())
}
//#endregion 🔖️Inverse
