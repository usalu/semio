//! 🧪️ Rewriting document ↔ exchange round trips, checked against quick-xml.

use super::*;
use semio_s_artifact_stdio_exchange_graph::{export, import, GraphEdgeId, GraphFormat, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioPoint2};

fn document() -> RewritingDocument {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture");
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_string();
    let mut snapshot = crate::standards::v1::subsets::any::content::empty_rule_state();
    let content = SemioGraphSnapshot {
        schema: snapshot_schema(),
        nodes: fixture["nodes"].as_array().expect("nodes").iter().map(|node| SemioGraphNode { id: GraphNodeId::new(text(&node["id"])), kind: text(&node["kind"]), label: text(&node["label"]), position: SemioPoint2 { x: node["x"].as_f64().expect("x"), y: node["y"].as_f64().expect("y") }, width: 0.0, height: 0.0, ports: Vec::new(), properties: Vec::new() }).collect(),
        edges: fixture["edges"].as_array().expect("edges").iter().map(|edge| SemioGraphEdge { id: GraphEdgeId::new(text(&edge["id"])), source: GraphNodeId::new(text(&edge["source"])), target: GraphNodeId::new(text(&edge["target"])), kind: text(&edge["kind"]), label: String::new(), source_port: None, target_port: None, properties: Vec::new() }).collect(),
    };
    snapshot.working_graph.content = jack_content_handle(&content);
    RewritingDocument { snapshot, content }
}

fn snapshot_schema() -> String {
    semio_s_artifact_stdio_semio_graph::schema::snapshot::STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into()
}

#[test]
fn every_importable_format_restores_the_document() {
    let document = document();
    for format in [GraphFormat::Json, GraphFormat::Txt, GraphFormat::GraphMl] {
        let exported = export(&to_exchange(&document), format).expect("export");
        let (restored, _) = from_exchange(&import(&exported.bytes, format).expect("import").exchange).expect("read");
        assert_eq!(restored, document, "{format:?}");
    }
}

#[test]
fn a_third_party_reader_sees_every_node_and_edge() {
    let exported = export(&to_exchange(&document()), GraphFormat::GraphMl).expect("export");
    let mut reader = quick_xml::Reader::from_reader(exported.bytes.as_slice());
    let (mut buffer, mut nodes, mut edges) = (Vec::new(), 0, 0);
    loop {
        match reader.read_event_into(&mut buffer).expect("well-formed GraphML") {
            quick_xml::events::Event::Start(element) | quick_xml::events::Event::Empty(element) => match element.local_name().as_ref() {
                name if AsRef::<[u8]>::as_ref(name) == b"node" => nodes += 1,
                name if AsRef::<[u8]>::as_ref(name) == b"edge" => edges += 1,
                _ => {}
            },
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    assert_eq!((nodes, edges), (2, 1));
}

#[test]
fn the_fixture_draws_and_tabulates() {
    for format in [GraphFormat::NodesCsv, GraphFormat::EdgesCsv, GraphFormat::Xlsx, GraphFormat::Svg, GraphFormat::Pdf, GraphFormat::Png] {
        assert!(!export(&to_exchange(&document()), format).expect("export").bytes.is_empty(), "{format:?}");
    }
}
