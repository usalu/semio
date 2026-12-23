//! ▶️ Compiles the persisted rule record into the budgeted engine's two-sided rule.

use crate::standards::v1::subsets::any::schema::expression::parse;
use crate::standards::v1::subsets::any::schema::rule::{default_parameter_bindings, Rule, RuleDangling, RuleEndpoint, RuleMode, RulePortDirection, RuleRole};
use semio_framework_graph_manifest::PropertyBag;
use semio_s_trinity_port_graph_rewriting as engine;

fn side(rule: &Rule, keeps: impl Fn(RuleRole, &Option<String>) -> bool) -> engine::PatternGraph {
    let direction = |direction| match direction {
        RulePortDirection::In => engine::PortDirection::In,
        RulePortDirection::Out => engine::PortDirection::Out,
        RulePortDirection::Undirected => engine::PortDirection::Undirected,
    };
    let endpoint = |end: &RuleEndpoint| engine::Endpoint { node: end.node.clone(), port: end.port.clone() };
    engine::PatternGraph {
        nodes: rule
            .nodes
            .iter()
            .filter(|node| keeps(node.role, &node.group))
            .map(|node| engine::PatternNode {
                var: node.var.clone(),
                kind: node.kind.clone(),
                ports: node.ports.iter().map(|port| engine::PatternPort { id: port.id.clone(), kind: port.kind.clone(), direction: port.direction.map(direction), ..Default::default() }).collect(),
                ensure: node.ensure && node.role == RuleRole::Create,
            })
            .collect(),
        edges: rule
            .edges
            .iter()
            .filter(|edge| keeps(edge.role, &edge.group))
            .map(|edge| engine::PatternEdge { var: edge.var.clone(), kind: edge.kind.clone(), source: endpoint(&edge.source), target: endpoint(&edge.target), directed: edge.directed, ensure: edge.ensure && edge.role == RuleRole::Create })
            .collect(),
    }
}

/// 🧾️ Maps `preserve` and `delete` to the left side, `preserve` and `create` to the right side and every `forbid` group to one
/// forbidden pattern. Text that does not parse is a diagnostic: on its element for an assignment, without one for the condition.
pub fn compile_rule(rule: &Rule) -> Result<engine::Rule, Vec<engine::Diagnostic>> {
    let unparsed = |element: Option<String>| engine::Diagnostic { code: engine::DiagnosticCode::InvalidExpression, element, severity: engine::Severity::Error };
    let mut findings = Vec::new();
    let condition = rule.condition.as_deref().filter(|text| !text.trim().is_empty()).and_then(|text| parse(text).map_err(|_| findings.push(unparsed(None))).ok());
    let assignments = rule
        .assignments
        .iter()
        .filter_map(|assignment| {
            parse(&assignment.expression)
                .map_err(|_| findings.push(unparsed(Some(assignment.var.clone()))))
                .ok()
                .map(|value| engine::Assignment { var: assignment.var.clone(), property: assignment.property.clone(), value })
        })
        .collect();
    if !findings.is_empty() {
        return Err(findings);
    }
    let groups: std::collections::BTreeSet<&Option<String>> =
        rule.nodes.iter().filter(|node| node.role == RuleRole::Forbid).map(|node| &node.group).chain(rule.edges.iter().filter(|edge| edge.role == RuleRole::Forbid).map(|edge| &edge.group)).collect();
    let strategy = &rule.strategy;
    Ok(engine::Rule {
        left: side(rule, |role, _| matches!(role, RuleRole::Preserve | RuleRole::Delete)),
        forbidden: groups.into_iter().map(|group| engine::ForbiddenPattern { group: group.clone().unwrap_or_default(), pattern: side(rule, |role, other| role == RuleRole::Forbid && other == group), condition: None }).collect(),
        condition,
        right: side(rule, |role, _| matches!(role, RuleRole::Preserve | RuleRole::Create)),
        assignments,
        strategy: engine::Strategy {
            mode: match strategy.mode {
                RuleMode::Once => engine::Mode::Once,
                RuleMode::All => engine::Mode::All,
                RuleMode::Exhaustive => engine::Mode::Exhaustive,
            },
            dangling: match strategy.dangling {
                RuleDangling::Delete => engine::Dangling::Delete,
                RuleDangling::Refuse => engine::Dangling::Refuse,
            },
            injective: strategy.injective,
            limits: engine::Limits { steps: strategy.limits.steps, elements: strategy.limits.elements, matches: strategy.limits.matches },
            times: None,
        },
    })
}

/// 🧮️ The parameter defaults of a rule overlaid with the bound values.
pub fn effective_bindings(rule: &Rule, bindings: &PropertyBag) -> PropertyBag {
    let mut merged = default_parameter_bindings(rule);
    for (key, value) in bindings {
        merged.insert(key.clone(), value.clone());
    }
    merged
}

#[cfg(test)]
#[path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️rule-application/🦀️.rs"]
mod tests;
