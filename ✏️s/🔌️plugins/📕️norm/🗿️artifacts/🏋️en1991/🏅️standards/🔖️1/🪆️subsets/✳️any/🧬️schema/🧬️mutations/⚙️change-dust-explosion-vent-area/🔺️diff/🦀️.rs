//! ⚙ `change-dust-explosion-vent-area` diff: patches `vent_area` of the addressed dust explosion row.

use crate::change_dust_explosion_vent_area::ChangeDustExplosionVentArea;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991DustExplosionDelta, En1991DustExplosionPatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeDustExplosionVentArea, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_vent_area.is_finite() && payload.new_vent_area > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    let Some(r0) = base.dust_explosions.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Dust explosion {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.vent_area == payload.new_vent_area {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The dust explosion already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { dust_explosions: En1991DustExplosionDelta::modification(&payload.id, En1991DustExplosionPatch { vent_area: Some(payload.new_vent_area), ..Default::default() }), ..Default::default() })
}
