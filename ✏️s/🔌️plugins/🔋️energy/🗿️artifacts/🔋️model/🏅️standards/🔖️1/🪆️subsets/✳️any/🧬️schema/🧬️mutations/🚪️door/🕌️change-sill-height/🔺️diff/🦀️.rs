//! 🔺️ Sparse diff builder for `ChangeDoorSillHeight` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, DoorPatch, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeDoorSillHeight, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Door {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if !payload.new_sill_height_m.is_finite() || payload.new_sill_height_m < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Door {}: the value {} is out of bounds.", payload.id.0, payload.new_sill_height_m), [payload.id.0.to_string()]);
    }
    if existing.sill_height_m == payload.new_sill_height_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Door {} already has this value.", payload.id.0));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::modifying(DoorPatch { sill_height_m: Some(payload.new_sill_height_m), ..DoorPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
