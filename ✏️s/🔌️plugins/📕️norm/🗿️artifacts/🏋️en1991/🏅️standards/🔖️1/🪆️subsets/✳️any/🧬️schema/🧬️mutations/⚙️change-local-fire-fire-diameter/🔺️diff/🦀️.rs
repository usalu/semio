//! ⚙ `change-local-fire-fire-diameter` diff: patches `fire_diameter` of the addressed localised fire row.

use crate::change_local_fire_fire_diameter::ChangeLocalFireFireDiameter;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991LocalFireDelta, En1991LocalFirePatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeLocalFireFireDiameter, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_fire_diameter.is_finite() && payload.new_fire_diameter > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    let Some(r0) = base.local_fires.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Localised fire {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.fire_diameter == payload.new_fire_diameter {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The localised fire already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { local_fires: En1991LocalFireDelta::modification(&payload.id, En1991LocalFirePatch { fire_diameter: Some(payload.new_fire_diameter), ..Default::default() }), ..Default::default() })
}
