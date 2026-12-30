//! 🔺️ Diff for `change-fire-duration`.
use crate::change_fire_duration::ChangeFireDuration;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn diff(payload: &ChangeFireDuration, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_fire_duration.is_finite() && payload.new_fire_duration > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    if base.fire_duration == payload.new_fire_duration {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Value unchanged.");
    }
    protocol::MutationOutcome::new(En1991Diff { fire_duration: Some(payload.new_fire_duration), ..Default::default() })
}
