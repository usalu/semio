//! ▶️ Compiles the persisted rule record into the budgeted engine's two-sided rule.

use crate::standards::v1::subsets::any::schema::expression::parse;
use crate::standards::v1::subsets::any::schema::rule::{default_parameter_bindings, Rule, RuleDangling, RuleEndpoint, RuleMode, RuleNode, RulePort, RulePortDirection, RulePortRole, RuleRole};
use crate::standards::v1::subsets::any::schema::{layout::RuleLayout, model::LayoutPoint};
use semio_framework_graph_manifest::PropertyBag;
use semio_s_trinity_port_graph_rewriting as engine;

#[derive(Clone, Copy, PartialEq)]
enum Side<'a> {
    Left,
    Right,
    Forbidden(&'a str),
}

impl Side<'_> {
    fn keeps(self, role: RuleRole, group: &Option<String>) -> bool {
        match self {
            Self::Left => matches!(role, RuleRole::Preserve | RuleRole::Delete),
            Self::Right => matches!(role, RuleRole::Preserve | RuleRole::Create),
            Self::Forbidden(name) => role == RuleRole::Forbid && group.as_deref().unwrap_or_default() == name,
        }
    }
}

fn pattern_port(node: &RuleNode, port: &RulePort, side: Side) -> Option<engine::PatternPort> {
    let role = port.role.filter(|_| node.role == RuleRole::Preserve);
    let absent = match side {
        Side::Left => Some(RulePortRole::Create),
        Side::Right => Some(RulePortRole::Delete),
        Side::Forbidden(_) => None,
    };
    if role.is_some() && role == absent {
        return None;
    }
    let after = side == Side::Right && node.role == RuleRole::Preserve && role.is_none();
    let matches = side != Side::Right && node.role != RuleRole::Create;
    Some(engine::PatternPort {
        id: port.id.clone(),
        kind: port.new_kind.as_ref().filter(|_| after).or(port.kind.as_ref()).cloned(),
        direction: port.direction.map(|direction| match direction {
            RulePortDirection::In => engine::PortDirection::In,
            RulePortDirection::Out => engine::PortDirection::Out,
            RulePortDirection::Undirected => engine::PortDirection::Undirected,
        }),
        any: matches && port.is_any(),
        free: matches && port.is_free(),
    })
}

fn side(rule: &Rule, side: Side) -> engine::PatternGraph {
    let endpoint = |end: &RuleEndpoint| engine::Endpoint { node: end.node.clone(), port: end.port.clone() };
    engine::PatternGraph {
        nodes: rule
            .nodes
            .iter()
            .filter(|node| side.keeps(node.role, &node.group))
            .map(|node| engine::PatternNode {
                var: node.var.clone(),
                kind: if side == Side::Right { node.kind_after() } else { node.kind.as_deref() }.map(str::to_owned),
                ports: node.ports.iter().filter_map(|port| pattern_port(node, port, side)).collect(),
                ensure: node.ensure && node.role == RuleRole::Create,
                offset: None,
            })
            .collect(),
        edges: rule
            .edges
            .iter()
            .filter(|edge| side.keeps(edge.role, &edge.group))
            .map(|edge| engine::PatternEdge {
                var: edge.var.clone(),
                kind: if side == Side::Right { edge.kind_after() } else { edge.kind.as_deref() }.map(str::to_owned),
                source: endpoint(&edge.source),
                target: endpoint(&edge.target),
                directed: edge.directed,
                ensure: edge.ensure && edge.role == RuleRole::Create,
            })
            .collect(),
    }
}

/// 🧾️ Maps `preserve` and `delete` to the left side, `preserve` and `create` to the right side and every `forbid` group to one
/// forbidden pattern with its condition. A preserved element takes its new kind on the right, a port of a preserved node is
/// only on the right when created and only on the left when deleted. Text that does not parse is a diagnostic: on its element
/// for an assignment, without one for a condition.
pub fn compile_rule(rule: &Rule) -> Result<engine::Rule, Vec<engine::Diagnostic>> {
    let unparsed = |element: Option<String>| engine::Diagnostic { code: engine::DiagnosticCode::InvalidExpression, element, severity: engine::Severity::Error };
    let mut findings = Vec::new();
    let mut read = |text: Option<&str>| text.filter(|text| !text.trim().is_empty()).and_then(|text| parse(text).map_err(|_| findings.push(unparsed(None))).ok());
    let condition = read(rule.condition.as_deref());
    let forbidden = rule.forbidden_groups().into_iter().map(|group| engine::ForbiddenPattern { group: group.to_owned(), pattern: side(rule, Side::Forbidden(group)), condition: read(rule.group_condition(group)) }).collect();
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
    let strategy = &rule.strategy;
    Ok(engine::Rule {
        left: side(rule, Side::Left),
        forbidden,
        condition,
        right: side(rule, Side::Right),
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
            times: strategy.times,
        },
    })
}

/// 📐️ Every rule node variable with its default position: key order, four per row, 220 units apart and 160 between rows.
pub fn rule_graph_slots(rule: &Rule) -> Vec<(String, LayoutPoint)> {
    rule.nodes.iter().enumerate().map(|(index, node)| (node.var.clone(), LayoutPoint { x: (index % 4) as f64 * 220.0, y: (index / 4) as f64 * 160.0 })).collect()
}

/// 📍️ [`compile_rule`] whose created nodes land where the rule draws them: as far from the match of the left node they are
/// wired to, or else of the first left node, as in `layout`.
pub fn compile_placed_rule(rule: &Rule, layout: &RuleLayout) -> Result<engine::Rule, Vec<engine::Diagnostic>> {
    let mut compiled = compile_rule(rule)?;
    let points: std::collections::BTreeMap<String, _> = rule_graph_slots(rule).into_iter().map(|(var, slot)| (var.clone(), layout.get(&var).copied().unwrap_or(slot))).collect();
    let matched = |var: &str| compiled.left.nodes.iter().any(|node| node.var == var);
    let first = compiled.left.nodes.first().map(|node| node.var.clone());
    let wired = |var: &str| compiled.right.edges.iter().find_map(|edge| [(&edge.source, &edge.target), (&edge.target, &edge.source)].into_iter().find(|(end, other)| end.node == var && matched(&other.node)).map(|(_, other)| other.node.clone()));
    let offsets: Vec<Option<engine::Offset>> = compiled.right.nodes.iter().map(|node| {
        let from = (!matched(&node.var)).then(|| wired(&node.var).or_else(|| first.clone())).flatten()?;
        let (at, anchor) = (points.get(&node.var)?, points.get(&from)?);
        Some(engine::Offset { x: at.x - anchor.x, y: at.y - anchor.y, from })
    }).collect();
    for (node, offset) in compiled.right.nodes.iter_mut().zip(offsets) {
        node.offset = offset;
    }
    Ok(compiled)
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
