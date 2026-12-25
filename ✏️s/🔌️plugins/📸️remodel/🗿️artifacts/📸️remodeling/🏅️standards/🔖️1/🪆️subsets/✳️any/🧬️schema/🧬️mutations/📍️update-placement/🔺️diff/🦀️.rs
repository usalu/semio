//! 🔺️ Sparse diff builder for `UpdatePlacement`. A non-finite number, a scale not above zero or a rotation whose norm is not
//! within 1e-6 of 1 ⇒ Fatal `mutation.invariant`; an identical placement ⇒ Warning `mutation.no-op`.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::update_placement::component::UpdatePlacement, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let placement = &payload.placement;
    let finite = placement.rotation_wxyz.iter().chain(placement.translation.iter()).chain(std::iter::once(&placement.scale)).all(|value| value.is_finite());
    let norm = placement.rotation_wxyz.iter().map(|value| value * value).sum::<f64>().sqrt();
    if !finite || placement.scale <= 0.0 || (norm - 1.0).abs() > 1e-6 {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Placement needs finite numbers, a scale above zero and a unit rotation.".to_string(), ["placement".to_string()]);
    }
    if base.placement == *placement {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Placement is unchanged.".to_string());
    }
    protocol::MutationOutcome::new(RemodelingDiff::placement_assigned(placement.clone()))
}
//#endregion 🔖️Diff
