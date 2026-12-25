//! 🔺️ Sparse diff builder for `CreateSpace` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateSpace, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.spaces.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Space {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.name.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A space name must not be blank.", [payload.id.0.to_string()]);
    }
    if base.model.spaces.iter().any(|item| item.name == payload.name) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Another space is already named \"{}\".", payload.name), [payload.id.0.to_string()]);
    }
    if !base.model.zones.iter().any(|item| item.id == payload.zone_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone {} does not exist.", payload.zone_id.0), [payload.id.0.to_string()]);
    }
    if !payload.floor_area_m2.is_finite() || payload.floor_area_m2 < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Space {} needs a non-negative finite floor area, got {}.", payload.id.0, payload.floor_area_m2), [payload.id.0.to_string()]);
    }
    let position = payload.index.map_or_else(|| base.model.spaces.iter().position(|item| item.id > payload.id).unwrap_or(base.model.spaces.len()), |index| index as usize);
    if position > base.model.spaces.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} spaces.", position, base.model.spaces.len()), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { spaces: Rows::inserting(position, crate::model::Space { id: payload.id, name: payload.name.clone(), zone_id: payload.zone_id, floor_area_m2: payload.floor_area_m2 }), ..Default::default() }))
}
//#endregion 🔖️Diff
