//! 🔺️ Diff of `set-group`: the patched or emptied group and the groups its new members leave.

use crate::standards::v1::subsets::any::schema::mutations::set_group::SetGroup;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::{Entry, KeyedDelta, Patch};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::{groupable, leaving, members, regrouped, INVERSE_ROWS};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::diff::patches::hand_written::GroupPatch;
use protocol::{MutationOutcome, OutcomeCode};
use std::collections::{BTreeMap, BTreeSet};

pub fn diff(payload: &SetGroup, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    let Some(group) = base.groups.get(&payload.id) else {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Group \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if let Some(member) = payload.add.iter().find(|member| !groupable(base, member) && semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::taken(base, member).is_some()) {
        return MutationOutcome::refuse(OutcomeCode::Invariant, format!("\"{member}\" cannot be a member of a group."), [member.clone()]);
    }
    let joined = members(base, &payload.add);
    let mut kept: BTreeSet<String> = group.members.iter().filter(|member| !payload.remove.contains(member)).cloned().collect();
    kept.extend(joined.iter().cloned());
    let left = regrouped(base, &payload.id, &joined);
    if left.len() >= INVERSE_ROWS {
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("Group \"{}\" takes members from too many groups.", payload.id), [payload.id.clone()]);
    }
    let mut rows: BTreeMap<_, _> = left.iter().map(|(id, group, lost)| (id.clone(), leaving(group, lost))).collect();
    if kept.is_empty() {
        rows.insert(payload.id.clone(), Entry::Deleted);
    } else {
        let patch = GroupPatch { name: payload.name.clone(), members: Some(kept.into_iter().collect()) }.minimal(group);
        if !patch.is_empty() {
            rows.insert(payload.id.clone(), Entry::Patched(patch));
        }
    }
    if rows.is_empty() {
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("Group \"{}\" already has this name and these members.", payload.id), [payload.id.clone()]);
    }
    let mut diff = ModelDiff::default();
    diff.groups = Some(KeyedDelta(rows));
    MutationOutcome::new(diff)
}
