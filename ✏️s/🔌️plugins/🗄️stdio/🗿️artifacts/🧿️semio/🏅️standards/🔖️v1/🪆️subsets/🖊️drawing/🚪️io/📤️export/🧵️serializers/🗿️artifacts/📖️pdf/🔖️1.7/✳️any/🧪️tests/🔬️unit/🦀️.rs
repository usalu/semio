use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioQuaternion;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing_png_export::rasterize_drawing;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::encode_pdf;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn p(x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x, y }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn scene() -> SemioDrawingSnapshot {
    let styles = vec![
        DrawStyle { name: "red".into(), fill: Some(SemioRgba { r: 0.9, g: 0.1, b: 0.1, a: 1.0 }), stroke: None, stroke_width: None, opacity: None, paint: None },
        DrawStyle { name: "outline".into(), fill: None, stroke: Some(SemioRgba { r: 0.1, g: 0.2, b: 0.9, a: 1.0 }), stroke_width: Some(6.0), opacity: None, paint: None },
        DrawStyle { name: "ghost".into(), fill: Some(SemioRgba { r: 0.1, g: 0.8, b: 0.2, a: 1.0 }), stroke: None, stroke_width: None, opacity: Some(0.5), paint: None },
    ];
    let turned = SemioTransform { translation: SemioPoint3 { x: 150.0, y: 60.0, z: 0.0 }, rotation: SemioQuaternion { x: 0.0, y: 0.0, z: (0.3f64).sin(), w: (0.3f64).cos() }, scale: SemioPoint3 { x: 1.5, y: 0.75, z: 1.0 } };
    let square = |x0: f64, y0: f64, x1: f64, y1: f64, style: Option<&str>| DrawNode::Path { segments: vec![PathSegment::MoveTo { to: p(x0, y0) }, PathSegment::LineTo { to: p(x1, y0) }, PathSegment::LineTo { to: p(x1, y1) }, PathSegment::LineTo { to: p(x0, y1) }, PathSegment::Close], style: style.map(Into::into) };
    SemioDrawingSnapshot {
        canvas: DrawCanvas { width: 240.0, height: 160.0, background: None },
        styles,
        layers: vec![DrawLayer {
            id: "0".into(),
            name: "0".into(),
            visible: true,
            root: DrawNode::Group {
                transform: SemioTransform::identity(),
                children: vec![
                    square(10.0, 10.0, 90.0, 70.0, Some("red")),
                    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: p(20.0, 140.0) }, PathSegment::CubicTo { c1: p(60.0, 80.0), c2: p(120.0, 200.0), to: p(200.0, 120.0) }], style: Some("outline".into()) },
                    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: p(100.0, 40.0) }, PathSegment::ArcTo { rx: 30.0, ry: 20.0, x_rotation: 15.0, large_arc: true, sweep: false, to: p(160.0, 40.0) }, PathSegment::QuadTo { c: p(130.0, 0.0), to: p(100.0, 40.0) }, PathSegment::Close], style: Some("ghost".into()) },
                    DrawNode::Group { transform: turned, children: vec![square(-20.0, -10.0, 20.0, 10.0, None)] },
                    DrawNode::Text { metadata: None, value: "hello".into(), at: p(10.0, 150.0), style: None },
                    DrawNode::Text { metadata: None, value: "semio".into(), at: p(60.0, 150.0), style: Some("red".into()) },
                ],
            },
        }],
        ..SemioDrawingSnapshot::default()
    }
}

#[semio_framework_async_macros::async_test]
async fn the_page_keeps_its_text_through_the_pdf_codec() {
    let pdf = SemioDrawingToPdf::serialize(&scene()).await.expect("serialize");
    let bytes = encode_drawing_pdf(&scene(), "1.7").expect("write drawing");
    assert_eq!(bytes, encode_pdf(&pdf).expect("reference encoding"));
    let decoded = decode_pdf(&bytes).expect("decode");
    assert_eq!(decoded.pages.len(), 1);
    assert_eq!(decoded.pages[0].media_box, [0.0, 0.0, 240.0, 160.0]);
    assert_eq!(decoded.pages[0].text(), "hello\nsemio");
    assert!(decoded.pages[0].content.iter().any(|op| matches!(op, PdfOp::CurveTo { .. })));
}

/// 🔮️ hayro (third-party PDF rasterizer, test-only) paints the pdf leaf's bytes; geometry and glyphs it
/// shows must match what the png leaf paints for the same drawing.
#[test]
fn hayro_paints_the_same_geometry_the_rasterizer_paints() {
    let drawing = scene();
    let bytes = encode_drawing_pdf(&drawing, "1.7").expect("write drawing");
    let document = hayro::Pdf::new(std::sync::Arc::new(bytes)).expect("hayro opens the pdf leaf output");
    let pages = document.pages();
    assert_eq!(pages.len(), 1);
    let pixmap = hayro::render(&pages[0], &hayro::InterpreterSettings::default(), &hayro::RenderSettings::default());
    assert_eq!((u32::from(pixmap.width()), u32::from(pixmap.height())), (240, 160));
    let theirs: Vec<f32> = pixmap.data_as_u8_slice().iter().map(|v| *v as f32 / 255.0).collect();
    let raster = rasterize_drawing(&drawing).expect("raster");
    let ours: Vec<f32> = raster
        .rgba8
        .chunks(4)
        .flat_map(|px| {
            let a = px[3] as f32 / 255.0;
            [px[0] as f32 / 255.0 * a + (1.0 - a), px[1] as f32 / 255.0 * a + (1.0 - a), px[2] as f32 / 255.0 * a + (1.0 - a), 1.0]
        })
        .collect();
    assert_eq!(ours.len(), theirs.len());
    let differences: Vec<f32> = ours.iter().zip(&theirs).map(|(a, b)| (a - b).abs()).collect();
    let mean = differences.iter().sum::<f32>() / differences.len() as f32;
    let far = differences.iter().filter(|d| **d > 0.25).count() as f32 / differences.len() as f32;
    assert!(mean < 0.01, "mean channel difference {mean}");
    assert!(far < 0.006, "fraction of channels differing by more than a quarter {far}");
}

#[test]
fn a_canvas_without_size_is_refused() {
    let mut drawing = scene();
    drawing.canvas.width = 0.0;
    assert!(drawing_to_pdf(&drawing).is_err());
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn text_fixtures() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../../📷️png/🔖️1.2/✳️any/🧪️tests/🧫️fixtures/🔣️.json")).expect("text fixtures")
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn text_drawing(canvas: &serde_json::Value, case: &serde_json::Value) -> SemioDrawingSnapshot {
    let number = |value: &serde_json::Value| value.as_f64().expect("number");
    let family = case["family"].as_str().map(|family| DrawingNamedFamily::new(family.into()).expect("family"));
    let size = match &case["size"] {
        serde_json::Value::Null => None,
        serde_json::Value::String(expression) => Some(DrawingSourceTextSize::expression(expression.clone()).expect("size expression")),
        value => Some(DrawingSourceTextSize::unitless(number(value)).expect("size")),
    };
    let transform = case["transform"].as_array().map(|m| DrawingTextAffine { a: number(&m[0]), b: number(&m[1]), c: number(&m[2]), d: number(&m[3]), e: number(&m[4]), f: number(&m[5]) });
    let node = DrawNode::Text { value: case["value"].as_str().expect("value").into(), at: p(number(&case["at"][0]), number(&case["at"][1])), style: None, metadata: Some(DrawingSourceTextMetadata { family, size, transform }) };
    let mut drawing = scene();
    drawing.canvas = DrawCanvas { width: number(&canvas[0]), height: number(&canvas[1]), background: None };
    drawing.layers[0].root = DrawNode::Group { transform: SemioTransform::identity(), children: vec![node] };
    drawing
}

/// 🔮️ hayro paints the glyphs and reads the authored size; the page's own decoder reads the lines back.
#[test]
fn text_keeps_its_size_transform_and_lines() {
    let fixtures = text_fixtures();
    for case in fixtures["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let drawing = text_drawing(&fixtures["canvas"], case);
        let bytes = encode_drawing_pdf(&drawing, "1.7").expect(name);
        let decoded = decode_pdf(&bytes).expect("decode");
        let lines: Vec<&str> = case["lines"].as_array().expect("lines").iter().map(|line| line.as_str().expect("line")).collect();
        assert_eq!(decoded.pages[0].text(), lines.join("\n"), "{name}");
        let size = case["size"].as_f64().unwrap_or(12.0);
        assert!(decoded.pages[0].content.iter().any(|op| matches!(op, PdfOp::SetFont { size: written, .. } if *written == size)), "{name}");
        let document = hayro::Pdf::new(std::sync::Arc::new(bytes)).expect("hayro opens the pdf leaf output");
        let pixmap = hayro::render(&document.pages()[0], &hayro::InterpreterSettings::default(), &hayro::RenderSettings::default());
        let theirs: Vec<f32> = pixmap.data_as_u8_slice().chunks(4).map(|px| px[3] as f32 / 255.0 * (1.0 - px[0] as f32 / 255.0)).collect();
        let ours: Vec<f32> = rasterize_drawing(&drawing).expect("raster").rgba8.chunks(4).map(|px| px[3] as f32 / 255.0).collect();
        let (their_ink, our_ink): (f32, f32) = (theirs.iter().sum(), ours.iter().sum());
        assert!(our_ink > 40.0, "{name}: nothing painted");
        assert!((their_ink / our_ink - 1.0).abs() < 0.08, "{name}: ink {their_ink} against {our_ink}");
        let far = ours.iter().zip(&theirs).filter(|(a, b)| (**a - **b).abs() > 0.5).count() as f32;
        assert!(far < our_ink * 0.05, "{name}: {far} pixels differ");
    }
}

#[test]
fn text_the_fonts_cannot_write_as_stated_is_written_and_reported() {
    let fixtures = text_fixtures();
    for case in fixtures["adjusted"].as_array().expect("adjusted") {
        let name = case["name"].as_str().expect("name");
        let page = drawing_to_pdf_reporting(&text_drawing(&fixtures["canvas"], case)).expect(name);
        let codes: Vec<&str> = page.notices.iter().map(|notice| notice.code.0.as_str()).collect();
        let expected: Vec<&str> = case["pdf"].as_array().expect("codes").iter().map(|code| code.as_str().expect("code")).collect();
        assert_eq!(codes, expected, "{name}");
    }
}

/// 🔮️ hayro paints the shadings, clips, dashes and caps of the paint fixture as its samples state.
#[test]
fn hayro_paints_the_samples_of_the_paint_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧫️fixtures/🖌️paint/🔣️.json")).expect("paint fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let parsed = semio_framework_pack_json::parse(&case["drawing"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("drawing json");
        let drawing = <SemioDrawingSnapshot as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).expect("drawing");
        let bytes = encode_drawing_pdf(&drawing, "1.7").expect("write drawing");
        let document = hayro::Pdf::new(std::sync::Arc::new(bytes)).expect("hayro opens the pdf leaf output");
        let pixmap = hayro::render(&document.pages()[0], &hayro::InterpreterSettings::default(), &hayro::RenderSettings::default());
        let pixels = pixmap.data_as_u8_slice();
        for sample in case["samples"].as_array().expect("samples") {
            let at = |index: usize| sample["at"][index].as_u64().expect("coordinate") as usize;
            let pixel = &pixels[(at(1) * usize::from(pixmap.width()) + at(0)) * 4..][..4];
            for channel in 0..3 {
                let seen = f64::from(pixel[channel]) + f64::from(255 - pixel[3]);
                let expected = sample["rgb"][channel].as_f64().expect("channel");
                assert!((seen - expected).abs() <= 8.0, "{} at {:?}: {pixel:?} against {}", case["name"], sample["at"], sample["rgb"]);
            }
        }
    }
}
