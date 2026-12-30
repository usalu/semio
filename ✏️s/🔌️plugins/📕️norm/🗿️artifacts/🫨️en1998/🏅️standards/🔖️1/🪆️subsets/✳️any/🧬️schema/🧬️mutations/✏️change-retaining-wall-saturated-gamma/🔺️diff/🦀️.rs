//! ✏️ `change-retaining-wall-saturated-gamma` diff — patches the one field of the addressed row; a missing target is a `mutation.target-missing`.

use crate::change_retaining_wall_saturated_gamma::ChangeRetainingWallSaturatedGamma;
use semio_s_artifact_norm_en1998_diff::{En1998Diff, En1998RetainingWallDelta, En1998RetainingWallPatch};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn diff(payload: &ChangeRetainingWallSaturatedGamma, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    if !payload.new_saturated_gamma.is_finite() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
    }
    let Some(row) = base.retaining_walls.get(payload.index) else {
        return protocol::MutationOutcome::error("mutation.target-missing", "retaining wall", Vec::<String>::new());
    };
    if row.saturated_gamma == payload.new_saturated_gamma {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The retaining wall already has this value.");
    }
    let patch = En1998RetainingWallPatch { saturated_gamma: Some(payload.new_saturated_gamma), ..Default::default() };
    protocol::MutationOutcome::new(En1998Diff { retaining_walls: En1998RetainingWallDelta::modification(&row.id, patch), ..Default::default() })
}
