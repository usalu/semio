use super::*;
use crate::editor::fem2d::interaction::fem2d_layer_to_canvas;
use crate::editor::fem2d::interaction::FEM2D_GRANULARITY_NODE;
use crate::editor::fem2d::interaction::find_node_2d;
use crate::editor::fem2d::interaction::screen_2d;

/// 🪟️ Any Canvas2d window kind: the gesture store is window-kind agnostic.
const WINDOW_KIND_ID: &str = "fem2d-model";
/// 🧍️ The body key the addressed window refreshes under.
const BODY_KEY: &str = "fem2d.play.model";
use semio_os_kernel::Viewport2d;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::HistoryView;
use semio_plugin::NoConfig;
use semio_plugin::ViewModel;
use semio_plugin::ViewWindowInstance;
use pack::snapshot::ArtifactDsl;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

const CANVAS_WIDTH: f64 = 800.0;
const CANVAS_HEIGHT: f64 = 600.0;

#[test]
fn selection_gesture_reproduces_language_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🧪️tests/🧫️fixtures/🔲️selection-drag.json")).expect("gesture fixture");
    let point = |value: &serde_json::Value| (value[0].as_f64().expect("x"), value[1].as_f64().expect("y"));
    for case in fixture["cases"].as_array().expect("cases") {
        let start = point(&case["start"]);
        let mut gesture = Fem2dCanvasGesture { tracking: true, method: case["method"].as_str().expect("method").into(), canvas_points: vec![start], layer_points: vec![start], ..Default::default() };
        let samples = case["samples"].as_array().expect("samples").iter().map(point).collect::<Vec<_>>();
        append_gesture_samples(&mut gesture, &samples, &Viewport2d::default(), CANVAS_WIDTH, CANVAS_HEIGHT);
        append_gesture_samples(&mut gesture, &[point(&case["release"])], &Viewport2d::default(), CANVAS_WIDTH, CANVAS_HEIGHT);
        let expected = case["retained"].as_array().expect("retained").iter().map(point).collect::<Vec<_>>();
        assert_eq!(gesture.canvas_points, expected, "{}", case["id"]);
        assert_eq!(gesture.active, case["active"].as_bool().expect("active"), "{}", case["id"]);
    }
}

fn demo() -> semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring {
    semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("the bundled demo fixture parses"))
}

fn addressed(utility: &str) -> ViewModel {
    ViewModel {
        window_id: Some("w".into()),
        window_instances: vec![ViewWindowInstance { id: "w".into(), window_kind_id: WINDOW_KIND_ID.into() }],
        active_utility_id: Some(utility.into()),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

#[test]
fn marquee_overlay_uses_canvas2d_path_segments() {
    let gesture = Fem2dCanvasGesture {
        tracking: true,
        active: true,
        method: "rectangle".to_string(),
        canvas_points: vec![(0.0, 0.0), (100.0, 80.0)],
        layer_points: vec![(0.0, 0.0), (100.0, 80.0)],
    };
    let layers = fem2d_marquee_overlay_layers(&gesture);
    assert_eq!(layers.len(), 1);
    let segments = layers[0].get("segments").and_then(|value| value.as_array()).expect("segments array");
    assert!(segments.iter().all(|segment| segment.get("kind").is_some()));
    assert_eq!(layers[0].get("role").and_then(|value| value.as_str()), Some("overlay"));
}

#[test]
fn marquee_hits_multiple_nodes_in_a_screen_rectangle() {
    let doc = demo();
    let camera = Viewport2d::default();
    let n1 = find_node_2d(&doc.nodes, "n1").expect("n1");
    let n2 = find_node_2d(&doc.nodes, "n2").expect("n2");
    let p1 = fem2d_layer_to_canvas(&camera, screen_2d(n1.x, n1.y), CANVAS_WIDTH, CANVAS_HEIGHT);
    let p2 = fem2d_layer_to_canvas(&camera, screen_2d(n2.x, n2.y), CANVAS_WIDTH, CANVAS_HEIGHT);
    let min_x = p1.0.min(p2.0) - 20.0;
    let max_x = p1.0.max(p2.0) + 20.0;
    let min_y = p1.1.min(p2.1) - 20.0;
    let max_y = p1.1.max(p2.1) + 20.0;
    let hits = fem2d_marquee_hits(&doc, &camera, "rectangle", &[(min_x, min_y), (max_x, max_y)], CANVAS_WIDTH, CANVAS_HEIGHT).expect("canonical marquee targets");
    assert!(hits.iter().any(|(granularity, id)| *granularity == FEM2D_GRANULARITY_NODE && id == "scope:1:4:node2:n1"));
    assert!(hits.iter().any(|(granularity, id)| *granularity == FEM2D_GRANULARITY_NODE && id == "scope:1:4:node2:n2"));
}

#[test]
fn crossing_marquee_picks_the_inside_of_a_region_edge_support() {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring;
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemRegion, FemSupport};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("support-marquee.json")).unwrap();
    let mut snapshot = demo().to_reference();
    snapshot.regions.push(FemRegion {
        id: "marquee-region".into(),
        name: "Marquee region".into(),
        outline: serde_json::from_value(fixture["outline"].clone()).unwrap(),
        holes: Vec::new(),
        thickness: 0.2,
        material_id: snapshot.materials[0].id.clone(),
        mesh_size: None,
    });
    let support: FemSupport = semio_framework_pack_json::from_json_str(
        &fixture["support"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap();
    let target = crate::editor::fem2d::interaction::fem2d_entity_target_id(FEM2D_GRANULARITY_SUPPORT, &support.id).unwrap();
    snapshot.supports.push(support);
    let doc = Fem2dSnapshotRetiring::new(Fem2dSnapshot::from_reference(snapshot).unwrap());
    let camera = Viewport2d::default();
    let corners: [[f64; 2]; 2] = serde_json::from_value(fixture["window"].clone()).unwrap();
    let [a, b] = corners.map(|[x, y]| fem2d_layer_to_canvas(&camera, screen_2d(x, y), CANVAS_WIDTH, CANVAS_HEIGHT));
    for (corners, expected) in [([a, b], "enclosing"), ([b, a], "crossing")] {
        let hits = fem2d_marquee_hits(&doc, &camera, "rectangle", &corners, CANVAS_WIDTH, CANVAS_HEIGHT).unwrap();
        assert_eq!(hits.iter().any(|(kind, id)| *kind == FEM2D_GRANULARITY_SUPPORT && id == &target), fixture[expected].as_bool().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn marquee_drag_commits_on_pointer_up() {
    let doc = demo();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let model = addressed(FEM2D_UTILITY_SELECT_MARQUEE);
    let camera = Viewport2d::default();
    let start = (12.0, 12.0);
    let end = (CANVAS_WIDTH - 12.0, CANVAS_HEIGHT - 12.0);
    pointer_down(view.snapshot, &camera, &model, BODY_KEY, start.0, start.1, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    pointer_move(view.snapshot, &camera, &model, BODY_KEY, &[end], CANVAS_WIDTH, CANVAS_HEIGHT).expect("move");
    let emit = pointer_up(view.snapshot, &camera, &model, BODY_KEY, end.0, end.1, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", false).expect("up");
    let Some(semio_framework::kernel::Effect::ReplayShellCommand { args, .. }) = emit.effects.first() else { panic!("marquee commits through interactionSelect") };
    let args = args.as_ref().expect("args");
    assert_eq!(args.get("method").and_then(semio_framework_value::DslValue::as_str), Some("rectangle"));
    assert!(args.get("targets").and_then(semio_framework_value::DslValue::as_str).is_some_and(|raw| raw.contains("n1") && raw.contains("n2")));
    let _ = (&view, &cfg);
}

//#region 🧪️BatchedSamples
const LASSO_PATH: [(f64, f64); 4] = [(40.0, 40.0), (400.0, 40.0), (400.0, 500.0), (40.0, 500.0)];

#[test]
fn a_batch_of_samples_builds_the_same_lasso_polyline_as_separate_moves() {
    let doc = demo();
    let camera = Viewport2d::default();
    let start = (12.0, 12.0);

    let separate = addressed(FEM2D_UTILITY_SELECT_LASSO);
    pointer_down(&doc, &camera, &separate, BODY_KEY, start.0, start.1, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    for sample in LASSO_PATH {
        pointer_move(&doc, &camera, &separate, BODY_KEY, &[sample], CANVAS_WIDTH, CANVAS_HEIGHT).expect("move");
    }
    let one_per_event = gesture_for_window("w");
    clear_gesture("w");

    let batched = addressed(FEM2D_UTILITY_SELECT_LASSO);
    pointer_down(&doc, &camera, &batched, BODY_KEY, start.0, start.1, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    let emit = pointer_move(&doc, &camera, &batched, BODY_KEY, &LASSO_PATH, CANVAS_WIDTH, CANVAS_HEIGHT).expect("batched move");
    let one_batch = gesture_for_window("w");
    clear_gesture("w");

    assert_eq!(one_batch, one_per_event, "four samples in one command trace the polyline four moves did");
    assert_eq!(one_batch.canvas_points.len(), 1 + LASSO_PATH.len(), "every sample joins the path");
    assert!(one_batch.active, "the threshold is judged against the last sample");
    assert!(matches!(emit.ui_scope, UiDirtyScope::Partial { .. }), "one refresh per batch");
    assert!(emit.effects.is_empty(), "a tracking move never hovers");
}

#[test]
fn a_rectangle_batch_reads_its_last_sample() {
    let doc = demo();
    let camera = Viewport2d::default();
    let model = addressed(FEM2D_UTILITY_SELECT_MARQUEE);
    pointer_down(&doc, &camera, &model, BODY_KEY, 12.0, 12.0, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    let samples = [(200.0, 300.0), (600.0, 100.0), (CANVAS_WIDTH - 12.0, CANVAS_HEIGHT - 12.0)];
    pointer_move(&doc, &camera, &model, BODY_KEY, &samples, CANVAS_WIDTH, CANVAS_HEIGHT).expect("batched move");
    let gesture = gesture_for_window("w");
    assert_eq!(gesture.canvas_points.len(), 2, "rectangle tracking retains only its endpoints");
    assert_eq!(gesture.layer_points.len(), 2);
    let layers = fem2d_marquee_overlay_layers(&gesture);
    clear_gesture("w");
    assert_eq!(layers.len(), 1);
    let segments = layers[0].get("segments").and_then(|value| value.as_array()).expect("segments");
    let corner = segments.get(2).and_then(|segment| segment.get("to")).and_then(|value| value.as_array()).expect("far corner");
    let expected = canvas_to_layer(&camera, CANVAS_WIDTH - 12.0, CANVAS_HEIGHT - 12.0, CANVAS_WIDTH, CANVAS_HEIGHT);
    assert!((corner[0].as_f64().unwrap() - expected.0).abs() < 1e-9 && (corner[1].as_f64().unwrap() - expected.1).abs() < 1e-9, "the rectangle spans start → LAST sample, not an intermediate one");
    let hits = fem2d_marquee_hits(&doc, &camera, &gesture.method, &gesture.canvas_points, CANVAS_WIDTH, CANVAS_HEIGHT).expect("canonical marquee targets");
    assert!(hits.iter().any(|(_, id)| id == "scope:1:4:node2:n1") && hits.iter().any(|(_, id)| id == "scope:1:4:node2:n2"));
}

#[test]
fn rectangle_release_coordinates_complete_a_drag_without_a_move() {
    let doc = demo();
    let camera = Viewport2d::default();
    let model = addressed(FEM2D_UTILITY_SELECT_MARQUEE);
    pointer_down(&doc, &camera, &model, BODY_KEY, 12.0, 12.0, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    let emit = pointer_up(&doc, &camera, &model, BODY_KEY, CANVAS_WIDTH - 12.0, CANVAS_HEIGHT - 12.0, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", false).expect("up");
    let Some(semio_framework::kernel::Effect::ReplayShellCommand { args: Some(args), .. }) = emit.effects.first() else { panic!("selection effect") };
    assert_eq!(args.get("method").and_then(semio_framework_value::DslValue::as_str), Some("rectangle"));
    assert!(args.get("targets").and_then(semio_framework_value::DslValue::as_str).is_some_and(|raw| raw.contains("n1") && raw.contains("n2")));
    assert_eq!(gesture_for_window("w"), Fem2dCanvasGesture::default());
    
}

#[test]
fn empty_modified_picks_preserve_the_requested_merge() {
    let doc = demo();
    let camera = Viewport2d::default();
    let model = addressed(FEM2D_UTILITY_SELECT_DIRECT);
    for merge in ["replace", "additive", "subtractive", "invertive"] {
        let emit = pointer_down(&doc, &camera, &model, BODY_KEY, -1000.0, -1000.0, CANVAS_WIDTH, CANVAS_HEIGHT, 0, merge).expect("down");
        let Some(semio_framework::kernel::Effect::ReplayShellCommand { args: Some(args), .. }) = emit.effects.first() else { panic!("selection effect") };
        assert_eq!(args.get("merge").and_then(semio_framework_value::DslValue::as_str), Some(merge));
    }
}

#[test]
fn enclosing_lasso_requires_the_entire_member_and_crossing_selects_it() {
    let lasso = selection_polygon("lasso", &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
    assert!(!entity_in_marquee(&lasso, true, (5.0, 5.0), Some(((-2.0, 5.0), (12.0, 5.0)))));
    assert!(entity_in_marquee(&lasso, false, (5.0, 5.0), Some(((-2.0, 5.0), (12.0, 5.0)))));
}

#[test]
fn rectangle_endpoints_ignore_intermediate_excursions() {
    let polygon = selection_polygon("rectangle", &[(0.0, 0.0), (100.0, 100.0), (10.0, 10.0)]);
    assert!(!entity_in_marquee(&polygon, true, (50.0, 50.0), None));
}

#[test]
fn a_cancelled_release_selects_nothing_and_leaves_no_gesture() {
    let doc = demo();
    let camera = Viewport2d::default();
    let model = addressed(FEM2D_UTILITY_SELECT_MARQUEE);
    let end = (CANVAS_WIDTH - 12.0, CANVAS_HEIGHT - 12.0);
    pointer_down(&doc, &camera, &model, BODY_KEY, 12.0, 12.0, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    pointer_move(&doc, &camera, &model, BODY_KEY, &[end], CANVAS_WIDTH, CANVAS_HEIGHT).expect("move");
    assert!(gesture_for_window("w").active, "the marquee is live before the cancel");
    let emit = pointer_up(&doc, &camera, &model, BODY_KEY, end.0, end.1, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", true).expect("cancel");
    assert!(emit.effects.is_empty(), "a cancel never selects or picks");
    assert!(emit.artifact_mutations.is_empty() && emit.window_config_mutations.is_empty());
    assert!(matches!(emit.ui_scope, UiDirtyScope::Partial { .. }), "the overlay is refreshed away");
    assert_eq!(gesture_for_window("w"), Fem2dCanvasGesture::default(), "no gesture survives a cancel");

    let direct = addressed(FEM2D_UTILITY_SELECT_DIRECT);
    let n1 = find_node_2d(&doc.nodes, "n1").expect("n1");
    let (x, y) = fem2d_layer_to_canvas(&camera, screen_2d(n1.x, n1.y), CANVAS_WIDTH, CANVAS_HEIGHT);
    let emit = pointer_up(&doc, &camera, &direct, BODY_KEY, x, y, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", true).expect("cancel");
    assert!(emit.effects.is_empty(), "no pick on a cancelled release");
}
/// 🪶️ A plain pick press asks for no refresh of its own (the applied `interactionSelect` declares the scope it earns), and the release that follows tracks no gesture: no effect, no refresh.
#[test]
fn a_plain_pick_press_and_its_untracked_release_ask_for_no_refresh_of_their_own() {
    let doc = demo();
    let camera = Viewport2d::default();
    let direct = addressed(FEM2D_UTILITY_SELECT_DIRECT);
    let n1 = find_node_2d(&doc.nodes, "n1").expect("n1");
    let (x, y) = fem2d_layer_to_canvas(&camera, screen_2d(n1.x, n1.y), CANVAS_WIDTH, CANVAS_HEIGHT);
    let pressed = pointer_down(&doc, &camera, &direct, BODY_KEY, x, y, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
    assert_eq!(pressed.effects.len(), 1, "the press carries the pick");
    assert_eq!(pressed.ui_scope, UiDirtyScope::None);
    let released = pointer_up(&doc, &camera, &direct, BODY_KEY, x, y, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", false).expect("up");
    assert!(released.effects.is_empty() && released.artifact_mutations.is_empty() && released.window_config_mutations.is_empty());
    assert_eq!(released.ui_scope, UiDirtyScope::None);
    let cancelled = pointer_up(&doc, &camera, &direct, BODY_KEY, x, y, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", true).expect("cancel");
    assert_eq!(cancelled.ui_scope, UiDirtyScope::None, "a cancel with no gesture has no overlay to clear");
}

/// 🪶️ A hover over the canvas asks for no refresh of its own: the applied `interactionHover` declares the narrow pointer-transient scope, and a `Full` carrier would absorb it and repaint every window and panel for every pointer move.
#[test]
fn a_hover_move_asks_for_no_refresh_of_its_own() {
    let doc = demo();
    let camera = Viewport2d::default();
    let direct = addressed(FEM2D_UTILITY_SELECT_DIRECT);
    let n1 = find_node_2d(&doc.nodes, "n1").expect("n1");
    let (x, y) = fem2d_layer_to_canvas(&camera, screen_2d(n1.x, n1.y), CANVAS_WIDTH, CANVAS_HEIGHT);
    let moved = pointer_move(&doc, &camera, &direct, BODY_KEY, &[(x, y)], CANVAS_WIDTH, CANVAS_HEIGHT).expect("move");
    assert_eq!(moved.effects.len(), 1, "the move carries the hover");
    assert_eq!(moved.ui_scope, UiDirtyScope::None);
}

//#endregion 🧪️BatchedSamples

/// 🖱️ The 2D camera binding the host reads from the meta layer: right drag always pans, a plain left drag pans only under the direct-select utility, so marquee and lasso keep the left button.
#[test]
fn the_meta_layer_declares_which_buttons_pan() {
    let direct = fem2d_canvas_meta_utility_layer(FEM2D_UTILITY_SELECT_DIRECT);
    assert_eq!((direct["leftDragPans"].as_bool(), direct["rightDragPans"].as_bool()), (Some(true), Some(true)));
    for utility in [FEM2D_UTILITY_SELECT_MARQUEE, FEM2D_UTILITY_SELECT_LASSO, FEM2D_UTILITY_TRANSFORM, FEM2D_UTILITY_PAN] {
        let layer = fem2d_canvas_meta_utility_layer(utility);
        assert_eq!((layer["leftDragPans"].as_bool(), layer["rightDragPans"].as_bool()), (Some(false), Some(true)), "{utility}");
    }
}

/// 🖱️ The pointer contract the shell reads: only the direct-select utility completes its work on the press, so its release matters only after a drag; every other utility needs its release.
#[test]
fn the_meta_layer_declares_that_only_direct_select_needs_no_release_without_a_move() {
    for utility in [FEM2D_UTILITY_SELECT_DIRECT, FEM2D_UTILITY_SELECT_MARQUEE, FEM2D_UTILITY_SELECT_LASSO, FEM2D_UTILITY_TRANSFORM, FEM2D_UTILITY_PAN] {
        let layer = fem2d_canvas_meta_utility_layer(utility);
        assert_eq!(layer["releaseAfterMove"].as_bool(), Some(utility == FEM2D_UTILITY_SELECT_DIRECT), "{utility}");
    }
}

/// 📦️ The shell previews a marquee or lasso itself, so the only guest command of the gesture is the release carrying the whole path: it selects what press + move + release selected, asks for no refresh and leaves no gesture behind.
#[test]
fn a_release_carrying_the_whole_path_selects_what_press_moves_and_release_selected_without_a_refresh() {
    let doc = demo();
    let camera = Viewport2d::default();
    let selected = |emit: &Emit<Fem2dMutation, NoConfigMutation>| {
        let Some(semio_framework::kernel::Effect::ReplayShellCommand { args: Some(args), .. }) = emit.effects.first() else { panic!("selection effect") };
        (args.get("method").and_then(semio_framework_value::DslValue::as_str).map(str::to_string), args.get("targets").and_then(semio_framework_value::DslValue::as_str).map(str::to_string))
    };
    for (utility, path) in [(FEM2D_UTILITY_SELECT_MARQUEE, vec![(12.0, 12.0), (CANVAS_WIDTH - 12.0, CANVAS_HEIGHT - 12.0)]), (FEM2D_UTILITY_SELECT_LASSO, [vec![(12.0, 12.0)], LASSO_PATH.to_vec()].concat())] {
        let tracked = addressed(utility);
        pointer_down(&doc, &camera, &tracked, BODY_KEY, path[0].0, path[0].1, CANVAS_WIDTH, CANVAS_HEIGHT, 0, "replace").expect("down");
        pointer_move(&doc, &camera, &tracked, BODY_KEY, &path[1..path.len() - 1], CANVAS_WIDTH, CANVAS_HEIGHT).expect("move");
        let last = *path.last().unwrap();
        let reference = pointer_up(&doc, &camera, &tracked, BODY_KEY, last.0, last.1, CANVAS_WIDTH, CANVAS_HEIGHT, "replace", false).expect("up");
        let carried = pointer_release(&doc, &camera, &addressed(utility), &path[..path.len() - 1], last.0, last.1, CANVAS_WIDTH, CANVAS_HEIGHT, "replace").expect("release");
        assert_eq!(selected(&carried), selected(&reference), "{utility}");
        assert_eq!(carried.ui_scope, UiDirtyScope::None, "{utility}: the shell clears its own preview");
        assert_eq!(gesture_for_window("w"), Fem2dCanvasGesture::default(), "{utility}: the guest tracked nothing");
    }
}

/// 📦️ A one-point path is a click under a selection utility: the release picks at its point.
#[test]
fn a_release_carrying_one_point_picks_at_it() {
    let doc = demo();
    let camera = Viewport2d::default();
    let n1 = find_node_2d(&doc.nodes, "n1").expect("n1");
    let (x, y) = fem2d_layer_to_canvas(&camera, screen_2d(n1.x, n1.y), CANVAS_WIDTH, CANVAS_HEIGHT);
    let emit = pointer_release(&doc, &camera, &addressed(FEM2D_UTILITY_SELECT_MARQUEE), &[(x, y)], x, y, CANVAS_WIDTH, CANVAS_HEIGHT, "replace").expect("release");
    let Some(semio_framework::kernel::Effect::ReplayShellCommand { args: Some(args), .. }) = emit.effects.first() else { panic!("selection effect") };
    assert_eq!(args.get("method").and_then(semio_framework_value::DslValue::as_str), Some("pick"));
    assert!(args.get("targets").and_then(semio_framework_value::DslValue::as_str).is_some_and(|raw| raw.contains("n1")));
}

/// 📦️ A utility that is no selection drag refuses a path quietly: no effect, no refresh.
#[test]
fn a_release_carrying_a_path_under_a_non_selection_utility_does_nothing() {
    let doc = demo();
    let emit = pointer_release(&doc, &Viewport2d::default(), &addressed(FEM2D_UTILITY_TRANSFORM), &[(12.0, 12.0)], 300.0, 300.0, CANVAS_WIDTH, CANVAS_HEIGHT, "replace").expect("release");
    assert!(emit.effects.is_empty() && emit.ui_scope == UiDirtyScope::None);
}

/// 🖱️ The meta layer names the shape the host previews itself and keeps from the guest until the release: marquee and lasso only.
#[test]
fn the_meta_layer_declares_the_drags_the_host_previews_locally() {
    for (utility, shape) in [(FEM2D_UTILITY_SELECT_MARQUEE, Some("rectangle")), (FEM2D_UTILITY_SELECT_LASSO, Some("lasso")), (FEM2D_UTILITY_SELECT_DIRECT, None), (FEM2D_UTILITY_TRANSFORM, None), (FEM2D_UTILITY_PAN, None)] {
        assert_eq!(fem2d_canvas_meta_utility_layer(utility)["localDrag"].as_str(), shape, "{utility}");
    }
}

#[test]
fn polygon_drafts_are_document_scoped_and_retire() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("polygon-owners.json")).unwrap();
    let documents = fixture["documents"].as_array().unwrap();
    let view = addressed(FEM2D_UTILITY_DRAW_REGION);
    let camera = Viewport2d::default();
    let instance = 71241;
    for document in documents {
        let owner = (instance, document.as_str().unwrap());
        for point in fixture["canvasPoints"].as_array().unwrap() {
            polygon_pointer_down(owner, &camera, &view, BODY_KEY, point[0].as_f64().unwrap(), point[1].as_f64().unwrap(), CANVAS_WIDTH, CANVAS_HEIGHT).unwrap();
        }
        assert_eq!(polygon_overlay_layers(owner, fixture["window"].as_str().unwrap()).len(), 4);
    }
    let first = (instance, documents[0].as_str().unwrap());
    let second = (instance, documents[1].as_str().unwrap());
    polygon_cancel(first, "w");
    assert!(polygon_overlay_layers(first, "w").is_empty());
    assert_eq!(polygon_overlay_layers(second, "w").len(), 4);
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    for _ in 0..10_000 {
        if !polygon_retirement_pending(instance, true) { return; }
        let cx = scope.cx();
        let grant = cx.retained_grant();
        polygon_retirement_step(instance, true, cx, grant).expect("funded polygon retirement");
    }
    panic!("polygon owners did not retire");
}
