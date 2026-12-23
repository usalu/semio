//! 🔺️ Sparse diff builder for `SetGuideLocked`.
use semio_s_artifact_draw_drawing_diff::{diff_guide, DrawingDiff};
use semio_s_artifact_draw_drawing_model::guide::DrawingGuide;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Diff
/// 🔺️ One guide entry, or the refusal or no-op of `set-guide-locked`.
pub fn diff(payload: &super::mutation::SetGuideLocked, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
    let id = payload.guide_id.to_string_owner();
    let Some(guide) = base.guides.get(&payload.guide_id).copied() else {
        return protocol::MutationOutcome::error("mutation.target-missing", "The guide does not exist", [id]);
    };
    if guide.locked == payload.locked {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The guide lock already has this value");
    }
    protocol::MutationOutcome::new(diff_guide(id, Some(DrawingGuide { locked: payload.locked, ..guide })))
}
//#endregion 🔖️Diff
