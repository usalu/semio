//! ✋️ Canvas, menu, key and panel gestures as rule mutations. Pure: each gesture yields the mutations of one edit, in an order
//! in which every intermediate rule is valid.

use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::rule_views::{rule_positions, RuleSide, ANY_INPUT, ANY_OUTPUT};
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::standards::v1::subsets::any::schema::rule::{edge_role_fits, is_identifier, put_keyed, Rule, RuleAssignment, RuleEdge, RuleEndpoint, RuleNode, RulePort, RulePortDirection, RulePortRole, RuleRole, RuleStrategy};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

/// 🧾️ The mutations of one gesture.
pub type Gesture = Result<Vec<RewriteRuleMutation>, Message>;

/// 🗂️ The group a newly forbidden element joins.
pub const DEFAULT_FORBID_GROUP: &str = "forbidden";

/// 🆕️ The first unused variable after `stem`: the stem itself, then `stem2`, `stem3`.
pub fn fresh_variable(rule: &Rule, stem: &str) -> String {
    let stem: String = stem.chars().filter(|character| character.is_ascii_alphanumeric() || *character == '_').collect::<String>().to_ascii_lowercase();
    let stem = if is_identifier(&stem) { stem.chars().take(12).collect() } else { "v".to_owned() };
    (1..).map(|index| if index == 1 { stem.clone() } else { format!("{stem}{index}") }).find(|name| !rule.declares(name)).expect("an unbounded counter finds a free name")
}

fn place(var: &str, x: f64, y: f64) -> RewriteRuleMutation {
    crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::change_rule_layout_point::<RewriteRuleMutation>(var.to_owned(), LayoutPoint { x, y })
}

fn node_of(kind: Option<&str>, var: String, role: RuleRole, group: Option<String>, ports: Vec<RulePort>) -> RuleNode {
    RuleNode { var, kind: kind.filter(|kind| !kind.is_empty()).map(str::to_owned), new_kind: None, role, group, ensure: false, ports }
}

/// ✏️ What a drawing on `side` starts as: the left side is found and kept, the right side adds.
const fn drawn(side: RuleSide) -> RuleRole {
    match side {
        RuleSide::Left => RuleRole::Preserve,
        RuleSide::Right => RuleRole::Create,
    }
}

/// ➕️ A node at the drop point, kept when drawn on the left and created when drawn on the right.
pub fn insert_node(rule: &Rule, side: RuleSide, kind: Option<&str>, x: f64, y: f64) -> Vec<RewriteRuleMutation> {
    let var = fresh_variable(rule, kind.and_then(|kind| kind.get(..1)).unwrap_or("n"));
    vec![create_rule_node::create_rule_node::<RewriteRuleMutation>(node_of(kind, var.clone(), drawn(side), None, Vec::new())), place(&var, x, y)]
}

fn end(node: &str, port: &str) -> RuleEndpoint {
    RuleEndpoint { node: node.to_owned(), port: (!port.is_empty() && port != ANY_INPUT && port != ANY_OUTPUT).then(|| port.to_owned()) }
}

fn edge_role(source: &RuleNode, target: &RuleNode) -> Result<(RuleRole, Option<String>), Message> {
    let ends = [source, target];
    let has = |role| ends.iter().any(|node| node.role == role);
    if has(RuleRole::Forbid) {
        let group = ends.iter().find(|node| node.role == RuleRole::Forbid).and_then(|node| node.group.clone());
        let fits = ends.iter().all(|node| node.role != RuleRole::Create && (node.role != RuleRole::Forbid || node.group == group));
        return if fits { Ok((RuleRole::Forbid, group)) } else { Err(Message::EdgeImpossible) };
    }
    match (has(RuleRole::Create), has(RuleRole::Delete)) {
        (true, true) => Err(Message::EdgeImpossible),
        (true, false) => Ok((RuleRole::Create, None)),
        (false, true) => Ok((RuleRole::Delete, None)),
        (false, false) => Ok((RuleRole::Preserve, None)),
    }
}

/// 🔗️ An edge between two ports. Between kept ends it is kept when drawn on the left and created when drawn on the right.
pub fn connect(rule: &Rule, side: RuleSide, source: (&str, &str), target: (&str, &str)) -> Gesture {
    let (Some(from), Some(to)) = (rule.node(source.0), rule.node(target.0)) else { return Err(Message::EdgeImpossible) };
    let (role, group) = match edge_role(from, to)? {
        (RuleRole::Preserve, group) => (drawn(side), group),
        fixed => fixed,
    };
    let edge = RuleEdge { var: fresh_variable(rule, "e"), kind: None, new_kind: None, role, group, ensure: false, directed: true, source: end(source.0, source.1), target: end(target.0, target.1) };
    Ok(vec![create_rule_edge::create_rule_edge::<RewriteRuleMutation>(edge)])
}

/// 🌱️ A wire released on empty canvas: the neighbour it asks for and the edge to it.
pub fn insert_connected(rule: &Rule, side: RuleSide, origin: (&str, &str), from_output: bool, kind: Option<&str>, x: f64, y: f64) -> Gesture {
    let anchor = rule.node(origin.0).ok_or(Message::EdgeImpossible)?;
    let var = fresh_variable(rule, kind.and_then(|kind| kind.get(..1)).unwrap_or("n"));
    let role = if anchor.role == RuleRole::Preserve { drawn(side) } else { anchor.role };
    let neighbour = node_of(kind, var.clone(), role, anchor.group.clone(), Vec::new());
    let (role, group) = edge_role(anchor, &neighbour)?;
    let (near, far) = (end(origin.0, origin.1), end(&var, ""));
    let (source, target) = if from_output { (near, far) } else { (far, near) };
    let edge = RuleEdge { var: fresh_variable(rule, "e"), kind: None, new_kind: None, role, group, ensure: false, directed: true, source, target };
    Ok(vec![create_rule_node::create_rule_node::<RewriteRuleMutation>(neighbour), place(&var, x, y), create_rule_edge::create_rule_edge::<RewriteRuleMutation>(edge)])
}

/// ✂️ Deleting on the left removes from the rule; deleting a preserved element on the right marks it `delete`.
pub fn delete(rule: &Rule, side: RuleSide, nodes: &[String], edges: &[String]) -> Gesture {
    let mut work = Vec::new();
    let mut rule = rule.clone();
    for var in edges {
        let Some(edge) = rule.edge(var).cloned() else { continue };
        if side == RuleSide::Right && edge.role == RuleRole::Preserve {
            let changed = RuleEdge { role: RuleRole::Delete, ..edge };
            work.push(change_rule_edge::change_rule_edge::<RewriteRuleMutation>(changed.clone()));
            put_keyed(&mut rule.edges, changed);
        } else {
            work.push(delete_rule_edge::delete_rule_edge::<RewriteRuleMutation>(var.clone()));
            rule.edges.retain(|other| other.var != *var);
        }
    }
    for var in nodes {
        let Some(node) = rule.node(var).cloned() else { continue };
        if side == RuleSide::Right && node.role == RuleRole::Preserve {
            work.extend(set_node_role(&rule, var, RuleRole::Delete)?);
            rule = preview_roles(&rule, var, RuleRole::Delete);
        } else {
            work.push(delete_rule_node::delete_rule_node::<RewriteRuleMutation>(var.clone()));
            rule.nodes.retain(|other| other.var != *var);
            rule.edges.retain(|edge| edge.source.node != *var && edge.target.node != *var);
        }
    }
    Ok(work)
}

fn incident<'a>(rule: &'a Rule, var: &'a str) -> impl Iterator<Item = &'a RuleEdge> {
    rule.edges.iter().filter(move |edge| edge.source.node == var || edge.target.node == var)
}

fn role_after(rule: &Rule, var: &str, node: &RuleNode, edge: &RuleEdge) -> Option<(RuleRole, Option<String>)> {
    let look = |end: &str| if end == var { Some(node.clone()) } else { rule.node(end).cloned() };
    edge_role(&look(&edge.source.node)?, &look(&edge.target.node)?).ok()
}

fn retyped(node: &RuleNode, role: RuleRole) -> RuleNode {
    let group = (role == RuleRole::Forbid).then(|| node.group.clone().unwrap_or_else(|| DEFAULT_FORBID_GROUP.to_owned()));
    RuleNode { role, group, ensure: node.ensure && role == RuleRole::Create, ..node.clone() }
}

fn preview_roles(rule: &Rule, var: &str, role: RuleRole) -> Rule {
    let mut next = rule.clone();
    let Some(node) = rule.node(var).map(|node| retyped(node, role)) else { return next };
    next.edges = rule.edges.iter().filter_map(|edge| {
        if edge.source.node != var && edge.target.node != var {
            return Some(edge.clone());
        }
        role_after(rule, var, &node, edge).map(|(role, group)| RuleEdge { role, group, ..edge.clone() })
    }).collect();
    put_keyed(&mut next.nodes, node);
    next
}

/// 🎭️ Gives a node a role; its edges follow to the role their ends allow and edges no role fits are removed. A node passes
/// through `preserve`, which every edge role accepts, so each intermediate rule is valid.
pub fn set_node_role(rule: &Rule, var: &str, role: RuleRole) -> Gesture {
    let node = rule.node(var).cloned().ok_or(Message::Unsupported)?;
    if node.role == role {
        return Ok(Vec::new());
    }
    let target = retyped(&node, role);
    let neutral = retyped(&node, RuleRole::Preserve);
    let mut work = Vec::new();
    if node.role != RuleRole::Preserve {
        work.push(change_rule_node::change_rule_node::<RewriteRuleMutation>(neutral.clone()));
    }
    for edge in incident(rule, var) {
        match role_after(rule, var, &target, edge) {
            Some((next, group)) if next == edge.role && group == edge.group => {}
            Some((next, group)) => work.push(change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { role: next, group, ensure: edge.ensure && next == RuleRole::Create, ..edge.clone() })),
            None => work.push(delete_rule_edge::delete_rule_edge::<RewriteRuleMutation>(edge.var.clone())),
        }
    }
    if matches!(role, RuleRole::Delete | RuleRole::Forbid) {
        work.extend(rule.assignments.iter().filter(|assignment| assignment.var == var).map(|assignment| remove_assignment::remove_assignment::<RewriteRuleMutation>(assignment.var.clone(), assignment.property.clone())));
    }
    if role != RuleRole::Preserve {
        work.push(change_rule_node::change_rule_node::<RewriteRuleMutation>(target));
    }
    Ok(work)
}

fn edge_role_change(rule: &Rule, var: &str, role: RuleRole) -> Result<(Vec<RewriteRuleMutation>, Rule), Message> {
    let edge = rule.edge(var).cloned().ok_or(Message::Unsupported)?;
    let mut work = Vec::new();
    let mut current = rule.clone();
    if edge.role == role {
        return Ok((work, current));
    }
    let group = (role == RuleRole::Forbid).then(|| edge.group.clone().unwrap_or_else(|| DEFAULT_FORBID_GROUP.to_owned()));
    for end in [&edge.source.node, &edge.target.node] {
        let node = current.node(end).cloned().ok_or(Message::EdgeImpossible)?;
        if !edge_role_fits(&RuleEdge { role, group: group.clone(), ..edge.clone() }, &node, &node) {
            work.extend(set_node_role(&current, end, RuleRole::Preserve)?);
            current = preview_roles(&current, end, RuleRole::Preserve);
        }
    }
    let now = current.edge(var).cloned().ok_or(Message::EdgeImpossible)?;
    let next = RuleEdge { role, group, ensure: now.ensure && role == RuleRole::Create, ..now };
    put_keyed(&mut current.edges, next.clone());
    work.push(change_rule_edge::change_rule_edge::<RewriteRuleMutation>(next));
    if matches!(role, RuleRole::Delete | RuleRole::Forbid) {
        work.extend(rule.assignments.iter().filter(|assignment| assignment.var == var).map(|assignment| remove_assignment::remove_assignment::<RewriteRuleMutation>(assignment.var.clone(), assignment.property.clone())));
    }
    Ok((work, current))
}

/// 🎭️ The role change of every selected element: nodes first, then edges, whose ends move to a role that allows theirs.
pub fn set_role(rule: &Rule, vars: &[String], role: RuleRole) -> Gesture {
    let mut current = rule.clone();
    let mut work = Vec::new();
    for var in vars.iter().filter(|var| rule.node(var).is_some()) {
        work.extend(set_node_role(&current, var, role)?);
        current = preview_roles(&current, var, role);
    }
    for var in vars.iter().filter(|var| rule.edge(var).is_some()) {
        if current.edge(var).is_some() {
            let (changes, next) = edge_role_change(&current, var, role)?;
            work.extend(changes);
            current = next;
        }
    }
    Ok(work)
}

/// ✥️ One drag of the selected elements; the position is shared by both canvases.
pub fn move_nodes(snapshot: &RewritingSnapshot, vars: &[String], dx: f64, dy: f64) -> Vec<RewriteRuleMutation> {
    let positions = rule_positions(&snapshot.rule, &snapshot.rule_layout);
    vars.iter().filter_map(|var| positions.get(var).map(|point| place(var, point.x + dx, point.y + dy))).collect()
}

/// 🏷️ Renames a variable everywhere it is used.
pub fn rename(rule: &Rule, from: &str, to: &str) -> Gesture {
    let to = to.trim();
    if from == to {
        return Ok(Vec::new());
    }
    if !is_identifier(to) || rule.declares(to) || !rule.declares(from) {
        return Err(Message::NameTaken);
    }
    Ok(vec![rename_rule_variable::rename_rule_variable::<RewriteRuleMutation>(from.to_owned(), to.to_owned())])
}

/// 🧬️ Sets or clears the kind of nodes and edges.
pub fn change_kind(rule: &Rule, vars: &[String], kind: &str) -> Vec<RewriteRuleMutation> {
    let kind = (!kind.trim().is_empty()).then(|| kind.trim().to_owned());
    vars.iter().filter_map(|var| {
        if let Some(node) = rule.node(var).filter(|node| node.kind != kind) {
            return Some(change_rule_node::change_rule_node::<RewriteRuleMutation>(RuleNode { kind: kind.clone(), ..node.clone() }));
        }
        rule.edge(var).filter(|edge| edge.kind != kind).map(|edge| change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { kind: kind.clone(), ..edge.clone() }))
    }).collect()
}

/// 🦋️ Sets or clears the kind preserved nodes and edges have after a step.
pub fn change_new_kind(rule: &Rule, vars: &[String], kind: &str) -> Vec<RewriteRuleMutation> {
    let new_kind = (!kind.trim().is_empty()).then(|| kind.trim().to_owned());
    vars.iter().filter_map(|var| {
        if let Some(node) = rule.node(var).filter(|node| node.role == RuleRole::Preserve && node.new_kind != new_kind) {
            return Some(change_rule_node::change_rule_node::<RewriteRuleMutation>(RuleNode { new_kind: new_kind.clone(), ..node.clone() }));
        }
        rule.edge(var).filter(|edge| edge.role == RuleRole::Preserve && edge.new_kind != new_kind).map(|edge| change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { new_kind: new_kind.clone(), ..edge.clone() }))
    }).collect()
}

/// ⇄️ Switches an edge between directed and either direction.
pub fn toggle_directed(rule: &Rule, var: &str) -> Gesture {
    let edge = rule.edge(var).ok_or(Message::Unsupported)?;
    Ok(vec![change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { directed: !edge.directed, ..edge.clone() })])
}

/// ♻️ Switches reuse of an existing equal element on a created element.
pub fn toggle_ensure(rule: &Rule, var: &str) -> Gesture {
    if let Some(node) = rule.node(var).filter(|node| node.role == RuleRole::Create) {
        return Ok(vec![change_rule_node::change_rule_node::<RewriteRuleMutation>(RuleNode { ensure: !node.ensure, ..node.clone() })]);
    }
    let edge = rule.edge(var).filter(|edge| edge.role == RuleRole::Create).ok_or(Message::Unsupported)?;
    Ok(vec![change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { ensure: !edge.ensure, ..edge.clone() })])
}

/// 🔌️ Adds a named port to a node.
pub fn add_port(rule: &Rule, var: &str, id: &str, direction: RulePortDirection) -> Gesture {
    let node = rule.node(var).ok_or(Message::Unsupported)?;
    let id = id.trim();
    if !is_identifier(id) || node.ports.iter().any(|port| port.id == id) {
        return Err(Message::NameTaken);
    }
    let mut next = node.clone();
    next.ports.push(RulePort { id: id.to_owned(), kind: None, direction: Some(direction), ..RulePort::default() });
    Ok(vec![change_rule_node::change_rule_node::<RewriteRuleMutation>(next)])
}

/// 🎛️ Writes one field of a port: `kind`, `newKind` and `role` (`preserve`, `delete`, `create`) of a preserved node, `any` and
/// `free` (`true`, `false`) of a matched node. Empty text clears a kind.
pub fn set_port(rule: &Rule, var: &str, id: &str, field: &str, value: &str) -> Gesture {
    let node = rule.node(var).ok_or(Message::Unsupported)?;
    let mut next = node.clone();
    let port = next.ports.iter_mut().find(|port| port.id == id).ok_or(Message::Unsupported)?;
    let text = (!value.trim().is_empty()).then(|| value.trim().to_owned());
    let flag = match value {
        "true" => Ok(Some(true)),
        "false" => Ok(None),
        _ => Err(Message::Unsupported),
    };
    let (kept, matched) = (node.role == RuleRole::Preserve, node.role != RuleRole::Create);
    match field {
        "kind" => port.kind = text,
        "newKind" if kept => port.new_kind = text,
        "role" if kept => {
            port.role = match value {
                "preserve" => None,
                "delete" => Some(RulePortRole::Delete),
                "create" => Some(RulePortRole::Create),
                _ => return Err(Message::Unsupported),
            }
        }
        "any" if matched => port.any = flag?,
        "free" if matched => port.free = flag?,
        _ => return Err(Message::Unsupported),
    }
    Ok((next != *node).then(|| change_rule_node::change_rule_node::<RewriteRuleMutation>(next)).into_iter().collect())
}

/// 🔌️ Removes a port; edges that used it keep their node.
pub fn remove_port(rule: &Rule, var: &str, id: &str) -> Gesture {
    let node = rule.node(var).ok_or(Message::Unsupported)?;
    let mut next = node.clone();
    next.ports.retain(|port| port.id != id);
    let mut work: Vec<RewriteRuleMutation> = incident(rule, var).filter(|edge| [&edge.source, &edge.target].into_iter().any(|end| end.node == var && end.port.as_deref() == Some(id))).map(|edge| {
        let strip = |end: &RuleEndpoint| RuleEndpoint { node: end.node.clone(), port: end.port.clone().filter(|port| end.node != var || port != id) };
        change_rule_edge::change_rule_edge::<RewriteRuleMutation>(RuleEdge { source: strip(&edge.source), target: strip(&edge.target), ..edge.clone() })
    }).collect();
    work.push(change_rule_node::change_rule_node::<RewriteRuleMutation>(next));
    Ok(work)
}

/// 📝️ Sets `property` of a preserved or created element to an expression; an empty expression removes the assignment.
pub fn assign(rule: &Rule, var: &str, property: &str, text: &str) -> Gesture {
    let (property, text) = (property.trim(), text.trim());
    if text.is_empty() {
        return Ok(vec![remove_assignment::remove_assignment::<RewriteRuleMutation>(var.to_owned(), property.to_owned())]);
    }
    let role = rule.node(var).map(|node| node.role).or_else(|| rule.edge(var).map(|edge| edge.role));
    if !is_identifier(property) || !matches!(role, Some(RuleRole::Preserve | RuleRole::Create)) {
        return Err(Message::Unsupported);
    }
    Ok(vec![set_assignment::set_assignment::<RewriteRuleMutation>(RuleAssignment { var: var.to_owned(), property: property.to_owned(), expression: text.to_owned() })])
}

/// ❓️ Replaces the condition; empty text removes it.
pub fn set_condition(rule: &Rule, text: &str) -> Vec<RewriteRuleMutation> {
    let next = (!text.trim().is_empty()).then(|| text.trim().to_owned());
    if next == rule.condition {
        return Vec::new();
    }
    vec![edit_condition::edit_condition::<RewriteRuleMutation>(None, next)]
}

/// 🛑️ Replaces the condition of a forbidden group of the rule; empty text removes it.
pub fn set_group_condition(rule: &Rule, group: &str, text: &str) -> Gesture {
    let next = (!text.trim().is_empty()).then(|| text.trim().to_owned());
    if next.as_deref() == rule.group_condition(group) {
        return Ok(Vec::new());
    }
    if next.is_some() && !rule.forbidden_groups().contains(group) {
        return Err(Message::Unsupported);
    }
    Ok(vec![edit_condition::edit_condition::<RewriteRuleMutation>(Some(group.to_owned()), next)])
}

/// ♟️ Replaces the strategy when it differs.
pub fn set_strategy(rule: &Rule, next: RuleStrategy) -> Vec<RewriteRuleMutation> {
    if next == rule.strategy {
        return Vec::new();
    }
    vec![change_strategy::change_strategy::<RewriteRuleMutation>(next)]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
