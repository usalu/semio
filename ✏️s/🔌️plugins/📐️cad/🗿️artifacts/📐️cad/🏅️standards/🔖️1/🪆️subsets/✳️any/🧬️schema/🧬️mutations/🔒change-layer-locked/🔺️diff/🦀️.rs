//! 🔺️ Sparse diff builder for `ChangeLayerLocked`.
use super::ChangeLayerLocked;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayerPatch, CadLayersDelta};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ChangeLayerLocked, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(layer) = base.layers.iter().find(|layer| layer.id == payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    if layer.locked == payload.new_locked {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" already has that lock state.", payload.layer_id));
    }
    let patch = CadLayerPatch { locked: Some(payload.new_locked), ..Default::default() };
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::modification(payload.layer_id.clone(), patch)), ..Default::default() })
}
//#endregion 🔖️Diff
