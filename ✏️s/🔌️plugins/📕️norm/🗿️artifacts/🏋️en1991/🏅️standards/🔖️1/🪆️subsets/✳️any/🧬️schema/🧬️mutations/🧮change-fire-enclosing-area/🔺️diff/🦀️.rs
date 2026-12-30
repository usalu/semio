//! 🔺️ Diff for `change-fire-enclosing-area`.
use crate::change_fire_enclosing_area::ChangeFireEnclosingArea;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn diff(payload: &ChangeFireEnclosingArea, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_fire_enclosing_area.is_finite() && payload.new_fire_enclosing_area >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be at least 0.", Vec::<String>::new());
    }
    if base.fire_enclosing_area == payload.new_fire_enclosing_area {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Value unchanged.");
    }
    protocol::MutationOutcome::new(En1991Diff { fire_enclosing_area: Some(payload.new_fire_enclosing_area), ..Default::default() })
}
