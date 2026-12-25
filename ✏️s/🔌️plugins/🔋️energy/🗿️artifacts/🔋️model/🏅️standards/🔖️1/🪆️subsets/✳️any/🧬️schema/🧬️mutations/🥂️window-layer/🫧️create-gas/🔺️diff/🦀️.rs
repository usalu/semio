//! 🔺️ Sparse diff builder for `CreateGasMaterial`, built from the payload and BASE.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
/// 📏️ Whether the thickness lies outside its authored bounds.
pub fn inadmissible(payload: &super::CreateGasMaterial) -> bool {
    !payload.thickness_m.is_finite() || payload.thickness_m <= 0.0
}

pub fn diff(payload: &super::CreateGasMaterial, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.gas_materials.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("GasMaterial {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.gas_materials.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the list of {}.", payload.index, base.model.gas_materials.len()), [payload.id.0.to_string()]);
    }
    if inadmissible(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A gas material needs a positive thickness.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { gas_materials: Rows::inserting(payload.index as usize, crate::model::GasMaterial {
            id: payload.id,
            name: payload.name.clone(),
            thickness_m: payload.thickness_m,
            gas: payload.gas,
        }), ..Default::default() }))
}
//#endregion 🔖️Diff
