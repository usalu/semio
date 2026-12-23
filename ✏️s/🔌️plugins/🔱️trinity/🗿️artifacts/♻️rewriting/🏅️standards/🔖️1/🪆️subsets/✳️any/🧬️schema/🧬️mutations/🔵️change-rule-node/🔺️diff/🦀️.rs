//! 🔺️ Sparse diff of `change-rule-node`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeRuleNode, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let node = &payload.node;
    if let Some(fault) = support::node_fault(node) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [node.var.clone()]);
    }
    let Some(current) = base.rule.node(&node.var) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule has no node \"{}\".", node.var), [node.var.clone()]);
    };
    if current == node {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule node \"{}\" is already up to date.", node.var));
    }
    if let Some((code, fault)) = support::incidence_fault(&base.rule, node) {
        return protocol::MutationOutcome::error(code, fault, [node.var.clone()]);
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { nodes: Some(MapDelta::set(node.var.clone(), node.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
