//! ↩️ `rotate-selection` — undo writes the base position of every vertex the motion moves back as ONE `set-vertex-positions`
//! (`crate::mutations::lowpoly_selection_motion_inverse`, read off `base` and the payload); a refused motion or one that moves
//! nothing inverts to nothing.

use super::RotateSelection;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::set_vertex_positions::SetVertexPositions>>(payload: &RotateSelection, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
    if payload.invariant_violation().is_some() || base.objects.iter().any(|object| object.id == payload.object_id && object.renumbered_since(payload.topology.as_deref())) {
        return Ok(Vec::new());
    }
    crate::set_vertex_positions::inverse::lowpoly_selection_motion_inverse(base, &payload.object_id, &payload.vertex_ids, &payload.motion())?

    })
}
//#endregion 🔖️Inverse
