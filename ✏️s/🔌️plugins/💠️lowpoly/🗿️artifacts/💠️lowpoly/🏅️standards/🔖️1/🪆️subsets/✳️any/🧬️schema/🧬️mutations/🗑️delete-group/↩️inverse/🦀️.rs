//! ↩️ `delete-group` — undo read off the base state; a missing target has nothing to undo.

use super::DeleteGroup;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::create_group::CreateGroup>>(payload: &DeleteGroup, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some(index) = base.groups.iter().position(|group| group.id == payload.id) else {
        return Vec::new();
    };
    vec![Op::from(crate::create_group::CreateGroup { index, group: base.groups[index].clone() })]
    })())
}
//#endregion 🔖️Inverse
