//! 🔺️ Sparse diff builder for `DeleteGasMaterial`, built from the payload and BASE.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::DeleteGasMaterial, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if !base.model.gas_materials.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("GasMaterial {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    }
    if base.model.constructions.iter().any(|construction| construction.layer_material_ids.contains(&payload.id)) {
        return protocol::MutationOutcome::error("mutation.target-referenced", format!("GasMaterial {} is still a layer of a construction.", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { gas_materials: Rows::removing(&base.model.gas_materials, &payload.id), ..Default::default() }))
}
//#endregion 🔖️Diff
