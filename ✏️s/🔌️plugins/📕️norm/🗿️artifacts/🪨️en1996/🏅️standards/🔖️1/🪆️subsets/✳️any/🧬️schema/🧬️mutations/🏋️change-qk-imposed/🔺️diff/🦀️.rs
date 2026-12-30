//! 🏋️ `change-qk-imposed` diff: patches `q_k_imposed_pa` of the addressed load case row.

use crate::change_qk_imposed::ChangeQKImposed;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996LoadCaseDelta, En1996LoadCasePatch, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &ChangeQKImposed, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::not_negative("WallLoadCase", "qKImposedPa", &payload.id, payload.new_q_k_imposed_pa) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    let Some(r1) = r0.load_cases.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("load case {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r1.q_k_imposed_pa == payload.new_q_k_imposed_pa {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The load case already has this value.");
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { load_cases: En1996LoadCaseDelta::modification(&payload.id, En1996LoadCasePatch { q_k_imposed_pa: Some(payload.new_q_k_imposed_pa), ..Default::default() }), ..Default::default() }), ..Default::default() })
}
