//! 🧷 `change-diaphragm-stiffness` diff: patches `diaphragm_stiffness_n_per_m` of the addressed wall row.

use crate::change_diaphragm_stiffness::ChangeDiaphragmStiffness;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeDiaphragmStiffness, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::not_negative("MasonryWall", "diaphragmStiffnessNPerM", &payload.id, payload.new_diaphragm_stiffness_n_per_m) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Wall {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.diaphragm_stiffness_n_per_m == payload.new_diaphragm_stiffness_n_per_m {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The wall already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.id, En1996WallPatch { diaphragm_stiffness_n_per_m: Some(payload.new_diaphragm_stiffness_n_per_m), ..Default::default() }), ..Default::default() })
}
