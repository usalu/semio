//! ↩️ `rename-group` — undo read off the base state; a missing target has nothing to undo.

use super::RenameGroup;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::rename_group::RenameGroup>>(payload: &RenameGroup, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some(group) = base.group(&payload.id) else {
        return Vec::new();
    };
    vec![Op::from(RenameGroup { id: payload.id.clone(), new_name: group.name.clone() })]
    })())
}
//#endregion 🔖️Inverse
