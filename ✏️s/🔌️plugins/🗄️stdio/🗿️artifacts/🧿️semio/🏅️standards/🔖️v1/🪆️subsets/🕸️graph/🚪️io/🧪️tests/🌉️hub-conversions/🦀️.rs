use super::{json::{graph_to_json, json_to_graph}, table::{graph_to_table, table_to_graph}};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

fn graph() -> SemioGraphSnapshot {
    let weight = vec![SemioValueEntry { key: "weight".into(), value: SemioValue::Int { lexeme: "7".into() } }];
    let node = |id: &str, x: f64| SemioGraphNode { id: GraphNodeId { value: id.into() }, kind: "k".into(), label: id.to_uppercase(), position: SemioPoint2 { x, y: -2.5 }, width: 40.0, height: 20.0, ports: vec![SemioGraphPort { name: "p".into(), kind: SemioGraphPortKind::InOut, category: "c".into(), properties: weight.clone() }], properties: weight.clone() };
    let edge = SemioGraphEdge { id: GraphEdgeId { value: "e".into() }, source: GraphNodeId { value: "a".into() }, target: GraphNodeId { value: "b".into() }, kind: "w".into(), label: "l".into(), source_port: Some("p".into()), target_port: None, properties: weight.clone() };
    SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes: vec![node("a", 1.0), node("b", 100.0)], edges: vec![edge] }
}

#[test]
fn a_graph_survives_the_way_through_a_table() {
    let table = graph_to_table(&graph());
    assert_eq!(table.value.rows.len(), 3);
    let back = table_to_graph(&table.value);
    assert!(back.notices.is_empty());
    assert_eq!(back.value, graph());
}

#[test]
fn a_plain_table_becomes_one_node_per_row() {
    let mut table = graph_to_table(&graph()).value;
    table.columns.iter_mut().for_each(|column| column.name = format!("other-{}", column.name));
    let graph = table_to_graph(&table);
    assert_eq!((graph.value.nodes.len(), graph.value.edges.len()), (3, 0));
    assert_eq!(graph.notices[0].code.as_str(), "convert.noLinks");
}

#[test]
fn a_graph_survives_the_way_through_json_that_serde_reads() {
    let json = graph_to_json(&graph()).unwrap();
    let text = semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_text(&json.value);
    let read: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(read["nodes"][1]["id"]["value"], "b");
    assert_eq!(read["edges"].as_array().unwrap().len(), 1);
    assert_eq!(json_to_graph(&json).unwrap(), graph());
}
