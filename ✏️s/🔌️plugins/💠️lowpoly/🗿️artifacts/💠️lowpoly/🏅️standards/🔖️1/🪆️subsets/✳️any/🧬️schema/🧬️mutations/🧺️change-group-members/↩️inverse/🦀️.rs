//! ↩️ `change-group-members` — undo read off the base state; a missing target has nothing to undo.

use super::ChangeGroupMembers;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::change_group_members::ChangeGroupMembers>>(payload: &ChangeGroupMembers, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some(group) = base.group(&payload.id).filter(|_| super::diff::diff(payload, base).into_parts().0 != Default::default()) else {
        return Vec::new();
    };
    vec![Op::from(ChangeGroupMembers { id: payload.id.clone(), members: group.members.clone() })]
    })())
}
//#endregion 🔖️Inverse
