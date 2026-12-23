//! 🔺️ Sparse diff of `remove-assignment`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::RemoveAssignment, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let key = assignment_key(&payload.var, &payload.property);
    if keyed(&base.rule.assignments, &key).is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Assignment \"{key}\" is already absent."));
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { assignments: Some(MapDelta::remove(key)), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
