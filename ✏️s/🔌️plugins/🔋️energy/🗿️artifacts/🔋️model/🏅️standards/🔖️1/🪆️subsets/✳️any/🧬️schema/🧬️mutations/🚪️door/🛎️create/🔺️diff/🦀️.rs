//! 🔺️ Sparse diff builder for `CreateDoor` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateDoor, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.doors.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Door {} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.name.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A door name must not be blank.", [payload.id.0.to_string()]);
    }
    if !base.model.surfaces.iter().any(|item| item.id == payload.surface_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Surface {} does not exist.", payload.surface_id.0), [payload.id.0.to_string()]);
    }
    if !base.model.constructions.iter().any(|item| item.id == payload.construction_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Construction {} does not exist.", payload.construction_id.0), [payload.id.0.to_string()]);
    }
    if !payload.vertices_m.is_empty() && payload.vertices_m.len() < 3 || !payload.vertices_m.iter().flatten().all(|coordinate| coordinate.is_finite()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A door polygon is empty or has at least three finite points.", [payload.id.0.to_string()]);
    }
    if !payload.area_m2.is_finite() || payload.area_m2 <= 0.0 || !payload.height_m.is_finite() || payload.height_m <= 0.0 || !payload.sill_height_m.is_finite() || payload.sill_height_m < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Door {} needs a positive area and height and a sill height of zero or more.", payload.id.0), [payload.id.0.to_string()]);
    }
    let position = payload.index.map_or_else(|| base.model.doors.iter().position(|item| item.id > payload.id).unwrap_or(base.model.doors.len()), |index| index as usize);
    if position > base.model.doors.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} doors.", position, base.model.doors.len()), [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::inserting(position, crate::model::Door { id: payload.id, name: payload.name.clone(), surface_id: payload.surface_id, construction_id: payload.construction_id, area_m2: payload.area_m2, height_m: payload.height_m, sill_height_m: payload.sill_height_m, vertices_m: payload.vertices_m.clone() }), ..Default::default() }))
}
//#endregion 🔖️Diff
