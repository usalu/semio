use super::*;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_dxf() -> DxfSnapshot {
    DxfSnapshot {
        entities: vec![
            DxfEntity::Line(DxfLine { start: [0.0, 0.0, 0.0], end: [1.0, 0.0, 0.0], layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Circle(DxfCircle { center: [2.0, 2.0, 0.0], radius: 1.0, layer: "walls".into(), unknown_group_codes: vec![] }),
            DxfEntity::Other(DxfOther { kind: "3DFACE".into(), group_codes: vec![] }),
        ],
        ..DxfSnapshot::default()
    }
}

#[semio_framework_async_macros::async_test]
async fn buckets_entities_by_layer_and_drops_unmodeled() {
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioDrawingFromDxf::deserialize(&sample_dxf())).expect("deserialize");
    assert_eq!(drawing.layers.len(), 2);
    assert_eq!(drawing.layers[0].id, "0");
    assert_eq!(drawing.layers[1].id, "walls");
    match &drawing.layers[0].root {
        DrawNode::Group { children, .. } => {
            assert_eq!(children.len(), 1);
            assert!(matches!(children[0], DrawNode::Path { .. }));
        }
        other => panic!("expected Group, got {other:?}"),
    }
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

/// 🧪️ A foreign `y`-up file without extents lands upright: its bulge, arc and three-cornered solid keep their
/// shape and its top edge is at the top of a page that is not negative.
#[semio_framework_async_macros::async_test]
async fn a_y_up_file_lands_upright() {
    let fixture = upright();
    let expected = &fixture["yUp"];
    let outline = expected["outline"].as_array().expect("outline");
    let vertex = |point: &serde_json::Value, bulge| semio_s_artifact_stdio_dxf::schema::snapshot::DxfVertex { x: pair(point).x, y: pair(point).y, z: 0.0, bulge, unknown_group_codes: vec![] };
    let arc = &expected["arc"];
    let centre = pair(&arc["centre"]);
    let dxf = DxfSnapshot {
        entities: vec![
            DxfEntity::Polyline(DxfPolyline { vertices: outline.iter().map(|point| vertex(point, 0.0)).collect(), closed: true, layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Polyline(DxfPolyline { vertices: vec![vertex(&arc["from"], arc["bulge"].as_f64().expect("bulge")), vertex(&arc["to"], 0.0)], closed: false, layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Arc(DxfArc { center: [centre.x, centre.y, 0.0], radius: 10.0, start_angle: arc["startAngle"].as_f64().expect("start"), end_angle: arc["endAngle"].as_f64().expect("end"), layer: "0".into(), unknown_group_codes: vec![] }),
            DxfEntity::Solid(DxfSolid { points: [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 4.0, 0.0]], layer: "0".into(), unknown_group_codes: vec![] }),
        ],
        ..DxfSnapshot::default()
    };
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioDrawingFromDxf::deserialize(&dxf)).expect("deserialize");
    assert_eq!(drawing.canvas.height, 70.0, "the top of the content");
    let DrawNode::Group { children, .. } = &drawing.layers[0].root else { panic!("group") };
    let points: Vec<Vec<SemioPoint2>> = children.iter().map(|child| {
        let DrawNode::Path { segments, .. } = child else { panic!("path") };
        segments.iter().filter_map(|segment| match segment { PathSegment::MoveTo { to } | PathSegment::LineTo { to } | PathSegment::ArcTo { to, .. } => Some(*to), _ => None }).collect()
    }).collect();
    let down = |point: SemioPoint2| SemioPoint2 { x: point.x, y: 70.0 - point.y };
    assert!(points[0].iter().zip(outline).all(|(at, point)| near(*at, down(pair(point)))));
    assert_eq!(points[0][0].y, 0.0, "the top edge of the L");
    for index in [1, 2] {
        let DrawNode::Path { segments, .. } = &children[index] else { panic!("path") };
        let Some(PathSegment::ArcTo { rx, large_arc, sweep, .. }) = segments.get(1) else { panic!("arc: {segments:?}") };
        assert!((rx - 10.0).abs() < 1e-9 && !large_arc);
        let [first, last] = [points[index][0], points[index][1]];
        let turns_back = near(first, down(pair(&arc["from"])));
        assert_eq!(*sweep, turns_back, "the polyline runs clockwise in the file, the arc entity counterclockwise");
        assert!(near(if turns_back { last } else { first }, down(pair(&arc["to"]))));
    }
    assert_eq!(points[3].len(), 3);
}

/// 🧪️ Every entity of the R2000 codec fixture either draws or is counted as dropped.
#[semio_framework_async_macros::async_test]
async fn modern_entities_draw_and_drops_are_counted() {
    let document = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(include_str!("../../../../../../../../../../../../../../🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/🧪️tests/🧫️fixtures/🆕️modern-entities/⬅️before.dxf")).expect("parse");
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioDrawingFromDxf::deserialize(&document)).expect("deserialize");
    let DrawNode::Group { children, .. } = &drawing.layers.iter().find(|layer| layer.id == "walls").expect("walls").root else { panic!("group") };
    assert_eq!(children.len(), 7);
    let DrawNode::Group { children: lines, .. } = &children[3] else { panic!("mtext: {:?}", children[3]) };
    let values: Vec<&str> = lines.iter().filter_map(|line| match line { DrawNode::Text { value, .. } => Some(value.as_str()), _ => None }).collect();
    assert_eq!(values, ["Küche", "Fläche 1/2 °"]);
    assert_eq!(dxf_dropped_entities(&document), vec![("HATCH".to_string(), 1), ("POINT".to_string(), 1)]);
}
