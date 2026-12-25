//! 📚️ The examples of the picker: the shipped documents, among them the chain that never stops growing, a rule that
//! oscillates and the blank rule.

use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleEdge, RuleEndpoint, RuleMode, RuleNode, RuleRole, RuleStrategy};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_ui_locale::LocalizedLabel;
use store::snapshot::ArtifactDsl;

/// 🧾️ One shipped example.
pub struct Example {
    pub id: &'static str,
    pub label: LocalizedLabel,
}

/// 🗂️ Every example in picker order.
pub fn all() -> Vec<Example> {
    use crate::examples::{blank, cap_open_ports, demo, grow_chain, oscillating, prune_stubs};
    vec![
        Example { id: demo::ID, label: demo::label() },
        Example { id: prune_stubs::ID, label: prune_stubs::label() },
        Example { id: cap_open_ports::ID, label: cap_open_ports::label() },
        Example { id: grow_chain::ID, label: grow_chain::label() },
        Example { id: oscillating::ID, label: oscillating::label() },
        Example { id: blank::ID, label: blank::label() },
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

/// 🔁️ The rule of the shipped example that mirrors a piece's height, again and again.
pub fn oscillating_rule() -> Rule {
    document(crate::examples::oscillating::ID).map(|document| document.rule).unwrap_or_default()
}

/// 📄️ The document of an example, or why there is none.
pub fn document(id: &str) -> Result<RewritingSnapshot, String> {
    use crate::examples::{blank, cap_open_ports, demo, grow_chain, oscillating, prune_stubs};
    let shipped = |text: &str| RewritingSnapshot::parse_dsl(text).map_err(|error| format!("the example {id:?} cannot be read: {error}"));
    match id {
        "" | "default" => Ok(crate::editor::rewriting::document::default_rule_state()),
        blank::ID => shipped(blank::PRIMARY_TEXT),
        demo::ID => shipped(demo::PRIMARY_TEXT),
        prune_stubs::ID => shipped(prune_stubs::PRIMARY_TEXT),
        cap_open_ports::ID => shipped(cap_open_ports::PRIMARY_TEXT),
        grow_chain::ID => shipped(grow_chain::PRIMARY_TEXT),
        oscillating::ID => shipped(oscillating::PRIMARY_TEXT),
        _ => Err(format!("there is no example {id:?}")),
    }
}
