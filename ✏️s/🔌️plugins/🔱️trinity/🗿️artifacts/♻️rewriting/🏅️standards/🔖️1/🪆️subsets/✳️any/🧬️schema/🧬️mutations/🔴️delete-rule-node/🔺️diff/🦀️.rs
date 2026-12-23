//! 🔺️ Sparse diff of `delete-rule-node`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::DeleteRuleNode, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let var = &payload.var;
    if base.rule.node(var).is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule node \"{var}\" is already absent."));
    }
    let edges = support::incident_edges(&base.rule, var);
    let removed: Vec<&str> = std::iter::once(var.as_str()).chain(edges.iter().map(|edge| edge.var.as_str())).collect();
    let mut edge_delta = MapDelta::default();
    for edge in &edges {
        edge_delta.absorb(MapDelta::remove(edge.var.clone()));
    }
    let patch = RulePatch {
        nodes: Some(MapDelta::remove(var.clone())),
        edges: (!edges.is_empty()).then_some(edge_delta),
        assignments: support::remove_assignments(&base.rule, &removed),
        ..Default::default()
    };
    let layout = base.rule_layout.contains_key(var).then(|| MapDelta::remove(var.clone()));
    let outcome = protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), rule_layout: layout, ..Default::default() });
    match edges.is_empty() {
        true => outcome,
        false => outcome.absorb_messages([protocol::MutationMessage::info("mutation.cascade", format!("{} edge(s) of \"{var}\" were removed with it.", edges.len())).at([var.clone()])]),
    }
}
//#endregion 🔖️Diff
