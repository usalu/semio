//! 🔺️ Sparse diff builder for `CreateGuide`.
use semio_s_artifact_draw_drawing_diff::{diff_guide, DrawingDiff};
use semio_s_artifact_draw_drawing_model::guide::{drawing_guide_id_valid, DrawingGuide, DRAWING_GUIDE_LIMIT};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Diff
/// 🔺️ One guide entry, or the refusal or no-op of `create-guide`.
pub fn diff(payload: &super::mutation::CreateGuide, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
    let id = payload.guide_id.to_string_owner();
    let guide = DrawingGuide { axis: payload.axis, position: payload.position, locked: payload.locked };
    if !drawing_guide_id_valid(&id) || !guide.valid() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A guide needs an identity and a finite position within reach", [id]);
    }
    match base.guides.get(&payload.guide_id) {
        Some(existing) if *existing == guide => protocol::MutationOutcome::empty().warning("mutation.no-op", "The guide already exists"),
        Some(_) => protocol::MutationOutcome::error("mutation.duplicate-id", "Another guide has this identity", [id]),
        None if base.guides.len() >= DRAWING_GUIDE_LIMIT => protocol::MutationOutcome::fatal("mutation.invariant", "The drawing already has the most guides it holds", [id]),
        None => protocol::MutationOutcome::new(diff_guide(id, Some(guide))),
    }
}
//#endregion 🔖️Diff
