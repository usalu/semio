//! 🔬️ Laws and fixtures of the display scene; three.js measures (`📏️measures.json`) are the third-party oracle.

use std::collections::BTreeSet;

use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::*;
use serde_json::Value;

use super::*;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture JSON")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn id(value: &Value) -> u64 {
    value.as_u64().expect("handle")
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn point(value: &Value) -> Vec<f64> {
    let mut point: Vec<f64> = list(value).iter().map(number).collect();
    point.resize(3, 0.0);
    point
}

fn z() -> Vec<f64> {
    vec![0.0, 0.0, 1.0]
}

fn object(handle: u64, owner: Option<u64>, body: DwgLogicalObjectBody) -> DwgLogicalObject {
    DwgLogicalObject { handle, owner_handle: owner, body: Some(body), ..Default::default() }
}

fn record(handle: u64, body: DwgTableRecordBody) -> DwgLogicalObject {
    object(handle, None, DwgLogicalObjectBody::TableRecord(body))
}

fn entity(handle: u64, owner: Option<u64>, body: DwgEntityBody) -> DwgLogicalObject {
    object(handle, owner, DwgLogicalObjectBody::Entity(body))
}

fn common_of(source: &Value) -> DwgEntityCommon {
    let color = match &source["color"] {
        Value::String(name) if name == "byBlock" => DwgEntityColor { kind: DwgEntityColorKind::ByBlock, ..Default::default() },
        Value::Number(index) => DwgEntityColor { kind: DwgEntityColorKind::Index, index: index.as_u64().unwrap_or_default() as u16, ..Default::default() },
        Value::Object(map) => DwgEntityColor { kind: DwgEntityColorKind::TrueColor, rgb: map["rgb"].as_u64().unwrap_or_default() as u32, ..Default::default() },
        _ => DwgEntityColor { kind: DwgEntityColorKind::ByLayer, index: 256, ..Default::default() },
    };
    DwgEntityCommon {
        mode: if source["owner"].is_u64() { DwgEntityMode::ExplicitOwner } else { DwgEntityMode::ModelSpace },
        color,
        linetype_scale: source["linetypeScale"].as_f64().unwrap_or(1.0),
        linetype: if source["linetype"] == "continuous" { DwgEntityReferenceMode::Continuous } else { DwgEntityReferenceMode::ByLayer },
        lineweight: match &source["lineweight"] {
            Value::String(_) => 30,
            value => value.as_u64().map_or(29, |code| code as u8),
        },
        layer_handle: source["layer"].as_u64().unwrap_or(10),
        ..Default::default()
    }
}

fn entity_of(source: &Value) -> DwgLogicalObject {
    let common = common_of(source);
    let body = match source["type"].as_str().expect("type") {
        "line" => DwgEntityBody::Line(DwgLineEntity { common, start: point(&source["from"]), end: point(&source["to"]), thickness: 0.0, extrusion: z() }),
        "circle" => DwgEntityBody::Circle(DwgCircleEntity { common, center: point(&source["center"]), radius: number(&source["radius"]), thickness: 0.0, extrusion: z() }),
        "arc" => DwgEntityBody::Arc(DwgArcEntity { common, center: point(&source["center"]), radius: number(&source["radius"]), thickness: 0.0, extrusion: z(), start_angle: number(&source["start"]), end_angle: number(&source["end"]) }),
        "ellipse" => DwgEntityBody::Ellipse(DwgEllipseEntity { common, center: point(&source["center"]), major_axis: point(&source["major"]), extrusion: z(), axis_ratio: number(&source["ratio"]), start_parameter: 0.0, end_parameter: std::f64::consts::TAU }),
        "lwpolyline" => DwgEntityBody::LwPolyline(DwgLwPolylineEntity {
            common,
            closed: source["closed"] == true,
            extrusion: z(),
            vertices: list(&source["vertices"]).iter().enumerate().map(|(i, vertex)| DwgLwPolylineVertex { point: point(vertex)[..2].to_vec(), bulge: source["bulges"][i].as_f64().unwrap_or_default(), ..Default::default() }).collect(),
            ..Default::default()
        }),
        "spline" => DwgEntityBody::Spline(DwgSplineEntity {
            common,
            degree: source["degree"].as_u64().unwrap_or(3) as u32,
            rational: false,
            closed: false,
            periodic: false,
            knot_tolerance: 0.0,
            control_tolerance: 0.0,
            knots: list(&source["knots"]).iter().map(number).collect(),
            control_points: list(&source["controls"]).iter().flat_map(point).collect(),
            weights: Vec::new(),
        }),
        "insert" => DwgEntityBody::Insert(DwgInsertEntity {
            common,
            insertion: point(&source["at"]),
            scale: source["scale"].as_array().map_or(vec![1.0; 3], |scale| vec![number(&scale[0]), number(&scale[1]), 1.0]),
            rotation: source["rotation"].as_f64().unwrap_or_default(),
            extrusion: z(),
            block_header_handle: id(&source["block"]),
            attribute_handles: Vec::new(),
            sequence_end_handle: None,
        }),
        other => panic!("unknown fixture entity {other}"),
    };
    entity(id(&source["handle"]), source["owner"].as_u64(), body)
}

fn drawing_of(section: &Value) -> DwgLogicalDrawing {
    let mut objects = Vec::new();
    for layer in list(&section["layers"]) {
        objects.push(record(
            id(&layer["handle"]),
            DwgTableRecordBody::Layer(DwgLayerTableRecord {
                common: DwgTableRecordCommon { name: layer["name"].as_str().unwrap_or_default().into(), ..Default::default() },
                off: layer["off"] == true,
                frozen: layer["frozen"] == true,
                locked: layer["locked"] == true,
                plottable: layer["plottable"] != false,
                lineweight: layer["lineweight"].as_u64().map_or(31, |code| code as u8),
                color: DwgComplexColor { index: layer["color"].as_u64().unwrap_or(7) as u16, value: DwgComplexColorValue::ByAci { index: layer["color"].as_u64().unwrap_or(7) as u16 }, name: None, book_name: None },
                linetype_handle: layer["linetype"].as_u64(),
                ..Default::default()
            }),
        ));
    }
    for linetype in list(&section["linetypes"]) {
        objects.push(record(id(&linetype["handle"]), DwgTableRecordBody::Linetype(DwgLinetypeTableRecord { dashes: list(&linetype["dashes"]).iter().map(|dash| DwgLinetypeDash { length: number(dash), ..Default::default() }).collect(), ..Default::default() })));
    }
    for block in list(&section["blocks"]) {
        let base = point(&block["base"]);
        objects.push(record(
            id(&block["handle"]),
            DwgTableRecordBody::BlockHeader(DwgBlockHeaderTableRecord {
                common: DwgTableRecordCommon { name: block["name"].as_str().unwrap_or_default().into(), ..Default::default() },
                owned_entity_handles: list(&block["entities"]).iter().map(id).collect(),
                base_point: [base[0], base[1], base[2]],
                ..Default::default()
            }),
        ));
    }
    objects.extend(list(&section["entities"]).iter().map(entity_of));
    DwgLogicalDrawing { objects, ..Default::default() }
}

fn header_of(section: &Value) -> DwgHeaderVariables {
    let mut header = DwgHeaderVariables::default();
    header.scalars.linetype_scale = section["linetypeScale"].as_f64().unwrap_or(1.0);
    header
}

fn build(drawing: &DwgLogicalDrawing) -> DwgScene {
    DwgScene::build(drawing, &DwgHeaderVariables::default(), DwgSpace::Model)
}

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

fn set(handles: impl IntoIterator<Item = u64>) -> BTreeSet<u64> {
    handles.into_iter().collect()
}

const MEASURES: &str = include_str!("../🧫️fixtures/📏️measures.json");

fn measures() -> Value {
    serde_json::from_str(MEASURES).expect("measures JSON")
}

#[test]
fn measures_and_bounds_agree_with_three() {
    let scene = build(&drawing_of(&fixture()["geometry"]));
    for expected in list(&measures()["entities"]) {
        let handle = id(&expected["handle"]);
        let length = number(&expected["length"]);
        let ours = scene.length(handle).expect("length");
        assert!(close(ours, length, 2e-4 * length.max(1.0)), "length of {handle}: {ours} vs {length}");
        let bounds = scene.bounds_of(&[handle]).expect("bounds");
        for (ours, theirs) in bounds.into_iter().zip(list(&expected["bounds"])) {
            assert!(close(ours, number(theirs), 2e-3), "bounds of {handle}: {ours} vs {theirs}");
        }
        match (scene.area(handle), expected["area"].as_f64()) {
            (Some(ours), Some(theirs)) => assert!(close(ours, theirs, 2e-4 * theirs), "area of {handle}: {ours} vs {theirs}"),
            (ours, theirs) => assert_eq!(ours.is_some(), theirs.is_some(), "closedness of {handle}"),
        }
    }
}

#[test]
fn picks_and_regions_agree_with_three() {
    let scene = build(&drawing_of(&fixture()["geometry"]));
    let measures = measures();
    for case in list(&measures["nearest"]) {
        let at = point(&case["point"]);
        assert_eq!(scene.pick([at[0], at[1]], 0.3), case["handle"].as_u64(), "{case}");
    }
    assert!(list(&measures["nearest"]).len() > 50);
    for case in list(&measures["regions"]) {
        let rect: Vec<f64> = list(&case["rect"]).iter().map(number).collect();
        let rect = [rect[0], rect[1], rect[2], rect[3]];
        for (crossing, name) in [(false, "window"), (true, "crossing")] {
            assert_eq!(set(scene.region(rect, crossing)), set(list(&case[name]).iter().map(id)), "{name} {rect:?}");
        }
    }
}

#[test]
fn queries_follow_the_fixture() {
    let fixture = fixture();
    let scene = build(&drawing_of(&fixture["geometry"]));
    for case in list(&fixture["queries"]["pick"]) {
        let at = point(&case["point"]);
        assert_eq!(scene.pick([at[0], at[1]], number(&case["tolerance"])), case["handle"].as_u64(), "{case}");
    }
    for case in list(&fixture["queries"]["region"]) {
        let rect: Vec<f64> = list(&case["rect"]).iter().map(number).collect();
        let found = scene.region([rect[0], rect[1], rect[2], rect[3]], case["crossing"] == true);
        assert_eq!(set(found), set(list(&case["handles"]).iter().map(id)), "{case}");
    }
    for case in list(&fixture["queries"]["snap"]) {
        let (at, expected) = (point(&case["point"]), point(&case["at"]));
        let mut kinds = DwgSnapKinds { grid: case["grid"].as_f64(), ..Default::default() };
        for kind in list(&case["kinds"]) {
            match kind.as_str().expect("kind") {
                "endpoint" => kinds.endpoint = true,
                "midpoint" => kinds.midpoint = true,
                "nearest" => kinds.nearest = true,
                "center" => kinds.center = true,
                "quadrant" => kinds.quadrant = true,
                "perpendicular" => kinds.perpendicular = true,
                "tangent" => kinds.tangent = true,
                other => panic!("unknown kind {other}"),
            }
        }
        let from = case["from"].is_array().then(|| point(&case["from"])).map(|from| [from[0], from[1]]);
        let snap = scene.snap([at[0], at[1]], number(&case["tolerance"]), kinds, from).unwrap_or_else(|| panic!("no snap for {case}"));
        assert_eq!(format!("{:?}", snap.kind).to_lowercase(), case["kind"].as_str().expect("kind"), "{case}");
        assert!(close(snap.point[0], expected[0], 1e-6) && close(snap.point[1], expected[1], 1e-6), "{case}: {:?}", snap.point);
    }
}

#[test]
fn intersections_snap_onto_both_curves() {
    let section = serde_json::json!({ "layers": [], "blocks": [{ "handle": 1, "name": "*Model_Space", "entities": [100, 101, 102] }], "entities": [
        { "handle": 100, "type": "line", "from": [0, 0], "to": [10, 10] },
        { "handle": 101, "type": "circle", "center": [5, 5], "radius": 2 },
        { "handle": 102, "type": "ellipse", "center": [5, 5], "major": [4, 0], "ratio": 0.25 }
    ] });
    let scene = build(&drawing_of(&section));
    let kinds = DwgSnapKinds { intersection: true, ..Default::default() };
    let line_circle = 5.0 + std::f64::consts::SQRT_2;
    let snap = scene.snap([line_circle + 0.05, line_circle], 0.2, kinds, None).expect("line and circle");
    assert!(close(snap.point[0], line_circle, 1e-9) && close(snap.point[1], line_circle, 1e-9));
    let x = 5.0 + (3.0_f64 / (1.0 - 1.0 / 16.0)).sqrt();
    let snap = scene.snap([x, 5.0 + (4.0 - (x - 5.0) * (x - 5.0)).sqrt()], 0.2, kinds, None).expect("circle and ellipse");
    assert!(close(snap.point[0], x, 1e-6), "{:?}", snap.point);
}

#[test]
fn styles_resolve_like_the_fixture() {
    let section = &fixture()["styles"];
    let scene = DwgScene::build(&drawing_of(section), &header_of(section), DwgSpace::Model);
    let expected = list(&section["expected"]);
    let actual: Vec<&DwgSceneItem> = scene.items().iter().collect();
    assert_eq!(actual.len(), expected.len(), "{:?}", actual.iter().map(|item| (item.handle, item.source)).collect::<Vec<_>>());
    for (item, expected) in actual.iter().zip(expected) {
        assert_eq!((item.handle, item.source, item.layer_handle), (id(&expected["handle"]), id(&expected["source"]), id(&expected["layer"])));
        let color: Vec<u64> = item.color[..3].iter().map(|channel| (channel * 255.0).round() as u64).collect();
        assert_eq!(color, list(&expected["color"]).iter().map(id).collect::<Vec<_>>(), "colour of {}", item.source);
        assert!(close(item.width, number(&expected["width"]), 1e-9), "width of {}: {}", item.source, item.width);
        assert_eq!(item.dashes, list(&expected["dashes"]).iter().map(number).collect::<Vec<_>>(), "dashes of {}", item.source);
        assert_eq!((item.locked, item.plottable), (expected["locked"] == true, expected["plottable"] != false));
    }
    assert!(scene.items().iter().all(|item| !item.foreground && item.resolved_color(true) == item.color));
}

#[test]
fn text_codes_reduce_to_runs() {
    let fixture = fixture();
    for case in list(&fixture["text"]) {
        let plain: String = text_runs(case["value"].as_str().expect("value")).iter().map(|run| run.text.as_str()).collect();
        assert_eq!(plain, case["plain"].as_str().expect("plain"));
    }
    for case in list(&fixture["mtext"]) {
        let lines: Vec<Vec<String>> = mtext_lines(case["value"].as_str().expect("value"), 1.0).into_iter().map(|line| line.into_iter().map(|run| run.text).collect()).collect();
        assert_eq!(serde_json::json!(lines), case["lines"], "{case}");
    }
}

fn assert_same(updated: &DwgScene, rebuilt: &DwgScene) {
    assert_eq!(updated.items(), rebuilt.items());
    for x in 0..40 {
        for y in 0..10 {
            let at = [f64::from(x) * 3.0, f64::from(y) * 3.0 - 5.0];
            assert_eq!(updated.pick(at, 1.0), rebuilt.pick(at, 1.0), "pick at {at:?}");
            let rect = [at[0], at[1], at[0] + 9.0, at[1] + 7.0];
            assert_eq!(updated.region(rect, true), rebuilt.region(rect, true), "region {rect:?}");
        }
    }
}

#[test]
fn update_equals_rebuild() {
    let section = &fixture()["geometry"];
    let mut drawing = drawing_of(section);
    let mut scene = build(&drawing);
    let position = |drawing: &DwgLogicalDrawing, handle: u64| drawing.objects.iter().position(|object| object.handle == handle).expect("object");

    let row = position(&drawing, 100);
    if let Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))) = drawing.objects[row].body.as_mut() {
        line.end = vec![10.0, 8.0, 0.0];
    }
    scene.update(&drawing, &[100]);
    assert_same(&scene, &build(&drawing));

    let row = position(&drawing, 201);
    if let Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Circle(circle))) = drawing.objects[row].body.as_mut() {
        circle.radius = 2.0;
    }
    scene.update(&drawing, &[201]);
    assert_same(&scene, &build(&drawing));

    let row = position(&drawing, 10);
    if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) = drawing.objects[row].body.as_mut() {
        layer.off = true;
    }
    scene.update(&drawing, &[10]);
    assert_eq!(scene.items().len(), 0);
    assert_same(&scene, &build(&drawing));
    if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) = drawing.objects[row].body.as_mut() {
        layer.off = false;
    }
    scene.update(&drawing, &[10]);
    assert_same(&scene, &build(&drawing));

    drawing.objects.remove(position(&drawing, 101));
    scene.update(&drawing, &[101]);
    assert_same(&scene, &build(&drawing));

    drawing.objects.push(entity_of(&serde_json::json!({ "handle": 900, "type": "line", "from": [0, 2], "to": [9, 2] })));
    scene.update(&drawing, &[900]);
    assert_eq!(scene.items().last().map(|item| item.handle), Some(900));
    assert_same(&scene, &build(&drawing));

    drawing.objects.push(entity_of(&serde_json::json!({ "handle": 901, "type": "line", "owner": 2, "from": [1, 1], "to": [3, 3] })));
    let row = position(&drawing, 2);
    if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) = drawing.objects[row].body.as_mut() {
        block.owned_entity_handles.push(901);
    }
    scene.update(&drawing, &[901, 2]);
    assert_same(&scene, &build(&drawing));

    let row = position(&drawing, 1);
    if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) = drawing.objects[row].body.as_mut() {
        block.owned_entity_handles.reverse();
    }
    scene.update(&drawing, &[1]);
    assert_same(&scene, &build(&drawing));
}

#[test]
fn an_update_moves_the_origin_only_when_the_drawing_drifted_far() {
    let mut drawing = drawing_of(&fixture()["geometry"]);
    drawing.objects.retain(|object| object.handle == 100 || !matches!(object.body, Some(DwgLogicalObjectBody::Entity(_))));
    let mut scene = build(&drawing);
    let origin = scene.origin();
    let row = drawing.objects.iter().position(|object| object.handle == 100).expect("object");
    let shift = |drawing: &mut DwgLogicalDrawing, dx: f64| {
        if let Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))) = drawing.objects[row].body.as_mut() {
            line.start[0] += dx;
            line.end[0] += dx;
        }
    };
    shift(&mut drawing, -5.0);
    assert!(scene.update(&drawing, &[100]).is_some());
    assert_eq!(scene.origin(), origin);
    shift(&mut drawing, -2_600_000.0);
    assert_eq!(scene.update(&drawing, &[100]), None, "a moved origin changes every published coordinate");
    assert_eq!((scene.origin(), scene.anchors()), (build(&drawing).origin(), 1));
}

#[test]
fn cyclic_blocks_terminate_and_stepping_equals_building() {
    let section = serde_json::json!({ "layers": [], "blocks": [
        { "handle": 1, "name": "*Model_Space", "entities": [100] },
        { "handle": 2, "name": "A", "entities": [200, 201] }
    ], "entities": [
        { "handle": 100, "type": "insert", "block": 2, "at": [0, 0] },
        { "handle": 200, "type": "line", "owner": 2, "from": [0, 0], "to": [1, 0] },
        { "handle": 201, "type": "insert", "owner": 2, "block": 2, "at": [5, 0] }
    ] });
    let drawing = drawing_of(&section);
    let scene = build(&drawing);
    assert_eq!(scene.items().len(), 1);
    let drawing = drawing_of(&fixture()["geometry"]);
    let mut stepped = DwgSceneBuild::new(&drawing, &DwgHeaderVariables::default(), DwgSpace::Model);
    let finished = loop {
        let (done, total) = stepped.progress();
        assert!(done <= total);
        if let std::task::Poll::Ready(scene) = stepped.step(&drawing, 1) {
            break scene;
        }
    };
    assert_eq!(finished.items(), build(&drawing).items());
}

#[test]
fn survey_coordinates_keep_their_precision() {
    let section = serde_json::json!({ "layers": [], "blocks": [{ "handle": 1, "name": "*Model_Space", "entities": [100, 101] }], "entities": [
        { "handle": 100, "type": "line", "from": [2600000.000, 1200000.000], "to": [2600000.001, 1200000.000] },
        { "handle": 101, "type": "circle", "center": [2600010.0, 1200000.0], "radius": 0.002 }
    ] });
    let scene = build(&drawing_of(&section));
    assert!(close(scene.length(100).expect("length"), 0.001, 1e-9));
    assert_eq!(scene.pick([2_600_010.002, 1_200_000.0], 0.0001), Some(101));
    assert_eq!(scene.pick([2_600_010.0, 1_200_000.0], 0.0001), None);
    assert_eq!(scene.origin(), [2_600_000.0, 1_199_999.0]);
    assert_eq!(scene.visible([2_599_000.0, 1_199_000.0, 2_601_000.0, 1_201_000.0], 0.5), Vec::<usize>::new());
}

#[test]
fn a_hundred_thousand_entities_stay_interactive() {
    let mut entities = Vec::new();
    for i in 0..100_000_u64 {
        let (x, y) = ((i % 400) as f64 * 5.0, (i / 400) as f64 * 5.0);
        let common = DwgEntityCommon { mode: DwgEntityMode::ModelSpace, linetype_scale: 1.0, lineweight: 29, layer_handle: 10, ..Default::default() };
        let body = if i % 4 == 0 {
            DwgEntityBody::Circle(DwgCircleEntity { common, center: vec![x, y, 0.0], radius: 2.0, thickness: 0.0, extrusion: z() })
        } else {
            DwgEntityBody::Line(DwgLineEntity { common, start: vec![x, y, 0.0], end: vec![x + 4.0, y + 3.0, 0.0], thickness: 0.0, extrusion: z() })
        };
        entities.push(entity(1000 + i, None, body));
    }
    let mut drawing = DwgLogicalDrawing { objects: entities, ..Default::default() };
    let clock = std::time::Instant::now();
    let mut scene = build(&drawing);
    let built = clock.elapsed();
    let clock = std::time::Instant::now();
    let mut hits = 0;
    for i in 0..1000_u64 {
        hits += usize::from(scene.pick([(i % 400) as f64 * 5.0 + 2.0, (i % 250) as f64 * 5.0 + 1.5], 0.5).is_some());
    }
    let picked = clock.elapsed() / 1000;
    let clock = std::time::Instant::now();
    let inside = scene.region([100.0, 100.0, 160.0, 140.0], true).len();
    let region = clock.elapsed();
    let clock = std::time::Instant::now();
    let snap = scene.snap([504.1, 503.1], 0.5, DwgSnapKinds::all(), Some([0.0, 0.0]));
    let snapped = clock.elapsed();
    if let Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))) = drawing.objects[50_001].body.as_mut() {
        line.end[0] += 1.0;
    }
    let clock = std::time::Instant::now();
    scene.update(&drawing, &[51_001]);
    let updated = clock.elapsed();
    println!("100k: build {built:?}, pick {picked:?}, region({inside}) {region:?}, snap {snapped:?}, update {updated:?}");
    assert!(hits > 0 && inside > 0 && snap.is_some());
    if !cfg!(debug_assertions) {
        assert!(built.as_millis() < 1000 && picked.as_micros() < 1000 && updated.as_millis() < 5);
    }
}

#[test]
fn rational_splines_and_cubic_lengths_agree_with_three() {
    let measures = measures();
    let rational = &measures["rational"];
    let controls: Vec<[f64; 3]> = list(&rational["controls"]).iter().map(|p| [number(&p[0]), number(&p[1]), 0.0]).collect();
    let knots: Vec<f64> = list(&rational["knots"]).iter().map(number).collect();
    let weights: Vec<f64> = list(&rational["weights"]).iter().map(number).collect();
    let nurbs = curves::Nurbs::new(id(&rational["degree"]) as usize, &controls, &knots, &weights, false).expect("nurbs");
    let mut spans = Vec::new();
    nurbs.beziers().iter().for_each(|polygon| curves::cubic_spans(polygon, &mut spans));
    let cubics: Vec<curves::Curve> = spans.iter().map(|span| curves::Curve::Cubic(span.map(|p| [p[0], p[1]]))).collect();
    for sample in list(&rational["samples"]) {
        let at = [number(&sample[0]), number(&sample[1])];
        let distance = cubics.iter().map(|cubic| cubic.nearest(at).0).fold(f64::INFINITY, f64::min);
        assert!(distance < 1e-4, "{sample}: {distance}");
    }
    let points = &measures["bezier"]["points"];
    let bezier = curves::Curve::Cubic(std::array::from_fn(|i| [number(&points[i][0]), number(&points[i][1])]));
    assert!(close(bezier.length(), number(&measures["bezier"]["length"]), 1e-4));
}

#[test]
fn the_colour_table_keeps_its_anchors() {
    assert_eq!([aci(1), aci(5), aci(10), aci(11), aci(20), aci(30), aci(250), aci(255)], [[255, 0, 0], [0, 0, 255], [255, 0, 0], [255, 127, 127], [255, 63, 0], [255, 127, 0], [51, 51, 51], [255, 255, 255]]);
}

#[test]
fn the_preview_is_a_closed_svg() {
    let svg = preview_svg(&drawing_of(&fixture()["geometry"]));
    assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>") && svg.contains("<path d=\"M"));
}

#[test]
fn the_architectural_drawing_projects_completely() {
    let bytes = include_bytes!("../../../🖼️assets/🏛️architectural/🏛️architectural.dwg");
    let clock = std::time::Instant::now();
    let snapshot = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes).expect("the real file opens");
    let decoded = clock.elapsed();
    let mut spaces = vec![DwgSpace::Model];
    spaces.extend(snapshot.drawing.objects.iter().filter(|object| matches!(&object.body, Some(DwgLogicalObjectBody::Layout(layout)) if !layout.name.eq_ignore_ascii_case("Model"))).map(|object| DwgSpace::Layout(object.handle)));
    let mut kinds = std::collections::BTreeMap::new();
    for object in &snapshot.drawing.objects {
        if let Some(DwgLogicalObjectBody::Entity(entity)) = &object.body {
            let name = format!("{entity:?}");
            *kinds.entry(name.split('(').next().unwrap_or_default().to_string()).or_insert(0) += 1;
        }
    }
    println!("decoded in {decoded:?}: {kinds:?}");
    for (number, space) in spaces.into_iter().enumerate() {
        let clock = std::time::Instant::now();
        let scene = DwgScene::build(&snapshot.drawing, &snapshot.header, space);
        let built = clock.elapsed();
        let handles = set(scene.items().iter().map(|item| item.handle));
        println!("{space:?}: {} items of {} entities in {built:?}, bounds {:?}", scene.items().len(), handles.len(), scene.bounds());
        if space == DwgSpace::Model {
            assert!(scene.items().len() > 100);
        }
        assert!(scene.items().iter().all(|item| item.bounds.iter().all(|value| value.is_finite())));
        if let Ok(folder) = std::env::var("DWG_SCENE_SVG") {
            std::fs::write(format!("{folder}/space-{number}.svg"), scene.svg(DwgSvgOptions { width: 2400, height: 1800, dark: false })).expect("SVG written");
        }
    }
}

#[test]
fn hatch_lines_fill_the_rings() {
    for case in list(&fixture()["hatch"]) {
        let pair = |value: &Value| [number(&value[0]), number(&value[1])];
        let rings: Vec<Vec<[f64; 2]>> = list(&case["rings"]).iter().map(|ring| list(ring).iter().map(pair).collect()).collect();
        let dashes: Vec<f64> = list(&case["dashes"]).iter().map(number).collect();
        let pieces = hatch::hatch_lines(&rings, number(&case["angle"]), pair(&case["base"]), pair(&case["offset"]), &dashes, 10_000).expect("within budget");
        assert_eq!(pieces.len() as u64, id(&case["pieces"]), "{case}");
        let length: f64 = pieces.iter().map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1])).sum();
        assert!(close(length, number(&case["length"]), 1e-6), "{case}: {length}");
    }
}

#[test]
fn dimensions_without_a_block_are_constructed() {
    for case in list(&fixture()["dimensions"]) {
        let dimension = DwgDimensionEntityCommon { common: common_of(&Value::Null), extrusion: z(), text_midpoint: vec![1.0, 1.0, 0.0], ..Default::default() };
        let at = |name: &str| point(&case[name]);
        let body = match case["type"].as_str().expect("type") {
            "linear" => DwgEntityBody::DimensionLinear(DwgLinearDimensionEntity { dimension, extension_line_1: at("first"), extension_line_2: at("second"), definition_point: at("on"), oblique_angle: 0.0, dimension_rotation: number(&case["angle"]) }),
            "aligned" => DwgEntityBody::DimensionAligned(DwgAlignedDimensionEntity { dimension, extension_line_1: at("first"), extension_line_2: at("second"), definition_point: at("on"), ..Default::default() }),
            "angular" => DwgEntityBody::DimensionAngular3Point(DwgAngular3PointDimensionEntity { dimension, vertex: at("vertex"), extension_line_1: at("first"), extension_line_2: at("second"), definition_point: at("arc") }),
            "radius" => DwgEntityBody::DimensionRadius(DwgRadialDimensionEntity { dimension, definition_point: at("center"), chord_point: at("chord"), ..Default::default() }),
            "diameter" => DwgEntityBody::DimensionDiameter(DwgRadialDimensionEntity { dimension, definition_point: at("first"), chord_point: at("second"), ..Default::default() }),
            _ => DwgEntityBody::DimensionOrdinate(DwgOrdinateDimensionEntity { dimension, definition_point: at("origin"), feature_location: at("feature"), leader_endpoint: at("end"), flags: u8::from(case["alongX"] == true), ..Default::default() }),
        };
        let scene = build(&DwgLogicalDrawing { objects: vec![entity(100, None, body)], ..Default::default() });
        let text: String = scene.items().iter().flat_map(|item| &item.texts).flat_map(|text| &text.runs).map(|run| run.text.as_str()).collect();
        assert_eq!(text, case["text"].as_str().expect("text"), "{case}");
        assert!(scene.items().iter().any(|item| !item.segments.is_empty()) && scene.items().iter().all(|item| item.handle == 100), "{case}");
    }
}

#[test]
fn hatches_solids_multiline_text_and_arrays_are_drawn() {
    let common = || common_of(&Value::Null);
    let square = |from: f64, to: f64| DwgHatchPath { flags: 2, closed: true, vertices: [[from, from], [to, from], [to, to], [from, to]].iter().map(|p| DwgHatchVertex { point: p.to_vec(), bulge: 0.0 }).collect(), ..Default::default() };
    let hatch = DwgHatchEntity { common: common(), solid: true, extrusion: z(), paths: vec![square(0.0, 10.0), square(2.0, 8.0)], ..Default::default() };
    let solid = DwgSolidEntity { common: common(), corners: vec![20.0, 0.0, 24.0, 0.0, 20.0, 3.0, 24.0, 3.0], extrusion: z(), ..Default::default() };
    let text = DwgMTextEntity { common: common(), insertion: vec![30.0, 10.0, 0.0], extrusion: z(), x_axis_direction: vec![1.0, 0.0, 0.0], height: 1.0, attachment: 1, value: "one\\Ptwo".into(), ..Default::default() };
    let ray = DwgRayEntity { common: common(), point: vec![0.0, -5.0, 0.0], direction: vec![1.0, 0.0, 0.0] };
    let drawing = DwgLogicalDrawing {
        objects: vec![entity(100, None, DwgEntityBody::Hatch(hatch)), entity(101, None, DwgEntityBody::Solid(solid)), entity(102, None, DwgEntityBody::MText(text)), entity(103, None, DwgEntityBody::XLine(ray))],
        ..Default::default()
    };
    let scene = build(&drawing);
    assert!(close(scene.area(100).expect("hatch area"), 64.0, 1e-9));
    assert!(close(scene.area(101).expect("solid area"), 12.0, 1e-9));
    assert_eq!(scene.pick([1.0, 5.0], 0.1), Some(100));
    assert_eq!(scene.pick([5.0, 5.0], 0.1), None);
    assert_eq!(scene.pick([22.0, 1.5], 0.1), Some(101));
    assert_eq!(scene.pick([5000.0, -5.0], 0.1), Some(103));
    assert_eq!(scene.items().iter().find(|item| item.handle == 102).map(|item| item.texts.len()), Some(2));
    assert!(scene.bounds().expect("bounds")[2] < 100.0);

    let line = serde_json::json!({ "handle": 200, "type": "line", "owner": 2, "from": [0, 0], "to": [1, 0] });
    let insert = DwgInsertEntity { common: common(), insertion: vec![0.0; 3], scale: vec![1.0; 3], extrusion: z(), block_header_handle: 2, ..Default::default() };
    let array = DwgMInsertEntity { insert, columns: 3, rows: 2, column_spacing: 4.0, row_spacing: 5.0 };
    let block = record(2, DwgTableRecordBody::BlockHeader(DwgBlockHeaderTableRecord { owned_entity_handles: vec![200], ..Default::default() }));
    let scene = build(&DwgLogicalDrawing { objects: vec![block, entity_of(&line), entity(100, None, DwgEntityBody::MInsert(array))], ..Default::default() });
    assert_eq!(scene.items().len(), 6);
    assert_eq!(scene.bounds(), Some([0.0, 0.0, 9.0, 5.0]));
}

#[test]
fn an_unbuilt_scene_ignores_updates() {
    let mut scene = DwgScene::default();
    scene.update(&drawing_of(&fixture()["geometry"]), &[100]);
    assert!(scene.items().is_empty());
}

#[test]
fn dashes_below_the_float_resolution_terminate_and_dots_survive() {
    let square = |x: f64, width: f64, height: f64| vec![vec![[x, 0.0], [x + width, 0.0], [x + width, height], [x, height]]];
    let lines = |rings: &[Vec<[f64; 2]>], dashes: &[f64]| hatch::hatch_lines(rings, 0.0, [0.0, 0.5], [0.0, 1.0], dashes, 10_000);
    assert_eq!(lines(&square(1e17, 64.0, 4.0), &[1.0, -1.0]), None);
    let dots = lines(&square(0.0, 10.0, 10.0), &[0.0, -2.0]).expect("dots");
    assert!(dots.len() == 60 && dots.iter().all(|(a, b)| a == b));
    let survey = lines(&square(2_600_000.0, 10.0, 10.0), &[1.5, -0.5]).expect("dashes");
    assert!(survey.len() == 50 && survey.iter().all(|(a, b)| b[0] - a[0] == 1.5));
}
