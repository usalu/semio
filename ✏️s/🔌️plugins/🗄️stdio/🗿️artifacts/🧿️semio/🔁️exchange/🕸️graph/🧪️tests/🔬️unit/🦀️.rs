//! 🧪️ Round trips of the complete formats and third-party readers of every written format.

use crate::{export, import, GraphExchange, GraphFormat, SemioValue};
use std::io::Cursor;

const FIXTURE: &str = include_str!("../🧫️fixtures/🕸️graph.json");
const THIRD_PARTY: &str = include_str!("../🧫️fixtures/🌐️third-party.graphml");

fn fixture() -> GraphExchange {
    import(FIXTURE.as_bytes(), GraphFormat::Json).expect("the fixture reads").exchange
}

fn written(format: GraphFormat) -> Vec<u8> {
    export(&fixture(), format).expect("the fixture writes").bytes
}

#[test]
fn complete_formats_round_trip() {
    for format in GraphFormat::ALL.into_iter().filter(|format| format.importable()) {
        let exported = export(&fixture(), format).unwrap();
        assert!(exported.notices.is_empty(), "{format:?} {:?}", exported.notices);
        let imported = import(&exported.bytes, format).unwrap();
        assert_eq!(imported.exchange, fixture(), "{format:?}\n{}", String::from_utf8_lossy(&exported.bytes));
        assert!(imported.notices.is_empty(), "{format:?} {:?}", imported.notices);
    }
}

fn utf8(name: &(impl AsRef<[u8]> + ?Sized)) -> String {
    String::from_utf8_lossy(name.as_ref()).into_owned()
}

#[test]
fn quick_xml_reads_the_graphml() {
    let bytes = written(GraphFormat::GraphMl);
    let mut reader = quick_xml::Reader::from_reader(bytes.as_slice());
    let mut buffer = Vec::new();
    let mut counts = std::collections::HashMap::new();
    loop {
        match reader.read_event_into(&mut buffer).expect("well-formed xml") {
            quick_xml::events::Event::Start(start) | quick_xml::events::Event::Empty(start) => *counts.entry(utf8(start.name().as_ref())).or_insert(0) += 1,
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    assert_eq!((counts["graphml"], counts["graph"], counts["node"], counts["edge"], counts["port"]), (1, 1, 2, 2, 2));
}

#[test]
fn a_foreign_graphml_reads_with_notices() {
    let imported = import(THIRD_PARTY.as_bytes(), GraphFormat::GraphMl).unwrap();
    let graph = &imported.exchange.graph;
    assert_eq!((graph.nodes.len(), graph.edges.len()), (2, 1));
    assert_eq!(graph.nodes[0].label, "Alpha");
    assert_eq!(crate::property(&graph.nodes[0].properties, "rank"), Some(&SemioValue::Int { lexeme: "2".into() }));
    assert_eq!(crate::property(&graph.edges[0].properties, "weight"), Some(&SemioValue::Float { lexeme: "1.0".into() }));
    assert_eq!(imported.notices.iter().map(|notice| notice.code).collect::<Vec<_>>(), ["graphml.undirected-read-as-directed"]);
}

#[test]
fn broken_input_is_refused() {
    assert!(import(b"<graph/>", GraphFormat::GraphMl).is_err());
    assert!(import(br#"<graphml><graph><edge source="a" target="b"/></graph></graphml>"#, GraphFormat::GraphMl).is_err());
    assert!(import(b"{}", GraphFormat::Json).is_err());
    assert!(import(b"nonsense", GraphFormat::Txt).is_err());
    assert!(import(b"", GraphFormat::Png).is_err());
}

#[test]
fn the_csv_crate_reads_the_tables() {
    for (format, rows, first) in [(GraphFormat::NodesCsv, 2, "a"), (GraphFormat::EdgesCsv, 2, "e1")] {
        let bytes = written(format);
        let mut reader = csv::Reader::from_reader(bytes.as_slice());
        assert_eq!(&reader.headers().unwrap()[0], "id");
        let records: Vec<_> = reader.records().map(Result::unwrap).collect();
        assert_eq!(records.len(), rows, "{format:?}");
        assert_eq!(&records[0][0], first);
    }
}

#[test]
fn calamine_reads_the_workbook() {
    use calamine::Reader;
    let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(written(GraphFormat::Xlsx))).unwrap();
    assert_eq!(workbook.sheet_names(), ["nodes", "edges"]);
    assert_eq!(workbook.worksheet_range("nodes").unwrap().height(), 3);
    assert_eq!(workbook.worksheet_range("edges").unwrap().height(), 3);
}

#[test]
fn resvg_renders_the_svg() {
    let tree = resvg::usvg::Tree::from_data(&written(GraphFormat::Svg), &resvg::usvg::Options::default()).unwrap();
    assert!(tree.size().width() > 300.0 && tree.size().height() > 60.0);
}

#[test]
fn lopdf_loads_the_pdf() {
    let document = lopdf::Document::load_mem(&written(GraphFormat::Pdf)).unwrap();
    assert_eq!(document.get_pages().len(), 1);
}

#[test]
fn the_png_crate_decodes_the_image() {
    let mut reader = png::Decoder::new(Cursor::new(written(GraphFormat::Png))).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert!(info.width > 300 && info.height > 60);
    assert!(pixels.chunks(4).any(|pixel| pixel[0] < 200), "something is painted");
}

#[test]
fn graphs_without_positions_are_layered() {
    let mut exchange = fixture();
    for node in &mut exchange.graph.nodes {
        node.position = Default::default();
    }
    let frames = crate::drawing::layout(&exchange);
    assert_ne!((frames[0].x, frames[0].y), (frames[1].x, frames[1].y));
}
