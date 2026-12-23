//! 🔺️ Sparse diff of `create-rule-node`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateRuleNode, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let node = &payload.node;
    if let Some(fault) = support::node_fault(node) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [node.var.clone()]);
    }
    if base.rule.declares(&node.var) {
        return protocol::MutationOutcome::error("mutation.duplicate-id", format!("The rule already declares the variable \"{}\".", node.var), [node.var.clone()]);
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { nodes: Some(MapDelta::set(node.var.clone(), node.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
