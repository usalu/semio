//! 🧪️ DAG document ↔ exchange round trips, checked against quick-xml.

use super::*;
use semio_s_artifact_stdio_exchange_graph::{export, import, GraphFormat};

fn document() -> DagDocument {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture");
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_string();
    let nodes = fixture["nodes"].as_array().expect("nodes").iter().map(|node| crate::standards::v1::subsets::any::schema::default_node_for_kind(&text(&node["kind"]), &text(&node["id"]), node["x"].as_f64().expect("x"), node["y"].as_f64().expect("y"))).collect();
    let edges = fixture["edges"].as_array().expect("edges").iter().map(|edge| crate::DagHostSnapshotEdge { id: text(&edge["id"]), source: text(&edge["source"]), target: text(&edge["target"]), ..Default::default() }).collect();
    let scene = DagScene { nodes, edges };
    let content = dag_content_handle(&dag_content_snapshot(&scene));
    DagDocument { snapshot: DagSnapshot { schema: crate::DAG_DOCUMENT_SCHEMA.into(), content }, scene }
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
