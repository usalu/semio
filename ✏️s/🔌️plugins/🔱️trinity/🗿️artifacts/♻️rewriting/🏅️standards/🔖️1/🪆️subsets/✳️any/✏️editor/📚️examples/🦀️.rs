//! 📚️ The examples of the picker: the shipped documents, among them the chain that never stops growing, a rule that
//! oscillates on the demo's working graph, and the blank rule.

use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleAssignment, RuleEdge, RuleEndpoint, RuleMode, RuleNode, RuleRole, RuleStrategy};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_ui_locale::LocalizedLabel;
use store::snapshot::ArtifactDsl;

/// 🧾️ One shipped example.
pub struct Example {
    pub id: &'static str,
    pub label: LocalizedLabel,
}

pub const OSCILLATING_ID: &str = "oscillating";
pub const BLANK_ID: &str = "blank";

/// 🗂️ Every example in picker order.
pub fn all() -> Vec<Example> {
    use crate::examples::{cap_open_ports, demo, grow_chain, prune_stubs};
    vec![
        Example { id: demo::ID, label: demo::label() },
        Example { id: prune_stubs::ID, label: prune_stubs::label() },
        Example { id: cap_open_ports::ID, label: cap_open_ports::label() },
        Example { id: grow_chain::ID, label: grow_chain::label() },
        Example { id: OSCILLATING_ID, label: LocalizedLabel::native("Oscillates", "Schwingt") },
        Example { id: BLANK_ID, label: LocalizedLabel::native("Blank rule", "Leere Regel") },
    ]
}

fn piece(var: &str, role: RuleRole) -> RuleNode {
    RuleNode { var: var.into(), kind: Some("Piece".into()), role, ..RuleNode::default() }
}

fn exhaustive(rule: Rule) -> Rule {
    Rule { strategy: RuleStrategy { mode: RuleMode::Exhaustive, ..RuleStrategy::default() }, ..rule }
}

/// 🌱️ Every piece gets a new neighbour, forever.
pub fn growing_rule() -> Rule {
    let end = |node: &str| RuleEndpoint { node: node.into(), port: None };
    exhaustive(Rule {
        nodes: vec![piece("a", RuleRole::Preserve), piece("b", RuleRole::Create)],
        edges: vec![RuleEdge { var: "e".into(), kind: Some("Connection".into()), role: RuleRole::Create, directed: true, source: end("a"), target: end("b"), ..RuleEdge::default() }],
        ..Rule::default()
    })
}

/// 🔁️ Mirrors a piece's height, again and again.
pub fn oscillating_rule() -> Rule {
    exhaustive(Rule {
        nodes: vec![piece("a", RuleRole::Preserve)],
        assignments: vec![RuleAssignment { var: "a".into(), property: "y".into(), expression: "1000 - a.y".into() }],
        ..Rule::default()
    })
}

/// 📄️ The document of an example; `None` for an unknown id.
pub fn document(id: &str) -> Option<RewritingSnapshot> {
    use crate::examples::{cap_open_ports, demo, grow_chain, prune_stubs};
    let shipped = |text: &str| RewritingSnapshot::parse_dsl(text).ok();
    match id {
        "" | "default" | BLANK_ID => Some(crate::editor::rewriting::document::default_rule_state()),
        demo::ID => shipped(demo::PRIMARY_TEXT),
        prune_stubs::ID => shipped(prune_stubs::PRIMARY_TEXT),
        cap_open_ports::ID => shipped(cap_open_ports::PRIMARY_TEXT),
        grow_chain::ID => shipped(grow_chain::PRIMARY_TEXT),
        OSCILLATING_ID => shipped(demo::PRIMARY_TEXT).map(|demo| RewritingSnapshot { rule: oscillating_rule(), parameter_bindings: Default::default(), rule_layout: Default::default(), ..demo }),
        _ => None,
    }
}
