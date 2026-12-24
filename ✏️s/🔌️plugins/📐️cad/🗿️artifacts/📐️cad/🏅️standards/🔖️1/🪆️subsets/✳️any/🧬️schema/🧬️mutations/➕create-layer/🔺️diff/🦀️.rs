//! 🔺️ Sparse diff builder for `CreateLayer`.
use super::CreateLayer;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadLayersDelta};
use semio_s_artifact_cad_cad_model::{snapshot::cad_color, snapshot::cad_material, snapshot::CadSnapshot};

//#region 🔖️Diff
pub fn diff(payload: &CreateLayer, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let layer = &payload.layer;
    if base.layers.iter().any(|known| known.id == layer.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A layer with id \"{}\" already exists.", layer.id), [layer.id.clone()]);
    }
    let valid = !layer.id.is_empty() && layer.color.as_ref().is_none_or(|color| cad_color(color).as_ref() == Some(color)) && layer.material.as_deref().is_none_or(|material| cad_material(material).is_some());
    if !valid {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Layer \"{}\" needs an id, a canonical colour and a catalogue material.", layer.id), [layer.id.clone()]);
    }
    let index = payload.index.map_or(base.layers.len(), |index| index as usize);
    if index > base.layers.len() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Layer insertion index {index} exceeds the {} existing layers.", base.layers.len()), [layer.id.clone()]);
    }
    protocol::MutationOutcome::new(CadDiff { layers: Some(CadLayersDelta::insertion(index, layer.clone())), ..Default::default() })
}
//#endregion 🔖️Diff
