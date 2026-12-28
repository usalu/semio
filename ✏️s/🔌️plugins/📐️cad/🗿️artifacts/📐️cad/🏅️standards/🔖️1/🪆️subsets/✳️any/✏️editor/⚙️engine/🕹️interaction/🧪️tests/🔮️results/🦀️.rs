//! 🔮️ Live results against the shared table (`🎬️interaction-spec/🧪️tests/🧫️fixtures/🔮️results`), whose solids OpenCASCADE
//! reproduces, and the laws of the slot that computes them a slice at a time.
//! @see [`super::super::result`]

use super::*;
use super::super::edits::{Boolean, EditJob, EditProgress, EditRequest, SceneSource};
use super::super::result::{attach, forget, landed, run_slice, take_hop, want, Slice};
use super::super::scene::{norm, sub};
use semio_framework_test_fixtures::fixture_path;

type Point = [f64; 3];

fn fixture() -> DslValue {
    let raw = std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🔮️results/🔣️.json")).expect("shared fixture");
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

fn point(value: &DslValue, key: &str) -> Point {
    value.get(key).and_then(as_point).unwrap_or_else(|| panic!("no {key} in {value:?}"))
}

fn object(id: &str, typology: &str, origin: Point, extent: Point) -> CadObject {
    CadObject { id: id.into(), label: CadObjectName::literal(id), typology: typology.into(), visible: true, locked: false, origin, orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent: Some(extent), solid_handle: None, primitives: Vec::new(), styling: Default::default() }
}

/// 🌍️ The scene of the table: boxes, upright cylinders by their corner, polylines and level planes.
fn scene(rows: &DslValue) -> CommitScene {
    rows.as_object().expect("scene").iter().fold(CommitScene::new(Vec::new(), None), |scene, (id, row)| {
        let made = match row.get("kind").and_then(DslValue::as_str).expect("kind") {
            "box" => object(id, "spatial.shape.primitive.box", point(row, "origin"), point(row, "extent")),
            "cylinder" => {
                let (origin, extent) = (point(row, "origin"), point(row, "extent"));
                object(id, "spatial.shape.solid.cylinder", [origin[0] + extent[0] * 0.5, origin[1] + extent[1] * 0.5, origin[2]], extent)
            }
            "plane" => {
                let at = point(row, "point");
                object(id, "spatial.shape.surface.plane", [at[0] - 20.0, at[1] - 20.0, at[2]], [40.0, 40.0, 0.02])
            }
            "wire" => {
                let points: Vec<Point> = row.get("points").and_then(DslValue::as_array).expect("points").iter().filter_map(as_point).collect();
                return scene.with_created(&[wires::curve_object(wires::POLYLINE_TYPOLOGY, CadObjectName::literal(id), &wires::line_run(&points, false), &|_| id.clone()).expect("curve")]);
            }
            _ => return scene,
        };
        scene.with_created(&[CreatedObject { object: made, geometry: None, attributes: Vec::new() }])
    })
}

/// 🎯️ The parameters of a row with every `{object, at}` pick replaced by this engine's id of that edge.
fn params(scene: &CommitScene, row: &DslValue) -> HashMap<String, DslValue> {
    let resolve = |pick: &DslValue| match pick.get("at").and_then(as_point) {
        Some(at) => {
            let owner = pick.get("object").and_then(DslValue::as_str).expect("object");
            let near = |id: &String| scene.component(id).is_some_and(|edge| edge.points.first().zip(edge.points.last()).is_some_and(|(from, to)| norm(sub(at, std::array::from_fn(|axis| (from[axis] + to[axis]) * 0.5))) < 1e-3));
            DslValue::String((0..64).map(|index| format!("{owner}.edge.{index}")).find(near).unwrap_or_else(|| panic!("no edge at {pick:?}")))
        }
        None => pick.clone(),
    };
    row.get("params")
        .and_then(DslValue::as_object)
        .expect("params")
        .iter()
        .map(|(name, value)| (name.clone(), value.as_array().map_or_else(|| value.clone(), |picks| DslValue::Array(picks.iter().map(resolve).collect()))))
        .collect()
}

fn next_id(prefix: &str) -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    format!("{prefix}-{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

#[semio_framework_async_macros::async_test]
async fn every_edit_of_the_table_has_its_measures() {
    let fixture = fixture();
    let scene = scene(fixture.get("scene").expect("scene"));
    for row in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
        let name = row.get("name").and_then(DslValue::as_str).expect("name");
        let request = EditRequest::read(row.get("action").and_then(DslValue::as_str).expect("action"), &params(&scene, row)).expect("a computed edit");
        let outcome = EditJob::new(request, "spatial.shape.edit", &CadObjectName::literal("edit")).finish(&scene, &next_id);
        let expect = row.get("expect").expect("expect");
        if let Some(code) = expect.get("refused").and_then(DslValue::as_str) {
            assert_eq!(outcome.expect_err(name).reason.code(), code, "{name}");
            continue;
        }
        let edit = outcome.unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
        assert!(!edit.lines.is_empty(), "{name}: the result is drawn");
        for (figure, wanted) in expect.as_object().expect("measures") {
            let Some(wanted) = wanted.as_f64() else { continue };
            let found = edit.figures.iter().find(|(held, _)| held == figure).unwrap_or_else(|| panic!("{name}: no {figure} in {:?}", edit.figures)).1;
            assert!((found - wanted).abs() <= 1e-3 * wanted.abs().max(1.0), "{name}: {figure} {found}, expected {wanted}");
        }
    }
}

fn two_boxes() -> CommitScene {
    let boxes = [("a", [0.0; 3]), ("b", [1.0; 3])].map(|(id, origin)| object(id, "spatial.shape.primitive.box", origin, [2.0; 3]));
    CommitScene::new(boxes.to_vec(), None)
}

#[semio_framework_async_macros::async_test]
async fn boolean_operand_loading_reports_completed_solids_before_kernel_work() {
    let scene = two_boxes();
    let source = SceneSource::Held(&scene);
    let request = EditRequest::Boolean { kind: Boolean::Union, sets: [vec!["a".into(), "b".into()], Vec::new()] };
    let mut job = EditJob::new(request, "spatial.shape.edit", &CadObjectName::literal("union"));
    assert!(job.step(&source, &next_id).unwrap().is_none());
    assert_eq!(job.progress(), Some(EditProgress::LoadingSolids { done: 0, total: 2 }));
    assert!(job.step(&source, &next_id).unwrap().is_none());
    assert_eq!(job.progress(), Some(EditProgress::LoadingSolids { done: 1, total: 2 }));
    assert!(job.step(&source, &next_id).unwrap().is_none());
    assert_eq!(job.progress(), Some(EditProgress::LoadingSolids { done: 2, total: 2 }));
    assert!(job.finish(&scene, &next_id).is_ok());
}

fn uniting(scene: &CommitScene, window: &str, picks: &[&str]) -> CadEngagementScratch {
    let mut session = start_session("solid.booleanUnion", CadPaneId::Shape).expect("session");
    attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(scene)));
    assert!(apply_event(&mut session, "start", None));
    picks.iter().for_each(|id| pick_for_tool(&mut session, scene, id, None));
    attach(&mut session, window);
    session
}

fn status(session: &CadEngagementScratch) -> Option<String> {
    session.result.record().and_then(|record| record.get("status")).and_then(DslValue::as_str).map(str::to_string)
}

/// 🏁️ Runs the hops of `window` as the host does, each only when one was asked for.
fn run_hops(window: &str, scene: &CommitScene) -> Slice {
    for _ in 0..200_000 {
        if !take_hop(window) {
            return Slice::Idle;
        }
        assert!(!take_hop(window), "one hop at a time");
        landed(window);
        let slice = run_slice(window, &|| std::sync::Arc::new(scene.clone()), &next_id);
        if slice != Slice::Working {
            return slice;
        }
    }
    panic!("the result never settles");
}

#[semio_framework_async_macros::async_test]
async fn the_commit_builds_what_the_slices_showed() {
    let (scene, window) = (two_boxes(), "result-law-commit");
    let mut session = uniting(&scene, window, &["a", "b"]);
    assert_eq!(status(&session).as_deref(), Some("computing"));
    want(window, Some(&session));
    assert_eq!(run_hops(window, &scene), Slice::Settled { armed: false });
    attach(&mut session, window);
    assert_eq!(status(&session).as_deref(), Some("ready"));
    assert_eq!(session.result.record().and_then(|record| record.get("volume")).and_then(DslValue::as_f64).map(|volume| (volume * 1e6).round()), Some(15e6));
    assert_eq!(session.result.consumed(), ["a".to_string(), "b".to_string()]);
    let drawn = preview_display_items(&session, Terminology::Native, Locale::En).into_iter().any(|item| item.get("kind").and_then(DslValue::as_str) == Some("result"));
    assert!(drawn, "the result is part of the display");
    assert!(apply_event(&mut session, "confirm", None));
    attach(&mut session, window);
    let Some(CommitOutcome::Replace(shown)) = commit_session(&mut Brep::new(), &session, &scene, 6, |_| panic!("the shown edit is taken, nothing is built again")) else { panic!("a replacement") };
    assert!(matches!(&shown.created[0].object.label, CadObjectName::Interaction { ordinal: 7, .. }), "the name counts from the document: {:?}", shown.created[0].object.label);
    session.result = Default::default();
    let Some(CommitOutcome::Replace(built)) = commit_session(&mut Brep::new(), &session, &scene, 6, next_id) else { panic!("a replacement") };
    assert_eq!((shown.consumed, &shown.created[0].geometry), (built.consumed, &built.created[0].geometry), "computed at once or in slices, the same body");
    forget(window);
}

#[semio_framework_async_macros::async_test]
async fn new_operands_drop_the_running_edit_and_cancelling_drops_everything() {
    let (scene, window) = (two_boxes(), "result-law-cancel");
    let mut session = uniting(&scene, window, &["a", "b"]);
    want(window, Some(&session));
    assert!(take_hop(window));
    landed(window);
    let _ = run_slice(window, &|| std::sync::Arc::new(scene.clone()), &next_id);
    pick_for_tool(&mut session, &scene, "b", None);
    want(window, Some(&session));
    assert_eq!(run_hops(window, &scene), Slice::Settled { armed: false });
    attach(&mut session, window);
    assert_eq!(session.result.record().and_then(|record| record.get("refused")).and_then(DslValue::as_str), Some("union-needs-two"), "the answer belongs to the new operands");
    let refusal = step_refusal(&session).expect("a failed preview explains itself before confirmation");
    assert_eq!(refusal.reason, RefusalReason::UnionNeedsTwo);
    assert_eq!(refusal.text(Terminology::Native, Locale::En), "a union needs at least two solids");
    assert_eq!(refusal.text(Terminology::Native, Locale::De), "eine Vereinigung braucht mindestens zwei Volumenkörper");
    pick_for_tool(&mut session, &scene, "b", None);
    want(window, Some(&session));
    attach(&mut session, window);
    assert!(step_refusal(&session).is_none(), "the previous refusal cannot follow the corrected operands");
    want(window, None);
    assert!(!take_hop(window), "a cancelled tool asks for no hop");
    assert_eq!(run_slice(window, &|| panic!("no scene is read for a cancelled tool"), &next_id), Slice::Idle);
}

#[semio_framework_async_macros::async_test]
async fn a_changed_scene_starts_the_edit_again() {
    let (before, window) = (two_boxes(), "result-law-scene");
    want(window, Some(&uniting(&before, window, &["a", "b"])));
    assert!(take_hop(window));
    landed(window);
    let _ = run_slice(window, &|| std::sync::Arc::new(before.clone()), &next_id);
    let boxes = [("a", [0.0; 3]), ("b", [1.0, 0.0, 0.0])].map(|(id, origin)| object(id, "spatial.shape.primitive.box", origin, [2.0; 3]));
    let after = CommitScene::new(boxes.to_vec(), None);
    let mut session = uniting(&after, window, &["a", "b"]);
    attach_scene(&mut session, scene_index(0x7e57_0002, || after.clone()));
    attach(&mut session, window);
    assert_eq!(status(&session).as_deref(), Some("computing"), "a result of the earlier scene is not offered");
    want(window, Some(&session));
    assert_eq!(run_hops(window, &after), Slice::Settled { armed: false });
    attach(&mut session, window);
    assert_eq!(session.result.record().and_then(|record| record.get("volume")).and_then(DslValue::as_f64).map(|volume| (volume * 1e6).round()), Some(12e6));
    forget(window);
}

#[semio_framework_async_macros::async_test]
async fn a_refused_result_keeps_the_tool_open() {
    let boxes = [("a", [0.0; 3]), ("far", [6.0, 0.0, 0.0])].map(|(id, origin)| object(id, "spatial.shape.primitive.box", origin, [2.0; 3]));
    let scene = CommitScene::new(boxes.to_vec(), None);
    let mut session = start_session("solid.booleanIntersection", CadPaneId::Shape).expect("session");
    attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(&scene)));
    assert!(apply_event(&mut session, "start", None));
    pick_for_tool(&mut session, &scene, "a", None);
    assert!(apply_event(&mut session, "confirm", None));
    pick_for_tool(&mut session, &scene, "far", None);
    let picking = session.state.clone();
    assert!(apply_event(&mut session, "confirm", None));
    assert!(at_end(&session));
    let run = commit_run(&mut Brep::new(), &session, &scene, 0, next_id);
    assert!(matches!(run.outcomes.as_slice(), [CommitOutcome::Rejected(refusal)] if refusal.reason == RefusalReason::EmptyShape), "{:?}", run.outcomes);
    let open = run.resumed.expect("the tool stays open");
    assert_eq!((open.state, open.context, run.restarted), (picking, session.context, false));
}

#[semio_framework_async_macros::async_test]
async fn dragging_a_radius_keeps_showing_the_last_result() {
    let (scene, window) = (CommitScene::new(vec![object("block", "spatial.shape.primitive.box", [0.0; 3], [4.0, 3.0, 2.0])], None), "result-law-drag");
    let mut session = start_session("edit.fillet", CadPaneId::Shape).expect("session");
    attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(&scene)));
    assert!(apply_event(&mut session, "start", None));
    pick_for_tool(&mut session, &scene, "block.edge.0", None);
    assert!(apply_event(&mut session, "confirm", None));
    let resize = |session: &mut CadEngagementScratch, radius: f64| {
        assert!(apply_event(session, "set.radius", Some(&DslValue::float(radius))));
        want(window, Some(session));
    };
    resize(&mut session, 0.2);
    assert_eq!(run_hops(window, &scene), Slice::Settled { armed: false });
    resize(&mut session, 0.3);
    attach(&mut session, window);
    assert_eq!(status(&session).as_deref(), Some("computing"));
    let stale = preview_display_items(&session, Terminology::Native, Locale::En).into_iter().find(|item| item.get("kind").and_then(DslValue::as_str) == Some("result")).expect("the last result stays");
    assert_eq!(stale.get("tone").and_then(DslValue::as_str), Some("warning"));
    for radius in [0.31, 0.32, 0.33] {
        resize(&mut session, radius);
    }
    assert_eq!(run_hops(window, &scene), Slice::Settled { armed: false }, "only the latest radius is left to compute");
    attach(&mut session, window);
    let removed = session.result.record().and_then(|record| record.get("volumeChange")).and_then(DslValue::as_f64).expect("volume change");
    let length = scene.component("block.edge.0").map(|edge| norm(sub(edge.points[0], edge.points[1]))).expect("edge");
    assert!((removed + 0.33 * 0.33 * (1.0 - std::f64::consts::FRAC_PI_4) * length).abs() < 1e-5, "{removed}");
    forget(window);
}

/// ⏱️ What one pointer move pays for a live result: the evaluated parameters and a key, never the kernel.
#[semio_framework_async_macros::async_test]
#[ignore = "timing"]
async fn asking_for_a_result_stays_far_below_a_frame() {
    let (scene, window) = (two_boxes(), "result-law-timing");
    let session = uniting(&scene, window, &["a", "b"]);
    let mut spent: Vec<u128> = (0..1_000)
        .map(|_| {
            let started = std::time::Instant::now();
            want(window, Some(&session));
            started.elapsed().as_micros()
        })
        .collect();
    spent.sort_unstable();
    assert!(spent[950] < 1_000, "p95 {} µs", spent[950]);
    forget(window);
}
