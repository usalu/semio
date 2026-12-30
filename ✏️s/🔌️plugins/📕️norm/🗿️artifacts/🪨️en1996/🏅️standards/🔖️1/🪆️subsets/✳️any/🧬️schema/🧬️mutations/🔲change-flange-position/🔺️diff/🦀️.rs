//! 🔲 `change-flange-position` diff: patches `position_m` of the addressed flange row.

use crate::change_flange_position::ChangeFlangePosition;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996FlangeDelta, En1996FlangePatch, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeFlangePosition, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::not_negative("ShearFlange", "positionM", &payload.id, payload.new_position_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    let Some(r1) = r0.flanges.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("flange {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r1.position_m == payload.new_position_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The flange already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { flanges: En1996FlangeDelta::modification(&payload.id, En1996FlangePatch { position_m: Some(payload.new_position_m), ..Default::default() }), ..Default::default() }), ..Default::default() })
}
