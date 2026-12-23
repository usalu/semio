//! 🔺️ Sparse diff construction for `create-position`.
use crate::schema::feature::creation_fault;
use super::CreatePosition;
use crate::diff::{GisMapDiff, GisMapFeaturesDelta};
use crate::GisMapSnapshot;

//#region 🔹Diff
/// 🔺️ Builds the sparse `positions` delta directly from the payload — a single `inserted` row at its after index — real
/// handcrafted construction, never apply-then-capture, never a snapshot clone. Every [`creation_fault`] is Fatal.
pub fn diff(payload: &CreatePosition, base: &GisMapSnapshot) -> protocol::MutationOutcome<GisMapDiff> {
    if let Some((code, message)) = creation_fault("positions", &base.positions, payload.index, &payload.item) {
        return protocol::MutationOutcome::fatal(code, message, [payload.item.id.clone()]);
    }
    protocol::MutationOutcome::new(GisMapDiff { positions: Some(GisMapFeaturesDelta::insertion(payload.index, payload.item.clone())), ..Default::default() })
}
//#endregion 🔹Diff
