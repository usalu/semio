use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawLayer;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn ellipse_path(cx: f64, cy: f64, r: f64) -> Vec<PathSegment> {
    vec![
        PathSegment::MoveTo { to: SemioPoint2 { x: cx + r, y: cy } },
        PathSegment::ArcTo { rx: r, ry: r, x_rotation: 0.0, large_arc: true, sweep: true, to: SemioPoint2 { x: cx - r, y: cy } },
        PathSegment::ArcTo { rx: r, ry: r, x_rotation: 0.0, large_arc: true, sweep: true, to: SemioPoint2 { x: cx + r, y: cy } },
        PathSegment::Close,
    ]
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_drawing() -> SemioDrawingSnapshot {
    SemioDrawingSnapshot {
        layers: vec![DrawLayer {
            id: "0".into(),
            name: "0".into(),
            visible: true,
            root: DrawNode::Group {
                transform: SemioTransform::identity(),
                children: vec![
                    DrawNode::Path { segments: ellipse_path(2.0, 2.0, 1.0), style: None },
                    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 0.0, y: 0.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 5.0, y: 0.0 } }], style: None },
                    DrawNode::Text { metadata: None, value: "hi".into(), at: SemioPoint2 { x: 1.0, y: 1.0 }, style: None },
                ],
            },
        }],
        ..SemioDrawingSnapshot::default()
    }
}

/// 🧪️ Real round trip through dxf's own real ASCII writer/reader; a genuine circle round
/// trips EXACTLY (not flattened), a straight-line path becomes a real POLYLINE.
#[semio_framework_async_macros::async_test]
async fn real_text_round_trip_through_dxf_codec() {
    let drawing = sample_drawing();
    let dxf = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDxf::serialize(&drawing)).expect("serialize");
    assert_eq!(dxf.entities.len(), 3);
    assert!(matches!(dxf.entities[0], DxfEntity::Circle(DxfCircle { .. })));
    assert!(matches!(dxf.entities[1], DxfEntity::Polyline(DxfPolyline { .. })));
    assert!(matches!(dxf.entities[2], DxfEntity::Text(DxfText { .. })));

    let text = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&dxf);
    let reparsed = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(&text).expect("reparse real dxf text");
    match &reparsed.entities[0] {
        DxfEntity::Circle(DxfCircle { center, radius, .. }) => {
            assert!((center[0] - 2.0).abs() < 1e-6);
            assert!((radius - 1.0).abs() < 1e-6);
        }
        other => panic!("expected exact Circle, got {other:?}"),
    }
}

fn styled_square() -> SemioDrawingSnapshot {
    let rgba = |r, g, b| SemioRgba { r, g, b, a: 1.0 };
    let point = |x, y| SemioPoint2 { x, y };
    let segments = vec![PathSegment::MoveTo { to: point(0.0, 0.0) }, PathSegment::LineTo { to: point(4.0, 0.0) }, PathSegment::LineTo { to: point(4.0, 4.0) }, PathSegment::LineTo { to: point(0.0, 4.0) }, PathSegment::Close];
    let mut drawing = sample_drawing();
    drawing.styles = vec![DrawStyle { name: "square".into(), fill: Some(rgba(1.0, 0.0, 0.0)), stroke: Some(rgba(0.0, 0.0, 1.0)), stroke_width: Some(1.5), opacity: None, paint: None }];
    let DrawNode::Group { children, .. } = &mut drawing.layers[0].root else { panic!("group") };
    *children = vec![DrawNode::Path { segments, style: Some("square".into()) }];
    drawing
}

/// 🧪️ A styled polygon keeps its fill as a coloured `SOLID` and its stroke colour and width on the line.
#[semio_framework_async_macros::async_test]
async fn styled_paths_keep_colours_widths_and_fills() {
    let dxf = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDxf::serialize(&styled_square())).expect("serialize");
    let text = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&dxf);
    let reparsed = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(&text).expect("reparse real dxf text");
    let [DxfEntity::Solid(solid), DxfEntity::Polyline(line)] = reparsed.entities.as_slice() else { panic!("solid and line: {:?}", reparsed.entities) };
    assert_eq!(solid.points, [[0.0, 4.0, 0.0], [4.0, 4.0, 0.0], [0.0, 0.0, 0.0], [4.0, 0.0, 0.0]]);
    assert!(solid.unknown_group_codes.contains(&(62, DxfValue::Int { value: 1 })), "{:?}", solid.unknown_group_codes);
    for code in [(62, DxfValue::Int { value: 5 }), (40, DxfValue::Double { value: 1.5 }), (41, DxfValue::Double { value: 1.5 })] {
        assert!(line.unknown_group_codes.contains(&code), "{code:?} in {:?}", line.unknown_group_codes);
    }
}

#[test]
fn colour_indices_follow_the_autocad_table() {
    let index = |r, g, b, a| nearest_aci(SemioRgba { r, g, b, a });
    assert_eq!([index(1.0, 0.0, 0.0, 1.0), index(0.0, 0.0, 0.0, 1.0), index(0.0, 0.0, 1.0, 1.0), index(1.0, 63.0 / 255.0, 0.0, 1.0), index(0.0, 0.0, 0.0, 0.0)], [1, 7, 5, 20, 255]);
}

fn upright() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../../../../../🧫️fixtures/🔣️upright.json")).expect("fixture")
}

fn pair(value: &serde_json::Value) -> SemioPoint2 {
    SemioPoint2 { x: value[0].as_f64().expect("x"), y: value[1].as_f64().expect("y") }
}

fn near(a: SemioPoint2, b: SemioPoint2) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}

/// 🧫️ The fixture's `y`-down drawing: an L and a text near the top left, and a quarter arc.
fn upright_drawing(fixture: &serde_json::Value) -> SemioDrawingSnapshot {
    let outline = fixture["outline"].as_array().expect("outline");
    let mut segments: Vec<PathSegment> = outline.iter().enumerate().map(|(index, point)| if index == 0 { PathSegment::MoveTo { to: pair(point) } } else { PathSegment::LineTo { to: pair(point) } }).collect();
    segments.push(PathSegment::Close);
    let arc = &fixture["arc"];
    let radius = arc["radius"].as_f64().expect("radius");
    let turn = vec![PathSegment::MoveTo { to: pair(&arc["from"]) }, PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: false, sweep: arc["sweep"].as_bool().expect("sweep"), to: pair(&arc["to"]) }];
    let text = DrawNode::Text { metadata: None, value: fixture["text"]["value"].as_str().expect("value").into(), at: pair(&fixture["text"]["at"]), style: None };
    let mut drawing = SemioDrawingSnapshot::default();
    (drawing.canvas.width, drawing.canvas.height) = (pair(&fixture["canvas"]).x, pair(&fixture["canvas"]).y);
    drawing.layers = vec![DrawLayer { id: "0".into(), name: "0".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children: vec![DrawNode::Path { segments, style: None }, DrawNode::Path { segments: turn, style: None }, text] } }];
    drawing
}

/// 🧪️ The top of the page is the top of the file: every `y` is mirrored about the page height `$EXTMAX` records,
/// an arc stays on its side, and reading the file back gives the drawing again.
#[semio_framework_async_macros::async_test]
async fn the_top_of_the_page_is_the_top_of_the_file() {
    let fixture = upright();
    let (drawing, expected) = (upright_drawing(&fixture), &fixture["yUp"]);
    let dxf = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDxf::serialize(&drawing)).expect("serialize");
    let maximum = dxf.header_vars.iter().find(|var| var.name == "$EXTMAX").expect("extents");
    let top = pair(&expected["extentsMaximum"]);
    assert_eq!(maximum.value, DxfValue::Point { value: [top.x, top.y, 0.0] });
    let [DxfEntity::Polyline(outline), DxfEntity::Polyline(arc), DxfEntity::Text(text)] = dxf.entities.as_slice() else { panic!("outline, arc and text: {:?}", dxf.entities) };
    for (vertex, point) in outline.vertices.iter().zip(expected["outline"].as_array().expect("outline")) {
        assert!(near(SemioPoint2 { x: vertex.x, y: vertex.y }, pair(point)), "{vertex:?} {point}");
    }
    assert!(near(SemioPoint2 { x: text.position[0], y: text.position[1] }, pair(&expected["text"])));
    let centre = pair(&expected["arc"]["centre"]);
    let (first, last) = (arc.vertices.first().expect("first"), arc.vertices.last().expect("last"));
    assert!(near(SemioPoint2 { x: first.x, y: first.y }, pair(&expected["arc"]["from"])) && near(SemioPoint2 { x: last.x, y: last.y }, pair(&expected["arc"]["to"])));
    assert!(arc.vertices.iter().all(|at| ((at.x - centre.x).hypot(at.y - centre.y) - 10.0).abs() < 0.01 && at.x >= centre.x - 1e-9 && at.y >= centre.y - 1e-9), "{:?}", arc.vertices);
    let bytes = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document(&dxf).into_bytes();
    let back = semio_s_artifact_stdio_semio_drawing_import::decode_drawing(&bytes, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Dxf).expect("import").value;
    assert_eq!((back.canvas.width, back.canvas.height), (drawing.canvas.width, drawing.canvas.height));
    let DrawNode::Group { children, .. } = &back.layers[0].root else { panic!("group") };
    let DrawNode::Path { segments, .. } = &children[0] else { panic!("outline") };
    for (segment, point) in segments.iter().zip(fixture["outline"].as_array().expect("outline")) {
        let (PathSegment::MoveTo { to } | PathSegment::LineTo { to }) = segment else { panic!("{segment:?}") };
        assert!(near(*to, pair(point)));
    }
    let DrawNode::Text { at, .. } = &children[2] else { panic!("text") };
    assert!(near(*at, pair(&fixture["text"]["at"])));
}

/// 🧪️ Mirroring turns arcs, rotated axes and group rotations, and twice gives the drawing back.
#[test]
fn mirroring_is_its_own_inverse_and_keeps_group_geometry() {
    use semio_s_artifact_stdio_semio_drawing::schema::geometry::{drawing_extent, mirrored};
    let mut drawing = upright_drawing(&upright());
    let DrawNode::Group { children, .. } = &mut drawing.layers[0].root else { panic!("group") };
    let mut transform = SemioTransform::identity();
    (transform.translation.x, transform.translation.y, transform.rotation.z, transform.rotation.w) = (7.0, 3.0, 0.25f64.sin(), 0.25f64.cos());
    let inner = DrawNode::Group { transform, children: std::mem::take(children) };
    children.push(inner);
    let mut flipped = drawing.clone();
    flipped.layers[0].root = mirrored(&drawing.layers[0].root, 80.0);
    let ([left, top, right, bottom], [l, t, r, b]) = (drawing_extent(&drawing), drawing_extent(&flipped));
    assert!([l - left, r - right, t - (80.0 - bottom), b - (80.0 - top)].iter().all(|error| error.abs() < 1e-6), "{:?} {:?}", [left, top, right, bottom], [l, t, r, b]);
    assert_eq!(mirrored(&flipped.layers[0].root, 80.0), drawing.layers[0].root);
}
