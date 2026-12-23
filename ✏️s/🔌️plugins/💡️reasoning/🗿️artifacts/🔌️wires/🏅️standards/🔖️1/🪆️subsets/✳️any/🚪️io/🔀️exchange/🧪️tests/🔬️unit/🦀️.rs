use super::*;
use semio_s_artifact_stdio_exchange_graph::{export, import, GraphFormat};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");
const FOREIGN: &str = r#"<?xml version="1.0" encoding="UTF-8"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns"><key id="d0" for="graph" attr.name="author" attr.type="string"/><graph id="G" edgedefault="directed"><data key="d0">someone</data><node id="a"/><node id="b"/><edge source="a" target="b"/></graph></graphml>"#;

fn representative() -> WiresDocument {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json");
    let list = |key: &str| fixture.get(key).and_then(DslValue::as_array).expect("fixture list").to_vec();
    let content = crate::wires_content_snapshot(&list("nodes"), &list("edges"));
    let snapshot = WiresSnapshot { wires_snapshot: fixture.get("identityLayer").expect("identity layer").clone(), content: wires_content_handle(&content), meta: fixture.get("meta").expect("meta").clone() };
    WiresDocument { snapshot, content }
}

fn metabolism() -> WiresDocument {
    let snapshot = crate::standards::v1::subsets::any::io::text::snapshot::metabolism_wires_example_snapshot().expect("demo parses");
    let content = crate::wires_bundled_contents().iter().find(|(id, _)| *id == snapshot.content.child_id).expect("demo board is bundled").1.clone();
    WiresDocument { snapshot, content }
}

fn empty() -> WiresDocument {
    WiresDocument { snapshot: crate::empty_wires_snapshot(), content: crate::empty_wires_content() }
}

#[test]
fn every_importable_format_round_trips_the_whole_document() {
    for document in [representative(), metabolism(), empty()] {
        for format in GraphFormat::ALL.into_iter().filter(|format| format.importable()) {
            let bytes = export(&to_exchange(&document), format).expect("export").bytes;
            let imported = import(&bytes, format).expect("import");
            assert_eq!(imported.notices, Vec::new(), "{}", format.id());
            let (restored, notices) = from_exchange(&imported.exchange).expect("wires document");
            assert_eq!(notices, Vec::new(), "{}", format.id());
            assert_eq!(restored, document, "{}", format.id());
        }
    }
}

#[test]
fn every_format_exports() {
    for format in GraphFormat::ALL {
        assert!(!export(&to_exchange(&representative()), format).expect("export").bytes.is_empty(), "{}", format.id());
    }
}

#[test]
fn handles_are_ports_of_the_exchanged_graph() {
    let exchange = to_exchange(&representative());
    assert_eq!(exchange.graph.nodes[0].ports[0].name, "handle-out");
    let edge = &exchange.graph.edges[0];
    assert_eq!((edge.source.value.as_str(), edge.source_port.as_deref(), edge.target.value.as_str(), edge.target_port.as_deref()), ("node-1", Some("handle-out"), "node-2", Some("handle-in")));
}

#[test]
fn quick_xml_counts_the_nodes_and_edges_of_the_graphml() {
    let bytes = export(&to_exchange(&representative()), GraphFormat::GraphMl).expect("export").bytes;
    let mut reader = quick_xml::Reader::from_reader(bytes.as_slice());
    let (mut buffer, mut nodes, mut edges) = (Vec::new(), 0, 0);
    loop {
        match reader.read_event_into(&mut buffer).expect("well-formed xml") {
            quick_xml::events::Event::Start(start) | quick_xml::events::Event::Empty(start) => match start.name().as_ref() {
                b"node" => nodes += 1,
                b"edge" => edges += 1,
                _ => {}
            },
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    assert_eq!((nodes, edges), (3, 2));
}

#[test]
fn a_foreign_graphml_becomes_a_board_and_names_what_it_dropped() {
    let exchange = import(FOREIGN.as_bytes(), GraphFormat::GraphMl).expect("foreign graphml").exchange;
    let (document, notices) = from_exchange(&exchange).expect("wires document");
    assert_eq!((document.content.nodes.len(), document.content.edges.len()), (2, 1));
    assert_ne!(document.content.nodes[0].position, document.content.nodes[1].position);
    assert_eq!(notices.iter().map(|notice| notice.code).collect::<Vec<_>>(), ["wires.exchange.attributes-dropped", "wires.exchange.positions-generated"]);
}

#[test]
fn a_wires_graph_without_its_attributes_is_refused() {
    let exchange = GraphExchange::new(WIRES_EXCHANGE_KIND, crate::empty_wires_content());
    assert!(from_exchange(&exchange).is_err());
}
