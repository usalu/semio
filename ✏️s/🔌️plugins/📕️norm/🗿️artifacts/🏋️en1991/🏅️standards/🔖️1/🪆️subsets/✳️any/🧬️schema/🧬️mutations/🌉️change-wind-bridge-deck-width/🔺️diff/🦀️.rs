//! 🌉 `change-wind-bridge-deck-width` diff: patches `deck_width` of the addressed bridge wind case row.

use crate::change_wind_bridge_deck_width::ChangeWindBridgeDeckWidth;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991WindBridgeDelta, En1991WindBridgePatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeWindBridgeDeckWidth, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_deck_width.is_finite() && payload.new_deck_width > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    let Some(r0) = base.wind_bridges.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Bridge wind case {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.deck_width == payload.new_deck_width {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The bridge wind case already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { wind_bridges: En1991WindBridgeDelta::modification(&payload.id, En1991WindBridgePatch { deck_width: Some(payload.new_deck_width), ..Default::default() }), ..Default::default() })
}
