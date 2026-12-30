//! 🔺️ `change-construction-state` sparse diff.

use semio_s_artifact_norm_din18599_diff::Din18599Diff;
use crate::change_construction_state::ChangeConstructionState;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn diff(payload: &ChangeConstructionState, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {

    if base.construction_state == payload.new_construction_state {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "construction state already has this value.");
    }
    protocol::MutationOutcome::new(Din18599Diff { construction_state: Some(payload.new_construction_state), ..Default::default() })
}
