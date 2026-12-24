//! 🔺️ `change-group-members` — sparse group-list delta.

use super::ChangeGroupMembers;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_group_patch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::{LowpolyDiff, LowpolyGroupPatch};
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::group_violation, snapshot::LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &ChangeGroupMembers, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(index) = base.groups.iter().position(|group| group.id == payload.id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.id, format!("Group \"{}\" does not exist.", payload.id));
    };
    if base.groups[index].members == payload.members {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Group \"{}\" already has these members.", payload.id));
    }
    let mut groups = base.groups.clone();
    groups[index].members = payload.members.clone();
    if let Some(violation) = group_violation(&groups, &base.objects) {
        let alone = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyGroup { id: payload.id.clone(), name: String::new(), members: payload.members.clone() };
        return match group_violation(std::slice::from_ref(&alone), &base.objects) {
            Some(own) => protocol::MutationOutcome::fatal("mutation.invariant", own, [payload.id.clone()]),
            None => semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_drifted_target(&payload.id, violation),
        };
    }
    protocol::MutationOutcome::new(diff_group_patch(payload.id.clone(), LowpolyGroupPatch { name: None, members: Some(payload.members.clone()) }))
}
//#endregion 🔖️Diff
