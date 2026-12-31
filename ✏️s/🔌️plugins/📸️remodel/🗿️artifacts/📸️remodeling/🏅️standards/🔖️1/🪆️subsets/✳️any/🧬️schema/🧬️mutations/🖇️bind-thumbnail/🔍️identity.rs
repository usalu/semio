//! 🔍️ Funded identity classification before a retained thumbnail binding.

use super::{plan_thumbnail_binding_identity, ThumbnailBinding, THUMBNAIL_RECIPE};
pub use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ThumbnailBindingPlan as ThumbnailIdentityPlan;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

/// 🧮️ One atomic identity decision over bounded metadata (at most 2,048 scanned or compared bytes).
pub const THUMBNAIL_IDENTITY_WORK: u64 = 1;

/// 📏️ Quotes the fixed-size verdict and bounded metadata scan.
pub fn thumbnail_identity_demand() -> (RetirementDemand, u64) {
    (RetirementDemand { copy_bytes: std::mem::size_of::<ThumbnailIdentityPlan>(), depth: 1, ..Default::default() }, THUMBNAIL_IDENTITY_WORK)
}

/// 🔒️ Classifies borrowed identity only; caller must pay for lookup and recheck source/content at commit.
pub fn classify_thumbnail_identity_with_effect(current_source: Option<&str>, existing: Option<&ThumbnailBinding>, proposed: &ThumbnailBinding, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ThumbnailIdentityPlan, RetainedCloneProgress)>, ValueError> {
    let (demand, units) = thumbnail_identity_demand();
    if !effect.funds(demand, units)? { return Ok(None); }
    if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail identity classification refused")); }
    let plan = if proposed.recipe != THUMBNAIL_RECIPE { ThumbnailIdentityPlan::Invalid } else { plan_thumbnail_binding_identity(current_source, existing, proposed) };
    Ok(Some((plan, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
}
