//! 🧪️ Scene laws of ISO 16757: determinism, valid ids, layers, diagrams and the 1000-object timing.

use super::*;
use model::Iso16757Snapshot;
use scene::projection_kit::test_support::assert_scene_laws;

fn report_of(document: &Iso16757Snapshot) -> CheckReport {
    semio_s_artifact_norm_iso16757_inferences::evaluate(document)
}

fn input(document: &Iso16757Snapshot, report: &CheckReport) -> SceneInput<'static> {
    let leaked: &'static Iso16757Snapshot = Box::leak(Box::new(document.clone()));
    let report: &'static CheckReport = Box::leak(Box::new(report.clone()));
    SceneInput { document: leaked, report, placements: &[], revision: SceneRevision { document_seq: 1, report_seq: 1 } }
}

/// ⚖️ The whole drawing of `document` obeys every scene law, and the live scene is that drawing without a refusal.
fn assert_lawful(document: &Iso16757Snapshot, report: &CheckReport) {
    let (whole, live) = (project(&input(document, report)), live_scene_of(document, report));
    assert_scene_laws(&whole);
    assert!(!live.annotations.iter().any(|note| note.id() == scene::projection::refusal::REFUSAL_NOTE_ID), "{:?}", live.description);
    assert_eq!((live.entities, live.description), (whole.entities, whole.description));
}

#[test]
fn the_reference_fixture_projects_a_valid_deterministic_scene() {
    let document = Iso16757Snapshot::reference_fixture();
    let report = report_of(&document);
    let first = project(&input(&document, &report));
    let second = project(&input(&document, &report));
    assert_eq!(first, second);
    assert_lawful(&document, &report);
    assert!(first.entities.iter().any(|e| e.entity.id == "geom-valve-50"));
    assert!(first.entities.iter().any(|e| e.entity.id == "geom-valve-50:space-installation"));
    assert!(first.entities.iter().any(|e| e.entity.id == "geom-valve-50:port-port-in"));
    assert!(first.entities.iter().all(|e| first.layers.iter().any(|l| l.id == e.layer)));
}

#[test]
fn every_object_has_a_plan_and_an_elevation_with_table_twins() {
    let document = Iso16757Snapshot::reference_fixture();
    let all = diagrams(&document, &report_of(&document), None);
    assert_eq!(all.len(), 2 * document.geometry.objects.len());
    assert!(all.iter().all(|d| !d.table_twin.columns.is_empty()));
    assert_eq!(diagrams(&document, &report_of(&document), Some("geom-valve-50:port-port-in")).len(), 2);
}

#[test]
fn handles_exist_for_the_selected_object_and_are_unique() {
    let document = Iso16757Snapshot::reference_fixture();
    let selection = entities_of(&document);
    let grips = handles(&document, &[], &selection);
    let spaces = 3 * document.geometry.objects.values().map(|o| o.spaces.len()).sum::<usize>();
    let shape: Vec<_> = grips.iter().filter(|h| h.id.contains(":shape-")).collect();
    assert!(!shape.is_empty() && grips.len() == spaces + shape.len(), "primitive dimension grips come on top of the envelope grips");
    let width = grips.iter().find(|h| h.id == "geom-valve-50:shape-width").expect("width grip");
    assert_eq!(width.writes[0].path, "geometry.objects.geom-valve-50.shape.parameters.width");
    let stored = match document.geometry.objects.get("geom-valve-50").expect("object").shape.as_ref() {
        Some(model::part_2::GeometryNode::Primitive { parameters, .. }) => parameters["width"],
        other => panic!("expected a primitive, got {other:?}"),
    };
    assert!((width.writes[0].map.apply(stored) - stored).abs() < 1e-12);
    let mut ids: Vec<&str> = grips.iter().map(|h| h.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), grips.len());
}

#[test]
#[cfg_attr(debug_assertions, ignore = "latency gate: the 30 s budget of projecting a thousand objects holds for a release build; run it there by name")]
fn a_thousand_objects_project_within_the_budget() {
    let mut document = Iso16757Snapshot::reference_fixture();
    let template = document.geometry.objects.get("geom-valve-50").expect("object").clone();
    for index in 0..1000 {
        let id = format!("geom-{index}");
        document.geometry.objects.cold_insert(id.clone(), model::part_2::GeometryObject { id, ..template.clone() });
    }
    let started = std::time::Instant::now();
    let scene = project(&input(&document, &report_of(&document)));
    assert!(scene.entities.len() >= 1000);
    assert!(started.elapsed().as_secs() < 30);
}

mod model_range {
    use crate::model::Iso16757Snapshot;
    include!("../../../🧪️tests/🧫️fixtures/🚧️model-range/🦀️.rs");
}

/// 🚧️ Whatever the entries, the drawing ends within the time budget with finite coordinates, and the description names in both languages what is not drawn.
#[test]
fn entries_beyond_the_model_are_drawn_in_time_or_named() {
    let (budget, cases) = model_range::range_cases();
    let report = CheckReport::default();
    for case in cases {
        let started = std::time::Instant::now();
        let input = SceneInput { document: &case.document, report: &report, placements: &[], revision: SceneRevision { document_seq: 1, report_seq: 1 } };
        let scene = project(&input);
        let views = diagrams(&case.document, &report, None);
        assert!(started.elapsed() < budget, "{}: {:?}", case.id, started.elapsed());
        for entity in &scene.entities {
            if let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Mesh { vertices, .. } }) = &entity.geometry {
                assert!(vertices.iter().all(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite()), "{}: {}", case.id, entity.entity.id);
            }
        }
        assert!(views.iter().all(|view| view.series.len() <= crate::diagrams::MAX_OUTLINES + 10), "{}", case.id);
        assert_lawful(&case.document, &report);
        for id in &case.undrawn {
            let layout = Layout::of(&case.document, &[]);
            assert!(layout.undrawn().iter().any(|gap| &gap.object == id), "{}: {id} counts as drawn", case.id);
            assert!(scene.description.en.contains("outside the range of our model") && scene.description.de.contains("außerhalb des Bereichs unseres Modells"), "{}", case.id);
            let view = views.iter().find(|view| view.id == format!("plan:{id}")).expect("plan");
            assert!(view.description.en.contains("not drawn") && view.description.de.to_lowercase().contains("nicht gezeichnet"), "{}: {}", case.id, view.description.en);
        }
        assert!(!case.undrawn.is_empty() || !case.expect.iter().any(|row| row["status"] == "info") || Layout::of(&case.document, &[]).undrawn().is_empty(), "{}", case.id);
    }
}

const NOTES: &str = include_str!("../../../🧪️tests/🧫️fixtures/🚧️undrawn-shapes/🔣️.json");

/// 🗣️ Whether both languages of `text` name the place of the case with its cause, and none a path of the document.
fn names(text: &LocalizedCopy, case: &serde_json::Value) -> bool {
    let word = |entry: &serde_json::Value| entry.as_str().expect("words").to_owned();
    let row = |language: &str| format!("{}: {}", word(&case["place"][language]), word(&case[language]));
    text.en.contains(&row("en")) && text.de.contains(&row("de")) && [&text.en, &text.de].iter().all(|text| !text.contains("geometry.objects"))
}

#[test]
fn a_shape_that_cannot_be_placed_is_named_with_its_cause() {
    let table: serde_json::Value = serde_json::from_str(NOTES).expect("table");
    let id = table["object"].as_str().expect("object");
    let report = CheckReport::default();
    for case in table["undrawn"].as_array().expect("undrawn") {
        let node = |field: &str| (!case[field].is_null()).then(|| serde_json::from_value(case[field].clone()).expect("node"));
        let mut document = Iso16757Snapshot::reference_fixture();
        let object = document.geometry.objects.get_mut(id).expect("object");
        (object.shape, object.symbolic) = (node("shape"), node("symbolic"));
        let scene = project(&input(&document, &report));
        assert!(names(&scene.description, case), "{}: {:?}", case["id"], scene.description);
        assert!(names(&live_scene_of(&document, &report).description, case), "{}: live", case["id"]);
        assert!(!scene.entities.iter().any(|entity| entity.entity.id == id) && scene.entities.len() > 1, "{}: the spaces and ports stay", case["id"]);
        let symbolic = !case["symbolic"].is_null();
        let view = diagrams::preview(&document, &report, id, symbolic).expect("preview");
        assert!(names(&view.description, case), "{}: {:?}", case["id"], view.description);
        assert!(symbolic || crate::layout::extent(&document, document.geometry.objects.get(id).expect("object")).is_err(), "{}", case["id"]);
    }
    let whole = live_scene_of(&Iso16757Snapshot::reference_fixture(), &report).description;
    assert!(!["Not drawn completely", "Drawing fault"].iter().any(|note| whole.en.contains(note)), "a complete drawing carries no note: {whole:?}");
}

#[test]
fn a_drawing_its_check_refuses_names_the_object_and_the_cause() {
    let table: serde_json::Value = serde_json::from_str(NOTES).expect("table");
    let id = table["object"].as_str().expect("object");
    let mut document = Iso16757Snapshot::reference_fixture();
    let object = document.geometry.objects.get_mut(id).expect("object");
    let twin = object.spaces[0].clone();
    object.spaces.push(twin);
    let report = CheckReport::default();
    let live = live_scene_of(&document, &report);
    let Some(scene::Annotation::Label { text, tone, .. }) = live.annotations.first() else { panic!("no note stands first") };
    assert_eq!(*tone, scene::Tone::Error);
    assert!(text.en.contains(id) && text.en.contains("another object has the same id"), "{}", text.en);
    assert!(text.de.contains(id) && text.de.contains("ein anderes Objekt hat dieselbe ID"), "{}", text.de);
    assert_eq!(live.entities.len(), project(&input(&document, &report)).entities.len());
    let whole = Iso16757Snapshot::reference_fixture();
    let fast = [scene::Violation { path: "$.entities[0].contentHash".into(), rule: "matches-content".into() }];
    let redrawn = notes::refused(project(&input(&whole, &report)), &fast);
    assert!(redrawn.description.en.contains("our drawing rule `matches-content` is not met"), "{:?}", redrawn.description);
}

const ORACLE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn shoelace(points: &[scene::Vec2]) -> f64 {
    0.5 * points.windows(2).map(|w| w[0].x * w[1].y - w[1].x * w[0].y).sum::<f64>().abs()
}

fn rect_of(points: &[scene::Vec2]) -> (f64, f64, f64, f64) {
    let xs = points.iter().map(|p| p.x);
    let ys = points.iter().map(|p| p.y);
    (xs.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max), ys.clone().fold(f64::MAX, f64::min), ys.fold(f64::MIN, f64::max))
}

#[test]
fn the_plan_diagram_matches_the_shapely_oracle() {
    let cases: serde_json::Value = serde_json::from_str(ORACLE).expect("oracle fixture");
    for case in cases.as_array().expect("cases") {
        let num = |v: &serde_json::Value| v.as_f64().expect("number");
        let vec3 = |v: &serde_json::Value| -> [f64; 3] { let a = v.as_array().expect("vec3"); [num(&a[0]), num(&a[1]), num(&a[2])] };
        let id = case["id"].as_str().expect("id");
        let mut document = Iso16757Snapshot::reference_fixture();
        let parameters = ["width", "depth", "height"].map(|k| (k.to_string(), num(&case["body"][k])));
        let mut object = document.geometry.objects.get("geom-valve-50").expect("object").clone();
        object.id = id.to_string();
        object.shape = Some(model::part_2::GeometryNode::Primitive { kind: "box".into(), parameters: parameters.into_iter().collect() });
        object.ports.clear();
        object.spaces = case["spaces"].as_array().expect("spaces").iter().map(|s| model::part_2::SpaceEnvelope { id: s["id"].as_str().expect("space id").into(), kind: model::part_2::SpaceKind::Installation, bounds: model::part_2::BoundingBox { min: vec3(&s["min"]), max: vec3(&s["max"]) } }).collect();
        document.geometry.objects.cold_clear();
        document.geometry.objects.cold_insert(id.to_string(), object);
        let plan = diagrams(&document, &report_of(&document), Some(id)).into_iter().find(|d| d.id == format!("plan:{id}")).expect("plan diagram");
        let ring = |series_id: &str| match plan.series.iter().find(|s| matches!(s, scene::Series::Polyline { id, .. } if id == series_id)) {
            Some(scene::Series::Polyline { points, .. }) => points.clone(),
            _ => panic!("series {series_id}"),
        };
        let expected = &case["expected"];
        let body = ring("body-0");
        assert!((shoelace(&body) - num(&expected["bodyPlanArea"])).abs() < 1e-12, "{id} body area");
        let (bx0, bx1, by0, by1) = rect_of(&body);
        for (index, space) in case["spaces"].as_array().expect("spaces").iter().enumerate() {
            let points = ring(&format!("space-{}", space["id"].as_str().expect("space id")));
            assert!((shoelace(&points) - num(&expected["spacePlanAreas"][index])).abs() < 1e-12, "{id} space area");
            let (sx0, sx1, sy0, sy1) = rect_of(&points);
            let overlap = (bx1.min(sx1) - bx0.max(sx0)).max(0.0) * (by1.min(sy1) - by0.max(sy0)).max(0.0);
            assert!((overlap - num(&expected["spaceOverlapAreas"][index])).abs() < 1e-12, "{id} overlap");
        }
        let extent = crate::layout::extent(&document, &document.geometry.objects.get(id).expect("object")).expect("extent");
        assert!((extent.min[0] - num(&expected["extentX"][0])).abs() < 1e-12 && (extent.max[0] - num(&expected["extentX"][1])).abs() < 1e-12, "{id} extent x");
        assert!((extent.min[2] - num(&expected["extentZ"][0])).abs() < 1e-12 && (extent.max[2] - num(&expected["extentZ"][1])).abs() < 1e-12, "{id} extent z");
    }
}

#[test]
fn scene_bounds_equal_check_bounds_for_a_rotated_primitive() {
    let mut document = Iso16757Snapshot::reference_fixture();
    let mut object = document.geometry.objects.get("geom-valve-50").expect("object").clone();
    object.spaces.clear();
    object.ports.clear();
    object.surfaces.clear();
    let primitive = model::part_2::GeometryNode::Primitive { kind: "box".into(), parameters: [("width".to_string(), 2.0), ("height".to_string(), 1.0), ("depth".to_string(), 0.5)].into_iter().collect() };
    object.shape = Some(model::part_2::GeometryNode::Transform { translation: [0.3, 0.0, 0.0], rotation_deg: [0.0, 0.0, 45.0], child: Box::new(primitive) });
    document.geometry.objects.cold_clear();
    document.geometry.objects.cold_insert(object.id.clone(), object.clone());
    let check = model::part_2::solid::bounding_box(object.shape.as_ref().expect("shape"), &document.geometry).expect("check bounds");
    let extent = crate::layout::extent(&document, &object).expect("extent");
    for axis in 0..3 {
        assert!((extent.min[axis] - check.min[axis]).abs() < 1e-12 && (extent.max[axis] - check.max[axis]).abs() < 1e-12, "extent axis {axis}");
    }
    assert!((check.max[0] - check.min[0] - (2.0 + 1.0) * std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12, "rotation widens the width extent");
    let scene = project(&input(&document, &report_of(&document)));
    let body = scene.entities.iter().find(|e| e.entity.id == object.id).expect("body");
    let scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Mesh { vertices, .. } }) = &body.geometry else { panic!("the body is no mesh") };
    let span = |pick: &dyn Fn(&scene::Vec3) -> f64| vertices.iter().map(pick).fold(f64::MIN, f64::max) - vertices.iter().map(pick).fold(f64::MAX, f64::min);
    let size = [check.max[0] - check.min[0], check.max[1] - check.min[1], check.max[2] - check.min[2]];
    assert!((span(&|v| v.y) - size[0]).abs() < 1e-9 && (span(&|v| v.z) - size[1]).abs() < 1e-9 && (span(&|v| v.x) - size[2]).abs() < 1e-9, "world Y, Z, X span the width, height, depth of the check bounds");
}

#[test]
fn diagrams_name_tokens_in_both_languages_and_carry_no_verdict_of_their_own() {
    let mut document = Iso16757Snapshot::reference_fixture();
    let id = "geom-valve-50";
    let object = document.geometry.objects.get_mut(id).expect("object");
    object.ports[0].medium = "water".into();
    object.spaces[0].kind = model::part_2::SpaceKind::Installation;
    let (port, space) = (object.ports[0].id.clone(), object.spaces[0].id.clone());
    let report = report_of(&document);
    let plan = diagrams(&document, &report, Some(id)).into_iter().find(|d| d.id == format!("plan:{id}")).expect("plan diagram");
    let governing = norm::governing_check(report.checks.iter().filter(|c| c.subject.entity_id == id)).map(|c| c.id.clone());
    assert!(governing.is_some() && plan.markers.iter().all(|marker| marker.bound_check == governing), "the ports lead to the governing check of their object");
    assert!(plan.markers.iter().any(|marker| marker.label == LocalizedCopy::new(format!("Port {port} (water)"), format!("Anschluss {port} (Wasser)"))));
    let label = |series_id: &str| match plan.series.iter().find(|s| matches!(s, scene::Series::Polyline { id, .. } if id == series_id)) {
        Some(scene::Series::Polyline { label, style, .. }) => (label.clone(), style.tone),
        _ => panic!("series {series_id}"),
    };
    assert_eq!(label("body-0"), (LocalizedCopy::new("Body primitive 1 (box)", "Grundkörper 1 (Quader)"), scene::Tone::Info));
    assert_eq!(label(&format!("space-{space}")), (LocalizedCopy::new(format!("Installation space {space}"), format!("Montageraum {space}")), scene::Tone::Neutral));
}

const WEB: &str = include_str!("../../../🧪️tests/🧫️fixtures/🌍️web-edits/🔣️.json");
const DEMO: &str = include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json");

fn points_of(entity: &scene::SceneEntity) -> &[scene::Vec3] {
    match &entity.geometry {
        scene::Geometry::Solid(scene::SolidGeometry { shape: scene::SolidShape::Mesh { vertices, .. } }) => vertices,
        _ => &[],
    }
}

fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| points_of(entity).len()).sum()
}

/// 🌍️ The edits the check list of the web page names give exactly its rows, and move only the bodies it names.
#[test]
fn the_edits_of_the_web_page_give_the_recorded_numbers() {
    let table: serde_json::Value = serde_json::from_str(WEB).expect("table");
    let demo: serde_json::Value = serde_json::from_str(DEMO).expect("demo");
    let read = |tree: &serde_json::Value| -> Iso16757Snapshot { serde_json::from_value(tree.clone()).expect("document") };
    let before = read(&demo);
    let first = report_of(&before);
    let drawn = live_scene_of(&before, &first);
    assert!(first.failing().next().is_none(), "the demo has no failing row");
    for edit in table["edits"].as_array().expect("edits") {
        let mut tree = demo.clone();
        let entry = tree.pointer_mut(edit["at"].as_str().expect("at")).expect("entry");
        assert_eq!(*entry, edit["before"], "{}", edit["id"]);
        *entry = edit["after"].clone();
        let after = read(&tree);
        let second = report_of(&after);
        for row in edit["rows"].as_array().expect("rows") {
            for (report, expected) in [(&first, &row["before"]), (&second, &row["after"])] {
                let found = report.checks.iter().find(|check| row["check"] == check.id.as_str());
                assert_eq!(found.is_some(), !expected.is_null(), "{}: {}", edit["id"], row["check"]);
                let Some(found) = found else { continue };
                assert_eq!(Some(format!("{:?}", found.status).to_lowercase()), expected["status"].as_str().map(str::to_lowercase), "{}", row["check"]);
                assert!((found.computed.value - expected["value"].as_f64().expect("value")).abs() < 1e-9, "{}: {}", row["check"], found.computed.value);
                assert!(expected["limit"].as_f64().is_none_or(|limit| (found.limit.value - limit).abs() < 1e-9), "{}: {}", row["check"], found.limit.value);
            }
        }
        let redrawn = live_scene_of(&after, &second);
        let moved: Vec<&str> = drawn.entities.iter().zip(&redrawn.entities).filter(|(old, new)| points_of(old) != points_of(new)).map(|(old, _)| old.entity.id.as_str()).collect();
        let expected: Vec<&str> = edit["moved"].as_array().expect("moved").iter().filter_map(|id| id.as_str()).collect();
        assert_eq!((drawn.entities.len(), moved), (redrawn.entities.len(), expected), "{}", edit["id"]);
        for (text, scene) in [(&edit["worst"]["before"], &drawn), (&edit["worst"]["after"], &redrawn)] {
            let text = text.as_str().expect("worst");
            assert!(scene.description.en.contains(&format!("worst utilisation {text}.")) && scene.description.de.contains(&format!("größte Ausnutzung {text}.")), "{}: {:?}", edit["id"], scene.description);
        }
    }
}

/// 🔗️ The drawing keeps the entered width and names it beside the length its bound property gives; the demo has no such difference.
#[test]
fn a_bound_dimension_that_differs_is_named_in_the_drawing() {
    let report = CheckReport::default();
    let mut document: Iso16757Snapshot = serde_json::from_str(DEMO).expect("demo");
    let before = live_scene_of(&document, &report);
    assert!(!before.description.en.contains("is entered as"), "{}", before.description.en);
    document.geometry.objects.get_mut("geom-valve-50").expect("object").parameter_bindings.cold_insert("width".into(), "prop-dn".into());
    let after = live_scene_of(&document, &report);
    assert!(after.description.en.contains("is entered as 0.15 m, but the property 'prop-dn' of 'variant-50' gives 0.05 m") && after.description.de.contains("ist mit 0,15 m eingegeben"), "{:?}", after.description);
    assert_eq!(points_of(&before.entities[0]), points_of(&after.entities[0]));
}

/// 🚧️ The number of vertices stays below the recorded bound, also when a few references repeat round bodies many times; the coarser drawing is named.
#[test]
fn the_number_of_vertices_is_bounded_and_a_coarser_drawing_is_named() {
    use model::part_2::{BooleanOperator, GeometryNode, GeometryObject};
    let table: serde_json::Value = serde_json::from_str(WEB).expect("table");
    let (small, bound) = (table["vertices"]["demo"].as_u64().expect("demo") as usize, table["vertices"]["extreme"].as_u64().expect("extreme") as usize);
    let report = CheckReport::default();
    let demo: Iso16757Snapshot = serde_json::from_str(DEMO).expect("demo");
    let drawn = project(&input(&demo, &report));
    assert_eq!(vertices_of(&drawn), small);
    assert!(!drawn.description.en.contains("fewer sides"));
    for case in model_range::range_cases().1 {
        assert!(vertices_of(&project(&input(&case.document, &report))) <= bound, "{}", case.id);
    }
    let mut document = demo;
    let template = document.geometry.objects.get("geom-valve-50").expect("object").clone();
    let mut add = |id: String, children: Vec<GeometryNode>| {
        let shape = Some(GeometryNode::Boolean { operator: BooleanOperator::Union, children });
        document.geometry.objects.cold_insert(id.clone(), GeometryObject { id, shape, spaces: Vec::new(), ports: Vec::new(), ..template.clone() });
    };
    let ball = || GeometryNode::Primitive { kind: "sphere".into(), parameters: [("radius".to_string(), 0.1)].into_iter().collect() };
    add("x-0".into(), (0..90).map(|_| ball()).collect());
    for step in 1..60 {
        add(format!("x-{step}"), vec![GeometryNode::Reference { geometry_id: "x-0".into() }; 40]);
    }
    let huge = project(&input(&document, &report));
    let count = vertices_of(&huge);
    assert!(count > 100_000 && count <= bound, "{count}");
    assert!(huge.description.en.contains("drawn with fewer sides") && huge.description.de.contains("mit weniger Seiten gezeichnet"), "{:?}", huge.description);
    assert_lawful(&document, &report);
}
