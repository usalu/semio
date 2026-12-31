//! 🔏️ Paid identity decision over the two original retained lookups.

use super::{classify_thumbnail_identity_with_effect, thumbnail_asset_source_demand, thumbnail_asset_source_with_effect, thumbnail_identity_demand, ThumbnailBinding, ThumbnailIdentityPlan, THUMBNAIL_RECIPE};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneRef, ordered_map::{BoundedOrdGrant, RetainedOrderedMapLookup, RetainedOrderedMapLookupCursor}};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingAssetStore, RemodelingSnapshot, ThumbnailBindingStore};

/// 📏️ Quotes the two borrowed selections, canonical key check and identity decision.
pub fn thumbnail_retained_identity_demand() -> (RetirementDemand, u64) {
    let (source, source_work) = thumbnail_asset_source_demand();
    let (identity, identity_work) = thumbnail_identity_demand();
    (RetirementDemand { copy_bytes: source.copy_bytes + identity.copy_bytes, depth: source.depth.max(identity.depth), ..Default::default() }, source_work + identity_work + 1)
}

fn canonical_key_matches(key: &str, source: &str, recipe: &str) -> bool {
    if source.len() > 160 || recipe != THUMBNAIL_RECIPE { return false; }
    let mut digits = [0u8; 20];
    let mut number = source.len();
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + (number % 10) as u8;
        number /= 10;
        if number == 0 { break; }
    }
    let prefix = &digits[start..];
    let bytes = key.as_bytes();
    bytes.len() == prefix.len() + 1 + source.len() + recipe.len()
        && bytes.starts_with(prefix)
        && bytes.get(prefix.len()) == Some(&b':')
        && &bytes[prefix.len() + 1..prefix.len() + 1 + source.len()] == source.as_bytes()
        && &bytes[prefix.len() + 1 + source.len()..] == recipe.as_bytes()
}

/// 🧭️ Classifies only completed original-loan lookups; content and commit validation remain mandatory.
/// The caller pays for both snapshot projections and owns both cursors, the canonical key loan and their cancellation/retirement paths.
pub fn classify_thumbnail_retained_identity(
    snapshot: RetainedCloneRef<'_, RemodelingSnapshot>, assets_cursor: &RetainedOrderedMapLookupCursor<String>, assets: RetainedCloneRef<'_, RemodelingAssetStore>, asset_id: RetainedCloneRef<'_, String>,
    bindings_cursor: &RetainedOrderedMapLookupCursor<String>, bindings: RetainedCloneRef<'_, ThumbnailBindingStore>, key: RetainedCloneRef<'_, String>,
    proposed: &ThumbnailBinding, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<Option<(ThumbnailIdentityPlan, RetainedCloneProgress)>, ValueError> {
    bindings_cursor.next_demand(bindings, key, BoundedOrdGrant::default(), 0)?;
    let outcome = bindings_cursor.outcome().ok_or_else(|| ValueError::invariant("thumbnail binding lookup is not complete"))?;
    let (demand, work) = thumbnail_retained_identity_demand();
    if effect.grant().maximum_items < 2 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
    let Some((source, source_progress)) = thumbnail_asset_source_with_effect(assets_cursor, assets, asset_id, effect)? else { return Err(ValueError::invariant("thumbnail source selection lost original grant")); };
    if !effect.performed(1)? { return Err(ValueError::invariant("thumbnail key check lost original Work")); }
    let root = snapshot.reference_identity();
    let asset_ref = assets.reference_identity();
    let binding_ref = bindings.reference_identity();
    if asset_ref.0 != root.0 || binding_ref.0 != root.0 || asset_ref.1 != root.2 || binding_ref.1 != root.2 || asset_ref.2 != &snapshot.get().assets as *const _ as usize || binding_ref.2 != &snapshot.get().thumbnail_bindings as *const _ as usize {
        return Err(ValueError::invariant("thumbnail lookup maps do not belong to the same snapshot").with_retained_progress(source_progress));
    }
    if !canonical_key_matches(key.get(), &proposed.source_content_id, &proposed.recipe) { return Err(ValueError::invariant("thumbnail lookup key does not match proposed identity").with_retained_progress(source_progress)); }
    let existing = match outcome {
        RetainedOrderedMapLookup::Found(index) => Some(bindings.get().get_index(index).ok_or_else(|| ValueError::invariant("thumbnail binding lookup index is outside its original map"))?.1),
        RetainedOrderedMapLookup::Missing(_) => None,
    };
    let Some((plan, mut progress)) = classify_thumbnail_identity_with_effect(source, existing, proposed, effect)? else { return Err(ValueError::invariant("thumbnail identity decision lost original grant")); };
    progress.copied_items += source_progress.copied_items;
    progress.copied_bytes += source_progress.copied_bytes;
    Ok(Some((plan, progress)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::thumbnail_binding_key;
    #[test]
    fn canonical_key_is_exact_without_allocating_a_second_key() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️binding-key.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let source = row["source"].as_str().unwrap();
            let key = row["key"].as_str().unwrap();
            let valid = row["valid"].as_bool().unwrap();
            assert_eq!(canonical_key_matches(key, source, THUMBNAIL_RECIPE), valid);
            assert_eq!(thumbnail_binding_key(source, THUMBNAIL_RECIPE).as_deref() == Some(key), valid);
            assert!(!canonical_key_matches(key, source, "other"));
        }
    }
}
