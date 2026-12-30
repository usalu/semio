//! 🔗️ `change-tie-capacity` diff: patches `capacity_n` of the addressed tie row.

use crate::change_tie_capacity::ChangeTieCapacity;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996TieDelta, En1996TiePatch, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeTieCapacity, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::not_negative("WallTie", "capacityN", &payload.id, payload.new_capacity_n) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    let Some(r1) = r0.ties.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("tie or anchor {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r1.capacity_n == payload.new_capacity_n {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The tie or anchor already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { ties: En1996TieDelta::modification(&payload.id, En1996TiePatch { capacity_n: Some(payload.new_capacity_n), ..Default::default() }), ..Default::default() }), ..Default::default() })
}
