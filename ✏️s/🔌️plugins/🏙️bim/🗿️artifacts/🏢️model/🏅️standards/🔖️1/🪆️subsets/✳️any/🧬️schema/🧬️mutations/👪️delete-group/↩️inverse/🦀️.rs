//! ↩️ Inverse of `delete-group`: the group is created again with its name and members.

use crate::standards::v1::subsets::any::schema::mutations::create_group::CreateGroup;
use crate::standards::v1::subsets::any::schema::mutations::delete_group::DeleteGroup;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

pub fn inverse<Op>(payload: &DeleteGroup, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<CreateGroup>,
{
    base.groups.get(&payload.id).map(|group| Op::from(CreateGroup { id: payload.id.clone(), group: group.clone() })).into_iter().collect()
}
