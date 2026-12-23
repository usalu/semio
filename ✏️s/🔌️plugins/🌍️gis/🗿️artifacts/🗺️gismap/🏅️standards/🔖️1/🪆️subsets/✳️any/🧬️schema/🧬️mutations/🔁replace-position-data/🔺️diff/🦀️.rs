//! 🔺️ Sparse diff construction for `replace-position-data`.
use crate::schema::feature::geometry_fault;
use super::ReplacePositionData;
use crate::diff::{GisMapDiff, GisMapFeaturesDelta};
use crate::{GisMapSnapshot, MapFeaturePatch};

//#region 🔹Diff
/// 🔺️ Builds the sparse `positions` delta directly from the payload — a single `modified` entry —
/// real handcrafted construction, never apply-then-capture, never a snapshot clone. Error
/// `target-missing` when `id` doesn't name a position; Warning `no-op` when `new_data` already
/// equals the position's current data.
pub fn diff(payload: &ReplacePositionData, base: &GisMapSnapshot) -> protocol::MutationOutcome<GisMapDiff> {
    let Some(existing) = base.positions.iter().find(|feature| feature.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Position \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if existing.data == payload.new_data {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Position \"{}\" data is already identical to the requested replacement.", payload.id));
    }
    if let Some(fault) = geometry_fault("positions", &payload.new_data) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(GisMapDiff {
        positions: Some(GisMapFeaturesDelta::modification(payload.id.clone(), MapFeaturePatch { data: Some(payload.new_data.clone()), ..Default::default() })),
        ..Default::default()
    })
}
//#endregion 🔹Diff
