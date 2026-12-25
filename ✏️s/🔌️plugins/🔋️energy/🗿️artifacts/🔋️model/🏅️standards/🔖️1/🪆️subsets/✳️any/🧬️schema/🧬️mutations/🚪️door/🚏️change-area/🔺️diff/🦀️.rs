//! 🔺️ Sparse diff builder for `ChangeDoorArea` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, DoorPatch, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeDoorArea, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Door {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if !payload.new_area_m2.is_finite() || payload.new_area_m2 <= 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Door {}: the value {} is out of bounds.", payload.id.0, payload.new_area_m2), [payload.id.0.to_string()]);
    }
    if existing.area_m2 == payload.new_area_m2 {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Door {} already has this value.", payload.id.0));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::modifying(DoorPatch { area_m2: Some(payload.new_area_m2), ..DoorPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
