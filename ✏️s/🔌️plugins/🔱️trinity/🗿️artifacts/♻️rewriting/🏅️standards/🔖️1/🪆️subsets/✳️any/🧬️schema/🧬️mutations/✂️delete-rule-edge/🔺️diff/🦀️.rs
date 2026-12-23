//! 🔺️ Sparse diff of `delete-rule-edge`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::DeleteRuleEdge, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let var = &payload.var;
    if base.rule.edge(var).is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule edge \"{var}\" is already absent."));
    }
    let patch = RulePatch { edges: Some(MapDelta::remove(var.clone())), assignments: support::remove_assignments(&base.rule, &[var.as_str()]), ..Default::default() };
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), ..Default::default() })
}
//#endregion 🔖️Diff
