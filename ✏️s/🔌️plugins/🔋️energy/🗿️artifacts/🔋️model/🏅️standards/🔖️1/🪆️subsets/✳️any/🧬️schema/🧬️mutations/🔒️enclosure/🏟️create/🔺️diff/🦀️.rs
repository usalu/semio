//! 🔺️ Sparse diff builder for `CreateThermalEnclosure` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateThermalEnclosure, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.thermal_enclosures.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Thermal enclosure {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.index as usize > base.model.thermal_enclosures.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} thermal_enclosures.", payload.index, base.model.thermal_enclosures.len()), [payload.id.0.to_string()]);
    }
    if let Some(missing) = payload.zone_ids.iter().find(|candidate| !base.model.zones.iter().any(|row| row.id == **candidate)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone {} does not exist.", missing.0), [missing.0.to_string()]);
    }
    if payload.name.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A thermal enclosure name must not be blank.", [payload.id.0.to_string()]);
    }
    if base.model.thermal_enclosures.iter().any(|item| item.name == payload.name) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Another thermal enclosure is already named \"{}\".", payload.name), [payload.id.0.to_string()]);
    }
    if payload.zone_ids.iter().enumerate().any(|(index, member)| payload.zone_ids[..index].contains(member)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A thermal enclosure names each zone once.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { thermal_enclosures: Rows::inserting(payload.index as usize, crate::model::ThermalEnclosure { id: payload.id, name: payload.name.clone(), zone_ids: payload.zone_ids.clone() }), ..Default::default() }))
}
//#endregion 🔖️Diff
