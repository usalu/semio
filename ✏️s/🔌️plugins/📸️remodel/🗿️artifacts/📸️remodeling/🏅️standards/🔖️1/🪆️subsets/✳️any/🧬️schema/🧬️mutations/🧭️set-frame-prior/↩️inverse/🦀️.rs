//! ↩️ Inverse for `SetFramePrior`: records the BASE facts again, or discards the ones it created.
use crate::standards::v1::subsets::any::schema::mutations::discard_frame_prior::DiscardFramePrior;
use crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::SetFramePrior;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<SetFramePrior> + From<DiscardFramePrior>>(payload: &crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::component::SetFramePrior, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if payload.prior.referenced_assets().any(|id| !base.assets.contains_key(id)) {
        return Ok(Vec::new());
    }
    Ok(match base.frame_priors.iter().find(|prior| prior.asset_id == payload.prior.asset_id) {
        Some(prior) => vec![crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::set_frame_prior(prior.clone())],
        None => vec![crate::standards::v1::subsets::any::schema::mutations::discard_frame_prior::discard_frame_prior(payload.prior.asset_id.clone())],
    })
}
//#endregion 🔖️Inverse
