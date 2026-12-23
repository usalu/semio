//! 🔺️ Sparse diff construction for `create-region`.
use crate::schema::feature::creation_fault;
use super::CreateRegion;
use crate::diff::{GisMapDiff, GisMapFeaturesDelta};
use crate::GisMapSnapshot;

//#region 🔹Diff
/// 🔺️ Builds the sparse `regions` delta directly from the payload — a single `inserted` row at its after index — real
/// handcrafted construction, never apply-then-capture, never a snapshot clone. Every [`creation_fault`] is Fatal.
pub fn diff(payload: &CreateRegion, base: &GisMapSnapshot) -> protocol::MutationOutcome<GisMapDiff> {
    if let Some((code, message)) = creation_fault("regions", &base.regions, payload.index, &payload.item) {
        return protocol::MutationOutcome::fatal(code, message, [payload.item.id.clone()]);
    }
    protocol::MutationOutcome::new(GisMapDiff { regions: Some(GisMapFeaturesDelta::insertion(payload.index, payload.item.clone())), ..Default::default() })
}
//#endregion 🔹Diff
