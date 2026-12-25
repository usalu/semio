//! 🔺️ Sparse diff builder for `UpdateRegion`. A non-finite number, a rotation whose norm is not within 1e-6 of 1 or a half
//! extent not above zero ⇒ Fatal `mutation.invariant`; an identical region ⇒ Warning `mutation.no-op`.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::update_region::component::UpdateRegion, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    if let Some(region) = &payload.region {
        let finite = region.center.iter().chain(region.rotation_wxyz.iter()).chain(region.half_extents.iter()).all(|value| value.is_finite());
        let norm = region.rotation_wxyz.iter().map(|value| value * value).sum::<f64>().sqrt();
        if !finite || (norm - 1.0).abs() > 1e-6 || region.half_extents.iter().any(|extent| *extent <= 0.0) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "Region needs finite numbers, a unit rotation and half extents above zero.".to_string(), ["region".to_string()]);
        }
    }
    if base.region == payload.region {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Region is unchanged.".to_string());
    }
    protocol::MutationOutcome::new(RemodelingDiff::region_assigned(payload.region.clone()))
}
//#endregion 🔖️Diff
