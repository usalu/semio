//! 🔭️ The two views of one rule graph: what each canvas draws, where, and how every role is marked.

use std::collections::{BTreeMap, HashMap, HashSet};

#[path = "directed-edges.rs"]
mod directed_edges;
pub use directed_edges::DirectedEdges;

use crate::viewer::rewriting::messages::Message;
use crate::standards::v1::subsets::any::schema::layout::RuleLayout;
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleNode, RulePort, RulePortDirection, RulePortRole, RuleRole};
use semio_ui_scene::{NodeGraphMark, NodeGraphMarkTone};
use semio_plugin::{NodeGraphEdgeRecord, NodeGraphNodeRecord, NodeGraphPortRecord};
use semio_ui_locale::Locale;

/// 🔌️ The port id of an endpoint that names no port, on the incoming side.
pub const ANY_INPUT: &str = "";
/// 🔌️ The port id of an endpoint that names no port, on the outgoing side.
pub const ANY_OUTPUT: &str = "";

/// ↔️ The canvas a view is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleSide {
    Left,
    Right,
}

impl RuleSide {
    /// 👁️ Whether elements of `role` are drawn on this side.
    pub const fn draws(self, role: RuleRole) -> bool {
        match self {
            Self::Left => matches!(role, RuleRole::Preserve | RuleRole::Delete | RuleRole::Forbid),
            Self::Right => matches!(role, RuleRole::Preserve | RuleRole::Create),
        }
    }
}

/// 🖼️ What one canvas shows.
#[derive(Clone, Debug, Default)]
pub struct RuleView {
    pub nodes: Vec<NodeGraphNodeRecord>,
    pub edges: Vec<NodeGraphEdgeRecord>,
    pub marks: Vec<NodeGraphMark>,
    pub directed_edges: DirectedEdges,
}

/// 🎨️ The mark tone and the words of a role.
pub const fn role_mark(role: RuleRole) -> (NodeGraphMarkTone, Message) {
    match role {
        RuleRole::Preserve => (NodeGraphMarkTone::Kept, Message::KeptMark),
        RuleRole::Delete => (NodeGraphMarkTone::Removed, Message::DeletedMark),
        RuleRole::Create => (NodeGraphMarkTone::Added, Message::CreatedMark),
        RuleRole::Forbid => (NodeGraphMarkTone::Forbidden, Message::ForbiddenMark),
    }
}

/// 📐️ One position per variable, shared by both canvases: the laid out point, else a slot by key order.
pub fn rule_positions(rule: &Rule, layout: &RuleLayout) -> BTreeMap<String, LayoutPoint> {
    crate::standards::v1::subsets::any::schema::rule_graph_slots(rule).into_iter().map(|(var, slot)| {
        let point = layout.get(&var).copied().unwrap_or(slot);
        (var, point)
    }).collect()
}

fn port_record(node: &str, id: &str, label: String) -> NodeGraphPortRecord {
    NodeGraphPortRecord { id: format!("{node}@{id}"), label: Some(label), ..Default::default() }
}

/// 🔌️ Whether the canvas of `side` draws this port: a removed port is only found, an added one only built.
pub fn draws_port(node: &RuleNode, port: &RulePort, side: RuleSide) -> bool {
    let role = port.role.filter(|_| node.role == RuleRole::Preserve);
    match side {
        RuleSide::Left => role != Some(RulePortRole::Create),
        RuleSide::Right => role != Some(RulePortRole::Delete),
    }
}

fn kind_change(before: Option<&str>, after: Option<&str>, locale: Locale) -> String {
    let before = before.unwrap_or(Message::AnyKind.text(locale));
    match after.filter(|after| *after != before) {
        Some(after) => format!("{before} → {after}"),
        None => before.to_owned(),
    }
}

fn port_label(node: &RuleNode, port: &RulePort, side: RuleSide, locale: Locale) -> String {
    let after = port.new_kind.as_deref().filter(|_| side == RuleSide::Right && node.role == RuleRole::Preserve && port.role.is_none());
    let mut label = match (port.kind.as_deref(), after) {
        (None, None) => port.id.clone(),
        (kind, after) => format!("{}: {}", port.id, kind_change(kind, after, locale)),
    };
    if node.role == RuleRole::Preserve {
        match port.role {
            Some(RulePortRole::Delete) => label = format!("− {label}"),
            Some(RulePortRole::Create) => label = format!("+ {label}"),
            None => {}
        }
    }
    if side == RuleSide::Left {
        let marks: Vec<&str> = [(port.is_any(), Message::AnyShort), (port.is_free(), Message::FreeShort)].into_iter().filter(|(set, _)| *set).map(|(_, message)| message.text(locale)).collect();
        if !marks.is_empty() {
            label = format!("{label} ({})", marks.join(", "));
        }
    }
    label
}

fn node_record(node: &RuleNode, point: LayoutPoint, side: RuleSide, locale: Locale) -> NodeGraphNodeRecord {
    let column = |incoming: bool| {
        let mut ports: Vec<NodeGraphPortRecord> = node.ports.iter().filter(|port| draws_port(node, port, side) && match port.direction { Some(RulePortDirection::In) => incoming, Some(RulePortDirection::Out) => !incoming, Some(RulePortDirection::Undirected) | None => true }).map(|port| port_record(&node.var, &port.id, port_label(node, port, side, locale))).collect();
        ports.push(port_record(&node.var, if incoming { ANY_INPUT } else { ANY_OUTPUT }, String::new()));
        ports
    };
    let (inputs, outputs) = (column(true), column(false));
    let rows = inputs.len().max(outputs.len());
    let kind = kind_change(node.kind.as_deref(), node.kind_after().filter(|_| side == RuleSide::Right), locale);
    NodeGraphNodeRecord {
        id: node.var.clone(),
        label: Some(format!("{}: {kind}", node.var)),
        x: point.x,
        y: point.y,
        width: 160.0,
        height: 40.0 + 18.0 * rows as f64,
        inputs,
        outputs,
        ..Default::default()
    }
}

/// 🖼️ The canvas of `side`: its nodes, the edges between them and one role mark per element.
pub fn rule_view(rule: &Rule, layout: &RuleLayout, side: RuleSide, locale: Locale) -> RuleView {
    let positions = rule_positions(rule, layout);
    let mut view = RuleView::default();
    let mut mark = |marks: &mut Vec<NodeGraphMark>, target: &str, role: RuleRole, group: Option<&str>| {
        let (tone, message) = role_mark(role);
        let words = message.text(locale);
        let label = group.map_or_else(|| words.to_owned(), |group| match rule.group_condition(group) {
            Some(condition) => format!("{words} ({group}, {})", Message::OnlyIf.fill(locale, &[condition])),
            None => format!("{words} ({group})"),
        });
        marks.push(NodeGraphMark { target: target.to_owned(), tone, label: Some(label) });
    };
    for node in rule.nodes.iter().filter(|node| side.draws(node.role)) {
        view.nodes.push(node_record(node, positions[&node.var], side, locale));
        mark(&mut view.marks, &node.var, node.role, node.group.as_deref().filter(|_| node.role == RuleRole::Forbid));
    }
    if rule.edges.is_empty() { return view; }
    let mut visible_ports: HashMap<&str, Option<HashSet<&str>>> = HashMap::with_capacity(rule.nodes.len());
    for node in &rule.nodes {
        visible_ports.entry(node.var.as_str()).or_insert_with(|| side.draws(node.role).then(|| {
            node.ports.iter().filter(|port| draws_port(node, port, side)).map(|port| port.id.as_str()).collect()
        }));
    }
    let ports_at = |node: &str| visible_ports.get(node).and_then(Option::as_ref);
    let drawn_port = |ports: &HashSet<&str>, port: &Option<String>| port.as_ref().filter(|port| ports.contains(port.as_str())).cloned();
    for edge in rule.edges.iter().filter(|edge| side.draws(edge.role)) {
        let (Some(source), Some(target)) = (ports_at(&edge.source.node), ports_at(&edge.target.node)) else { continue; };
        if edge.directed { view.directed_edges.insert(edge.var.clone()); }
        view.edges.push(NodeGraphEdgeRecord {
            id: edge.var.clone(),
            source_node_id: edge.source.node.clone(),
            source_port_id: drawn_port(source, &edge.source.port).unwrap_or_else(|| ANY_OUTPUT.into()),
            target_node_id: edge.target.node.clone(),
            target_port_id: drawn_port(target, &edge.target.port).unwrap_or_else(|| ANY_INPUT.into()),
            label: Some(match (edge.kind.as_deref(), edge.kind_after().filter(|_| side == RuleSide::Right)) {
                (None, None) => edge.var.clone(),
                (kind, after) => format!("{}: {}", edge.var, kind_change(kind, after, locale)),
            }),
        });
        mark(&mut view.marks, &edge.var, edge.role, edge.group.as_deref().filter(|_| edge.role == RuleRole::Forbid));
    }
    view
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
