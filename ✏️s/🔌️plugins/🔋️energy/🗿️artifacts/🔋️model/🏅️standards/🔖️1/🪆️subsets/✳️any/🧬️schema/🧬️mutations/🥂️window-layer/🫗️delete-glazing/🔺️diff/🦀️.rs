//! 🔺️ Sparse diff builder for `DeleteGlazingMaterial`, built from the payload and BASE.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::DeleteGlazingMaterial, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if !base.model.glazing_materials.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("GlazingMaterial {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    }
    if base.model.constructions.iter().any(|construction| construction.layer_material_ids.contains(&payload.id)) {
        return protocol::MutationOutcome::error("mutation.target-referenced", format!("GlazingMaterial {} is still a layer of a construction.", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { glazing_materials: Rows::removing(&base.model.glazing_materials, &payload.id), ..Default::default() }))
}
//#endregion 🔖️Diff
