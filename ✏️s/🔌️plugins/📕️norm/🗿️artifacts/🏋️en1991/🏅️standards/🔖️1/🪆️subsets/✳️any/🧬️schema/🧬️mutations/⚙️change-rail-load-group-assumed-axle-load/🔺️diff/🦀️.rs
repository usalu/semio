//! ⚙ `change-rail-load-group-assumed-axle-load` diff: patches `assumed_axle_load` of the addressed rail load group row.

use crate::change_rail_load_group_assumed_axle_load::ChangeRailLoadGroupAssumedAxleLoad;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991RailLoadGroupDelta, En1991RailLoadGroupPatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeRailLoadGroupAssumedAxleLoad, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_assumed_axle_load.is_finite() && payload.new_assumed_axle_load >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be at least 0.", Vec::<String>::new());
    }
    let Some(r0) = base.rail_load_groups.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rail load group {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.assumed_axle_load == payload.new_assumed_axle_load {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The rail load group already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { rail_load_groups: En1991RailLoadGroupDelta::modification(&payload.id, En1991RailLoadGroupPatch { assumed_axle_load: Some(payload.new_assumed_axle_load), ..Default::default() }), ..Default::default() })
}
