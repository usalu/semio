//! 🔭️ The two views of one rule graph: what each canvas draws, where, and how every role is marked.

use std::collections::BTreeMap;

use crate::viewer::rewriting::messages::Message;
use crate::standards::v1::subsets::any::schema::layout::RuleLayout;
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleNode, RulePortDirection, RuleRole};
use semio_plugin::{NodeGraphEdgeRecord, NodeGraphMark, NodeGraphMarkTone, NodeGraphNodeRecord, NodeGraphPortRecord};
use semio_ui_locale::Locale;

/// 🔌️ The port id of an endpoint that names no port, on the incoming side.
pub const ANY_INPUT: &str = "*in";
/// 🔌️ The port id of an endpoint that names no port, on the outgoing side.
pub const ANY_OUTPUT: &str = "*out";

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

fn node_record(node: &RuleNode, point: LayoutPoint, locale: Locale) -> NodeGraphNodeRecord {
    let side = |incoming: bool| {
        let mut ports: Vec<NodeGraphPortRecord> = node.ports.iter().filter(|port| (port.direction == Some(RulePortDirection::In)) == incoming).map(|port| port_record(&node.var, &port.id, port.kind.as_ref().map_or_else(|| port.id.clone(), |kind| format!("{}: {kind}", port.id)))).collect();
        ports.push(port_record(&node.var, if incoming { ANY_INPUT } else { ANY_OUTPUT }, String::new()));
        ports
    };
    let (inputs, outputs) = (side(true), side(false));
    let rows = inputs.len().max(outputs.len());
    NodeGraphNodeRecord {
        id: node.var.clone(),
        label: Some(format!("{}: {}", node.var, node.kind.as_deref().unwrap_or(Message::AnyKind.text(locale)))),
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
        let label = group.map_or_else(|| words.to_owned(), |group| format!("{words} ({group})"));
        marks.push(NodeGraphMark { target: target.to_owned(), tone, label: Some(label) });
    };
    for node in rule.nodes.iter().filter(|node| side.draws(node.role)) {
        view.nodes.push(node_record(node, positions[&node.var], locale));
        mark(&mut view.marks, &node.var, node.role, node.group.as_deref().filter(|_| node.role == RuleRole::Forbid));
    }
    for edge in rule.edges.iter().filter(|edge| side.draws(edge.role)) {
        if ![&edge.source.node, &edge.target.node].into_iter().all(|end| rule.node(end).is_some_and(|node| side.draws(node.role))) {
            continue;
        }
        view.edges.push(NodeGraphEdgeRecord {
            id: edge.var.clone(),
            source_node_id: edge.source.node.clone(),
            source_port_id: edge.source.port.clone().unwrap_or_else(|| ANY_OUTPUT.into()),
            target_node_id: edge.target.node.clone(),
            target_port_id: edge.target.port.clone().unwrap_or_else(|| ANY_INPUT.into()),
            label: Some(edge.kind.as_ref().map_or_else(|| edge.var.clone(), |kind| format!("{}: {kind}", edge.var))),
        });
        mark(&mut view.marks, &edge.var, edge.role, edge.group.as_deref().filter(|_| edge.role == RuleRole::Forbid));
    }
    view
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
