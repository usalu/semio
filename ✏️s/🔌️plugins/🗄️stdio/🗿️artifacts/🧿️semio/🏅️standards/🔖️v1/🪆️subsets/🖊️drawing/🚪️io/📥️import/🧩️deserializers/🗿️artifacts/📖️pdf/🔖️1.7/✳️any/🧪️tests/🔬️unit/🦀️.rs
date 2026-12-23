use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;

#[semio_framework_async_macros::async_test]
async fn maps_page_text_and_media_box() {
    let pdf = semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::text_document(&[(200.0, 100.0, "hello semio")]);
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioDrawingFromPdf::deserialize(&pdf)).expect("deserialize");
    assert_eq!(drawing.canvas.width, 200.0);
    assert_eq!(drawing.canvas.height, 100.0);
    assert_eq!(drawing.layers.len(), 1);
    match &drawing.layers[0].root {
        DrawNode::Group { children, .. } => match &children[0] {
            DrawNode::Text { value, .. } => assert_eq!(value, "hello semio"),
            other => panic!("expected Text, got {other:?}"),
        },
        other => panic!("expected Group, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn rejects_no_pages() {
    assert!(::semio_framework_async::poll::resolve_ready(SemioDrawingFromPdf::deserialize(&PdfSnapshot::default())).is_err());
}

fn drawn(node: &DrawLayer) -> &[DrawNode] {
    match &node.root {
        DrawNode::Group { children, .. } => children,
        other => panic!("expected Group, got {other:?}"),
    }
}

/// 🔮️ A page written by lopdf, not by us: a transformed, stroked rectangle, a filled curve and a line of text.
fn lopdf_page() -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};
    let op = |name: &str, operands: &[f32]| Operation::new(name, operands.iter().map(|value| Object::Real(*value)).collect());
    let content = Content {
        operations: vec![
            op("q", &[]),
            op("cm", &[2.0, 0.0, 0.0, 2.0, 10.0, 10.0]),
            op("RG", &[1.0, 0.0, 0.0]),
            op("w", &[1.5]),
            op("re", &[0.0, 0.0, 20.0, 10.0]),
            op("S", &[]),
            op("Q", &[]),
            op("g", &[0.5]),
            op("m", &[0.0, 0.0]),
            op("c", &[10.0, 20.0, 30.0, 20.0, 40.0, 0.0]),
            op("h", &[]),
            op("f", &[]),
            op("BT", &[]),
            Operation::new("Tf", vec![Object::Name(b"F1".to_vec()), 12.into()]),
            op("Td", &[50.0, 60.0]),
            Operation::new("Tj", vec![Object::string_literal("oracle")]),
            op("ET", &[]),
        ],
    };
    let mut document = Document::with_version("1.7");
    let pages = document.new_object_id();
    let font = document.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Times-Roman", "Encoding" => "WinAnsiEncoding" });
    let resources = document.add_object(dictionary! { "Font" => dictionary! { "F1" => font } });
    let body = document.add_object(Stream::new(dictionary! {}, content.encode().expect("content")));
    let page = document.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => body, "Resources" => resources, "MediaBox" => vec![0.into(), 0.into(), 200.into(), 100.into()] });
    document.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }));
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).expect("save");
    bytes
}

#[semio_framework_async_macros::async_test]
async fn reads_vector_paths_and_text_written_by_lopdf() {
    let read = decode_drawing_pdf_reporting(&lopdf_page()).expect("decode");
    assert!(read.notices.is_empty(), "{:?}", read.notices);
    let drawing = read.value;
    let children = drawn(&drawing.layers[0]);
    assert_eq!(children.len(), 3);
    let style_of = |name: &Option<String>| drawing.styles.iter().find(|style| Some(&style.name) == name.as_ref()).expect("style");
    let DrawNode::Path { segments, style } = &children[0] else { panic!("expected the rectangle") };
    assert_eq!(segments[0], PathSegment::MoveTo { to: SemioPoint2 { x: 10.0, y: 90.0 } });
    assert_eq!(segments[2], PathSegment::LineTo { to: SemioPoint2 { x: 50.0, y: 70.0 } });
    assert_eq!(style_of(style).stroke_width, Some(3.0));
    assert_eq!(style_of(style).fill, None);
    let DrawNode::Path { segments, style } = &children[1] else { panic!("expected the curve") };
    assert_eq!(segments[1], PathSegment::CubicTo { c1: SemioPoint2 { x: 10.0, y: 80.0 }, c2: SemioPoint2 { x: 30.0, y: 80.0 }, to: SemioPoint2 { x: 40.0, y: 100.0 } });
    assert_eq!(style_of(style).fill.map(|color| color.r), Some(0.5));
    let DrawNode::Text { value, at, metadata, .. } = &children[2] else { panic!("expected the text") };
    assert_eq!((value.as_str(), at.x, at.y), ("oracle", 50.0, 40.0));
    let metadata = metadata.as_ref().expect("typography");
    assert_eq!(metadata.size.as_ref().and_then(|size| size.as_unitless()), Some(12.0));
    assert_eq!(metadata.family.as_ref().map(|family| family.as_str()), Some("Times New Roman"));
    assert!(metadata.transform.is_none());
}

#[semio_framework_async_macros::async_test]
async fn paths_round_trip_through_the_drawing_pdf_writer() {
    let drawing = drawing_from_pdf_reporting(&semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf(&lopdf_page()).expect("pdf")).expect("drawing").value;
    let bytes = semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf(&drawing, "1.7").expect("encode");
    assert!(lopdf::Document::load_mem(&bytes).is_ok());
    let again = decode_drawing_pdf(&bytes).expect("decode");
    assert_eq!(again.canvas, drawing.canvas);
    assert_eq!(again.styles, drawing.styles);
    assert_eq!(again.layers, drawing.layers);
}
