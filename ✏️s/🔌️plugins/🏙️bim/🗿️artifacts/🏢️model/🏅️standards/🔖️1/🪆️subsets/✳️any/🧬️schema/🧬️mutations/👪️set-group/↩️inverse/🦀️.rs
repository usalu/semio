//! ↩️ Inverse of `set-group`: the group gets its name and members back, then the groups that lost members to it.

use crate::standards::v1::subsets::any::schema::mutations::create_group::inverse::restoring;
use crate::standards::v1::subsets::any::schema::mutations::create_group::CreateGroup;
use crate::standards::v1::subsets::any::schema::mutations::set_group::SetGroup;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::{members, regrouped};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use std::collections::BTreeSet;

pub fn inverse<Op>(payload: &SetGroup, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<SetGroup> + From<CreateGroup>,
{
    let Some(group) = base.groups.get(&payload.id) else {
        return Vec::new();
    };
    if crate::standards::v1::subsets::any::schema::mutations::set_group::diff::diff(payload, base).diff().groups.is_none() {
        return Vec::new();
    }
    let joined = members(base, &payload.add);
    let old: BTreeSet<String> = group.members.iter().cloned().collect();
    let mut kept: BTreeSet<String> = old.iter().filter(|member| !payload.remove.contains(member)).cloned().collect();
    kept.extend(joined.iter().cloned());
    let mut rows = restoring::<Op>(regrouped(base, &payload.id, &joined));
    if kept.is_empty() {
        rows.push(Op::from(CreateGroup { id: payload.id.clone(), group: group.clone() }));
    } else {
        let name = payload.name.as_ref().filter(|name| **name != group.name).map(|_| group.name.clone());
        let add: Vec<String> = old.difference(&kept).cloned().collect();
        let remove: Vec<String> = kept.difference(&old).cloned().collect();
        if name.is_some() || !add.is_empty() || !remove.is_empty() {
            rows.push(Op::from(SetGroup { id: payload.id.clone(), name, add, remove }));
        }
    }
    rows
}
