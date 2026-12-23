//! 🔺️ Sparse diff of `create-rule-edge`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateRuleEdge, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let edge = &payload.edge;
    if let Some(fault) = support::variable_fault(&edge.var) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [edge.var.clone()]);
    }
    if base.rule.declares(&edge.var) {
        return protocol::MutationOutcome::error("mutation.duplicate-id", format!("The rule already declares the variable \"{}\".", edge.var), [edge.var.clone()]);
    }
    if let Some((code, fault)) = support::edge_fault(&base.rule, edge) {
        return protocol::MutationOutcome::error(code, fault, [edge.var.clone()]);
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { edges: Some(MapDelta::set(edge.var.clone(), edge.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
