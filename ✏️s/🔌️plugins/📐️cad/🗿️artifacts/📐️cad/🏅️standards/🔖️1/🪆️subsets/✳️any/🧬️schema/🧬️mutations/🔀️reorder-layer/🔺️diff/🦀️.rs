//! 🔺️ Sparse diff builder for `ReorderLayer`.
use super::ReorderLayer;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayersDelta};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ReorderLayer, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(from) = base.layers.iter().position(|layer| layer.id == payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    let to = payload.new_index as usize;
    if to >= base.layers.len() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Layer position {to} exceeds the {} existing layers.", base.layers.len()), [payload.layer_id.clone()]);
    }
    if from == to {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" already stands there.", payload.layer_id));
    }
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::relocation(&base.layers, from, to)), ..Default::default() })
}
//#endregion 🔖️Diff
