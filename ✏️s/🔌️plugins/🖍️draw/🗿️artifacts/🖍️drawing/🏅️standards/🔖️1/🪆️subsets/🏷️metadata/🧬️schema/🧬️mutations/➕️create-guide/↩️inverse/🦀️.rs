//! ↩️ Inverse for `CreateGuide`, read from the base state.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Inverse
/// ↩️ The events that undo `create-guide` against `base`.
pub fn inverse<Op: From<crate::delete_guide::mutation::DeleteGuide>>(payload: &super::mutation::CreateGuide, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match base.guides.get(&payload.guide_id) {
        None => vec![crate::delete_guide::mutation::delete_guide(payload.guide_id.clone())],
        Some(_) => Vec::new(),
    })
}
//#endregion 🔖️Inverse
