//! 🔗 `change-tie-run-span` diff: patches `span` of the addressed tie run row.

use crate::change_tie_run_span::ChangeTieRunSpan;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991TieRunDelta, En1991TieRunPatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeTieRunSpan, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_span.is_finite() && payload.new_span > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    let Some(r0) = base.tie_runs.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tie run {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.span == payload.new_span {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The tie run already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { tie_runs: En1991TieRunDelta::modification(&payload.id, En1991TieRunPatch { span: Some(payload.new_span), ..Default::default() }), ..Default::default() })
}
