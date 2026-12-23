//! 🔺️ Diff of `create-group`: the new group and the groups its members leave.

use crate::standards::v1::subsets::any::schema::mutations::create_group::CreateGroup;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::{Entry, KeyedDelta};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::{groupable, leaving, members, regrouped, INVERSE_ROWS};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Group, ModelSnapshot};
use protocol::{MutationOutcome, OutcomeCode};
use std::collections::BTreeMap;

pub fn diff(payload: &CreateGroup, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if let Some(kind) = semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::taken(base, &payload.id) {
        return MutationOutcome::refuse(OutcomeCode::DuplicateId, format!("{kind} \"{}\" already exists.", payload.id), [payload.id.clone()]);
    }
    if let Some(member) = payload.group.members.iter().find(|member| !groupable(base, member) && semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::taken(base, member).is_some()) {
        return MutationOutcome::refuse(OutcomeCode::Invariant, format!("\"{member}\" cannot be a member of a group."), [member.clone()]);
    }
    let joined = members(base, &payload.group.members);
    if joined.is_empty() {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, "None of the members exists.", ["members".to_string()]);
    }
    let left = regrouped(base, &payload.id, &joined);
    if left.len() >= INVERSE_ROWS {
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("Group \"{}\" takes members from too many groups.", payload.id), [payload.id.clone()]);
    }
    let mut rows: BTreeMap<_, _> = left.iter().map(|(id, group, lost)| (id.clone(), leaving(group, lost))).collect();
    rows.insert(payload.id.clone(), Entry::Created(Group { name: payload.group.name.clone(), members: joined.into_iter().collect() }));
    let mut diff = ModelDiff::default();
    diff.groups = Some(KeyedDelta(rows));
    MutationOutcome::new(diff)
}
