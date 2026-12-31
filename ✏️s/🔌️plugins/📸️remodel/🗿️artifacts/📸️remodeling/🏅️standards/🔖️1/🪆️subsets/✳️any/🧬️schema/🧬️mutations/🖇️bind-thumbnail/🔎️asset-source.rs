//! 🔎️ Borrows the exact asset source under the original retained lookup loan.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneRef, ordered_map::{BoundedOrdGrant, RetainedOrderedMapLookup, RetainedOrderedMapLookupCursor}};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingAssetStore;

/// 📏️ Quotes the bounded borrowed source selection after the paid lookup completes.
pub fn thumbnail_asset_source_demand() -> (RetirementDemand, u64) {
    (RetirementDemand { copy_bytes: std::mem::size_of::<Option<&str>>(), depth: 1, ..Default::default() }, 1)
}

/// 🔒️ Captures the current source without cloning it; retain the map loan through classification and commit revalidation.
/// The cursor must be complete, not taken or closing. Its existing paid close path remains the caller's cancellation path.
pub fn thumbnail_asset_source_with_effect<'a>(cursor: &RetainedOrderedMapLookupCursor<String>, assets: RetainedCloneRef<'a, RemodelingAssetStore>, asset_id: RetainedCloneRef<'_, String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<&'a str>, RetainedCloneProgress)>, ValueError> {
    cursor.next_demand(assets, asset_id, BoundedOrdGrant::default(), 0)?;
    let outcome = cursor.outcome().ok_or_else(|| ValueError::invariant("thumbnail asset lookup is not complete"))?;
    source_for_outcome(assets.get(), outcome, effect)
}

pub(super) fn source_for_outcome<'a>(assets: &'a RemodelingAssetStore, outcome: RetainedOrderedMapLookup, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<&'a str>, RetainedCloneProgress)>, ValueError> {
    let (demand, work) = thumbnail_asset_source_demand();
    if !effect.funds(demand, work)? { return Ok(None); }
    if !effect.performed(work)? { return Err(ValueError::invariant("thumbnail asset source selection lost original Work")); }
    let source = match outcome {
        RetainedOrderedMapLookup::Found(index) => Some(assets.get_index(index).ok_or_else(|| ValueError::invariant("thumbnail asset lookup index is outside its original map"))?.1.child_id.as_str()),
        RetainedOrderedMapLookup::Missing(_) => None,
    };
    Ok(Some((source, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
}
