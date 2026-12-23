//! 🔺️ Sparse diff builder for `DeleteGuide`.
use semio_s_artifact_draw_drawing_diff::{diff_guide, DrawingDiff};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Diff
/// 🔺️ One guide entry, or the refusal or no-op of `delete-guide`.
pub fn diff(payload: &super::mutation::DeleteGuide, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
    let id = payload.guide_id.to_string_owner();
    match base.guides.get(&payload.guide_id) {
        None => protocol::MutationOutcome::empty().warning("mutation.no-op", "The guide is already gone"),
        Some(guide) if guide.locked => protocol::MutationOutcome::error("mutation.target-mismatch", "The guide is locked", [id]),
        Some(_) => protocol::MutationOutcome::new(diff_guide(id, None)),
    }
}
//#endregion 🔖️Diff
