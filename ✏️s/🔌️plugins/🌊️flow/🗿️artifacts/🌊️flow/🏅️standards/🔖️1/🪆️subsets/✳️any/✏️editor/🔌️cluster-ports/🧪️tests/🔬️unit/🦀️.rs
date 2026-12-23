use crate::editor::flow::cluster_ports::*;
use crate::editor::flow::edit_rules::ContentEdit;
use flow::neural::{self, ColdRetire, Dictionary};
use semio_framework_artifact_flow_flow::Widget;
use semio_s_artifact_stdio_semio_flow::schema::mutations::{diff_semio_flow_mutation, SemioFlowMutation};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, PortRef, SemioFlowSnapshot};
use serde_json::{json, Value};

const CORPUS: &str = include_str!("../🧫️fixtures/🧫️ports/🔣️.json");

fn outer_node(id: &str) -> FlowNode {
    FlowNode { id: id.into(), kind: "outputPreview".into(), label: id.into(), params: Vec::new(), position: Default::default() }
}

fn outer_edge(id: String, from: (&str, &str), to: (&str, &str)) -> FlowEdge {
    FlowEdge { id, from: PortRef { node: from.0.into(), port: from.1.into() }, to: PortRef { node: to.0.into(), port: to.1.into() }, kind: "data".into() }
}

fn content(cluster: &Value) -> SemioFlowSnapshot {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let neurons: Vec<Value> = cluster["nodes"].as_object().expect("nodes").iter().map(|(id, node)| json!({ "id": id, "kind": node["kind"], "params": node["params"] })).collect();
    let synapses: Vec<Value> = cluster["wires"].as_array().expect("wires").iter().enumerate().map(|(at, wire)| json!({ "id": format!("w{at}"), "from": wire[0], "fromPort": wire[1], "to": wire[2], "toPort": wire[3] })).collect();
    let tree: neural::Tree = semio_framework_pack_json::from_json_str(&json!({ "neurons": neurons, "synapses": synapses }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("tree");
    let widget = Widget::Cluster { id: "f".into(), name: String::new(), tree, flow: Default::default(), params: Dictionary::new() };
    let mut content = SemioFlowSnapshot { nodes: vec![outer_node("source"), semio_s_artifact_flow_flow_schema::flow_content_node_from_working(&widget, None), outer_node("sink")], ..SemioFlowSnapshot::default() };
    widget.retire_cold();
    for (at, channel) in cluster["outer"]["in"].as_array().expect("in").iter().enumerate() {
        content.edges.push(outer_edge(format!("in{at}"), ("source", "out"), ("f", &text(channel))));
    }
    for (at, channel) in cluster["outer"]["out"].as_array().expect("out").iter().enumerate() {
        content.edges.push(outer_edge(format!("out{at}"), ("f", &text(channel)), ("sink", "in")));
    }
    content
}

fn replica(base: &SemioFlowSnapshot, changes: &Value) -> Vec<SemioFlowMutation> {
    let mut edit = ContentEdit::new(base.clone());
    for change in changes.as_array().expect("changes") {
        let text = |key: &str| change[key].as_str().unwrap_or_default();
        apply_cluster_field(&mut edit, "f", text("field"), text("value"), text("seed")).expect("the change applies");
    }
    edit.leaves
}

fn numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64()),
        Value::Array(values) => Value::Array(values.into_iter().map(numbers).collect()),
        Value::Object(entries) => Value::Object(entries.into_iter().map(|(key, value)| (key, numbers(value))).collect()),
        other => other,
    }
}

fn seen(content: &SemioFlowSnapshot) -> Value {
    let node = content.nodes.iter().find(|node| node.id == "f").expect("cluster");
    let cluster = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let body = semio_s_artifact_flow_flow_schema::cluster_body(&cluster).expect("body");
    cluster.retire_cold();
    let ports = |input: bool| cluster_ports(&body, input).into_iter().map(|port| json!([port.id, port.name, port.list])).collect::<Vec<_>>();
    let mut wires: Vec<String> = body.edges.iter().map(|edge| format!("{}.{}>{}.{}", edge.from.node, edge.from.port, edge.to.node, edge.to.port)).collect();
    wires.sort();
    let outer_in: Vec<&str> = content.edges.iter().filter(|edge| edge.to.node == "f").map(|edge| edge.to.port.as_str()).collect();
    let outer_out: Vec<&str> = content.edges.iter().filter(|edge| edge.from.node == "f").map(|edge| edge.from.port.as_str()).collect();
    let held = node.params.iter().find(|param| param.key == "params").map_or("{}", |param| param.value.as_str());
    let mut params: Value = serde_json::from_str(held).expect("params");
    params.as_object_mut().expect("dictionary").retain(|key, _| key != "name" && key != "$schema");
    numbers(json!({ "inputs": ports(true), "outputs": ports(false), "wires": wires, "outer": { "in": outer_in, "out": outer_out }, "params": params }))
}

#[test]
fn every_case_ends_in_the_ports_wires_and_parameters_the_oracle_states() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus");
    for case in corpus["cases"].as_array().expect("cases") {
        let base = content(&corpus["clusters"][case["cluster"].as_str().expect("cluster")]);
        let mut state = base.clone();
        for changes in case["replicas"].as_array().expect("replicas") {
            for leaf in replica(&base, changes) {
                let outcome = diff_semio_flow_mutation(&leaf, &state);
                state = semio_os_kernel::apply_diff_cold(outcome.diff(), &state).expect("a replica's leaf applies to the merged state");
            }
        }
        assert_eq!(seen(&state), numbers(case["expect"].clone()), "{}", case["name"]);
    }
}
