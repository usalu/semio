use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing_import::deserializers::artifacts::dwg::v_ac1024::any::SemioDrawingFromDwg;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawLayer;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;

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
                    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 0.0, y: 0.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 5.0, y: 0.0 } }], style: None },
                    DrawNode::Text { metadata: None, value: "hi".into(), at: SemioPoint2 { x: 1.0, y: 1.0 }, style: None },
                ],
            },
        }],
        ..SemioDrawingSnapshot::default()
    }
}

#[semio_framework_async_macros::async_test]
async fn real_round_trip_through_relocated_dwg_codec() {
    let drawing = sample_drawing();
    let dwg = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDwg::serialize(&drawing)).expect("serialize");
    assert_eq!(dwg.version, "AC1024");
    let round_tripped = ::semio_framework_async::poll::resolve_ready(SemioDrawingFromDwg::deserialize(&dwg)).expect("deserialize");
    assert_eq!(round_tripped.layers.len(), 1);
    match &round_tripped.layers[0].root {
        DrawNode::Group { children, .. } => {
            assert_eq!(children.len(), 2);
            assert!(matches!(children[0], DrawNode::Path { .. }));
            assert!(matches!(children[1], DrawNode::Text { .. }));
        }
        other => panic!("expected Group, got {other:?}"),
    }
}

/// 🧪️ A stroked style gives its polyline an AutoCAD colour index and a constant width the writer accepts.
#[semio_framework_async_macros::async_test]
async fn styled_paths_keep_colour_and_width() {
    let mut drawing = sample_drawing();
    drawing.styles = vec![DrawStyle { name: "line".into(), fill: None, stroke: Some(SemioRgba { r: 0.0, g: 0.0, b: 1.0, a: 1.0 }), stroke_width: Some(1.5), opacity: None, paint: None }];
    let DrawNode::Group { children, .. } = &mut drawing.layers[0].root else { panic!("group") };
    let DrawNode::Path { style, .. } = &mut children[0] else { panic!("path") };
    *style = Some("line".into());
    let dwg = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDwg::serialize(&drawing)).expect("serialize");
    let line = dwg.drawing.objects.iter().find_map(|object| match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Entity(DwgEntityBody::LwPolyline(polyline))) => Some(polyline),
        _ => None,
    });
    let line = line.expect("polyline");
    assert_eq!((line.constant_width, line.common.color.index), (Some(1.5), 5));
    assert!(!semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_r2004_snapshot(&dwg).expect("encode").is_empty());
}

/// 🧪️ A fill without a line becomes a face of the fill colour with invisible edges and no polyline.
#[semio_framework_async_macros::async_test]
async fn filled_quadrilaterals_become_hidden_edge_faces() {
    let point = |x, y| SemioPoint2 { x, y };
    let mut drawing = sample_drawing();
    drawing.styles = vec![DrawStyle { name: "area".into(), fill: Some(SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }), stroke: Some(SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }), stroke_width: None, opacity: None, paint: None }];
    let DrawNode::Group { children, .. } = &mut drawing.layers[0].root else { panic!("group") };
    let segments = vec![PathSegment::MoveTo { to: point(0.0, 0.0) }, PathSegment::LineTo { to: point(4.0, 0.0) }, PathSegment::LineTo { to: point(4.0, 4.0) }, PathSegment::LineTo { to: point(0.0, 4.0) }, PathSegment::Close];
    *children = vec![DrawNode::Path { segments, style: Some("area".into()) }];
    let dwg = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDwg::serialize(&drawing)).expect("serialize");
    let entities: Vec<_> = dwg.drawing.objects.iter().filter_map(|object| match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Entity(entity)) => Some(entity),
        _ => None,
    }).filter(|entity| matches!(entity, DwgEntityBody::Face3d(_) | DwgEntityBody::LwPolyline(_))).collect();
    let [DwgEntityBody::Face3d(face)] = entities.as_slice() else { panic!("one face: {entities:?}") };
    assert_eq!((face.invisible_edges, face.common.color.index), (15, 1));
    assert_eq!(face.corners, [0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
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

/// 🧪️ The DWG holds the drawing `y`-up: extents in the header, mirrored vertices, a clockwise (negative) bulge for
/// the arc, and reading the encoded file back gives the drawing again.
#[semio_framework_async_macros::async_test]
async fn the_top_of_the_page_is_the_top_of_the_file() {
    let fixture = upright();
    let (drawing, expected) = (upright_drawing(&fixture), &fixture["yUp"]);
    let dwg = ::semio_framework_async::poll::resolve_ready(SemioDrawingToDwg::serialize(&drawing)).expect("serialize");
    let top = pair(&expected["extentsMaximum"]);
    assert_eq!(dwg.header.model_space.extents_maximum, [top.x, top.y, 0.0]);
    let lines: Vec<_> = dwg.drawing.objects.iter().filter_map(|object| match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Entity(DwgEntityBody::LwPolyline(line))) => Some(line),
        _ => None,
    }).collect();
    for (vertex, point) in lines[0].vertices.iter().zip(expected["outline"].as_array().expect("outline")) {
        assert!(near(SemioPoint2 { x: vertex.point[0], y: vertex.point[1] }, pair(point)), "{vertex:?} {point}");
    }
    let bulge = expected["arc"]["bulge"].as_f64().expect("bulge");
    assert!((lines[1].vertices[0].bulge - bulge).abs() < 1e-9, "{:?}", lines[1].vertices);
    let bytes = semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_r2004_snapshot(&dwg).expect("encode");
    let back = semio_s_artifact_stdio_semio_drawing_import::decode_drawing(&bytes, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Dwg).expect("import").value;
    assert_eq!((back.canvas.width, back.canvas.height), (drawing.canvas.width, drawing.canvas.height));
    let DrawNode::Group { children, .. } = &back.layers[0].root else { panic!("group") };
    let ends: Vec<SemioPoint2> = children.iter().filter_map(|child| match child {
        DrawNode::Path { segments, .. } => segments.iter().find_map(|segment| match segment { PathSegment::ArcTo { sweep, to, .. } => sweep.then_some(*to), _ => None }),
        _ => None,
    }).collect();
    assert!(ends.iter().any(|end| near(*end, pair(&fixture["arc"]["to"]))), "the arc turns the same way again: {children:?}");
}
