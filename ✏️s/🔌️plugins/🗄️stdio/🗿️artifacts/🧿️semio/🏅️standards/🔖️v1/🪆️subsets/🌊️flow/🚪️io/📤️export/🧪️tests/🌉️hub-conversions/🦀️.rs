use crate::serializers::artifacts::semio::v1::graph::flow_to_graph;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_flow_import::deserializers::artifacts::semio::v1::graph::graph_to_flow;

fn flow() -> SemioFlowSnapshot {
    let node = |id: &str, x: f64| FlowNode { id: id.into(), kind: "op".into(), label: id.to_uppercase(), params: vec![FlowParam { key: "k".into(), value: "v".into() }], position: SemioPoint2 { x, y: 3.0 } };
    let end = |node: &str, port: &str| PortRef { node: node.into(), port: port.into() };
    SemioFlowSnapshot { schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), nodes: vec![node("a", 1.0), node("b", 9.0)], edges: vec![FlowEdge { id: "e".into(), from: end("a", "out"), to: end("b", ""), kind: "wire".into() }] }
}

#[test]
fn a_flow_survives_the_way_through_a_graph() {
    let graph = flow_to_graph(&flow());
    assert!(graph.notices.is_empty());
    let back = graph_to_flow(&graph.value);
    assert!(back.notices.is_empty());
    assert_eq!(back.value, flow());
}

#[test]
fn graph_detail_without_a_flow_field_is_named() {
    let mut graph = flow_to_graph(&flow()).value;
    graph.nodes[0].width = 10.0;
    graph.edges[0].label = "x".into();
    let codes: Vec<String> = graph_to_flow(&graph).notices.iter().map(|notice| notice.code.as_str().to_string()).collect();
    assert_eq!(codes, ["convert.nodeDetailDropped", "convert.edgeDetailDropped"]);
}
