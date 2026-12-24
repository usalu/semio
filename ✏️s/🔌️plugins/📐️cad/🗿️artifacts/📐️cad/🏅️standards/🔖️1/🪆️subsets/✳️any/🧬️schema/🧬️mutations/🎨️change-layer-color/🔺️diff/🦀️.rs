//! 🔺️ Sparse diff builder for `ChangeLayerColor`.
use super::ChangeLayerColor;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayerPatch, CadLayersDelta, CadTextSet};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ChangeLayerColor, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(layer) = base.layers.iter().find(|layer| layer.id == payload.layer_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Layer \"{}\" does not exist.", payload.layer_id), [payload.layer_id.clone()]);
    };
    if payload.new_color.as_ref().is_some_and(|color| semio_s_artifact_cad_cad_model::snapshot::cad_color(color).as_ref() != Some(color)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A layer colour is a canonical #rrggbb text.", [payload.layer_id.clone()]);
    }
    if layer.color == payload.new_color {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Layer \"{}\" already has that colour.", payload.layer_id));
    }
    let patch = CadLayerPatch { color: Some(CadTextSet { value: payload.new_color.clone() }), ..Default::default() };
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::modification(payload.layer_id.clone(), patch)), ..Default::default() })
}
//#endregion 🔖️Diff
