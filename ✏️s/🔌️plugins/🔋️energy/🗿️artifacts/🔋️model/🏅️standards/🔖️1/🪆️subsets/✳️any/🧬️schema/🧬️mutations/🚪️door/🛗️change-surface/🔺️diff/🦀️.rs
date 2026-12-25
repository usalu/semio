//! 🔺️ Sparse diff builder for `ChangeDoorSurface` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, DoorPatch, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeDoorSurface, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Door {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if !base.model.surfaces.iter().any(|item| item.id == payload.new_surface_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Surface {} does not exist.", payload.new_surface_id.0), [payload.id.0.to_string()]);
    }
    if existing.surface_id == payload.new_surface_id {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Door {} already has this surface.", payload.id.0));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::modifying(DoorPatch { surface_id: Some(payload.new_surface_id), ..DoorPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
