//! 🕸️ Law: every declared kind of the generation2d document is written and read by one mounted leaf. Third-party readers
//! (resvg, IxMilia dxf, acadrust, lopdf, serde_json) read every export, and third-party writers author the DXF, DWG and PDF
//! inputs of the imports.
//!
//! @see https://www.w3.org/TR/SVG11/
//! @see https://help.autodesk.com/view/OARX/2023/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3

use resvg::{tiny_skia, usvg};
use semio_s_artifact_procedural_2d_io::export::formats::{ExportSource, ExportedFile, Noticed, EXPORT_FORMATS};
use semio_s_artifact_procedural_2d_io::export::serializers::artifacts::{json::v_rfc8259::any as json_out, txt::v_utf_8::any as txt_out};
use semio_s_artifact_procedural_2d_io::import::deserializers::artifacts::{dwg::v_ac1018::any as dwg_in, dxf::v_r12::any as dxf_in, json::v_rfc8259::any as json_in, pdf::v1_4::any as pdf_in, svg::v1_1::any as svg_in, txt::v_utf_8::any as txt_in};
use semio_s_artifact_procedural_2d_io::import::drawing::snapshot_of;
use semio_s_artifact_procedural_2d_io::{export_stdio_kinds, import_stdio_kinds};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};

type Decode = fn(&[u8]) -> Result<Noticed<SemioDrawingSnapshot>, String>;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("fixture")
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("number")
}

fn nodes(node: &DrawNode, out: &mut (usize, Vec<String>)) {
    match node {
        DrawNode::Group { children, .. } => children.iter().for_each(|child| nodes(child, out)),
        DrawNode::Path { .. } => out.0 += 1,
        DrawNode::Text { value, .. } => out.1.push(value.clone()),
        DrawNode::Image { .. } => {}
    }
}

/// 🧮️ Paths and texts of a drawing.
fn content(drawing: &SemioDrawingSnapshot) -> (usize, Vec<String>) {
    let mut out = (0, Vec::new());
    drawing.layers.iter().for_each(|layer| nodes(&layer.root, &mut out));
    out
}

fn written(id: &str) -> Vec<u8> {
    let format = EXPORT_FORMATS.iter().find(|format| format.id == id).expect("offered format");
    let file: Noticed<ExportedFile> = format.write_scenes(&[fixture()["scene"].to_string()]).expect(id);
    file.value.into_bytes().expect(id)
}

fn acadrust_read(bytes: &[u8]) -> acadrust::CadDocument {
    acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes.to_vec())).read().expect("acadrust reads the DWG")
}

#[test]
fn the_offered_formats_and_import_leaves_are_exactly_the_declared_kinds() {
    let kinds = |ids: &[&str]| {
        let mut kinds: Vec<String> = ids.iter().map(|id| format!("stdio.{id}")).collect();
        kinds.sort();
        kinds
    };
    let offered: Vec<&str> = EXPORT_FORMATS.iter().map(|format| format.id).collect();
    assert_eq!(export_stdio_kinds(), kinds(&offered));
    assert_eq!(import_stdio_kinds(), kinds(&["dwg", "dxf", "json", "pdf", "svg", "txt"]));
}

#[test]
fn resvg_reads_the_svg_export_and_its_import_reads_it_back() {
    let bytes = written("svg");
    let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default()).expect("resvg reads the svg");
    assert!(tree.size().width() > 0.0);
    let text = std::str::from_utf8(&bytes).expect("utf-8");
    let document = usvg::roxmltree::Document::parse(text).expect("xml");
    assert_eq!(document.descendants().filter(|node| node.has_tag_name("path")).count(), 2);
    let back = content(&svg_in::decode_bytes(&bytes).expect("round trip").value);
    assert_eq!((back.0, back.1), (2, vec!["Plan".to_string()]));
}

#[test]
fn tiny_skia_reads_the_png_export() {
    let pixmap = tiny_skia::Pixmap::decode_png(&written("png")).expect("tiny-skia reads the png");
    let at: Vec<u32> = fixture()["page"]["red"].as_array().expect("sample").iter().map(|value| number(value) as u32).collect();
    let pixel = pixmap.pixel(at[0], at[1]).expect("pixel");
    assert_eq!((pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()), (255, 0, 0, 255));
}

#[test]
fn ixmilia_dxf_reads_the_dxf_export_and_its_import_reads_it_back() {
    let bytes = written("dxf");
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(bytes.clone())).expect("IxMilia reads the DXF");
    let circles: Vec<f64> = drawing.entities().filter_map(|entity| match &entity.specific { dxf::entities::EntityType::Circle(circle) => Some(circle.radius), _ => None }).collect();
    assert_eq!(circles, [10.0]);
    assert!(drawing.entities().any(|entity| matches!(&entity.specific, dxf::entities::EntityType::Text(text) if text.value == "Plan")));
    let back = content(&dxf_in::decode_bytes(&bytes).expect("round trip").value);
    assert!(back.0 >= 2 && back.1 == ["Plan"], "{back:?}");
}

#[test]
fn acadrust_reads_the_dwg_export_and_its_import_reads_it_back() {
    let bytes = written("dwg");
    let document = acadrust_read(&bytes);
    assert!(document.entities().any(|entity| matches!(entity, acadrust::entities::EntityType::Circle(circle) if (circle.radius - 10.0).abs() < 1e-6)));
    let back = content(&dwg_in::decode_bytes(&bytes).expect("round trip").value);
    assert!(back.0 >= 2 && back.1 == ["Plan"], "{back:?}");
}

#[test]
fn lopdf_reads_the_pdf_export_and_its_import_reads_its_text_back() {
    let bytes = written("pdf");
    let document = lopdf::Document::load_mem(&bytes).expect("lopdf reads the pdf");
    assert_eq!((document.version.as_str(), document.get_pages().len()), ("1.4", 1));
    let back = pdf_in::decode_bytes(&bytes).expect("round trip");
    assert_eq!(content(&back.value).1.concat(), "Plan");
    assert!(back.notices.iter().any(|notice| notice.code.0 == "import.drawing.pdf-text-only"));
}

fn dxf_input() -> Vec<u8> {
    let fixture = fixture();
    let mut drawing = dxf::Drawing::new();
    for line in fixture["drawing"]["lines"].as_array().expect("lines") {
        let at = |x: usize, y: usize| dxf::Point::new(number(&line[x]), number(&line[y]), 0.0);
        drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Line(dxf::entities::Line::new(at(0, 1), at(2, 3)))));
    }
    let circle = &fixture["drawing"]["circle"];
    drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Circle(dxf::entities::Circle::new(dxf::Point::new(number(&circle[0]), number(&circle[1]), 0.0), number(&circle[2])))));
    let mut bytes = Vec::new();
    drawing.save(&mut bytes).expect("IxMilia writes the DXF");
    bytes
}

fn dwg_input() -> Vec<u8> {
    use acadrust::entities::{Circle, EntityType, Line};
    use acadrust::types::{DxfVersion, Vector3};
    let fixture = fixture();
    let mut document = acadrust::CadDocument::new();
    document.version = DxfVersion::AC1018;
    let at = |x: f64, y: f64| Vector3 { x, y, z: 0.0 };
    for line in fixture["drawing"]["lines"].as_array().expect("lines") {
        document.add_entity(EntityType::Line(Line::from_points(at(number(&line[0]), number(&line[1])), at(number(&line[2]), number(&line[3]))))).expect("line");
    }
    let mut circle = Circle::new();
    circle.center = at(number(&fixture["drawing"]["circle"][0]), number(&fixture["drawing"]["circle"][1]));
    circle.radius = number(&fixture["drawing"]["circle"][2]);
    document.add_entity(EntityType::Circle(circle)).expect("circle");
    acadrust::DwgWriter::write_to_vec(&document).expect("acadrust writes the DWG")
}

fn pdf_input() -> Vec<u8> {
    use lopdf::{content::{Content, Operation}, dictionary, Document, Object, Stream};
    let text = fixture()["drawing"]["text"].as_str().expect("text").to_string();
    let mut document = Document::with_version("1.4");
    let pages = document.new_object_id();
    let font = document.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
    let operations = vec![Operation::new("BT", vec![]), Operation::new("Tf", vec!["F1".into(), 12.into()]), Operation::new("Td", vec![10.into(), 10.into()]), Operation::new("Tj", vec![Object::string_literal(text)]), Operation::new("ET", vec![])];
    let content = document.add_object(Stream::new(dictionary! {}, Content { operations }.encode().expect("content")));
    let page = document.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => content, "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } }, "MediaBox" => vec![0.into(), 0.into(), 100.into(), 100.into()] });
    document.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }));
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).expect("lopdf writes the PDF");
    bytes
}

fn graph_parts(extension: &str, bytes: &[u8]) -> (usize, Vec<String>) {
    let imported = snapshot_of(extension, bytes).unwrap_or_else(|refusal| panic!("{extension}: {refusal}"));
    let parts = imported.value.host_snapshot.widgets.len();
    imported.value.retire_cold();
    (parts, imported.notices.iter().map(|notice| notice.code.0.clone()).collect())
}

#[test]
fn third_party_inputs_import_as_graph_sources() {
    let svg = fixture()["drawing"]["svg"].as_str().expect("svg").as_bytes().to_vec();
    let cases: [(&str, Decode, Vec<u8>, usize, Vec<&str>); 4] = [
        ("svg", svg_in::decode_bytes, svg, 3, vec![]),
        ("dxf", dxf_in::decode_bytes, dxf_input(), 3, vec![]),
        ("dwg", dwg_in::decode_bytes, dwg_input(), 3, vec![]),
        ("pdf", pdf_in::decode_bytes, pdf_input(), 0, vec!["Plan"]),
    ];
    for (extension, decode, bytes, paths, texts) in cases {
        let (found_paths, found_texts) = content(&decode(&bytes).unwrap_or_else(|error| panic!("{extension}: {error}")).value);
        assert_eq!((found_paths, found_texts.iter().map(String::as_str).collect::<Vec<_>>()), (paths, texts), "{extension}");
        assert_eq!(graph_parts(extension, &bytes).0, 2, "{extension}: one note and the node that paints it");
    }
}

#[test]
fn the_document_carriers_round_trip_and_serde_json_reads_the_json() {
    let document = semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot();
    let dsl = |snapshot: &Generation2dSnapshot| <Generation2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot);
    let file = |id: &str| {
        let format = EXPORT_FORMATS.iter().find(|format| format.id == id).expect("offered format");
        let ExportSource::Document(write) = format.source else { panic!("{id} is written from the document") };
        write(&document).expect(id).value.into_bytes().expect(id)
    };
    let json = file("json");
    assert_eq!(json, json_out::serialize_bytes(&document).expect("json"));
    let read: serde_json::Value = serde_json::from_slice(&json).expect("serde_json reads the export");
    assert!(read.is_object());
    let back = json_in::deserialize_bytes(&serde_json::to_vec(&read).expect("serde_json writes it again")).expect("json import");
    assert_eq!(dsl(&back), dsl(&document));
    back.retire_cold();
    let txt = file("txt");
    assert_eq!(txt, txt_out::serialize_bytes(&document).expect("txt"));
    let back = txt_in::deserialize_bytes(&txt).expect("txt import");
    assert_eq!(dsl(&back), dsl(&document));
    back.retire_cold();
    document.retire_cold();
}
