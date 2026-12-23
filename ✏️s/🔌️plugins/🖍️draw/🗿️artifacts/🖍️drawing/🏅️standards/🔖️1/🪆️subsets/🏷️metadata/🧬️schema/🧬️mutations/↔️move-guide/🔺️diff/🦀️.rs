//! 🔺️ Sparse diff builder for `MoveGuide`.
use semio_s_artifact_draw_drawing_diff::{diff_guide, DrawingDiff};
use semio_s_artifact_draw_drawing_model::guide::DrawingGuide;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Diff
/// 🔺️ One guide entry, or the refusal or no-op of `move-guide`.
pub fn diff(payload: &super::mutation::MoveGuide, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
    let id = payload.guide_id.to_string_owner();
    let Some(guide) = base.guides.get(&payload.guide_id).copied() else {
        return protocol::MutationOutcome::error("mutation.target-missing", "The guide does not exist", [id]);
    };
    if guide.locked {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "The guide is locked", [id]);
    }
    let next = DrawingGuide { position: payload.position, ..guide };
    if !next.valid() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A guide needs a finite position within reach", [id]);
    }
    if next == guide {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The guide is already there");
    }
    protocol::MutationOutcome::new(diff_guide(id, Some(next)))
}
//#endregion 🔖️Diff
