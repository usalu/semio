//! 🔺️ Sparse diff construction for `change-exaggeration`.
use super::ChangeExaggeration;
use crate::diff::GisTerrainDiff;
use crate::GisTerrainSnapshot;

//#region 🔹Diff
/// 🔺️ Builds the sparse `exaggeration` field delta directly from the payload — real handcrafted
/// construction, never apply-then-capture, never a snapshot clone. Warning `no-op` when
/// `new_exaggeration` already equals `base.exaggeration`.
pub fn diff(payload: &ChangeExaggeration, base: &GisTerrainSnapshot) -> protocol::MutationOutcome<GisTerrainDiff> {
    if !crate::schema::snapshot::exaggeration_in_range(payload.new_exaggeration) {
        return protocol::MutationOutcome::error("terrain.exaggeration.invalid", "Exaggeration must be between 0.5 and 5.", ["exaggeration"]);
    }
    if base.exaggeration == payload.new_exaggeration {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Exaggeration is already {}.", payload.new_exaggeration));
    }
    protocol::MutationOutcome::new(crate::diff::diff_exaggeration(payload.new_exaggeration))
}
//#endregion 🔹Diff
