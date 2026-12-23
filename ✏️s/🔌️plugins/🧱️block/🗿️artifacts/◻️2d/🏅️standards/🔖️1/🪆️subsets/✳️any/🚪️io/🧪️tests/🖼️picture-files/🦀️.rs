//! 🖼️ The node kind's picture files, read by independent decoders, and each drawing back into shape and handles.

use semio_s_artifact_block_2d_io_read::deserializers::artifacts::{dwg::v_ac1024::any as read_dwg, dxf::v_r12::any as read_dxf, json::v_rfc8259::any::from_json_text, pdf::v1_4::any as read_pdf, svg::v1_1::any as read_svg, txt::v_utf_8::any::from_dsl_text, zip::v2_0::any::from_zip_bytes};
use semio_s_artifact_block_2d_io_write::serializers::artifacts::{dwg::v_ac1024::any as write_dwg, dxf::v_r12::any as write_dxf, json::v_rfc8259::any::json_text, pdf::v1_4::any as write_pdf, png::v1_2::any as write_png, svg::v1_1::any as write_svg, zip::v2_0::any::archive_of};
use semio_s_artifact_block_2d_model::{Block2dHandleTemplate, Block2dSnapshot};

const CASE: &str = include_str!("../🧫️fixtures/🖼️picture-files/🔣️.json");
const EXAMPLE: &str = include_str!("../../../📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🌲️hexagonal-cut-concrete-forest/🗣️.dsl.semio");

type Written = Result<semio_framework_diagnostic::notice::Noticed<Vec<u8>>, String>;
type Read = Result<semio_framework_diagnostic::notice::Noticed<Block2dSnapshot>, String>;

fn case() -> serde_json::Value {
    serde_json::from_str(CASE).unwrap()
}

fn block(presentation: &serde_json::Value) -> Block2dSnapshot {
    let case = case();
    let mut snapshot = from_dsl_text(EXAMPLE).unwrap();
    snapshot.node_kind.label = case["nodeKind"].as_str().unwrap().into();
    snapshot.presentation.shape = presentation["shape"].as_str().map(str::to_string);
    snapshot.presentation.radius = presentation["radius"].as_f64();
    snapshot.presentation.width = presentation["width"].as_f64();
    snapshot.presentation.height = presentation["height"].as_f64();
    snapshot.handles = case["handles"].as_array().unwrap().iter().enumerate().map(|(at, handle)| Block2dHandleTemplate { id: format!("h{at}"), handle_kind: handle["handleKind"].as_str().unwrap().into(), angle: handle["angle"].as_f64().unwrap(), radius: handle["radius"].as_f64().unwrap() }).collect();
    snapshot
}

fn round_trip(write: fn(&Block2dSnapshot) -> Written, read: fn(&[u8], &Block2dSnapshot) -> Read) {
    let tolerance = case()["tolerance"].as_f64().unwrap();
    let close = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() < tolerance,
        (a, b) => a == b,
    };
    for presentation in case()["presentations"].as_array().unwrap() {
        let source = block(presentation);
        let written = write(&source).unwrap();
        let mut base = source.clone();
        base.presentation.radius = None;
        base.handles.clear();
        let read = read(&written.value, &base).unwrap().value;
        assert_eq!(read.presentation.shape, source.presentation.shape);
        for (a, b) in [(read.presentation.radius, source.presentation.radius), (read.presentation.width, source.presentation.width), (read.presentation.height, source.presentation.height)] {
            assert!(close(a, b), "{a:?} != {b:?}");
        }
        assert_eq!(read.node_kind, source.node_kind);
        assert_eq!(read.handles.len(), source.handles.len());
        for wanted in &source.handles {
            let point = |handle: &Block2dHandleTemplate| [handle.radius * handle.angle.cos(), handle.radius * handle.angle.sin()];
            let found = read.handles.iter().find(|handle| handle.handle_kind == wanted.handle_kind).unwrap_or_else(|| panic!("handle {}", wanted.handle_kind));
            assert!(point(found).iter().zip(point(wanted)).all(|(a, b)| (a - b).abs() < tolerance), "{found:?} != {wanted:?}");
        }
    }
}

fn circle() -> Block2dSnapshot {
    block(&case()["presentations"][0])
}

fn circles_seen(document: acadrust::CadDocument) -> usize {
    document.entities().filter(|entity| matches!(entity, acadrust::entities::EntityType::Circle(_))).count()
}

#[test]
fn svg_round_trips_and_an_independent_xml_reader_sees_the_labels() {
    round_trip(write_svg::serialize_reporting, read_svg::deserialize_reporting);
    let text = String::from_utf8(write_svg::serialize_reporting(&circle()).unwrap().value).unwrap();
    let document = roxmltree::Document::parse(&text).unwrap();
    assert!(document.root_element().has_tag_name("svg"));
    let labels: Vec<&str> = document.descendants().filter(|node| node.has_tag_name("text")).filter_map(|node| node.text()).collect();
    assert!(["column", "steel", "timber", "glass"].iter().all(|wanted| labels.contains(wanted)), "{labels:?}");
}

#[test]
fn dxf_round_trips_and_an_independent_reader_sees_the_circles() {
    round_trip(write_dxf::serialize_reporting, read_dxf::deserialize_reporting);
    let bytes = write_dxf::serialize_reporting(&circle()).unwrap().value;
    assert_eq!(circles_seen(acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).unwrap().read().unwrap()), 4);
}

#[test]
fn dwg_round_trips_and_an_independent_reader_sees_the_circles() {
    round_trip(write_dwg::serialize_reporting, read_dwg::deserialize_reporting);
    let bytes = write_dwg::serialize_reporting(&circle()).unwrap().value;
    assert_eq!(circles_seen(acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes)).read().unwrap()), 4);
}

#[test]
fn pdf_round_trips_and_lopdf_reads_the_labels() {
    round_trip(write_pdf::serialize_reporting, read_pdf::deserialize_reporting);
    let document = lopdf::Document::load_mem(&write_pdf::serialize_reporting(&circle()).unwrap().value).unwrap();
    let pages: Vec<u32> = document.get_pages().keys().copied().collect();
    assert_eq!(pages.len(), 1);
    let text = document.extract_text(&pages).unwrap();
    assert!(text.contains("column") && text.contains("steel"), "{text}");
}

#[test]
fn png_is_decoded_by_an_independent_reader_and_losses_are_named() {
    let written = write_png::serialize_reporting(&circle()).unwrap();
    let reader = png::Decoder::new(std::io::Cursor::new(written.value)).read_info().unwrap();
    assert!(reader.info().width >= 200 && reader.info().height >= 200);
    for language in ["en", "de"] {
        assert!(written.notices.iter().all(|notice| notice.text.in_locale(language).is_some()));
    }
    assert!(!written.notices.is_empty());
}

#[test]
fn json_and_zip_round_trip_the_whole_node_kind() {
    let source = circle();
    assert_eq!(from_json_text(&json_text(&source)).unwrap(), source);
    let zip = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip(&archive_of(&source)).unwrap();
    assert_eq!(from_zip_bytes(&zip).unwrap(), source);
}
