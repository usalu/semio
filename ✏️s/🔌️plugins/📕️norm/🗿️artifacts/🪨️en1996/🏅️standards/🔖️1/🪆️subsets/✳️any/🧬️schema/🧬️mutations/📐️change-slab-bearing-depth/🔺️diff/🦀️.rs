//! 📐️ `change-slab-bearing-depth` diff: patches `slab_bearing_depth_m` of the addressed wall row.

use crate::change_slab_bearing_depth::ChangeSlabBearingDepth;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeSlabBearingDepth, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::above_zero("MasonryWall", "slabBearingDepthM", &payload.id, payload.new_slab_bearing_depth_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.slab_bearing_depth_m == payload.new_slab_bearing_depth_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The wall already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.id, En1996WallPatch { slab_bearing_depth_m: Some(payload.new_slab_bearing_depth_m), ..Default::default() }), ..Default::default() })
}
