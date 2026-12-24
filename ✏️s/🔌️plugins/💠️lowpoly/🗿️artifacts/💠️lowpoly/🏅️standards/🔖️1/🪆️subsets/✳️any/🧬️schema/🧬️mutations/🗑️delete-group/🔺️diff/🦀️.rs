//! 🔺️ `delete-group` — sparse group-list delta.

use super::DeleteGroup;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_group_remove;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &DeleteGroup, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(index) = base.groups.iter().position(|group| group.id == payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Group \"{}\" does not exist.", payload.id));
    };
    protocol::MutationOutcome::new(diff_group_remove(index, base))
}
//#endregion 🔖️Diff
