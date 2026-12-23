//! ↩️ Inverse of `create-group`: deletes the new group, then gives the other groups their members back.

use crate::standards::v1::subsets::any::schema::mutations::create_group::CreateGroup;
use crate::standards::v1::subsets::any::schema::mutations::delete_group::DeleteGroup;
use crate::standards::v1::subsets::any::schema::mutations::set_group::SetGroup;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::{members, regrouped};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Group, ModelSnapshot};

/// ↩️ The rows that give each group of `left` the members it lost: the group is created again when it lost them all.
pub fn restoring<Op>(left: Vec<(String, Group, Vec<String>)>) -> Vec<Op>
where
    Op: From<CreateGroup> + From<SetGroup>,
{
    left.into_iter()
        .map(|(id, group, lost)| if lost.len() == group.members.len() { Op::from(CreateGroup { id, group }) } else { Op::from(SetGroup { id, name: None, add: lost, remove: Vec::new() }) })
        .collect()
}

pub fn inverse<Op>(payload: &CreateGroup, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<CreateGroup> + From<SetGroup> + From<DeleteGroup>,
{
    if crate::standards::v1::subsets::any::schema::mutations::create_group::diff::diff(payload, base).diff().groups.is_none() {
        return Vec::new();
    }
    let mut rows = restoring::<Op>(regrouped(base, &payload.id, &members(base, &payload.group.members)));
    rows.push(Op::from(DeleteGroup { id: payload.id.clone() }));
    rows
}
