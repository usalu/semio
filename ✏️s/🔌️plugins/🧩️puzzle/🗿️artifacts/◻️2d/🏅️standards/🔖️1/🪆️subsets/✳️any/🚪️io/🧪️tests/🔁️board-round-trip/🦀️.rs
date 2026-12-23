//! 🔁️ Every picture format writes the board and reads it back; third-party readers check each written file.
use crate::standards::v1::subsets::any::io::export::serializers::artifacts as writers;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as readers;
use crate::Puzzle2dSnapshot;
use semio_framework_diagnostic::notice::Noticed;
use serde_json::{json, Value};

type Written = Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError>;
type Read = Result<Noticed<Puzzle2dSnapshot>, semio_framework_diagnostic::TextError>;

fn cases() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔁️board-round-trip/🔣️.json")).expect("round trip fixture")
}

struct Board(Option<Puzzle2dSnapshot>);
impl Board {
    fn get(&self) -> &Puzzle2dSnapshot {
        self.0.as_ref().expect("live board")
    }
}
impl Drop for Board {
    fn drop(&mut self) {
        if let Some(snapshot) = self.0.take() {
            let mut source = crate::standards::v1::subsets::any::schema::testkit::admit_source(std::sync::Arc::new(snapshot));
            crate::standards::v1::subsets::any::schema::testkit::close_source(&mut source);
        }
    }
}

fn board() -> Board {
    Board(Some(semio_framework_pack_json::from_json_str(&cases()["board"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("board json")))
}

/// 🧾️ The board in the fixture's `read` vocabulary.
fn summary(snapshot: &Puzzle2dSnapshot) -> Value {
    let value: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(snapshot)).expect("board json");
    let nodes = value["nodes"].as_array().expect("nodes");
    let origin = [nodes[0]["x"].as_f64().unwrap(), nodes[0]["y"].as_f64().unwrap()];
    let number = |value: &Value| (value.as_f64().unwrap_or_default() * 100.0).round() / 100.0;
    let relative = |item: &Value, key: &str, axis: usize| ((item[key].as_f64().unwrap() - origin[axis]) * 100.0).round() / 100.0;
    let owner = |end: &Value| nodes.iter().position(|node| node["handles"].as_array().is_some_and(|handles| handles.iter().any(|handle| handle["id"] == *end))).expect("edge end sits on a handle");
    let read_nodes: Vec<Value> = nodes
        .iter()
        .map(|node| {
            let mut read = json!({ "shape": node["shape"], "dx": relative(node, "x", 0), "dy": relative(node, "y", 1) });
            for key in ["radius", "width", "height"] {
                if node[key].is_number() {
                    read[key] = json!(number(&node[key]));
                }
            }
            if node["text"].is_string() {
                read["text"] = node["text"].clone();
            }
            read
        })
        .collect();
    let edges: Vec<Value> = value["edges"].as_array().map(|edges| edges.iter().map(|edge| json!([owner(&edge["source"]), owner(&edge["target"])])).collect()).unwrap_or_default();
    let regions: Vec<Value> = value["targetRegions"].as_array().map(|regions| regions.iter().map(|region| json!({ "dx": relative(region, "x", 0), "dy": relative(region, "y", 1), "width": number(&region["width"]), "height": number(&region["height"]), "label": region["label"] })).collect()).unwrap_or_default();
    json!({ "nodes": read_nodes, "edges": edges, "regions": regions })
}

fn normalised(value: &Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64().unwrap()),
        Value::Array(items) => Value::Array(items.iter().map(normalised).collect()),
        Value::Object(entries) => Value::Object(entries.iter().map(|(key, value)| (key.clone(), normalised(value))).collect()),
        other => other.clone(),
    }
}

fn round_trip(write: fn(&Puzzle2dSnapshot) -> Written, read: fn(&[u8]) -> Read) -> Vec<u8> {
    let board = board();
    let written = write(board.get()).expect("write");
    let codes: Vec<&str> = written.notices.iter().map(|notice| notice.code.as_str()).collect();
    for lost in cases()["lost"].as_array().unwrap() {
        assert!(codes.contains(&lost.as_str().unwrap()), "{lost} not reported: {codes:?}");
    }
    assert!(written.notices.iter().all(|notice| notice.text.in_locale("de").is_some() && notice.text.in_locale("en").is_some()));
    let back = Board(Some(read(&written.value).expect("read back").value));
    assert_eq!(normalised(&summary(back.get())), normalised(&cases()["read"]));
    written.value
}

#[test]
fn svg_round_trips_and_an_independent_xml_reader_sees_the_board() {
    let bytes = round_trip(writers::svg::v1_1::any::serialize_reporting, readers::svg::v1_1::any::deserialize_reporting);
    let document = roxmltree::Document::parse(std::str::from_utf8(&bytes).expect("utf-8")).expect("independent XML parse");
    assert_eq!(document.root_element().tag_name().name(), "svg");
    let labels: Vec<&str> = document.descendants().filter(|node| node.has_tag_name("text")).filter_map(|node| node.text()).collect();
    assert_eq!(labels, ["goal", "root", "Tür"]);
}

#[test]
fn dxf_round_trips_and_an_independent_reader_sees_two_circles() {
    let bytes = round_trip(writers::dxf::v_r12::any::serialize_reporting, readers::dxf::v_r12::any::deserialize_reporting);
    let document = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).expect("independent DXF header").read().expect("independent DXF read");
    let circles = document.entities().filter(|entity| matches!(entity, acadrust::entities::EntityType::Circle(_))).count();
    assert_eq!(circles, 2);
}

#[test]
fn dwg_round_trips_and_an_independent_reader_sees_two_circles() {
    let bytes = round_trip(writers::dwg::v_ac1024::any::serialize_reporting, readers::dwg::v_ac1024::any::deserialize_reporting);
    let document = acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes)).read().expect("independent DWG read");
    let circles = document.entities().filter(|entity| matches!(entity, acadrust::entities::EntityType::Circle(_))).count();
    assert_eq!(circles, 2);
}

#[test]
fn pdf_round_trips_and_lopdf_reads_the_labels() {
    let bytes = round_trip(writers::pdf::v1_4::any::serialize_reporting, readers::pdf::v1_4::any::deserialize_reporting);
    let document = lopdf::Document::load_mem(&bytes).expect("independent PDF parse");
    let pages: Vec<u32> = document.get_pages().keys().copied().collect();
    assert_eq!(pages.len(), 1);
    let text = document.extract_text(&pages).expect("independent PDF page text");
    assert!(text.contains("root") && text.contains("goal"), "{text}");
}

#[test]
fn png_is_read_by_an_independent_decoder() {
    let board = board();
    let bytes = writers::png::v1_2::any::serialize_bytes(board.get()).expect("png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("independent PNG header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("frame size")];
    let info = reader.next_frame(&mut pixels).expect("independent PNG decode");
    assert!(info.width >= 240 && info.height >= 170);
}

#[test]
fn a_foreign_svg_maps_shapes_and_reports_the_rest() {
    let case = &cases()["foreignSvg"];
    let read = readers::svg::v1_1::any::deserialize_reporting(case["source"].as_str().unwrap().as_bytes()).expect("foreign svg");
    let board = Board(Some(read.value));
    assert_eq!(board.get().nodes.len() as u64, case["nodes"].as_u64().unwrap());
    assert_eq!(board.get().edges.len() as u64, case["edges"].as_u64().unwrap());
    let codes: Vec<&str> = read.notices.iter().map(|notice| notice.code.as_str()).collect();
    for code in case["notices"].as_array().unwrap() {
        assert!(codes.contains(&code.as_str().unwrap()), "{code}: {codes:?}");
    }
}

#[test]
fn json_and_txt_keep_the_whole_board() {
    let board = board();
    let json = writers::json::v_rfc8259::any::serialize_bytes(board.get()).expect("json");
    let back = Board(Some(readers::json::v_rfc8259::any::deserialize_bytes(&json).expect("json back")));
    assert_eq!(back.get(), board.get());
    let text = writers::txt::v_utf_8::any::serialize_bytes(board.get()).expect("txt");
    let back = Board(Some(readers::txt::v_utf_8::any::deserialize_bytes(&text).expect("txt back")));
    assert_eq!(back.get(), board.get());
}
