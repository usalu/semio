//! 🔺️ Sparse diff of `set-assignment`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::SetAssignment, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let assignment = &payload.assignment;
    if let Some(fault) = support::property_fault(&assignment.property) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [assignment.property.clone()]);
    }
    if !base.rule.declares(&assignment.var) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule declares no variable \"{}\".", assignment.var), [assignment.var.clone()]);
    }
    let key = assignment_key(&assignment.var, &assignment.property);
    if keyed(&base.rule.assignments, &key) == Some(assignment) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Assignment \"{key}\" is already up to date."));
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { assignments: Some(MapDelta::set(key, assignment.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
