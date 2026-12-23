//! ↩️ Inverse for `SetGuideLocked`, read from the base state.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Inverse
/// ↩️ The events that undo `set-guide-locked` against `base`.
pub fn inverse<Op: From<super::mutation::SetGuideLocked>>(payload: &super::mutation::SetGuideLocked, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match base.guides.get(&payload.guide_id) {
        Some(guide) if guide.locked != payload.locked => vec![super::mutation::set_guide_locked(payload.guide_id.clone(), guide.locked)],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
