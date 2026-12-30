//! 🧰️ `change-confined-depth` diff: patches `depth_m` of the addressed confined row.

use crate::change_confined_depth::ChangeConfinedDepth;
use semio_s_artifact_norm_en1996_diff::{En1996ConfinedDelta, En1996ConfinedPatch, En1996Diff, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeConfinedDepth, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::above_zero("ConfinedElement", "depthM", &payload.id, payload.new_depth_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    let Some(r1) = r0.confined.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("confining element {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r1.depth_m == payload.new_depth_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The confining element already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { confined: En1996ConfinedDelta::modification(&payload.id, En1996ConfinedPatch { depth_m: Some(payload.new_depth_m), ..Default::default() }), ..Default::default() }), ..Default::default() })
}
