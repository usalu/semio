//! 🔺️ Sparse diff builder for `SetFramePrior`: inserts in `asset_id` order or replaces the record of that frame. A frame,
//! depth, confidence or mask id no asset holds ⇒ Error `mutation.target-missing`; identical facts ⇒ Warning `mutation.no-op`.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingRow;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::component::SetFramePrior, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let asset_id = &payload.prior.asset_id;
    if let Some(missing) = payload.prior.referenced_assets().find(|id| !base.assets.contains_key(*id)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Frame prior references unknown asset \"{missing}\"."), [missing.clone()]);
    }
    let existing = base.frame_priors.iter().find(|prior| prior.asset_id == *asset_id);
    if existing == Some(&payload.prior) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Capture facts of frame \"{asset_id}\" are unchanged."));
    }
    let entity = payload.prior.clone();
    let row = if existing.is_some() { RemodelingRow::Replace { entity } } else { RemodelingRow::Insert { entity } };
    protocol::MutationOutcome::new(RemodelingDiff::frame_prior_rows(vec![row]))
}
//#endregion 🔖️Diff
