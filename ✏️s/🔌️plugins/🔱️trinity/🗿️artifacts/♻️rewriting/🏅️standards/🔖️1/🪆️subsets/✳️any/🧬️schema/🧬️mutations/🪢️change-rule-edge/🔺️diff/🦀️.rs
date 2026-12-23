//! 🔺️ Sparse diff of `change-rule-edge`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeRuleEdge, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let edge = &payload.edge;
    let Some(current) = base.rule.edge(&edge.var) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule has no edge \"{}\".", edge.var), [edge.var.clone()]);
    };
    if current == edge {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule edge \"{}\" is already up to date.", edge.var));
    }
    if let Some((code, fault)) = support::edge_fault(&base.rule, edge) {
        return protocol::MutationOutcome::error(code, fault, [edge.var.clone()]);
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { edges: Some(MapDelta::set(edge.var.clone(), edge.clone())), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
