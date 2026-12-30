//! ⚙ `change-snow-guard-assumed-force` diff: patches `assumed_force` of the addressed snow guard row.

use crate::change_snow_guard_assumed_force::ChangeSnowGuardAssumedForce;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991SnowGuardDelta, En1991SnowGuardPatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeSnowGuardAssumedForce, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_assumed_force.is_finite() && payload.new_assumed_force >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be at least 0.", Vec::<String>::new());
    }
    let Some(r0) = base.snow_guards.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Snow guard {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.assumed_force == payload.new_assumed_force {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The snow guard already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { snow_guards: En1991SnowGuardDelta::modification(&payload.id, En1991SnowGuardPatch { assumed_force: Some(payload.new_assumed_force), ..Default::default() }), ..Default::default() })
}
