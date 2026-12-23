use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");
const FOREIGN: &str = include_str!("../🧫️fixtures/🌐️foreign.graphml");

fn document() -> FlowGraphDocument {
    from_json_str(FIXTURE, JsonMemberPolicy::Reject).expect("fixture")
}

#[test]
fn every_importable_format_returns_the_same_document() {
    let original = document();
    assert_eq!(original.widgets.len(), 9);
    for format in GraphFormat::ALL.into_iter().filter(|format| format.importable()) {
        let bytes = export_document(&original, format).expect("export").bytes;
        let read = import_document(&bytes, format).expect("import");
        assert_eq!(read.document, original, "{}", format.id());
        assert!(read.notices.is_empty(), "{}: {:?}", format.id(), read.notices);
        read.document.retire_cold();
    }
    original.retire_cold();
}

#[test]
fn every_format_is_written() {
    let original = document();
    for format in GraphFormat::ALL {
        assert!(!export_document(&original, format).expect("export").bytes.is_empty(), "{}", format.id());
    }
    original.retire_cold();
}

#[test]
fn a_third_party_reader_counts_the_graphml_nodes_and_edges() {
    let original = document();
    let bytes = export_document(&original, GraphFormat::GraphMl).expect("export").bytes;
    let text = std::str::from_utf8(&bytes).expect("utf-8");
    let mut reader = quick_xml::Reader::from_str(text);
    let (mut nodes, mut edges) = (0, 0);
    loop {
        match reader.read_event().expect("well formed") {
            quick_xml::events::Event::Start(element) | quick_xml::events::Event::Empty(element) => match element.name().as_ref() {
                b"node" => nodes += 1,
                b"edge" => edges += 1,
                _ => {}
            },
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    assert_eq!((nodes, edges), (9, 3));
    original.retire_cold();
}

#[test]
fn a_foreign_graph_becomes_notes_and_names_what_it_lost() {
    let read = import_document(FOREIGN.as_bytes(), GraphFormat::GraphMl).expect("import");
    assert_eq!(read.document.widgets.len(), 2);
    assert!(read.document.widgets.iter().all(|widget| matches!(widget, Widget::InputNote { .. })));
    assert_eq!(read.document.synapses.len(), 1);
    assert!(read.document.layout.is_empty());
    let codes: Vec<&str> = read.notices.iter().map(|notice| notice.code).collect();
    for code in ["flow.unknown-node-kind", "flow.node-property-dropped", "flow.node-unplaced"] {
        assert!(codes.contains(&code), "{code} in {codes:?}");
    }
    assert!(read.notices.iter().all(|notice| !notice.message(Language::En).is_empty() && !notice.message(Language::De).is_empty()));
    read.document.retire_cold();
}

#[test]
fn the_content_child_round_trips() {
    let original = document();
    let content = original.to_content();
    let read = FlowGraphDocument::from_content(&original.schema, &content);
    assert_eq!(read.to_content(), content);
    read.retire_cold();
    original.retire_cold();
}
