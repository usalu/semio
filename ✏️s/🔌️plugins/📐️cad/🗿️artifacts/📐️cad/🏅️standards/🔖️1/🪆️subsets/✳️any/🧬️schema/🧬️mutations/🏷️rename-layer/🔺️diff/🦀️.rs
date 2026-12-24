//! 🔺️ Sparse diff builder for `RenameLayer`.
use super::RenameLayer;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayerPatch, CadLayersDelta};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &RenameLayer, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(layer) = base.layers.iter().find(|layer| layer.id == payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    if payload.new_name.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A layer needs a name.", [payload.layer_id.clone()]);
    }
    if layer.name == payload.new_name {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" already has that name.", payload.layer_id));
    }
    let patch = CadLayerPatch { name: Some(payload.new_name.clone()), ..Default::default() };
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::modification(payload.layer_id.clone(), patch)), ..Default::default() })
}
//#endregion 🔖️Diff
