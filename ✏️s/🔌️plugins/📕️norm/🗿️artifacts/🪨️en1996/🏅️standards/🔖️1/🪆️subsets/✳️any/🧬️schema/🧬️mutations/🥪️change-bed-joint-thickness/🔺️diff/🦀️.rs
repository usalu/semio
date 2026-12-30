//! 🥪️ `change-bed-joint-thickness` diff: patches `bed_joint_thickness_m` of the addressed wall row.

use crate::change_bed_joint_thickness::ChangeBedJointThickness;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeBedJointThickness, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::above_zero("MasonryWall", "bedJointThicknessM", &payload.id, payload.new_bed_joint_thickness_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.bed_joint_thickness_m == payload.new_bed_joint_thickness_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The wall already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.id, En1996WallPatch { bed_joint_thickness_m: Some(payload.new_bed_joint_thickness_m), ..Default::default() }), ..Default::default() })
}
