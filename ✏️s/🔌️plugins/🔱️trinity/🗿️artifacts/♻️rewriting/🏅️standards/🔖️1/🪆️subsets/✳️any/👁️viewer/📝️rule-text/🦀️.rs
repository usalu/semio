//! 📝️ The readable form of a rule: clauses over its pattern, with expressions in their canonical text.

use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleEndpoint, RuleMode, RuleNode, RulePort, RulePortDirection, RulePortRole, RuleRole};
use semio_s_trinity_rewriting_expression::{parse, print};

fn readable(text: &str) -> String {
    parse(text).ok().and_then(|expression| print(&expression).ok()).unwrap_or_else(|| text.to_owned())
}

fn node_text(rule: &Rule, var: &str, bare: bool) -> String {
    match rule.node(var).and_then(|node| node.kind.as_deref()) {
        Some(kind) if !bare => format!("({var}:{kind})"),
        _ => format!("({var})"),
    }
}

fn end_text(rule: &Rule, end: &RuleEndpoint, bare: bool) -> String {
    let node = node_text(rule, &end.node, bare);
    match &end.port {
        Some(port) => format!("{}@{port})", node.trim_end_matches(')')),
        None => node,
    }
}

fn patterns(rule: &Rule, holds: &dyn Fn(RuleRole) -> bool) -> Vec<String> {
    let mut named = Vec::new();
    let mut found: Vec<String> = rule
        .edges
        .iter()
        .filter(|edge| holds(edge.role))
        .map(|edge| {
            let mut end = |end: &RuleEndpoint| {
                let bare = named.contains(&end.node) || rule.node(&end.node).is_some_and(|node| !holds(node.role));
                named.push(end.node.clone());
                end_text(rule, end, bare)
            };
            let source = end(&edge.source);
            let label = edge.kind.as_ref().map_or_else(|| edge.var.clone(), |kind| format!("{}:{kind}", edge.var));
            format!("{source}-[{label}]-{}{}", if edge.directed { ">" } else { "" }, end(&edge.target))
        })
        .collect();
    found.extend(rule.nodes.iter().filter(|node| holds(node.role) && !named.contains(&node.var)).map(|node| node_text(rule, &node.var, false)));
    found
}

fn port_text(node: &RuleNode, port: &RulePort) -> String {
    let direction = port.direction.map(|direction| match direction {
        RulePortDirection::In => "in",
        RulePortDirection::Out => "out",
        RulePortDirection::Undirected => "undirected",
    });
    let typed = match (direction, &port.kind) {
        (Some(direction), Some(kind)) => format!(" {direction}:{kind}"),
        (Some(direction), None) => format!(" {direction}"),
        (None, Some(kind)) => format!(" :{kind}"),
        (None, None) => String::new(),
    };
    format!("{}.{}{typed}", node.var, port.id)
}

/// 📜️ One clause per line: what is matched, what is required with each forbidden group, what is deleted, created and set, and
/// how often; a clause without content is left out. A port of a preserved node is written with the step it takes, `SET a:Kind` changes a kind.
pub fn rule_text(rule: &Rule) -> String {
    let matched = patterns(rule, &|role| matches!(role, RuleRole::Preserve | RuleRole::Delete));
    let mut lines: Vec<String> = (!matched.is_empty()).then(|| format!("MATCH {}", matched.join(", "))).into_iter().collect();
    for node in rule.nodes.iter().filter(|node| matches!(node.role, RuleRole::Preserve | RuleRole::Delete)) {
        for port in node.ports.iter().filter(|port| (port.is_any() || port.is_free()) && !(node.role == RuleRole::Preserve && port.role == Some(RulePortRole::Create))) {
            let marks = [(port.is_any(), " ANY"), (port.is_free(), " FREE")].into_iter().filter(|(set, _)| *set).map(|(_, word)| word).collect::<String>();
            lines.push(format!("PORT {}{marks}", port_text(node, port)));
        }
    }
    let mut required: Vec<String> = rule.condition.as_deref().filter(|text| !text.trim().is_empty()).map(readable).into_iter().collect();
    let groups = rule.forbidden_groups();
    if required.len() + groups.len() > 1 {
        required.iter_mut().filter(|condition| condition.contains(" or ")).for_each(|condition| *condition = format!("({condition})"));
    }
    for group in groups {
        let mut part = rule.clone();
        part.nodes.retain(|node| node.role != RuleRole::Forbid || node.group.as_deref().unwrap_or_default() == group);
        part.edges.retain(|edge| edge.role != RuleRole::Forbid || edge.group.as_deref().unwrap_or_default() == group);
        let pattern = patterns(&part, &|role| role == RuleRole::Forbid).join(", ");
        required.push(match rule.group_condition(group).filter(|text| !text.trim().is_empty()) {
            Some(condition) => format!("NOT EXISTS {{ {pattern} WHERE {} }}", readable(condition)),
            None => format!("NOT EXISTS {pattern}"),
        });
    }
    if !required.is_empty() {
        lines.push(format!("WHERE {}", required.join(" AND ")));
    }
    let deleted: Vec<&str> = rule.nodes.iter().filter(|node| node.role == RuleRole::Delete).map(|node| node.var.as_str()).chain(rule.edges.iter().filter(|edge| edge.role == RuleRole::Delete).map(|edge| edge.var.as_str())).collect();
    if !deleted.is_empty() {
        lines.push(format!("DELETE {}", deleted.join(", ")));
    }
    for (keyword, ensure) in [("CREATE", false), ("MERGE", true)] {
        let mut part = rule.clone();
        part.nodes.retain(|node| node.role != RuleRole::Create || node.ensure == ensure);
        part.edges.retain(|edge| edge.ensure == ensure);
        let created = patterns(&part, &|role| role == RuleRole::Create);
        if !created.is_empty() {
            lines.push(format!("{keyword} {}", created.join(", ")));
        }
    }
    let preserved = || rule.nodes.iter().filter(|node| node.role == RuleRole::Preserve);
    for (keyword, role) in [("REMOVE PORT", RulePortRole::Delete), ("ADD PORT", RulePortRole::Create)] {
        for node in preserved() {
            lines.extend(node.ports.iter().filter(|port| port.role == Some(role)).map(|port| format!("{keyword} {}", port_text(node, port))));
        }
    }
    let mut set: Vec<String> = preserved().filter_map(|node| node.new_kind.as_ref().map(|kind| format!("{}:{kind}", node.var))).collect();
    set.extend(preserved().flat_map(|node| node.ports.iter().filter(|port| port.role.is_none()).filter_map(|port| port.new_kind.as_ref().map(|kind| format!("{}.{}:{kind}", node.var, port.id)))));
    set.extend(rule.edges.iter().filter(|edge| edge.role == RuleRole::Preserve).filter_map(|edge| edge.new_kind.as_ref().map(|kind| format!("{}:{kind}", edge.var))));
    set.extend(rule.assignments.iter().map(|assignment| format!("{}.{} = {}", assignment.var, assignment.property, readable(&assignment.expression))));
    if !set.is_empty() {
        lines.push(format!("SET {}", set.join(", ")));
    }
    if let Some(times) = rule.strategy.times.filter(|_| rule.strategy.mode == RuleMode::Exhaustive) {
        lines.push(format!("TIMES {times}"));
    }
    lines.join("\n")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
