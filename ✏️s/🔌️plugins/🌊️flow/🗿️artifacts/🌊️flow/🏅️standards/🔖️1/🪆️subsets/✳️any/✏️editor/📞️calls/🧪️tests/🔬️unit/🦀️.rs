//! 🧪️ What copies call, what a new or retargeted call takes from its function, and which wires survive a change of its ports.

use super::{call_node, library, nested_functions, reshape, retire_library, set_function};
use crate::editor::flow::edit_rules::ContentEdit;
use semio_framework_artifact_flow_flow::{derive_call_contracts, Widget};
use semio_framework_pack_json::{self as json, Value as Json};
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot};

fn fixture() -> Json {
    json::parse(include_str!("../🧫️fixtures/🔣️.json"), json::JsonMemberPolicy::Reject).unwrap()
}

fn text<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap()
}

fn rows<'a>(value: &'a Json, key: &str) -> &'a [Json] {
    value.get(key).and_then(Json::as_array).unwrap()
}

fn texts(value: &Json, key: &str) -> Vec<String> {
    rows(value, key).iter().map(|entry| entry.as_str().unwrap().to_string()).collect()
}

fn node(row: &Json) -> FlowNode {
    let params = row.get("params").and_then(Json::as_object).unwrap().iter().map(|(key, value)| FlowParam { key: key.to_string(), value: value.as_str().unwrap().to_string() }).collect();
    FlowNode { id: text(row, "id").into(), kind: text(row, "kind").into(), label: String::new(), position: Default::default(), params }
}

fn port(row: &Json, key: &str) -> PortRef {
    let end = texts(row, key);
    PortRef { node: end[0].clone(), port: end[1].clone() }
}

fn document(case: &Json) -> SemioFlowSnapshot {
    let edges = case.get("edges").and_then(Json::as_array).map(|edges| edges.iter().map(|row| FlowEdge { id: text(row, "id").into(), from: port(row, "from"), to: port(row, "to"), ..FlowEdge::default() }).collect()).unwrap_or_default();
    SemioFlowSnapshot { nodes: rows(case, "document").iter().map(node).collect(), edges, ..SemioFlowSnapshot::default() }
}

fn refused(case: &Json) -> bool {
    case.get("refused").is_some()
}

fn param<'a>(node: &'a FlowNode, key: &str) -> &'a str {
    node.params.iter().find(|param| param.key == key).map_or("", |param| param.value.as_str())
}

fn found<'a>(edit: &'a ContentEdit, id: &str) -> &'a FlowNode {
    edit.content.nodes.iter().find(|node| node.id == id).unwrap()
}

fn ports(node: &FlowNode, key: &str) -> Vec<String> {
    json::from_json_str(param(node, key), json::JsonMemberPolicy::Reject).unwrap()
}

fn kept(edit: &ContentEdit) -> Vec<String> {
    edit.content.edges.iter().map(|edge| edge.id.clone()).collect()
}

/// 🌿️ The functions the calls in a tree name, a neuron before what it holds.
fn calls_in(tree: &Json, found: &mut Vec<String>) {
    for neuron in rows(tree, "neurons") {
        if text(neuron, "kind") == "call" {
            found.push(text(neuron.get("params").unwrap(), "function").to_string());
        }
        if let Some(body) = neuron.get("tree").filter(|body| body.get("neurons").is_some()) {
            calls_in(body, found);
        }
    }
}

fn calls_of(node: &FlowNode) -> Vec<String> {
    let parse = |value: &str| json::parse(value, json::JsonMemberPolicy::Reject).unwrap();
    let mut found = Vec::new();
    match node.kind.as_str() {
        "cluster" => calls_in(&parse(param(node, "tree")), &mut found),
        _ => found.push(text(&parse(param(node, "params")), "function").to_string()),
    }
    found
}

#[test]
fn every_paste_points_its_copies_at_the_copied_functions() {
    for case in rows(&fixture(), "pastes") {
        let before = document(case);
        let copied = texts(case, "copied");
        let fragment = SemioFlowSnapshot { nodes: copied.iter().map(|id| before.nodes.iter().find(|node| node.id == *id).unwrap().clone()).collect(), ..SemioFlowSnapshot::default() };
        let mut edit = ContentEdit::new(before);
        let added = edit.paste(&fragment, None);
        let mut renamed: Vec<(String, String)> = copied.iter().cloned().zip(added.iter().cloned()).collect();
        for (node, new) in fragment.nodes.iter().zip(&added) {
            renamed.extend(nested_functions(node).into_iter().zip(nested_functions(found(&edit, new))));
        }
        let meant = |name: &str| name.strip_suffix('\'').map_or_else(|| name.to_string(), |old| renamed.iter().find(|(known, _)| known == old).unwrap().1.clone());
        for (old, new) in copied.iter().zip(&added) {
            let wanted = case.get("copies").and_then(|copies| copies.get(old)).unwrap();
            let copy = found(&edit, new);
            assert_eq!(nested_functions(copy), texts(wanted, "functions").iter().map(|name| meant(name)).collect::<Vec<_>>(), "{}: {old}", text(case, "name"));
            assert_eq!(calls_of(copy), texts(wanted, "calls").iter().map(|name| meant(name)).collect::<Vec<_>>(), "{}: {old}", text(case, "name"));
        }
    }
}

#[test]
fn every_mode_change_keeps_only_the_wires_of_remaining_ports() {
    for case in rows(&fixture(), "modes") {
        let mut edit = ContentEdit::new(document(case));
        let functions = library(&edit.content);
        edit.set_node_value(text(case, "node"), "mode", &DslValue::String(text(case, "mode").into())).unwrap();
        reshape(&mut edit, &functions, text(case, "node"));
        retire_library(functions);
        assert_eq!(kept(&edit), texts(case, "kept"), "{}", text(case, "name"));
        let node = found(&edit, text(case, "node"));
        if node.kind == "neuron" {
            assert_eq!((ports(node, "inputPorts"), ports(node, "outputPorts")), (texts(case, "inputs"), texts(case, "outputs")), "{}", text(case, "name"));
        }
    }
}

#[test]
fn every_switch_takes_the_ports_of_the_new_function() {
    for case in rows(&fixture(), "switches") {
        let mut edit = ContentEdit::new(document(case));
        let functions = library(&edit.content);
        let outcome = set_function(&mut edit, &functions, text(case, "node"), text(case, "function"));
        retire_library(functions);
        assert_eq!(outcome.is_err(), refused(case), "{}", text(case, "name"));
        if refused(case) {
            assert!(edit.leaves.is_empty(), "{}", text(case, "name"));
            continue;
        }
        let node = found(&edit, text(case, "node"));
        assert_eq!((ports(node, "inputPorts"), ports(node, "outputPorts"), kept(&edit)), (texts(case, "inputs"), texts(case, "outputs"), texts(case, "kept")), "{}", text(case, "name"));
    }
}

#[test]
fn every_new_call_carries_the_contract_of_its_function() {
    for case in rows(&fixture(), "calls") {
        let content = document(case);
        let functions = library(&content);
        let outcome = call_node(&content, &functions, text(case, "function"), (0.0, 0.0));
        retire_library(functions);
        assert_eq!(outcome.is_err(), refused(case), "{}", text(case, "name"));
        if let Ok(node) = outcome {
            assert_eq!((node.id.as_str(), ports(&node, "inputPorts"), ports(&node, "outputPorts")), (text(case, "id"), texts(case, "inputs"), texts(case, "outputs")), "{}", text(case, "name"));
        }
    }
}

#[test]
fn every_projection_derives_the_contract_of_each_call() {
    for case in rows(&fixture(), "contracts") {
        let mut widgets: Vec<Widget> = document(case).nodes.iter().map(semio_s_artifact_flow_flow_schema::widget_from_node).collect();
        derive_call_contracts(&mut widgets);
        let Some(Widget::Neuron { params, input_ports, output_ports, .. }) = widgets.iter().find(|widget| matches!(widget, Widget::Neuron { id, .. } if id == text(case, "node"))) else { panic!("{}", text(case, "name")) };
        assert_eq!((input_ports, output_ports), (&texts(case, "inputs"), &texts(case, "outputs")), "{}", text(case, "name"));
        assert_eq!(params.get("$name").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()), case.get("title").and_then(Json::as_str), "{}", text(case, "name"));
        retire_library(widgets);
    }
}
