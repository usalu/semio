//! 🔺️ Sparse diff of `rename-rule-variable`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;
use crate::standards::v1::subsets::any::schema::rule::{Keyed, RuleAssignment, RuleEdge, RuleGroup};
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::RenameRuleVariable, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let (from, to) = (&payload.from, &payload.to);
    if let Some(fault) = support::variable_fault(to) {
        return protocol::MutationOutcome::fatal("mutation.invariant", fault, [to.clone()]);
    }
    if !base.rule.declares(from) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule declares no variable \"{from}\"."), [from.clone()]);
    }
    if from == to {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The variable is already named \"{to}\"."));
    }
    if base.rule.declares(to) {
        return protocol::MutationOutcome::error("mutation.duplicate-id", format!("The rule already declares the variable \"{to}\"."), [to.clone()]);
    }
    if support::mentions(&base.rule, to) || base.rule_layout.contains_key(to) {
        return protocol::MutationOutcome::error("mutation.target-referenced", format!("The rule already refers to \"{to}\" in an expression or its layout."), [to.clone()]);
    }
    let rule = &base.rule;
    let renamed = |var: &str| if var == from.as_str() { to.clone() } else { var.to_string() };
    let mut nodes = MapDelta::default();
    if let Some(node) = rule.node(from) {
        let mut next = node.clone();
        next.var = to.clone();
        nodes.absorb(MapDelta::remove(from.clone()));
        nodes.absorb(MapDelta::set(to.clone(), next));
    }
    let mut edges: MapDelta<RuleEdge> = MapDelta::default();
    for edge in rule.edges.iter().filter(|edge| [&edge.var, &edge.source.node, &edge.target.node].contains(&from)) {
        let mut next = edge.clone();
        next.var = renamed(&edge.var);
        next.source.node = renamed(&edge.source.node);
        next.target.node = renamed(&edge.target.node);
        if next.var != edge.var {
            edges.absorb(MapDelta::remove(edge.var.clone()));
        }
        edges.absorb(MapDelta::set(next.var.clone(), next));
    }
    let mut assignments: MapDelta<RuleAssignment> = MapDelta::default();
    for assignment in &rule.assignments {
        let next = RuleAssignment { var: renamed(&assignment.var), property: assignment.property.clone(), expression: support::rename_references(&assignment.expression, from, to) };
        if &next != assignment {
            if next.var != assignment.var {
                assignments.absorb(MapDelta::remove(assignment.key()));
            }
            assignments.absorb(MapDelta::set(next.key(), next));
        }
    }
    let condition = rule.condition.as_ref().map(|text| support::rename_references(text, from, to));
    let mut groups: MapDelta<RuleGroup> = MapDelta::default();
    for group in &rule.groups {
        let next = RuleGroup { name: group.name.clone(), condition: group.condition.as_ref().map(|text| support::rename_references(text, from, to)) };
        if &next != group {
            groups.absorb(MapDelta::set(next.name.clone(), next));
        }
    }
    let patch = RulePatch {
        groups: (!groups.is_empty()).then_some(groups),
        nodes: (!nodes.is_empty()).then_some(nodes),
        edges: (!edges.is_empty()).then_some(edges),
        condition: (condition != rule.condition).then_some(condition),
        assignments: (!assignments.is_empty()).then_some(assignments),
        ..Default::default()
    };
    let layout = base.rule_layout.get(from).map(|point| {
        let mut layout = MapDelta::remove(from.clone());
        layout.absorb(MapDelta::set(to.clone(), *point));
        layout
    });
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), rule_layout: layout, ..Default::default() })
}
//#endregion 🔖️Diff
