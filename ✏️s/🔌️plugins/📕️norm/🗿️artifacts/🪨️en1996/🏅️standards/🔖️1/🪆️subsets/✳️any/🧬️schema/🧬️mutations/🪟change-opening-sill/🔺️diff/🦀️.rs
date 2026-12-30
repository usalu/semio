//! 🪟 `change-opening-sill` diff: patches `sill_height_m` of the addressed opening row.

use crate::change_opening_sill::ChangeOpeningSill;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996OpeningDelta, En1996OpeningPatch, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeOpeningSill, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::not_negative("WallOpening", "sillHeightM", &payload.id, payload.new_sill_height_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    let Some(r1) = r0.openings.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("opening {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r1.sill_height_m == payload.new_sill_height_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The opening already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { openings: En1996OpeningDelta::modification(&payload.id, En1996OpeningPatch { sill_height_m: Some(payload.new_sill_height_m), ..Default::default() }), ..Default::default() }), ..Default::default() })
}
