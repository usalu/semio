//! 🔺️ Sparse diff builder for `ReplaceDoorVertices` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, DoorPatch, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ReplaceDoorVertices, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Door {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    if !payload.new_vertices_m.is_empty() && payload.new_vertices_m.len() < 3 || !payload.new_vertices_m.iter().flatten().all(|coordinate| coordinate.is_finite()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A door polygon is empty or has at least three finite points.", [payload.id.0.to_string()]);
    }
    if base.model.surfaces.iter().find(|item| item.id == existing.surface_id).is_some_and(|host| !crate::geometry::polygon_lies_on_plane(&payload.new_vertices_m, &host.vertices_m, crate::model::FENESTRATION_PLANE_TOLERANCE_M)) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Door {}: the polygon must lie in its host surface's plane.", payload.id.0), [payload.id.0.to_string()]);
    }
    if existing.vertices_m == payload.new_vertices_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Door {} already has this polygon.", payload.id.0));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::modifying(DoorPatch { vertices_m: Some(payload.new_vertices_m.clone()), ..DoorPatch::of(payload.id) }), ..Default::default() }))
}
//#endregion 🔖️Diff
