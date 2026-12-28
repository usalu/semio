//! 🔺️ Sparse diff builder for `ConnectKindCompatibility` — appends one row to `meta.kindCompatibility`.
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dKindCompatibilityDelta;
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dMetaPatch;
use crate::Puzzle2dSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ConnectKindCompatibility, base: &Puzzle2dSnapshot) -> protocol::MutationOutcome<Puzzle2dDiff> {
    if let Some(message) = payload.ownership_error() {
        return protocol::MutationOutcome::error("mutation.invariant", message, vec![payload.source.to_string_owner(), payload.target.to_string_owner()]);
    }
    if base.meta.kind_compatibility.iter().any(|row| row.identity() == payload.identity()) {
        return protocol::MutationOutcome::new(Puzzle2dDiff::default()).absorb_messages([protocol::MutationMessage::warning("mutation.no-op", "already connected").at(vec![payload.source.to_string_owner(), payload.target.to_string_owner()])]);
    }
    let row = payload.record();
    let index = payload.index.map_or(base.meta.kind_compatibility.len(), |index| index.min(base.meta.kind_compatibility.len()));
    protocol::MutationOutcome::new(Puzzle2dDiff { meta: Some(Puzzle2dMetaPatch { kind_compatibility: Some(Puzzle2dKindCompatibilityDelta::insertion(index, row)), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
