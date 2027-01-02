//! 🏁️ Turns a preview's recorded effects into the working graph's own mutations, and a selection of the working graph into a rule.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
#[cfg(test)]
use std::sync::Arc;

use crate::editor::rewriting::rule_gestures::fresh_variable;
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::standards::v1::subsets::any::schema::rule::{Rule, RuleEdge, RuleEndpoint, RuleNode, RulePort, RulePortDirection, RuleRole};
use semio_s_artifact_stdio_semio_base::schema::geometry::{binary64_lexeme, SemioPoint2};
use semio_s_artifact_stdio_semio_graph::schema::mutations::{add_edge_property::AddEdgeProperty, add_node_port::AddNodePort, add_node_property::AddNodeProperty, change_node_kind::ChangeNodeKind, change_node_label::ChangeNodeLabel, create_edge::CreateEdge, create_node::CreateNode, delete_edge::DeleteEdge, delete_node::DeleteNode, move_node::MoveNode, remove_edge_property::RemoveEdgeProperty, remove_node_port::RemoveNodePort, remove_node_property::RemoveNodeProperty, resize_node::ResizeNode, set_edge_property::SetEdgeProperty, set_node_property::SetNodeProperty, SemioGraphMutation};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, ValueId};
use semio_s_trinity_port_graph_rewriting::{Effect, PortDirection, PropertyValue, SharedStep, Target};
#[cfg(test)]
use semio_s_trinity_port_graph_rewriting::Step;

/// 💎️ An engine value as a stored value.
pub fn semio_value(value: &PropertyValue) -> SemioValue {
    match value {
        PropertyValue::Null => SemioValue::Null,
        PropertyValue::Bool(value) => SemioValue::Bool { value: *value },
        PropertyValue::Number(value) => SemioValue::Float { lexeme: binary64_lexeme(*value) },
        PropertyValue::Integer(lexeme) => SemioValue::Int { lexeme: lexeme.clone() },
        PropertyValue::String(value) => SemioValue::Str { value: value.clone() },
        PropertyValue::Bytes(value) => SemioValue::Bytes { value: value.clone() },
        PropertyValue::Ref(value) => SemioValue::Ref { id: ValueId::new(value.clone()) },
        PropertyValue::Array(values) => SemioValue::List { items: values.iter().map(semio_value).collect() },
        PropertyValue::Object(values) => SemioValue::Map { entries: values.iter().map(|(key, value)| SemioValueEntry { key: key.clone(), value: semio_value(value) }).collect() },
    }
}

fn entries(values: &semio_s_trinity_port_graph_rewriting::Properties) -> Vec<SemioValueEntry> {
    values.iter().map(|(key, value)| SemioValueEntry { key: key.clone(), value: semio_value(value) }).collect()
}

fn semio_port(port: &semio_s_trinity_port_graph_rewriting::Port, stored: Option<&[SemioValueEntry]>) -> SemioGraphPort {
    let kind = match port.direction {
        PortDirection::In => SemioGraphPortKind::In,
        PortDirection::Out => SemioGraphPortKind::Out,
        PortDirection::Undirected => SemioGraphPortKind::InOut,
    };
    SemioGraphPort { name: port.id.clone(), kind, category: port.kind.clone(), properties: stored.map_or_else(|| entries(&port.properties), |values| values.to_vec()) }
}

#[derive(Default)]
struct Known {
    keys: HashMap<(bool, String), Vec<String>>,
    ports: HashMap<String, Vec<SemioGraphPort>>,
}

/// 🧮️ The content child's leaves that replay `steps` on `base`, in order.
pub fn graph_leaves(base: &SemioGraphSnapshot, steps: &[SharedStep]) -> Vec<SemioGraphMutation> {
    graph_leaves_fitting(base, steps, usize::MAX).1
}

/// 🧯️ Converts the longest complete prefix within a mutation limit in one pass.
pub fn graph_leaves_fitting(base: &SemioGraphSnapshot, steps: &[SharedStep], maximum: usize) -> (usize, Vec<SemioGraphMutation>) {
    if steps.is_empty() {
        return (0, Vec::new());
    }
    let nodes = OnceCell::new();
    let edges = OnceCell::new();
    let node_at = |id: &str| {
        nodes.get_or_init(|| base.nodes.iter().map(|node| (node.id.value.as_str(), node)).collect::<HashMap<_, _>>()).get(id).copied()
    };
    let edge_at = |id: &str| {
        edges.get_or_init(|| base.edges.iter().map(|edge| (edge.id.value.as_str(), edge)).collect::<HashMap<_, _>>()).get(id).copied()
    };
    let mut known = Known::default();
    let mut edge_values: HashMap<String, Vec<SemioValueEntry>> = HashMap::new();
    let mut edge_order: Option<Vec<String>> = None;
    let mut removed_positions: HashMap<String, usize> = HashMap::new();
    let mut leaves = Vec::new();
    let (mut current, mut before) = (0, 0);
    for (index, effect) in steps.iter().enumerate().flat_map(|(index, step)| step.effects.iter().map(move |effect| (index, effect))) {
        if index != current {
            current = index;
            before = leaves.len();
        }
        match effect {
            Effect::CreateNode(node) => {
                known.keys.insert((true, node.id.clone()), node.properties.keys().cloned().collect());
                let ports: Vec<_> = node.ports.iter().map(|port| semio_port(port, None)).collect();
                known.ports.insert(node.id.clone(), ports.clone());
                leaves.push(SemioGraphMutation::CreateNode(CreateNode { id: GraphNodeId::new(node.id.clone()), kind: node.kind.clone(), label: node.name.clone(), position: SemioPoint2 { x: node.x, y: node.y }, width: node.width, height: node.height, ports, properties: entries(&node.properties), at: None }));
            }
            Effect::DeleteNode(id) => leaves.push(SemioGraphMutation::DeleteNode(DeleteNode { id: GraphNodeId::new(id.clone()) })),
            Effect::CreateEdge(edge) => {
                let preserved = edge.origin.as_deref() == Some(edge.id.as_str());
                let properties = if preserved {
                    edge_values.remove(&edge.id).or_else(|| edge_at(&edge.id).map(|original| original.properties.clone())).unwrap_or_else(|| entries(&edge.properties))
                } else { entries(&edge.properties) };
                known.keys.insert((false, edge.id.clone()), properties.iter().map(|entry| entry.key.clone()).collect());
                edge_values.insert(edge.id.clone(), properties.clone());
                let order = edge_order.get_or_insert_with(|| base.edges.iter().map(|edge| edge.id.value.clone()).collect());
                let removed_at = removed_positions.remove(&edge.id);
                let at = if preserved { removed_at } else { None };
                order.insert(at.unwrap_or(order.len()).min(order.len()), edge.id.clone());
                leaves.push(SemioGraphMutation::CreateEdge(CreateEdge { id: GraphEdgeId::new(edge.id.clone()), source: GraphNodeId::new(edge.source.node.clone()), target: GraphNodeId::new(edge.target.node.clone()), kind: edge.kind.clone(), label: edge.label.clone(), source_port: edge.source.port.clone(), target_port: edge.target.port.clone(), properties, at }));
            }
            Effect::DeleteEdge(id) => {
                let order = edge_order.get_or_insert_with(|| base.edges.iter().map(|edge| edge.id.value.clone()).collect());
                if let Some(index) = order.iter().position(|edge| edge == id) { order.remove(index); removed_positions.insert(id.clone(), index); }
                leaves.push(SemioGraphMutation::DeleteEdge(DeleteEdge { id: GraphEdgeId::new(id.clone()) }));
            }
            Effect::SetProperty { target, property, value } => {
                let (is_node, id) = match target {
                    Target::Node(id) => (true, id),
                    Target::Edge(id) => (false, id),
                };
                if !is_node {
                    let values = edge_values.entry(id.clone()).or_insert_with(|| edge_at(id).map_or_else(Vec::new, |edge| edge.properties.clone()));
                    match value {
                        Some(value) => {
                            let entry = SemioValueEntry { key: property.clone(), value: semio_value(value) };
                            if let Some(index) = values.iter().position(|entry| entry.key == *property) { values[index] = entry; }
                            else { let index = values.iter().position(|entry| entry.key > *property).unwrap_or(values.len()); values.insert(index, entry); }
                        }
                        None => values.retain(|entry| entry.key != *property),
                    }
                }
                let keys = known.keys.entry((is_node, id.clone())).or_insert_with(|| {
                    let held = if is_node { node_at(id).map(|node| &node.properties) } else { edge_at(id).map(|edge| &edge.properties) };
                    held.into_iter().flatten().map(|entry| entry.key.clone()).collect()
                });
                let held = keys.iter().any(|key| key == property);
                let index = keys.iter().position(|key| key > property).unwrap_or(keys.len());
                match value {
                    Some(value) if held => leaves.push(if is_node {
                        SemioGraphMutation::SetNodeProperty(SetNodeProperty { node_id: GraphNodeId::new(id.clone()), key: property.clone(), value: semio_value(value) })
                    } else {
                        SemioGraphMutation::SetEdgeProperty(SetEdgeProperty { edge_id: GraphEdgeId::new(id.clone()), key: property.clone(), value: semio_value(value) })
                    }),
                    Some(value) => {
                        keys.insert(index, property.clone());
                        let entry = SemioValueEntry { key: property.clone(), value: semio_value(value) };
                        leaves.push(if is_node {
                            SemioGraphMutation::AddNodeProperty(AddNodeProperty { node_id: GraphNodeId::new(id.clone()), index, property: entry })
                        } else {
                            SemioGraphMutation::AddEdgeProperty(AddEdgeProperty { edge_id: GraphEdgeId::new(id.clone()), index, property: entry })
                        });
                    }
                    None if held => {
                        keys.retain(|key| key != property);
                        leaves.push(if is_node {
                            SemioGraphMutation::RemoveNodeProperty(RemoveNodeProperty { node_id: GraphNodeId::new(id.clone()), key: property.clone() })
                        } else {
                            SemioGraphMutation::RemoveEdgeProperty(RemoveEdgeProperty { edge_id: GraphEdgeId::new(id.clone()), key: property.clone() })
                        });
                    }
                    None => {}
                }
            }
            Effect::Rename { node, name } => leaves.push(SemioGraphMutation::ChangeNodeLabel(ChangeNodeLabel { id: GraphNodeId::new(node.clone()), new_label: name.clone() })),
            Effect::Move { node, x, y } => leaves.push(SemioGraphMutation::MoveNode(MoveNode { id: GraphNodeId::new(node.clone()), new_position: SemioPoint2 { x: *x, y: *y } })),
            Effect::Resize { node, width, height } => leaves.push(SemioGraphMutation::ResizeNode(ResizeNode { id: GraphNodeId::new(node.clone()), width: *width, height: *height })),
            Effect::SetKind { node, kind } => leaves.push(SemioGraphMutation::ChangeNodeKind(ChangeNodeKind { id: GraphNodeId::new(node.clone()), new_kind: kind.clone() })),
            Effect::SetPorts { node, ports } => {
                let prior = known.ports.get(node).map(Vec::as_slice).or_else(|| node_at(node).map(|node| node.ports.as_slice())).unwrap_or_default();
                if prior.len().saturating_add(ports.len()) > maximum - leaves.len() {
                    leaves.truncate(before);
                    return (index, leaves);
                }
                let values: HashMap<_, _> = prior.iter().map(|port| (port.name.as_str(), port.properties.as_slice())).collect();
                let ports: Vec<_> = ports.iter().map(|port| semio_port(port, values.get(port.id.as_str()).copied())).collect();
                leaves.extend((0..prior.len()).rev().map(|index| SemioGraphMutation::RemoveNodePort(RemoveNodePort { node_id: GraphNodeId::new(node.clone()), index })));
                leaves.extend(ports.iter().enumerate().map(|(index, port)| SemioGraphMutation::AddNodePort(AddNodePort { node_id: GraphNodeId::new(node.clone()), index, port: port.clone() })));
                known.ports.insert(node.clone(), ports);
            }
        }
        if leaves.len() > maximum {
            leaves.truncate(before);
            return (index, leaves);
        }
    }
    (steps.len(), leaves)
}

/// 🪄️ The mutations that replace `rule` with one that matches the selected part of the working graph: every selected node and the
/// edges among them, all preserved, at their places.
pub fn rule_from_selection(rule: &Rule, graph: &SemioGraphSnapshot, selected: &[String]) -> Vec<RewriteRuleMutation> {
    let chosen: BTreeSet<&str> = selected.iter().map(String::as_str).collect();
    let picked: Vec<_> = graph.nodes.iter().filter(|node| chosen.contains(node.id.value.as_str())).collect();
    if picked.is_empty() {
        return Vec::new();
    }
    let mut work: Vec<RewriteRuleMutation> = rule.parameters.iter().map(|parameter| remove_parameter_spec::remove_parameter_spec::<RewriteRuleMutation>(parameter.name.clone())).collect();
    work.extend(rule.condition.is_some().then(|| edit_condition::edit_condition::<RewriteRuleMutation>(None, None)));
    work.extend(rule.groups.iter().map(|group| edit_condition::edit_condition::<RewriteRuleMutation>(Some(group.name.clone()), None)));
    work.extend(rule.nodes.iter().map(|node| delete_rule_node::delete_rule_node::<RewriteRuleMutation>(node.var.clone())));
    let origin = picked.iter().fold((f64::INFINITY, f64::INFINITY), |(x, y), node| (x.min(node.position.x), y.min(node.position.y)));
    let mut next = Rule::default();
    let mut variables: BTreeMap<&str, String> = BTreeMap::new();
    for node in picked {
        let var = fresh_variable(&next, node.kind.get(..1).unwrap_or("n"));
        let ports = node.ports.iter().map(|port| RulePort {
            id: port.name.clone(),
            kind: (!port.category.is_empty()).then(|| port.category.clone()),
            direction: Some(match port.kind {
                SemioGraphPortKind::In => RulePortDirection::In,
                SemioGraphPortKind::Out => RulePortDirection::Out,
                SemioGraphPortKind::InOut => RulePortDirection::Undirected,
            }),
            ..RulePort::default()
        });
        let drawn = RuleNode { var: var.clone(), kind: (!node.kind.is_empty()).then(|| node.kind.clone()), new_kind: None, role: RuleRole::Preserve, group: None, ensure: false, ports: ports.collect() };
        crate::standards::v1::subsets::any::schema::rule::put_keyed(&mut next.nodes, drawn.clone());
        work.push(create_rule_node::create_rule_node::<RewriteRuleMutation>(drawn));
        work.push(change_rule_layout_point::change_rule_layout_point::<RewriteRuleMutation>(var.clone(), LayoutPoint { x: node.position.x - origin.0, y: node.position.y - origin.1 }));
        variables.insert(node.id.value.as_str(), var);
    }
    for edge in &graph.edges {
        let (Some(source), Some(target)) = (variables.get(edge.source.value.as_str()), variables.get(edge.target.value.as_str())) else { continue };
        let var = fresh_variable(&next, "e");
        let drawn = RuleEdge { var, kind: (!edge.kind.is_empty()).then(|| edge.kind.clone()), new_kind: None, role: RuleRole::Preserve, group: None, ensure: false, directed: true, source: RuleEndpoint { node: source.clone(), port: edge.source_port.clone() }, target: RuleEndpoint { node: target.clone(), port: edge.target_port.clone() } };
        crate::standards::v1::subsets::any::schema::rule::put_keyed(&mut next.edges, drawn.clone());
        work.push(create_rule_edge::create_rule_edge::<RewriteRuleMutation>(drawn));
    }
    work
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
