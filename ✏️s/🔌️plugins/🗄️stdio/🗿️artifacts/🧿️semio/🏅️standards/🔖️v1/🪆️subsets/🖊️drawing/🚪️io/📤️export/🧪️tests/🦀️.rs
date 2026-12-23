use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;
use semio_s_artifact_stdio_dxf::schema::snapshot::{DxfEntity, DxfValue};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::io::refusal::DrawingRefusalCode;
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, DrawingSourceTextMetadata, DrawingSourceTextSize, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_import::{decode_drawing, decode_world_drawing};

const INPUT: &str = include_str!("../🧫️fixtures/input.svg");
const EXPECTED_SVG: &str = include_str!("../🧫️fixtures/expected.svg");
const EXPECTED_DXF: &str = include_str!("../🧫️fixtures/expected.dxf");

fn fixture_drawing() -> SemioDrawingSnapshot {
    decode_drawing(INPUT.as_bytes(), SemioDrawingFormat::Svg).expect("import").value
}

fn write(drawing: &SemioDrawingSnapshot, format: SemioDrawingFormat) -> Result<String, String> {
    crate::encode_drawing(drawing, format).map(|bytes| String::from_utf8(bytes).expect("utf-8"))
}

fn drawing(children: Vec<DrawNode>) -> SemioDrawingSnapshot {
    SemioDrawingSnapshot {
        canvas: DrawCanvas { width: 100.0, height: 80.0, background: None },
        styles: Vec::new(),
        layers: vec![DrawLayer { id: "0".into(), name: "0".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }],
        ..SemioDrawingSnapshot::default()
    }
}

fn text(value: &str, size: &str) -> DrawNode {
    DrawNode::Text { value: value.into(), at: SemioPoint2 { x: 5.0, y: 20.0 }, style: None, metadata: Some(DrawingSourceTextMetadata { family: None, size: Some(DrawingSourceTextSize::expression(size.into()).expect("size")), transform: None }) }
}

type Element = (String, Vec<(String, Vec<String>)>, String);

fn elements(svg: &str) -> Vec<Element> {
    let document = resvg::usvg::roxmltree::Document::parse(svg).expect("an independent XML reader accepts the SVG");
    document.descendants().filter(|node| node.is_element()).map(|node| {
        let mut attributes: Vec<_> = node.attributes().map(|a| (a.name().to_string(), a.value().split([' ', ',', '(', ')']).filter(|token| !token.is_empty()).map(str::to_string).collect())).collect();
        attributes.sort();
        let content = if node.has_tag_name("text") { node.descendants().filter(|child| child.is_text()).filter_map(|child| child.text()).collect() } else { String::new() };
        (node.tag_name().name().to_string(), attributes, content)
    }).collect()
}

fn entity_rows(dxf: &[DxfEntity]) -> Vec<(String, String, Vec<f64>)> {
    let codes = |codes: &[(i32, DxfValue)]| codes.iter().flat_map(|(code, value)| [f64::from(*code), match value { DxfValue::Double { value } => *value, DxfValue::Int { value } => *value as f64, _ => f64::NAN }]).collect::<Vec<_>>();
    dxf.iter().map(|entity| match entity {
        DxfEntity::Solid(s) => ("SOLID".into(), s.layer.clone(), [s.points.concat(), codes(&s.unknown_group_codes)].concat()),
        DxfEntity::Polyline(p) => (format!("POLYLINE {}", p.closed), p.layer.clone(), p.vertices.iter().flat_map(|v| [v.x, v.y, v.bulge]).chain(codes(&p.unknown_group_codes)).collect()),
        DxfEntity::Circle(c) => ("CIRCLE".into(), c.layer.clone(), [vec![c.center[0], c.center[1], c.radius], codes(&c.unknown_group_codes)].concat()),
        DxfEntity::Text(t) => (format!("TEXT {}", t.value), t.layer.clone(), [vec![t.position[0], t.position[1], t.height], codes(&t.unknown_group_codes)].concat()),
        other => panic!("unexpected entity {other:?}"),
    }).collect()
}

#[test]
fn the_svg_of_the_fixture_reads_as_the_reviewed_file() {
    assert_eq!(elements(&write(&fixture_drawing(), SemioDrawingFormat::Svg).expect("svg")), elements(EXPECTED_SVG));
}

#[test]
fn resvg_paints_the_fixture_with_its_translucent_fill_over_the_background() {
    let svg = write(&fixture_drawing(), SemioDrawingFormat::Svg).expect("svg");
    let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).expect("resvg accepts the SVG");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(100, 80).expect("pixmap");
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let pixel = pixmap.pixel(32, 16).expect("inside the triangle");
    assert_eq!((pixel.red(), pixel.alpha()), (255, 255));
    assert!(pixel.green().abs_diff(128) <= 1 && pixel.blue().abs_diff(128) <= 1, "{pixel:?}");
}

#[test]
fn the_dxf_of_the_fixture_is_the_reviewed_y_up_file() {
    let actual = parse_dxf_document(&write(&fixture_drawing(), SemioDrawingFormat::Dxf).expect("dxf")).expect("dxf");
    let expected = parse_dxf_document(EXPECTED_DXF).expect("golden dxf");
    let (actual_rows, expected_rows) = (entity_rows(&actual.entities), entity_rows(&expected.entities));
    assert_eq!(actual_rows.len(), expected_rows.len(), "{actual_rows:?}");
    for (a, e) in actual_rows.iter().zip(&expected_rows) {
        assert_eq!((&a.0, &a.1, a.2.len()), (&e.0, &e.1, e.2.len()), "{a:?}");
        assert!(a.2.iter().zip(&e.2).all(|(a, e)| (a - e).abs() < 1e-9), "{a:?} != {e:?}");
    }
    assert_eq!(actual.header_vars, expected.header_vars);
}

#[test]
fn a_counter_sweep_arc_bulges_to_the_other_side() {
    let arc = |sweep| DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 30.0, y: 50.0 } }, PathSegment::ArcTo { rx: 10.0, ry: 10.0, x_rotation: 0.0, large_arc: false, sweep, to: SemioPoint2 { x: 50.0, y: 50.0 } }], style: None };
    let dxf = parse_dxf_document(&write(&drawing(vec![arc(false)]), SemioDrawingFormat::Dxf).expect("dxf")).expect("dxf");
    let DxfEntity::Polyline(polyline) = &dxf.entities[0] else { panic!("{:?}", dxf.entities) };
    assert!((polyline.vertices[0].bulge - 1.0).abs() < 1e-9);
}

#[test]
fn an_ellipse_is_sampled_on_the_ellipse_not_collapsed_to_its_axis() {
    let half = |to| PathSegment::ArcTo { rx: 20.0, ry: 10.0, x_rotation: 0.0, large_arc: true, sweep: true, to: SemioPoint2 { x: to, y: 60.0 } };
    let node = DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 90.0, y: 60.0 } }, half(50.0), half(90.0), PathSegment::Close], style: None };
    let dxf = parse_dxf_document(&write(&drawing(vec![node]), SemioDrawingFormat::Dxf).expect("dxf")).expect("dxf");
    let DxfEntity::Polyline(polyline) = &dxf.entities[0] else { panic!("{:?}", dxf.entities) };
    assert!(polyline.closed && polyline.vertices.len() >= 64);
    assert!(polyline.vertices.iter().all(|v| (((v.x - 70.0) / 20.0).powi(2) + ((v.y - 20.0) / 10.0).powi(2) - 1.0).abs() < 1e-3));
    assert!(polyline.vertices.iter().any(|v| (v.y - 30.0).abs() < 1e-6) && polyline.vertices.iter().any(|v| (v.y - 10.0).abs() < 1e-6));
}

#[test]
fn every_text_line_becomes_one_sized_text_entity_and_one_tspan() {
    let multiline = drawing(vec![text("a  b\n\nc %%d", "12px")]);
    let dxf = parse_dxf_document(&write(&multiline, SemioDrawingFormat::Dxf).expect("dxf")).expect("the group code stream stays intact");
    let lines: Vec<_> = dxf.entities.iter().map(|entity| match entity { DxfEntity::Text(t) => (t.value.clone(), t.height, t.position[1]), other => panic!("{other:?}") }).collect();
    assert_eq!(lines.iter().map(|line| line.0.as_str()).collect::<Vec<_>>(), ["a  b", "c %%%%%%d"]);
    assert!(lines.iter().all(|line| (line.1 - 12.0).abs() < 1e-9));
    assert!((lines[0].2 - 60.0).abs() < 1e-9 && (lines[1].2 - (60.0 - 2.0 * 14.4)).abs() < 1e-9);
    let svg = write(&multiline, SemioDrawingFormat::Svg).expect("svg");
    let document = resvg::usvg::roxmltree::Document::parse(&svg).expect("xml");
    let offsets: Vec<_> = document.descendants().filter(|node| node.has_tag_name("tspan")).map(|node| node.attribute("dy")).collect();
    assert_eq!(offsets, [None, None, Some("2.4em")]);
}

#[test]
fn only_a_number_that_is_not_finite_is_refused_and_every_other_fault_is_adjusted() {
    let line = |x| DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 0.0, y: 0.0 } }, PathSegment::LineTo { to: SemioPoint2 { x, y: 0.0 } }], style: None };
    let adjusted = |drawing: &SemioDrawingSnapshot, format, code: &str| {
        let file = crate::encode_drawing_reporting(drawing, format).expect("a file");
        assert!(file.notices.iter().any(|notice| notice.code.0 == code), "{code}: {:?}", file.notices);
    };
    for format in [SemioDrawingFormat::Svg, SemioDrawingFormat::Dxf] {
        let error = write(&drawing(vec![line(f64::NAN)]), format).expect_err("refusal");
        let key = DrawingRefusalCode::NotFinite.key();
        assert!(error.contains(&format!("[{key}]")) && error.contains("en: ") && error.contains("de: "), "{error}");
        adjusted(&drawing(vec![text("a\u{1}b", "12")]), format, "export.characterReplaced");
        let mut tinted = drawing(vec![line(1.0)]);
        tinted.styles.push(DrawStyle { name: "bad".into(), fill: Some(SemioRgba { r: 2.0, g: 0.0, b: 0.0, a: 1.0 }), ..DrawStyle::default() });
        adjusted(&tinted, format, "export.colourClamped");
    }
    adjusted(&drawing(vec![text("a", "2em")]), SemioDrawingFormat::Dxf, "export.textSizeDefaulted");
    adjusted(&SemioDrawingSnapshot::default(), SemioDrawingFormat::Svg, "export.canvasOmitted");
}

fn dwg_anchors(bytes: &[u8]) -> (Vec<[f64; 2]>, [f64; 2], [f64; 2]) {
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::circle_normal_form;
    let world = decode_world_drawing(bytes, SemioDrawingFormat::Dwg).expect("dwg");
    let (mut triangle, mut circle, mut text) = (Vec::new(), [f64::NAN; 2], [f64::NAN; 2]);
    for layer in &world.layers {
        let DrawNode::Group { children, .. } = &layer.root else { panic!("layer group") };
        for child in children {
            match child {
                DrawNode::Path { segments, .. } => match circle_normal_form(segments) {
                    Some((centre, _)) => circle = centre,
                    None if triangle.is_empty() => triangle = segments.iter().filter_map(|segment| match segment { PathSegment::MoveTo { to } | PathSegment::LineTo { to } => Some([to.x, to.y]), _ => None }).collect(),
                    None => {}
                },
                DrawNode::Text { at, .. } => text = [at.x, at.y],
                _ => {}
            }
        }
    }
    (triangle, circle, text)
}

#[test]
fn the_dwg_of_the_fixture_has_the_axis_of_the_reviewed_dxf() {
    let bytes = crate::encode_drawing(&fixture_drawing(), SemioDrawingFormat::Dwg).expect("dwg");
    let (triangle, circle, text) = dwg_anchors(&bytes);
    assert_eq!(&triangle[..3], [[10.0, 70.0], [40.0, 70.0], [40.0, 50.0]]);
    assert_eq!((circle, text), ([70.0, 60.0], [20.0, 10.0]));
    let back = decode_drawing(&bytes, SemioDrawingFormat::Dwg).expect("page import").value;
    assert!(back.canvas.height > 0.0);
}

#[test]
fn a_world_drawing_keeps_its_y_up_coordinates_in_dxf_and_dwg_and_back() {
    let line = DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 7.5, y: -33.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 8.5, y: 47.0 } }], style: None };
    let world = drawing(vec![line.clone()]);
    for format in [SemioDrawingFormat::Dxf, SemioDrawingFormat::Dwg] {
        let bytes = crate::encode_world_drawing(&world, format).expect("world export");
        let back = decode_world_drawing(&bytes, format).expect("world import");
        let DrawNode::Group { children, .. } = &back.layers[0].root else { panic!("layer group") };
        let DrawNode::Path { segments, .. } = &children[0] else { panic!("path") };
        assert_eq!(&segments[..], [PathSegment::MoveTo { to: SemioPoint2 { x: 7.5, y: -33.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 8.5, y: 47.0 } }]);
    }
    let dxf = parse_dxf_document(&String::from_utf8(crate::encode_world_drawing(&world, SemioDrawingFormat::Dxf).expect("dxf")).expect("utf-8")).expect("dxf");
    let DxfEntity::Polyline(polyline) = &dxf.entities[0] else { panic!("{:?}", dxf.entities) };
    assert_eq!(polyline.vertices.iter().map(|v| v.y).collect::<Vec<_>>(), [-33.0, 47.0]);
    assert!(crate::encode_world_drawing(&world, SemioDrawingFormat::Svg).is_err());
}

#[test]
fn a_stroked_circle_comes_back_as_a_circle_from_dxf_and_dwg() {
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::circle_normal_form;
    let half = |to| PathSegment::ArcTo { rx: 8.0, ry: 8.0, x_rotation: 0.0, large_arc: true, sweep: true, to: SemioPoint2 { x: to, y: 20.0 } };
    let node = DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 78.0, y: 20.0 } }, half(62.0), half(78.0), PathSegment::Close], style: Some("ink".into()) };
    let mut stroked = drawing(vec![node]);
    stroked.styles.push(DrawStyle { name: "ink".into(), stroke: Some(SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }), stroke_width: Some(2.0), ..DrawStyle::default() });
    for format in [SemioDrawingFormat::Dxf, SemioDrawingFormat::Dwg] {
        let bytes = crate::encode_world_drawing(&stroked, format).expect("export");
        let back = decode_world_drawing(&bytes, format).expect("import");
        let DrawNode::Group { children, .. } = &back.layers[0].root else { panic!("layer group") };
        let DrawNode::Path { segments, .. } = &children[0] else { panic!("path") };
        let (centre, radius) = circle_normal_form(segments).expect("still a circle");
        assert!((centre[0] - 70.0).abs() < 1e-9 && (centre[1] - 20.0).abs() < 1e-9 && (radius - 8.0).abs() < 1e-9, "{centre:?} {radius}");
    }
}

#[test]
fn a_filled_quadrilateral_survives_the_solid_corner_order() {
    let corners = [[10.0, 10.0], [40.0, 10.0], [40.0, 30.0], [10.0, 30.0]].map(|[x, y]| SemioPoint2 { x, y });
    let segments = vec![PathSegment::MoveTo { to: corners[0] }, PathSegment::LineTo { to: corners[1] }, PathSegment::LineTo { to: corners[2] }, PathSegment::LineTo { to: corners[3] }, PathSegment::Close];
    let mut filled = drawing(vec![DrawNode::Path { segments: segments.clone(), style: Some("ink".into()) }]);
    filled.styles.push(DrawStyle { name: "ink".into(), fill: Some(SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }), ..DrawStyle::default() });
    let back = decode_drawing(&crate::encode_drawing(&filled, SemioDrawingFormat::Dxf).expect("dxf"), SemioDrawingFormat::Dxf).expect("import").value;
    let DrawNode::Group { children, .. } = &back.layers[0].root else { panic!("layer group") };
    let DrawNode::Path { segments: round_tripped, .. } = &children[0] else { panic!("path") };
    assert_eq!(round_tripped, &segments);
}

const PAINT: &str = include_str!("../🧫️fixtures/🖌️paint/🔣️.json");

fn paint_fixture() -> serde_json::Value {
    serde_json::from_str(PAINT).expect("paint fixture")
}

fn paint_drawing(case: &serde_json::Value) -> SemioDrawingSnapshot {
    let parsed = semio_framework_pack_json::parse(&case["drawing"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("drawing json");
    <SemioDrawingSnapshot as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).expect("drawing")
}

/// 🎯️ Every sample of a case against a straight-alpha RGBA8 picture of its canvas over white.
fn check_samples(case: &serde_json::Value, width: u32, rgba: &[u8], painter: &str) {
    for sample in case["samples"].as_array().expect("samples") {
        let at = |index: usize| sample["at"][index].as_u64().expect("coordinate") as usize;
        let pixel = &rgba[(at(1) * width as usize + at(0)) * 4..][..4];
        let alpha = f64::from(pixel[3]) / 255.0;
        for channel in 0..3 {
            let seen = f64::from(pixel[channel]) * alpha + 255.0 * (1.0 - alpha);
            let expected = sample["rgb"][channel].as_f64().expect("channel");
            assert!((seen - expected).abs() <= 8.0, "{painter} {} at {:?}: {pixel:?} against {}", case["name"], sample["at"], sample["rgb"]);
        }
    }
}

#[test]
fn the_png_painter_and_resvg_on_the_svg_leaf_agree_with_the_paint_fixture() {
    for case in paint_fixture()["cases"].as_array().expect("cases") {
        let drawing = paint_drawing(case);
        let raster = semio_s_artifact_stdio_semio_drawing_png_export::rasterize_drawing(&drawing).expect("raster");
        check_samples(case, raster.width, &raster.rgba8, "png");
        let svg = write(&drawing, SemioDrawingFormat::Svg).expect("svg");
        let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).expect("resvg accepts the SVG");
        let mut pixmap = resvg::tiny_skia::Pixmap::new(raster.width, raster.height).expect("pixmap");
        resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
        let straight: Vec<u8> = pixmap.pixels().iter().flat_map(|pixel| {
            let colour = pixel.demultiply();
            [colour.red(), colour.green(), colour.blue(), colour.alpha()]
        }).collect();
        check_samples(case, raster.width, &straight, "resvg");
    }
}

#[test]
fn every_format_reports_the_adjustments_the_paint_fixture_names() {
    for case in paint_fixture()["cases"].as_array().expect("cases") {
        let drawing = paint_drawing(case);
        for (name, format) in [("svg", SemioDrawingFormat::Svg), ("png", SemioDrawingFormat::Png), ("dxf", SemioDrawingFormat::Dxf), ("dwg", SemioDrawingFormat::Dwg)] {
            let file = crate::encode_drawing_reporting(&drawing, format).expect(name);
            let mut codes: Vec<&str> = file.notices.iter().map(|notice| notice.code.0.as_str()).collect();
            codes.sort_unstable();
            let expected: Vec<&str> = case["notices"][name].as_array().expect("notices").iter().map(|code| code.as_str().expect("code")).collect();
            assert_eq!(codes, expected, "{name} {}", case["name"]);
        }
    }
}

#[test]
fn a_filled_shape_without_outline_survives_a_dwg_round_trip() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🟥️faces/🔣️.json")).expect("faces fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let number = |value: &serde_json::Value| value.as_f64().expect("number");
        let [r, g, b] = [0, 1, 2].map(|channel| number(&case["fill"][channel]) as f32);
        let fill = Some(SemioRgba { r, g, b, a: 1.0 });
        let mut segments: Vec<PathSegment> = case["corners"].as_array().expect("corners").iter().enumerate().map(|(index, corner)| {
            let to = SemioPoint2 { x: number(&corner[0]), y: number(&corner[1]) };
            if index == 0 { PathSegment::MoveTo { to } } else { PathSegment::LineTo { to } }
        }).collect();
        segments.push(PathSegment::Close);
        let mut filled = drawing(vec![DrawNode::Path { segments: segments.clone(), style: Some("ink".into()) }]);
        filled.styles.push(DrawStyle { name: "ink".into(), fill, ..DrawStyle::default() });
        let bytes = crate::encode_world_drawing(&filled, SemioDrawingFormat::Dwg).expect("dwg");
        let back = decode_world_drawing(&bytes, SemioDrawingFormat::Dwg).expect("import");
        let DrawNode::Group { children, .. } = &back.layers[0].root else { panic!("layer group") };
        let [DrawNode::Path { segments: read, style: Some(style) }] = children.as_slice() else { panic!("{}: {children:?}", case["name"]) };
        assert_eq!(read, &segments, "{}", case["name"]);
        assert_eq!(Some(style.as_str()), case["style"].as_str(), "{}", case["name"]);
        assert_eq!(back.styles.iter().find(|held| &held.name == style).and_then(|held| held.fill), fill, "{}", case["name"]);
    }
}
