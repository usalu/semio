//! 🔺️ Sparse diff builder for `DiscardFramePrior`. Missing target ⇒ Error.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingRow;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::discard_frame_prior::component::DiscardFramePrior, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    if !base.frame_priors.iter().any(|prior| prior.asset_id == payload.asset_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Frame \"{}\" has no recorded capture facts.", payload.asset_id), [payload.asset_id.clone()]);
    }
    protocol::MutationOutcome::new(RemodelingDiff::frame_prior_rows(vec![RemodelingRow::Remove { key: payload.asset_id.clone() }]))
}
//#endregion 🔖️Diff
