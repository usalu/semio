//! 🧱 `change-support-sides` diff: patches `support_sides` of the addressed wall row.

use crate::change_support_sides::ChangeSupportSides;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeSupportSides, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::at_most("MasonryWall", "supportSides", &payload.id, f64::from(payload.new_support_sides), semio_s_artifact_norm_en1996_model::input_bounds::MOST_SUPPORT_SIDES) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.support_sides == payload.new_support_sides {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The wall already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.id, En1996WallPatch { support_sides: Some(payload.new_support_sides), ..Default::default() }), ..Default::default() })
}
