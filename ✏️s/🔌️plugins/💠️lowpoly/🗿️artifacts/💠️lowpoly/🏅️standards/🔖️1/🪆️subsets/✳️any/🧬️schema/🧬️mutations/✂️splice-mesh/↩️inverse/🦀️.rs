//! ↩️ `splice-mesh` — undo is the delta from the edited mesh back to the base, one `splice-mesh`; nothing when the leaf does
//! not apply.

use super::SpliceMesh;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshDelta;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::splice_mesh::SpliceMesh>>(payload: &SpliceMesh, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    let Some(state) = base.objects.iter().find(|object| object.id == payload.object_id && !object.mesh_changed_since(payload.base.as_deref())).and_then(|object| object.mesh_state.as_ref()) else {
        return Ok(Vec::new());
    };
    let mut next = state.clone();
    payload.delta.apply(&mut next)?;
    let delta = LowpolyMeshDelta::between(&next, state);
    Ok(if delta.is_empty() { Vec::new() } else { vec![Op::from(SpliceMesh { object_id: payload.object_id.clone(), delta, base: None })] })
}
//#endregion 🔖️Inverse
