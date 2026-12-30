//! 🔺️ Diff for `change-mixed-terrain-distance`.
use crate::change_mixed_terrain_distance::ChangeMixedTerrainDistance;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn diff(payload: &ChangeMixedTerrainDistance, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_mixed_terrain_distance.is_finite() && payload.new_mixed_terrain_distance >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be at least 0.", Vec::<String>::new());
    }
    if base.mixed_terrain_distance == payload.new_mixed_terrain_distance {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Value unchanged.");
    }
    protocol::MutationOutcome::new(En1991Diff { mixed_terrain_distance: Some(payload.new_mixed_terrain_distance), ..Default::default() })
}
