//! 🔺️ `rename-group` — sparse group-list delta.

use super::RenameGroup;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_group_patch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::{LowpolyDiff, LowpolyGroupPatch};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &RenameGroup, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(existing) = base.group(&payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Group \"{}\" does not exist.", payload.id));
    };
    if existing.name == payload.new_name {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Group \"{}\" is already named \"{}\".", payload.id, payload.new_name));
    }
    protocol::MutationOutcome::new(diff_group_patch(payload.id.clone(), LowpolyGroupPatch { name: Some(payload.new_name.clone()), members: None }))
}
//#endregion 🔖️Diff
