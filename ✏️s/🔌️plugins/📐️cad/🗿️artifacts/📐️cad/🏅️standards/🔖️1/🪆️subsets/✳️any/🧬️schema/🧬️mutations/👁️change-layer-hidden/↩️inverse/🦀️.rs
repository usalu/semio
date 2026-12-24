//! ↩️ Inverse for `ChangeLayerHidden` — recovers the pre-mutation value from `base`.
use super::ChangeLayerHidden;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::change_layer_hidden::ChangeLayerHidden>>(payload: &ChangeLayerHidden, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.layers.iter().find(|layer| layer.id == payload.layer_id).map(|layer| vec![Op::from(ChangeLayerHidden { layer_id: payload.layer_id.clone(), new_hidden: layer.hidden })]).unwrap_or_default())
}
//#endregion 🔖️Inverse
