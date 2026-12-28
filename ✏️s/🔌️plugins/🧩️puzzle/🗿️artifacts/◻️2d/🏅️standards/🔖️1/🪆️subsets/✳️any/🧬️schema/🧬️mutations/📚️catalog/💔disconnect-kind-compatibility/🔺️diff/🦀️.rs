//! 🔺️ Sparse diff builder for `DisconnectKindCompatibility` — removes one row from `meta.kindCompatibility`.
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dKindCompatibilityDelta;
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dMetaPatch;
use crate::Puzzle2dSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::DisconnectKindCompatibility, base: &Puzzle2dSnapshot) -> protocol::MutationOutcome<Puzzle2dDiff> {
    if let Some(message) = payload.ownership_error() {
        return protocol::MutationOutcome::error("mutation.invariant", message, vec![payload.source.to_string_owner(), payload.target.to_string_owner()]);
    }
    let Some(at) = base.meta.kind_compatibility.iter().position(|row| row.identity() == payload.identity()) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("{} not found", "kind-compatibility"), vec![payload.source.to_string_owner(), payload.target.to_string_owner()]);
    };
    let key = payload.key();
    protocol::MutationOutcome::new(Puzzle2dDiff { meta: Some(Puzzle2dMetaPatch { kind_compatibility: Some(Puzzle2dKindCompatibilityDelta::removal_by_id(key, at)), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
