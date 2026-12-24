//! 🔺️ Sparse diff builder for `DeleteLayer`.
use super::DeleteLayer;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayersDelta};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &DeleteLayer, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(index) = base.layers.iter().position(|layer| layer.id == payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::removal(&base.layers, index)), ..Default::default() })
}
//#endregion 🔖️Diff
