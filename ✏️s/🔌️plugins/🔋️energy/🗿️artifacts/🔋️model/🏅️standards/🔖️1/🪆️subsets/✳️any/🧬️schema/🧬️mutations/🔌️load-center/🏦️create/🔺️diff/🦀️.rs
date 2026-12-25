//! 🔺️ Sparse diff builder for `CreateElectricalLoadCenter` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateElectricalLoadCenter, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.electrical_load_centers.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Electrical load center {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.electrical_load_centers.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} electrical_load_centers.", payload.index, base.model.electrical_load_centers.len()), [payload.id.0.to_string()]);
    }
    if let Some(missing) = payload.pv_ids.iter().find(|candidate| !base.model.pv_systems.iter().any(|row| row.id == **candidate)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("PV system {} does not exist.", missing.0), [missing.0.to_string()]);
    }
    if let Some(missing) = payload.battery_ids.iter().find(|candidate| !base.model.battery_storage.iter().any(|row| row.id == **candidate)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Battery {} does not exist.", missing.0), [missing.0.to_string()]);
    }
    if payload.generator_ids.iter().enumerate().any(|(rank, id)| payload.generator_ids[..rank].contains(id))
        || payload.pv_ids.iter().enumerate().any(|(rank, id)| payload.pv_ids[..rank].contains(id))
        || payload.battery_ids.iter().enumerate().any(|(rank, id)| payload.battery_ids[..rank].contains(id)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Electrical load center {}: a member must not be listed twice.", payload.id.0), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { electrical_load_centers: Rows::inserting(payload.index as usize, crate::model::ElectricalLoadCenter { id: payload.id, name: payload.name.clone(), generator_ids: payload.generator_ids.clone(), pv_ids: payload.pv_ids.clone(), battery_ids: payload.battery_ids.clone() }), ..Default::default() }))
}
//#endregion 🔖️Diff
