//! ↩️ Inverse for `MoveGuide`, read from the base state.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Inverse
/// ↩️ The events that undo `move-guide` against `base`.
pub fn inverse<Op: From<super::mutation::MoveGuide>>(payload: &super::mutation::MoveGuide, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match base.guides.get(&payload.guide_id) {
        Some(guide) if !guide.locked && guide.position != payload.position => vec![super::mutation::move_guide(payload.guide_id.clone(), guide.position)],
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
