//! 🔺️ `create-group` — sparse group-list delta.

use super::CreateGroup;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_group_add;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::group_violation, snapshot::LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &CreateGroup, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let mut groups = base.groups.clone();
    groups.insert(payload.index.min(groups.len()), payload.group.clone());
    if let Some(violation) = group_violation(&groups, &base.objects) {
        return match group_violation(std::slice::from_ref(&payload.group), &base.objects) {
            Some(own) => protocol::MutationOutcome::fatal("mutation.invariant", own, [payload.group.id.clone()]),
            None => semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_drifted_target(&payload.group.id, violation),
        };
    }
    protocol::MutationOutcome::new(diff_group_add(payload.index, payload.group.clone(), base))
}
//#endregion 🔖️Diff
