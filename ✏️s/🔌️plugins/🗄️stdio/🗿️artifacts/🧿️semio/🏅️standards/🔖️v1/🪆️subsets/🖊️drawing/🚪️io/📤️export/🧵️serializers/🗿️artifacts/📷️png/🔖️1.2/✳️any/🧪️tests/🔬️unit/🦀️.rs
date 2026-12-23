use semio_s_artifact_stdio_semio_drawing_png_export::*;
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioTransform};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioQuaternion;
use crate::serializers::artifacts::svg::v1_1::any::SemioDrawingToSvg;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine};

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn p(x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x, y }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn rgba(r: f32, g: f32, b: f32, a: f32) -> Option<SemioRgba> {
    Some(SemioRgba { r, g, b, a })
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn drawing(width: f64, height: f64, styles: Vec<DrawStyle>, children: Vec<DrawNode>) -> SemioDrawingSnapshot {
    SemioDrawingSnapshot {
        canvas: DrawCanvas { width, height, background: None },
        styles,
        layers: vec![DrawLayer { id: "l".into(), name: "l".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }],
        ..SemioDrawingSnapshot::default()
    }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn square(x0: f64, y0: f64, x1: f64, y1: f64, style: Option<&str>) -> DrawNode {
    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: p(x0, y0) }, PathSegment::LineTo { to: p(x1, y0) }, PathSegment::LineTo { to: p(x1, y1) }, PathSegment::LineTo { to: p(x0, y1) }, PathSegment::Close], style: style.map(Into::into) }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn scene() -> SemioDrawingSnapshot {
    let styles = vec![
        DrawStyle { name: "red-fill".into(), fill: rgba(0.9, 0.1, 0.1, 1.0), stroke: None, stroke_width: None, opacity: None, paint: None },
        DrawStyle { name: "blue-outline".into(), fill: None, stroke: rgba(0.1, 0.2, 0.9, 1.0), stroke_width: Some(6.0), opacity: None, paint: None },
        DrawStyle { name: "green-both".into(), fill: rgba(0.1, 0.8, 0.2, 0.6), stroke: rgba(0.0, 0.0, 0.0, 1.0), stroke_width: Some(2.0), opacity: Some(0.8), paint: None },
    ];
    let rotated = SemioTransform { translation: SemioPoint3 { x: 150.0, y: 60.0, z: 0.0 }, rotation: SemioQuaternion { x: 0.0, y: 0.0, z: (0.3f64).sin(), w: (0.3f64).cos() }, scale: SemioPoint3 { x: 1.5, y: 0.75, z: 1.0 } };
    drawing(
        240.0,
        160.0,
        styles,
        vec![
            square(10.0, 10.0, 90.0, 70.0, Some("red-fill")),
            DrawNode::Path { segments: vec![PathSegment::MoveTo { to: p(20.0, 140.0) }, PathSegment::CubicTo { c1: p(60.0, 80.0), c2: p(120.0, 200.0), to: p(200.0, 120.0) }, PathSegment::LineTo { to: p(220.0, 150.0) }], style: Some("blue-outline".into()) },
            DrawNode::Path {
                segments: vec![PathSegment::MoveTo { to: p(100.0, 40.0) }, PathSegment::ArcTo { rx: 30.0, ry: 20.0, x_rotation: 15.0, large_arc: true, sweep: false, to: p(160.0, 40.0) }, PathSegment::QuadTo { c: p(130.0, 0.0), to: p(100.0, 40.0) }, PathSegment::Close],
                style: Some("green-both".into()),
            },
            DrawNode::Group { transform: rotated, children: vec![square(-20.0, -10.0, 20.0, 10.0, None)] },
        ],
    )
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn premultiplied(rgba8: &[u8]) -> Vec<f32> {
    rgba8.chunks(4).flat_map(|px| {
        let a = px[3] as f32 / 255.0;
        [px[0] as f32 / 255.0 * a, px[1] as f32 / 255.0 * a, px[2] as f32 / 255.0 * a, a]
    }).collect()
}

/// 🔮️ resvg (third-party, test-only) renders the svg leaf's output of the same drawing.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn resvg_premultiplied(drawing: &SemioDrawingSnapshot, width: u32, height: u32) -> Vec<f32> {
    let svg = ::semio_framework_async::poll::resolve_ready(SemioDrawingToSvg::serialize(drawing)).expect("svg leaf");
    let text = String::from_utf8(svg.export_utf8().expect("svg bytes")).expect("utf-8 svg");
    let tree = resvg::usvg::Tree::from_str(&text, &resvg::usvg::Options::default()).expect("resvg parses the svg leaf output");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).expect("pixmap");
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    pixmap.data().iter().map(|v| *v as f32 / 255.0).collect()
}

#[test]
fn a_pixel_aligned_square_covers_exactly_its_pixels() {
    let raster = rasterize_drawing(&drawing(10.0, 10.0, Vec::new(), vec![square(2.0, 2.0, 8.0, 8.0, None)])).expect("raster");
    let covered = raster.rgba8.chunks(4).filter(|px| px[3] == 255).count();
    let empty = raster.rgba8.chunks(4).filter(|px| px[3] == 0).count();
    assert_eq!((raster.width, raster.height, covered, empty), (10, 10, 36, 64));
    assert!(raster.rgba8.chunks(4).filter(|px| px[3] == 255).all(|px| px[..3] == [0, 0, 0]));
}

#[test]
fn a_half_pixel_edge_is_half_covered() {
    let raster = rasterize_drawing(&drawing(4.0, 1.0, Vec::new(), vec![square(0.0, 0.0, 1.5, 1.0, None)])).expect("raster");
    let alphas: Vec<u8> = raster.rgba8.chunks(4).map(|px| px[3]).collect();
    assert_eq!(alphas, vec![255, 128, 0, 0]);
}

#[test]
fn opposite_windings_cancel_under_the_non_zero_rule() {
    let hole = DrawNode::Path {
        segments: vec![
            PathSegment::MoveTo { to: p(0.0, 0.0) }, PathSegment::LineTo { to: p(10.0, 0.0) }, PathSegment::LineTo { to: p(10.0, 10.0) }, PathSegment::LineTo { to: p(0.0, 10.0) }, PathSegment::Close,
            PathSegment::MoveTo { to: p(3.0, 3.0) }, PathSegment::LineTo { to: p(3.0, 7.0) }, PathSegment::LineTo { to: p(7.0, 7.0) }, PathSegment::LineTo { to: p(7.0, 3.0) }, PathSegment::Close,
        ],
        style: None,
    };
    let raster = rasterize_drawing(&drawing(10.0, 10.0, Vec::new(), vec![hole])).expect("raster");
    assert_eq!(raster.rgba8.chunks(4).filter(|px| px[3] == 0).count(), 16);
}

#[test]
fn the_raster_matches_resvg_rendering_the_svg_export_of_the_same_drawing() {
    let scene = scene();
    let ours = rasterize_drawing(&scene).expect("raster");
    let oracle = resvg_premultiplied(&scene, ours.width, ours.height);
    let mine = premultiplied(&ours.rgba8);
    assert_eq!(mine.len(), oracle.len());
    let differences: Vec<f32> = mine.iter().zip(&oracle).map(|(a, b)| (a - b).abs()).collect();
    let mean = differences.iter().sum::<f32>() / differences.len() as f32;
    let far = differences.iter().filter(|d| **d > 0.25).count() as f32 / differences.len() as f32;
    let painted = oracle.chunks(4).filter(|px| px[3] > 0.5).count();
    assert!(painted > 4000, "the oracle painted {painted} pixels");
    assert!(mean < 0.006, "mean premultiplied channel difference {mean}");
    assert!(far < 0.004, "fraction of channels differing by more than a quarter {far}");
}

#[test]
fn png_bytes_decode_back_to_the_same_pixels() {
    let scene = scene();
    let png = ::semio_framework_async::poll::resolve_ready(SemioDrawingToPng::serialize(&scene)).expect("png leaf");
    let bytes = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&png).expect("encode");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    let decoded = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::project_png(&bytes).expect("decode projection");
    assert_eq!((decoded.width, decoded.height, decoded.pixels), (240, 160, rasterize_drawing(&scene).expect("raster").rgba8));
}

#[test]
fn a_canvas_without_size_is_refused() {
    assert!(rasterize_drawing(&drawing(0.0, 10.0, Vec::new(), Vec::new())).is_err());
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn text_fixtures() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("text fixtures")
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
    drawing(number(&canvas[0]), number(&canvas[1]), Vec::new(), vec![node])
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn ink(premultiplied: &[f32], width: usize) -> (f32, [usize; 4]) {
    let mut total = 0.0;
    let mut bounds = [usize::MAX, usize::MAX, 0, 0];
    for (index, pixel) in premultiplied.chunks(4).enumerate() {
        total += pixel[3];
        if pixel[3] > 0.5 {
            let (x, y) = (index % width, index / width);
            bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)];
        }
    }
    (total, bounds)
}

/// 🔮️ resvg shapes the svg leaf's text with its own shaper over the same shipped font bytes.
#[test]
fn the_text_raster_matches_resvg_rendering_the_svg_export() {
    let fixtures = text_fixtures();
    for case in fixtures["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let drawing = text_drawing(&fixtures["canvas"], case);
        let ours = rasterize_drawing(&drawing).expect(name);
        let svg = ::semio_framework_async::poll::resolve_ready(SemioDrawingToSvg::serialize(&drawing)).expect("svg leaf");
        let markup = String::from_utf8(svg.export_utf8().expect("svg bytes")).expect("utf-8 svg");
        let mut options = resvg::usvg::Options { font_family: "Anta".into(), ..Default::default() };
        for source in semio_framework_2d_text_font_catalog::FONT_SOURCES.iter().filter(|source| source.id == "latin") {
            options.fontdb_mut().load_font_data(source.bytes.0.to_vec());
        }
        let tree = resvg::usvg::Tree::from_str(&markup, &options).expect("resvg parses the svg leaf output");
        let mut pixmap = resvg::tiny_skia::Pixmap::new(ours.width, ours.height).expect("pixmap");
        resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
        let theirs: Vec<f32> = pixmap.data().iter().map(|v| *v as f32 / 255.0).collect();
        let (their_ink, their_bounds) = ink(&theirs, ours.width as usize);
        let (our_ink, our_bounds) = ink(&premultiplied(&ours.rgba8), ours.width as usize);
        assert!(their_ink > 40.0, "{name}: the oracle painted {their_ink}");
        assert!((our_ink / their_ink - 1.0).abs() < 0.08, "{name}: ink {our_ink} against {their_ink}");
        assert!(our_bounds.iter().zip(their_bounds).all(|(a, b)| a.abs_diff(b) <= 2), "{name}: bounds {our_bounds:?} against {their_bounds:?}");
    }
}

#[test]
fn text_the_fonts_cannot_paint_as_written_is_painted_and_reported() {
    let fixtures = text_fixtures();
    for case in fixtures["adjusted"].as_array().expect("adjusted") {
        let name = case["name"].as_str().expect("name");
        let mut rasterizer = semio_s_artifact_stdio_semio_drawing_png_export::DrawingRasterizer::new(&text_drawing(&fixtures["canvas"], case)).expect(name);
        while rasterizer.step().expect(name) {}
        let painted = rasterizer.finish();
        let codes: Vec<&str> = painted.notices.iter().map(|notice| notice.code.0.as_str()).collect();
        let expected: Vec<&str> = case["png"].as_array().expect("codes").iter().map(|code| code.as_str().expect("code")).collect();
        assert_eq!(codes, expected, "{name}");
        assert!(painted.value.rgba8.chunks(4).any(|pixel| pixel[3] > 0), "{name}: nothing painted");
    }
}
