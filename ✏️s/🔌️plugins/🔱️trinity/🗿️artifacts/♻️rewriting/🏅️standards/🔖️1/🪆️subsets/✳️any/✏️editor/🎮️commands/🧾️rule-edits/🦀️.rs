//! 🧾️ The document verbs of the rule: each yields the mutations of one gesture as one edit.

use std::collections::{HashMap, HashSet};

use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::rule_gestures::{self, Gesture};
use crate::editor::rewriting::rule_views::{rule_positions, RuleSide};
use crate::editor::rewriting::TrinityRewritingCommand as Command;
use crate::standards::v1::subsets::any::content::read;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::standards::v1::subsets::any::schema::rule::{is_identifier, ParameterKind, ParameterSpec, Rule, RuleDangling, RuleMode, RulePortDirection, RuleRole, RuleStrategy};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_graph_manifest::PropertyValue;
use semio_plugin::app::ChildContentView;
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin, NoConfigMutation};

/// 🚫️ The refusal of a gesture, with the sentence that explains it.
pub fn refused(reason: Message) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(reason.refusal_code()), reason.text(semio_ui_locale::Locale::En))
}

/// 🎭️ A role by its wire name.
pub fn role_of(name: &str) -> Option<RuleRole> {
    match name {
        "preserve" => Some(RuleRole::Preserve),
        "delete" => Some(RuleRole::Delete),
        "create" => Some(RuleRole::Create),
        "forbid" => Some(RuleRole::Forbid),
        _ => None,
    }
}

/// 🎚️ A parameter value read by its declared kind; `None` for text that is no such value.
pub fn parameter_value(kind: ParameterKind, text: &str) -> Option<PropertyValue> {
    match kind {
        ParameterKind::Number => semio_s_trinity_rewriting_expression::parse_number(text),
        ParameterKind::Boolean => match text.trim() {
            "true" => Some(PropertyValue::Bool(true)),
            "false" => Some(PropertyValue::Bool(false)),
            _ => None,
        },
        ParameterKind::String => Some(PropertyValue::String(text.to_owned())),
    }
}

/// ♟️ The strategy with one named field replaced; the refusal of an unknown field or value. A limit and the repetitions are
/// whole numbers greater than zero, empty repetitions mean no bound.
pub fn strategy_with(current: &RuleStrategy, field: &str, value: &str) -> Result<RuleStrategy, Message> {
    let mut next = current.clone();
    let whole = || value.trim().parse::<u32>().ok().filter(|number| *number > 0).ok_or(Message::WholeNumber);
    match (field, value) {
        ("mode", "once") => next.mode = RuleMode::Once,
        ("mode", "all") => next.mode = RuleMode::All,
        ("mode", "exhaustive") => next.mode = RuleMode::Exhaustive,
        ("dangling", "delete") => next.dangling = RuleDangling::Delete,
        ("dangling", "refuse") => next.dangling = RuleDangling::Refuse,
        ("injective", "true") => next.injective = true,
        ("injective", "false") => next.injective = false,
        ("steps", _) => next.limits.steps = whole()?,
        ("elements", _) => next.limits.elements = whole()?,
        ("matches", _) => next.limits.matches = whole()?,
        ("times", _) if value.trim().is_empty() => next.times = None,
        ("times", _) => next.times = Some(whole()?),
        _ => return Err(Message::Unsupported),
    }
    Ok(next)
}

fn targets<'a>(ids: &'a [String], selection: &'a [String]) -> &'a [String] {
    if ids.is_empty() { selection } else { ids }
}

/// 🎯️ The addressed elements, refused when there is none.
fn some_targets<'a>(ids: &'a [String], selection: &'a [String]) -> Result<&'a [String], Message> {
    Some(targets(ids, selection)).filter(|targets| !targets.is_empty()).ok_or(Message::SelectionEmpty)
}

fn role_parameters(state: &RewritingSnapshot, name: &str, kind: &str) -> Gesture {
    let kind = match kind {
        "number" => ParameterKind::Number,
        "boolean" => ParameterKind::Boolean,
        _ => ParameterKind::String,
    };
    let name = name.trim();
    if !is_identifier(name) || state.rule.parameters.iter().any(|parameter| parameter.name == name) {
        return Err(Message::NameTaken);
    }
    let default = match kind {
        ParameterKind::Number => PropertyValue::Number(0.0),
        ParameterKind::Boolean => PropertyValue::Bool(false),
        ParameterKind::String => PropertyValue::String(String::new()),
    };
    Ok(vec![set_parameter_spec::set_parameter_spec::<RewriteRuleMutation>(ParameterSpec { name: name.to_owned(), kind, default })])
}

/// ↔️ The rule side an argument names; everything but `right` is the left one.
fn side_of(side: &str) -> RuleSide {
    if side == "right" { RuleSide::Right } else { RuleSide::Left }
}

/// 🌿️ A neighbour of `anchor` on the drawn side, placed to its right.
fn connected(state: &RewritingSnapshot, side: RuleSide, anchor: &str, kind: &str) -> Gesture {
    let point = rule_positions(&state.rule, &state.rule_layout).get(anchor).copied().ok_or(Message::Unsupported)?;
    rule_gestures::insert_connected(&state.rule, side, (anchor, ""), true, Some(kind), point.x + 220.0, point.y)
}

fn visible_delete_targets(rule: &Rule, side: RuleSide, requested: &[String]) -> (Vec<String>, Vec<String>) {
    let mut pending: HashSet<_> = requested.iter().map(String::as_str).collect();
    let mut edges = HashMap::new();
    for edge in &rule.edges {
        if pending.contains(edge.var.as_str()) {
            edges.entry(edge.var.as_str()).or_insert(edge);
        }
    }

    let mut needed_nodes = pending.clone();
    for edge in edges.values() {
        needed_nodes.extend([edge.source.node.as_str(), edge.target.node.as_str()]);
    }
    let mut nodes = HashMap::new();
    for node in &rule.nodes {
        if needed_nodes.contains(node.var.as_str()) {
            nodes.entry(node.var.as_str()).or_insert(node);
        }
    }

    let visible_node = |id: &str| nodes.get(id).is_some_and(|node| side.draws(node.role));
    let mut selected_nodes = Vec::new();
    let mut selected_edges = Vec::new();
    for id in requested.iter().filter(|id| pending.remove(id.as_str())) {
        match (nodes.get(id.as_str()), edges.get(id.as_str())) {
            (Some(node), None) if side.draws(node.role) => selected_nodes.push(id.clone()),
            (None, Some(edge)) if side.draws(edge.role) && visible_node(&edge.source.node) && visible_node(&edge.target.node) => selected_edges.push(id.clone()),
            _ => {}
        }
    }
    (selected_nodes, selected_edges)
}

/// 🧮️ The mutations of a rule verb over `state`; `selection` is the rule selection.
pub fn rule_edit(state: &RewritingSnapshot, command: &Command, selection: &[String]) -> Gesture {
    let rule = &state.rule;
    let one = |var: &'_ String| targets(if var.is_empty() { &[] } else { std::slice::from_ref(var) }, selection).first().cloned().ok_or(Message::SelectionEmpty);
    Ok(match command {
        Command::AddRuleNode { kind, side } => {
            let count = rule.nodes.len();
            rule_gestures::insert_node(rule, side_of(side), Some(kind), (count % 4) as f64 * 220.0, (count / 4) as f64 * 160.0)
        }
        Command::AddConnected { kind, side, ids } => connected(state, side_of(side), some_targets(ids, selection)?.iter().find(|id| rule.node(id).is_some()).ok_or(Message::Unsupported)?, kind)?,
        Command::ConnectSelected { side, ids } => {
            let nodes: Vec<&String> = targets(ids, selection).iter().filter(|id| rule.node(id).is_some()).collect();
            let [source, target] = nodes[..] else { return Err(Message::EdgeImpossible) };
            rule_gestures::connect(rule, side_of(side), (source, ""), (target, ""))?
        }
        Command::SetRole { role, ids } => rule_gestures::set_role(rule, some_targets(ids, selection)?, role_of(role).ok_or(Message::Unsupported)?)?,
        Command::DeleteElements { side, ids } => {
            let side = side_of(side);
            let (nodes, edges) = visible_delete_targets(rule, side, some_targets(ids, selection)?);
            rule_gestures::delete(rule, side, &nodes, &edges)?
        }
        Command::RenameVariable { var, name } => rule_gestures::rename(rule, &one(var)?, name)?,
        Command::ChangeKind { kind, ids, after } => {
            let change = if *after { rule_gestures::change_new_kind } else { rule_gestures::change_kind };
            change(rule, some_targets(ids, selection)?, kind)
        }
        Command::ToggleDirected { var } => rule_gestures::toggle_directed(rule, &one(var)?)?,
        Command::ToggleEnsure { var } => rule_gestures::toggle_ensure(rule, &one(var)?)?,
        Command::AddPort { var, name, direction } => rule_gestures::add_port(rule, &one(var)?, name, match direction.as_str() {
            "in" => RulePortDirection::In,
            "out" => RulePortDirection::Out,
            _ => RulePortDirection::Undirected,
        })?,
        Command::RemovePort { var, port } => rule_gestures::remove_port(rule, &one(var)?, port)?,
        Command::SetPort { var, port, field, value } => rule_gestures::set_port(rule, &one(var)?, port, field, value)?,
        Command::SetAssignment { var, value } => {
            let (property, expression) = value.split_once('=').ok_or(Message::Unsupported)?;
            rule_gestures::assign(rule, &one(var)?, property, expression)?
        }
        Command::RemoveAssignment { var, property } => rule_gestures::assign(rule, &one(var)?, property, "")?,
        Command::SetCondition { group: None, value } => rule_gestures::set_condition(rule, value),
        Command::SetCondition { group: Some(group), value } => rule_gestures::set_group_condition(rule, group, value)?,
        Command::SetStrategy { field, value } => rule_gestures::set_strategy(rule, strategy_with(&rule.strategy, field, value)?),
        Command::SetParameter { name, value, .. } => {
            let Some(parameter) = rule.parameters.iter().find(|parameter| &parameter.name == name) else { return Ok(Vec::new()) };
            parameter_value(parameter.kind, value).filter(|parsed| state.parameter_bindings.get(name) != Some(parsed)).map(|parsed| change_parameter_binding::change_parameter_binding::<RewriteRuleMutation>(name.clone(), parsed)).into_iter().collect()
        }
        Command::AddParameter { name, kind } => role_parameters(state, name, kind)?,
        Command::RemoveParameter { name } => {
            let mut work = vec![remove_parameter_spec::remove_parameter_spec::<RewriteRuleMutation>(name.clone())];
            work.extend(state.parameter_bindings.contains_key(name).then(|| remove_parameter_binding::remove_parameter_binding::<RewriteRuleMutation>(name.clone())));
            work
        }
        _ => return Err(Message::Unsupported),
    })
}

/// 📤️ A rule verb as one edit.
pub fn emit(state: &RewritingSnapshot, command: &Command, selection: &[String]) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    rule_edit(state, command, selection).map(Emit::mutations).map_err(refused)
}

/// 🪄️ Replaces the rule with one matching the selected part of the working graph, as one edit.
pub fn rule_from_selection(state: &RewritingSnapshot, children: &ChildContentView, ids: &[String], selection: &[String]) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let graph = read(state, children)?;
    let work = crate::editor::rewriting::apply::rule_from_selection(&state.rule, &graph, targets(ids, selection));
    if work.is_empty() {
        return Err(refused(Message::SelectionEmpty));
    }
    Ok(Emit::mutations(work))
}

#[cfg(test)]
#[test]
fn rule_delete_indexes_only_unique_targets_visible_on_the_requested_side() {
    use crate::standards::v1::subsets::any::schema::rule::{RuleEdge, RuleEndpoint, RuleNode};
    use semio_framework_pack_json::{JsonMemberPolicy, Value};

    fn strings(value: &Value) -> Vec<String> {
        value.as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect()
    }
    let fixture = semio_framework_pack_json::parse(include_str!("delete-visible-selection.json"), JsonMemberPolicy::Reject).unwrap();
    let rows = |key| fixture.get(key).unwrap().as_array().unwrap();
    let rule = Rule {
        nodes: rows("nodes").iter().map(|row| {
            let item = strings(row);
            RuleNode { var: item[0].clone(), role: role_of(&item[1]).unwrap(), ..Default::default() }
        }).collect(),
        edges: rows("edges").iter().map(|row| {
            let item = strings(row);
            let end = |at: usize| RuleEndpoint { node: item[at].clone(), port: None };
            RuleEdge { var: item[0].clone(), role: role_of(&item[1]).unwrap(), source: end(2), target: end(3), ..Default::default() }
        }).collect(),
        ..Default::default()
    };
    for row in rows("cases") {
        let field = |key| row.get(key).unwrap();
        let side = side_of(field("side").as_str().unwrap());
        let targets = strings(field("targets"));
        assert_eq!(visible_delete_targets(&rule, side, &targets), (strings(field("nodes")), strings(field("edges"))), "{targets:?}");
    }
}
