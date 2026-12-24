//! 🔺️ Sparse diff builder for `ChangeLayerMaterial`.
use super::ChangeLayerMaterial;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayerPatch, CadLayersDelta, CadTextSet};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ChangeLayerMaterial, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(layer) = base.layers.iter().find(|layer| layer.id == payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    if payload.new_material.as_deref().is_some_and(|material| semio_s_artifact_cad_cad_model::snapshot::cad_material(material).is_none()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A layer material is a catalogue material.", [payload.layer_id.clone()]);
    }
    if layer.material == payload.new_material {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" already has that material.", payload.layer_id));
    }
    let patch = CadLayerPatch { material: Some(CadTextSet { value: payload.new_material.clone() }), ..Default::default() };
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::modification(payload.layer_id.clone(), patch)), ..Default::default() })
}
//#endregion 🔖️Diff
