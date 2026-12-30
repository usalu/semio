//! 🪢️ `change-bar-diameter` diff: patches `diameter_m` of the addressed bar row.

use crate::change_bar_diameter::ChangeBarDiameter;
use semio_s_artifact_norm_en1996_diff::{En1996BarDelta, En1996BarPatch, En1996Diff, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeBarDiameter, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::above_zero("WallBar", "diameterM", &payload.id, payload.new_diameter_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    let Some(r1) = r0.bars.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("reinforcing bar {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r1.diameter_m == payload.new_diameter_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The reinforcing bar already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { bars: En1996BarDelta::modification(&payload.id, En1996BarPatch { diameter_m: Some(payload.new_diameter_m), ..Default::default() }), ..Default::default() }), ..Default::default() })
}
