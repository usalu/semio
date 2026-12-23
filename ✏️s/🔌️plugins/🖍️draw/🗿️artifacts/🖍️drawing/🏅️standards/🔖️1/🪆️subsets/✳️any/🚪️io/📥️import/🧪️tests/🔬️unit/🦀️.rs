use super::*;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, PathSegment};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment as Hub, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use serde_json::{json, Value};

const EXPECTED: &str = include_str!("../../🧫️fixtures/🔣️expected.json");

fn letters(segments: impl Iterator<Item = PathSegment>) -> String {
    segments.map(|segment| match segment { PathSegment::Move { .. } => 'M', PathSegment::Line { .. } => 'L', PathSegment::Quad { .. } => 'Q', PathSegment::Cubic { .. } => 'C', PathSegment::Arc { .. } => 'A', PathSegment::Close => 'Z' }).collect()
}

fn colour(color: [f64; 4]) -> Value {
    json!(color.map(|channel| (channel * 100.0).round() / 100.0))
}

fn summary(imported: &lift::Imported) -> Vec<Value> {
    imported.snapshot.layers.iter().map(|layer| {
        let DrawingLayerNode::Group(group) = layer else { panic!("every imported layer is a group") };
        let nodes: Vec<Value> = group.children.iter().map(|child| match child {
            DrawingLayerNode::Path(path) => {
                let stroke = path.base.attributes.stroke.as_ref();
                let fill = match &path.base.attributes.fill { Some(FillStyle::Solid { color }) => colour(*color), _ => Value::Null };
                json!({"kind": "path", "stroke": stroke.map(|stroke| colour(stroke.color)), "width": stroke.map(|stroke| stroke.width), "fill": fill, "segments": letters(path.segments.iter().cloned())})
            }
            DrawingLayerNode::Text(text) => {
                let fill = match &text.base.attributes.fill { Some(FillStyle::Solid { color }) => colour(*color), _ => Value::Null };
                json!({"kind": "text", "content": text.content.to_string_owner(), "fill": fill, "size": text.size, "x": text.x, "y": text.y})
            }
            other => panic!("unexpected layer {other:?}"),
        }).collect();
        json!({"name": group.base.name.to_string_owner(), "nodes": nodes})
    }).collect()
}

/// 🔎️ Numbers compare by value and a `null` segment list is not checked (circle arcs differ per writer).
fn assert_matches(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (_, Value::Null) if path.ends_with(".segments") => {}
        (Value::Number(a), Value::Number(b)) => assert!((a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-3, "{path}: {a} != {b}"),
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: {actual} != {expected}");
            a.iter().zip(b).enumerate().for_each(|(index, (a, b))| assert_matches(a, b, &format!("{path}[{index}]")));
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: {actual} != {expected}");
            b.iter().for_each(|(key, value)| assert_matches(&a[key], value, &format!("{path}.{key}")));
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn check(format: ImportFormat, bytes: &[u8]) -> lift::Imported {
    let imported = drawing_from_file(format, bytes, "doc").expect(format.name());
    let expected: Value = serde_json::from_str(EXPECTED).unwrap();
    assert_matches(&Value::Array(summary(&imported)), &expected[format.name()]["layers"], format.name());
    imported
}

#[test]
fn dxf_keeps_layers_colours_widths_and_text() {
    check(ImportFormat::Dxf, include_bytes!("../../🧫️fixtures/📐️layers.dxf"));
}

#[test]
fn pdf_keeps_paint_curves_and_text() {
    check(ImportFormat::Pdf, include_bytes!("../../🧫️fixtures/📖️paths-and-text.pdf"));
}

#[test]
fn text_lines_become_text_layers() {
    check(ImportFormat::Txt, include_bytes!("../../🧫️fixtures/🔤️lines.txt"));
}

#[test]
fn the_format_follows_the_extension_then_the_content() {
    assert_eq!(ImportFormat::of("plan.DXF", b""), ImportFormat::Dxf);
    assert_eq!(ImportFormat::of("", b"%PDF-1.4"), ImportFormat::Pdf);
    assert_eq!(ImportFormat::of("", b"AC1018"), ImportFormat::Dwg);
    assert_eq!(ImportFormat::of("", b"<svg/>"), ImportFormat::Svg);
    assert_eq!(ImportFormat::of("", b"{}"), ImportFormat::Json);
    assert_eq!(ImportFormat::of("", b"0\nSECTION"), ImportFormat::Dxf);
    assert_eq!(ImportFormat::of("", b"note"), ImportFormat::Txt);
}

#[test]
fn a_drawing_json_round_trips() {
    let source = drawing_from_file(ImportFormat::Txt, b"one", "doc").unwrap().snapshot;
    let text = semio_framework_pack_json::to_json_string(&source);
    assert_eq!(drawing_from_file(ImportFormat::Json, text.as_bytes(), "other").unwrap().snapshot, source);
    assert_eq!(drawing_from_file(ImportFormat::Json, b"{}", "other").unwrap_err(), "drawing.import.json");
}

fn hub() -> SemioDrawingSnapshot {
    let point = |x: f64, y: f64| SemioPoint2 { x, y };
    let red = SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
    let styles = vec![DrawStyle { name: "s".into(), fill: None, stroke: Some(red), stroke_width: Some(2.0), opacity: None, paint: None }];
    let layer = |name: &str, children| DrawLayer { id: name.into(), name: name.into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } };
    let layers = vec![
        layer("walls", vec![DrawNode::Path { segments: vec![Hub::MoveTo { to: point(10.0, 10.0) }, Hub::LineTo { to: point(60.0, 10.0) }, Hub::LineTo { to: point(60.0, 40.0) }], style: Some("s".into()) }]),
        layer("notes", vec![DrawNode::Text { value: "Hello".into(), at: point(5.0, 70.0), style: None, metadata: None }]),
    ];
    SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas { width: 100.0, height: 80.0, background: None }, styles, layers }
}

fn round_trip(format: ImportFormat, writer: semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat) {
    let bytes = semio_s_artifact_stdio_semio_drawing_export::encode_drawing(&hub(), writer).expect("stdio writer");
    let imported = drawing_from_file(format, &bytes, "doc").expect("import");
    let layers = summary(&imported);
    assert_eq!(layers.iter().map(|layer| layer["name"].as_str().unwrap()).collect::<Vec<_>>(), ["walls", "notes"]);
    let path = &layers[0]["nodes"][0];
    assert_matches(&path["stroke"], &json!([1.0, 0.0, 0.0, 1.0]), "stroke");
    assert_matches(&path["width"], &json!(2.0), "width");
    assert_eq!(layers[1]["nodes"][0]["content"], "Hello");
}

#[test]
fn an_exported_dxf_reads_back_its_layers_colour_and_width() {
    round_trip(ImportFormat::Dxf, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Dxf);
}

#[test]
fn an_exported_dwg_reads_back_its_layers_colour_and_width() {
    round_trip(ImportFormat::Dwg, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Dwg);
}
