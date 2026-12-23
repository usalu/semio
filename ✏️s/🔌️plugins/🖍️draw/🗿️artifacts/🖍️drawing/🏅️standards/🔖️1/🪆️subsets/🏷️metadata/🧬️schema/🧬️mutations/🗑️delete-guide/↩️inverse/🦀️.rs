//! ↩️ Inverse for `DeleteGuide`, read from the base state.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Inverse
/// ↩️ The events that undo `delete-guide` against `base`.
pub fn inverse<Op: From<crate::create_guide::mutation::CreateGuide>>(payload: &super::mutation::DeleteGuide, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match base.guides.get(&payload.guide_id) {
        Some(guide) if !guide.locked => vec![crate::create_guide::mutation::create_guide(payload.guide_id.clone(), guide.axis, guide.position, guide.locked)],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
