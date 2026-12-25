//! ↩️ Inverse for `DiscardFramePrior`: records the BASE facts again. Missing target ⇒ `Vec::new()`.
use crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::SetFramePrior;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<SetFramePrior>>(payload: &crate::standards::v1::subsets::any::schema::mutations::discard_frame_prior::component::DiscardFramePrior, base: &RemodelingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.frame_priors.iter().filter(|prior| prior.asset_id == payload.asset_id).map(|prior| crate::standards::v1::subsets::any::schema::mutations::set_frame_prior::set_frame_prior(prior.clone())).collect())
}
//#endregion 🔖️Inverse
