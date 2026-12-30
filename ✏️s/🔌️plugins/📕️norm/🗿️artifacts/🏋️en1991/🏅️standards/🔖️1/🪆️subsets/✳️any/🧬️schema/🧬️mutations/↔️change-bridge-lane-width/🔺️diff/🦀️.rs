//! 🔺️ Diff for `change-bridge-lane-width`.
use crate::change_bridge_lane_width::ChangeBridgeLaneWidth;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn diff(payload: &ChangeBridgeLaneWidth, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_bridge_lane_width.is_finite() && payload.new_bridge_lane_width > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    if base.bridge_lane_width == payload.new_bridge_lane_width {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Value unchanged.");
    }
    protocol::MutationOutcome::new(En1991Diff { bridge_lane_width: Some(payload.new_bridge_lane_width), ..Default::default() })
}
