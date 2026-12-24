//! ↩️ `create-group` — undo read off the base state; a missing target has nothing to undo.

use super::CreateGroup;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::delete_group::DeleteGroup>>(payload: &CreateGroup, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    if super::diff::diff(payload, base).into_parts().0 == Default::default() {
        return Vec::new();
    }
    vec![Op::from(crate::delete_group::DeleteGroup { id: payload.group.id.clone() })]
    })())
}
//#endregion 🔖️Inverse
