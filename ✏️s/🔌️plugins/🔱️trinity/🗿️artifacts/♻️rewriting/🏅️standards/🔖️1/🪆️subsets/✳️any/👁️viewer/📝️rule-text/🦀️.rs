//! 📝️ The readable form of a rule: clauses over its pattern, with expressions in their canonical text.

use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleEndpoint, RuleRole};
use semio_s_trinity_rewriting_expression::{parse, print};

fn readable(text: &str) -> String {
    parse(text).map_or_else(|_| text.to_owned(), |expression| print(&expression))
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

/// 📜️ One clause per line: what is matched, what is required, forbidden, deleted, created and set.
pub fn rule_text(rule: &Rule) -> String {
    let mut lines = vec![format!("MATCH {}", patterns(rule, &|role| matches!(role, RuleRole::Preserve | RuleRole::Delete)).join(", "))];
    if let Some(condition) = rule.condition.as_deref().filter(|text| !text.trim().is_empty()) {
        lines.push(format!("WHERE {}", readable(condition)));
    }
    let forbidden = patterns(rule, &|role| role == RuleRole::Forbid);
    if !forbidden.is_empty() {
        lines.push(format!("WHERE NOT EXISTS {}", forbidden.join(", ")));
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
    if !rule.assignments.is_empty() {
        lines.push(format!("SET {}", rule.assignments.iter().map(|assignment| format!("{}.{} = {}", assignment.var, assignment.property, readable(&assignment.expression))).collect::<Vec<_>>().join(", ")));
    }
    lines.join("\n")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
