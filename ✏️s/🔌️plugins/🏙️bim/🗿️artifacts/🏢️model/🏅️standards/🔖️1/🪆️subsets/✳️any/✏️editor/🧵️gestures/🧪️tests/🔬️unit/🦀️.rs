use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{GESTURE_KEYBINDINGS, GestureOwner, Raw, eye_of, grounded, pointer_of};
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening;
use semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world;
use semio_s_artifact_bim_model_bim::editor::bim::BimModelApp;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ColumnType, DoorType, Material, RoofType, SlabType, WindowType};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{DoorLeaves, Layer, LayerFunction, MaterialCategory, Profile, Rgb, Swing};
use semio_plugin::ArtifactEditor;
use semio_framework_test_fixtures::fixture_text;

use semio_s_artifact_bim_model_bim::editor::bim::fixture::*;

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Modifiers, Surface, ToolEvent};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Shape;

#[semio_framework_async_macros::async_test]
async fn every_utility_of_the_registry_arms_a_tool_that_owns_a_gesture() {
    for row in semio_s_artifact_bim_model_kit::editor::bim::utilities::UTILITIES.iter().filter(|row| row.id != "select") {
        let mut rig = match row.id {
            "component" => Rig::plan(row.id, furnished()),
            "viewport" => Rig::on(row.id, model(), Surface::Sheet { sheet: "sh-any".into() }),
            _ => Rig::plan(row.id, model()),
        };
        let before = rig.snapshot.clone();
        rig.mv(1.0, 1.0);
        assert_eq!(rig.snapshot, before, "{}: a move never writes", row.id);
        assert!(!rig.preview.marks.is_empty() || matches!(row.id, "move" | "rotate" | "window" | "door" | "opening" | "slab-walls" | "split-wall" | "copy" | "mirror" | "array" | "array-radial" | "offset" | "trim" | "extend" | "align" | "split" | "sweep" | "column-tilt" | "curtain-grid" | "curtain-cell"), "{} shows the snapped pointer", row.id);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_hotkeys_cover_the_specified_tools_and_each_arms_an_existing_command() {
    let bindings = semio_s_artifact_bim_model_kit::editor::bim::utilities::keybindings();
    for (key, utility) in [("w", "wall"), ("c", "column"), ("b", "beam"), ("s", "slab"), ("r", "roof"), ("n", "window"), ("d", "door"), ("t", "stair"), ("l", "railing"), ("p", "space"), ("g", "grid"), ("m", "measure"), ("v", "select"), ("e", "move"), ("q", "rotate"), ("shift+s", "slab-walls"), ("shift+w", "split-wall"), ("k", "copy"), ("shift+k", "mirror"), ("y", "array"), ("shift+y", "array-radial"), ("f", "offset"), ("x", "trim"), ("shift+x", "extend"), ("z", "align"), ("shift+z", "split")] {
        let (_, action) = bindings.iter().find(|(keys, _)| *keys == key).unwrap_or_else(|| panic!("no hotkey {key}"));
        let command = semio_s_artifact_bim_model_bim::editor::bim::BimModelApp::command_from_action(action, &mut None, &mut None).unwrap_or_else(|error| panic!("{action}: {}", error.message));
        let armed = semio_s_artifact_bim_model_kit::editor::bim::utilities::UTILITIES.iter().find(|row| row.arm == Some(*action)).map(|row| row.id);
        assert_eq!(armed, Some(utility), "{key} arms {utility}");
        assert!(semio_s_artifact_bim_model_bim::editor::bim::BIM_TOOL_IDS.contains(&command.command_id()));
    }
    let keys: Vec<&str> = bindings.iter().map(|(keys, _)| *keys).collect();
    let mut unique = keys.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), keys.len(), "no hotkey is bound twice");
    assert_eq!(GESTURE_KEYBINDINGS, &[("escape", "canvasEscape"), ("enter", "canvasCommitDraft"), ("mod+arrowleft", "cursorLeft"), ("mod+arrowright", "cursorRight"), ("mod+arrowup", "cursorUp"), ("mod+arrowdown", "cursorDown"), ("mod+shift+arrowleft", "cursorLeftFar"), ("mod+shift+arrowright", "cursorRightFar"), ("mod+shift+arrowup", "cursorUpFar"), ("mod+shift+arrowdown", "cursorDownFar"), ("mod+enter", "cursorPlace")]);
}

#[semio_framework_async_macros::async_test]
async fn a_utility_switch_drops_the_gesture_in_progress_without_a_trace() {
    let mut owner = GestureOwner::default();
    let snapshot = model();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, |inference| inference.clone());
    let mut context = semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolContext::new(&snapshot, &inference, Surface::Plan { storey: "st-ground".into() }, "seed");
    let pointer = |x: f64| ToolEvent::Down(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Pointer { at: [x, 0.0], modifiers: Modifiers::default(), tolerance: PIXEL });
    owner.advance("w1", PLAN, "wall", &mut context, &pointer(0.0));
    let (_, preview) = owner.advance("w1", PLAN, "wall", &mut context, &ToolEvent::Move(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Pointer { at: [3.0, 0.0], modifiers: Modifiers::default(), tolerance: PIXEL }));
    assert!(preview.marks.iter().any(|mark| mark.shape == Shape::Label), "the chain shows its rubber band");
    let (step, preview) = owner.advance("w1", PLAN, "column", &mut context, &ToolEvent::Move(semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Pointer { at: [3.0, 0.0], modifiers: Modifiers::default(), tolerance: PIXEL }));
    assert!(step.mutations.is_empty() && !preview.marks.iter().any(|mark| mark.shape == Shape::Label), "the rubber band died with the utility");
    assert_eq!(owner.windows(), vec!["w1".to_string()]);
}

#[semio_framework_async_macros::async_test]
async fn the_owner_closes_empty() {
    let mut owner = GestureOwner::default();
    let snapshot = model();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, |inference| inference.clone());
    let mut context = semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolContext::new(&snapshot, &inference, Surface::Plan { storey: "st-ground".into() }, "seed");
    owner.advance("w1", PLAN, "wall", &mut context, &ToolEvent::Escape);
    assert!(!semio_plugin::ArtifactInstanceOperationOwner::terminal_is_empty(&owner));
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 4 };
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    assert!(matches!(semio_plugin::ArtifactInstanceOperationOwner::close_step(&mut owner, scope.cx(), grant), Ok(semio_plugin::PluginLifecycleStep::Complete(_))));
    assert!(semio_plugin::ArtifactInstanceOperationOwner::terminal_is_empty(&owner));
}

#[semio_framework_async_macros::async_test]
async fn the_preview_is_typed_state_that_equal_moves_share_and_a_default_one_shows_nothing() {
    let mut rig = Rig::plan("wall", model());
    rig.click(0.0, 0.0);
    rig.mv(3.0, 0.0);
    let shown = rig.preview.clone();
    rig.mv(3.0, 0.0);
    assert_eq!(rig.preview, shown, "the same pointer shows the same marks, so the window transient is left alone");
    rig.mv(4.0, 0.0);
    assert_ne!(rig.preview, shown);
    assert!(semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview::default().is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_coalesced_batch_follows_every_sample_and_shows_what_the_last_one_shows() {
    let mut single = Rig::plan("wall", model());
    single.click(0.0, 0.0);
    single.mv(3.0, 0.0);
    let mut batch = Rig::plan("wall", model());
    batch.click(0.0, 0.0);
    let step = batch.trail(&[[1.0, 0.0], [2.0, 0.5], [3.0, 0.0]]);
    assert!(step.mutations.is_empty() && step.refused.is_none(), "a batch of moves never writes");
    assert_eq!(batch.preview, single.preview, "the marks of a batch are the marks of its newest sample");
    assert_eq!(batch.session.cursor([9.0, 9.0]), [3.0, 0.0], "the pointer stands where the newest sample put it");
}

#[semio_framework_async_macros::async_test]
async fn the_3d_window_draws_in_the_plan_of_the_building_where_it_stands() {
    let mut snapshot = model();
    for building in snapshot.buildings.clone().keys() {
        let building = snapshot.buildings.get_mut(building).expect("a building");
        (building.origin.x, building.origin.y, building.rotation) = (1000.0, 0.0, std::f64::consts::FRAC_PI_2);
    }
    let raw = Raw { ground: Some([998.0, 3.0]), ..Raw::default() };
    let ground = grounded(&snapshot, &Surface::World { storey: "st-ground".into() }, &raw).ground.expect("a ground point");
    assert!((ground[0] - 3.0).abs() < 1e-9 && (ground[1] - 2.0).abs() < 1e-9, "the world point (998, 3) is plan (3, 2), got {ground:?}");
    let back = world::to_world(&snapshot, "st-ground", None, [ground[0], ground[1], 0.0]);
    assert!((back[0] - 998.0).abs() < 1e-9 && (back[1] - 3.0).abs() < 1e-9, "the marks float where the ray hit, got {back:?}");
    assert_eq!(grounded(&snapshot, &Surface::Plan { storey: "st-ground".into() }, &raw).ground, raw.ground, "a plan window already works in plan coordinates");
    let mut rig = Rig::plan("wall", model());
    rig.mv(1.0, 1.0);
    let painted = |snapshot: &ModelSnapshot| {
        let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, snapshot, Clone::clone);
        world::preview_items(snapshot, &inference, &world::config::BimWorldWindowConfig::default(), &rig.preview)
    };
    assert_ne!(painted(&snapshot), painted(&model()), "the preview moves with the building");
}

static PLACED_CASES: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🏗️placed-building/🔣️.json"));

fn placed_cases() -> serde_json::Value {
    serde_json::from_str((*PLACED_CASES)).expect("the committed cases")
}

fn triple_of(value: &serde_json::Value) -> [f64; 3] {
    [value[0].as_f64().expect("x"), value[1].as_f64().expect("y"), value[2].as_f64().expect("z")]
}

fn stood(mut snapshot: ModelSnapshot, case: &serde_json::Value) -> ModelSnapshot {
    let number = |key: &str| case[key].as_f64().expect("a number");
    for id in snapshot.buildings.clone().keys() {
        let building = snapshot.buildings.get_mut(id).expect("a building");
        [building.origin.x, building.origin.y] = point_of(&case["origin"]);
        (building.rotation, building.elevation) = (number("rotation"), number("buildingElevation"));
    }
    for id in snapshot.sites.clone().keys() {
        snapshot.sites.get_mut(id).expect("a site").elevation = number("siteElevation");
    }
    snapshot
}

fn seen_in(snapshot: &ModelSnapshot, ground: [f64; 2]) -> [f64; 2] {
    grounded(snapshot, &Surface::World { storey: "st-ground".into() }, &Raw { ground: Some(ground), ..Raw::default() }).ground.expect("a ground point")
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}

#[semio_framework_async_macros::async_test]
async fn a_column_dragged_in_3d_in_a_placed_building_stores_what_it_stores_unplaced_and_returns() {
    let cases = placed_cases();
    let plan = &cases["plan"];
    let mut drawn = Rig::plan("column", model());
    let before: Vec<String> = drawn.snapshot.columns.keys().cloned().collect();
    drawn.click(point_of(&plan["column"])[0], point_of(&plan["column"])[1]);
    let id = drawn.snapshot.columns.keys().find(|id| !before.contains(id)).cloned().expect("a column");
    let mut stored = Vec::new();
    for case in cases["cases"].as_array().expect("cases") {
        let snapshot = stood(drawn.snapshot.clone(), case);
        let original = snapshot.columns[&id].clone();
        let mut ctx = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx::default();
        ctx.window_kind = world::WINDOW_KIND_ID.into();
        ctx.world.framed = true;
        ctx.world.camera = store::Viewport3dOrbit { position: triple_of(&case["camera"]), target: triple_of(&case["target"]), zoom: 1.0, up: None };
        let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
        assert_eq!(inference.storey_levels["st-ground"].top_elevation, plan["columnTop"].as_f64().expect("top"));
        let (top, raised) = (seen_in(&snapshot, point_of(&case["columnTopSeen"])), seen_in(&snapshot, point_of(&case["columnRaisedSeen"])));
        let mut rig = Rig::on("select", snapshot.clone(), Surface::World { storey: "st-ground".into() });
        rig.selected = vec![id.clone()];
        rig.eye = eye_of(&ctx, &snapshot, &inference, &rig.selected);
        rig.down(top[0], top[1]);
        rig.mv(raised[0], raised[1]);
        rig.up(raised[0], raised[1]);
        let lifted = rig.snapshot.columns[&id].clone();
        assert_ne!(lifted, original, "the top is picked where it is seen: {}", case["name"]);
        rig.down(raised[0], raised[1]);
        rig.mv(top[0], top[1]);
        rig.up(top[0], top[1]);
        assert_eq!(rig.snapshot.columns[&id], original, "up and down again: {}", case["name"]);
        let (press, release) = (seen_in(&snapshot, point_of(&case["moveSeen"][0])), seen_in(&snapshot, point_of(&case["moveSeen"][1])));
        rig.eye = None;
        rig.down(press[0], press[1]);
        rig.mv(release[0], release[1]);
        rig.up(release[0], release[1]);
        let moved = [rig.snapshot.columns[&id].position.x, rig.snapshot.columns[&id].position.y];
        rig.down(release[0], release[1]);
        rig.mv(press[0], press[1]);
        rig.up(press[0], press[1]);
        let back = [rig.snapshot.columns[&id].position.x, rig.snapshot.columns[&id].position.y];
        assert!(near(back, [original.position.x, original.position.y]), "there and back: {} {back:?}", case["name"]);
        stored.push((lifted.base_offset, lifted.top, moved));
    }
    assert_eq!((stored[0].0, &stored[0].1), (stored[1].0, &stored[1].1), "the same heights are stored wherever the building stands");
    assert!(near(stored[0].2, stored[1].2) && !near(stored[0].2, point_of(&plan["column"])), "the same position is stored wherever the building stands: {stored:?}");
}

#[semio_framework_async_macros::async_test]
async fn the_working_plane_stands_on_the_floor_of_the_placed_storey_so_drawing_stores_the_unplaced_coordinates() {
    let cases = placed_cases();
    for case in cases["cases"].as_array().expect("cases") {
        let snapshot = stood(model(), case);
        let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
        let height = world::working_plane(&snapshot, &inference, &world::config::BimWorldWindowConfig::default()).origin[2];
        assert!((height - case["plane"].as_f64().expect("plane")).abs() < 1e-9, "site, building and storey elevation: {} {height}", case["name"]);
        let camera = triple_of(&case["camera"]);
        let mut rig = Rig::on("wall", snapshot.clone(), Surface::World { storey: "st-ground".into() });
        for floor in case["wallFloor"].as_array().expect("points") {
            let floor = triple_of(floor);
            let reach = (camera[2] - height) / (camera[2] - floor[2]);
            let at = seen_in(&snapshot, [camera[0] + reach * (floor[0] - camera[0]), camera[1] + reach * (floor[1] - camera[1])]);
            rig.click(at[0], at[1]);
        }
        let wall = rig.snapshot.walls.values().next().expect("the drawn wall");
        let (start, end) = plane::axis_ends(&wall.axis);
        assert!(near(start, point_of(&cases["plan"]["walls"][0])) && near(end, point_of(&cases["plan"]["walls"][1])), "stored in plan coordinates: {} {start:?} {end:?}", case["name"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn pointers_convert_from_pixels_in_every_surface() {
    let mut ctx = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx::default();
    ctx.plan.viewport = store::Viewport2d { x: 0.0, y: 0.0, zoom: 40.0 };
    ctx.section.viewport = store::Viewport2d { x: 5.0, y: -1.5, zoom: 40.0 };
    let raw = Raw { x: 440.0, y: 260.0, width: 800.0, height: 600.0, ..Raw::default() };
    let plan = pointer_of(&ctx, &Surface::Plan { storey: String::new() }, 0.025, &raw);
    assert_eq!(plan.at, [1.0, 1.0], "the press at (440, 260) of an 800 by 600 plan is model (1, 1)");
    let section = pointer_of(&ctx, &Surface::Section { start: [0.0, 0.0], end: [10.0, 0.0] }, 0.025, &raw);
    assert_eq!(section.at, [6.0, 2.5], "section u runs along the line and v up: v = -(canvas y)");
}

#[semio_framework_async_macros::async_test]
async fn drawing_four_walls_placing_a_window_and_dragging_the_storey_top_re_infers_the_walls_and_the_window_frame() {
    let mut walls = Rig::plan("wall", model());
    for (x, y) in [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)] {
        walls.down(x, y);
    }
    walls.down(0.0, 0.0);
    assert_eq!(walls.snapshot.walls.len(), 4, "five clicks draw four walls and close the loop");
    let mut windows = Rig::plan("window", walls.snapshot.clone());
    let placed = windows.down(3.0, 0.0);
    assert_eq!(placed.mutations.len(), 1);
    let opening = windows.snapshot.openings.keys().next().expect("the window").clone();
    let infer = |snapshot: &ModelSnapshot| semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, snapshot, |inference| inference.clone());
    let before = infer(&windows.snapshot);
    assert!(before.wall_layout.values().all(|layout| (layout.height - 3.0).abs() < 1e-9), "every wall starts as high as its 3 m storey");
    assert!((before.opening_frames[&opening].host_height - 3.0).abs() < 1e-9 && before.opening_frames[&opening].valid);
    let mut section = Rig::on("select", windows.snapshot.clone(), Surface::Section { start: [0.0, 0.0], end: [6.0, 0.0] });
    section.down(3.0, 3.0);
    section.mv(3.0, 3.5);
    let step = section.up(3.0, 3.5);
    assert!(matches!(step.mutations.as_slice(), [semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::SetStoreyHeight(set)] if set.id == "st-ground" && (set.height - 3.5).abs() < 1e-9), "the handle writes exactly one set-storey-height, got {:?}", step.mutations);
    let after = infer(&section.snapshot);
    assert!(after.wall_layout.values().all(|layout| (layout.height - 3.5).abs() < 1e-9), "the four walls follow the storey");
    assert!((after.opening_frames[&opening].host_height - 3.5).abs() < 1e-9, "the window frame follows its host");
    assert_eq!(section.snapshot.walls, windows.snapshot.walls, "no wall was touched: the heights are inferred, never stored");
    assert!((after.storey_levels["st-first"].elevation - 3.5).abs() < 1e-9, "the storey above is lifted too");
}

static GESTURE_CASES: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🛠️gestures/🔣️.json"));

fn point_of(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")]
}

fn ring_of(value: &serde_json::Value) -> Vec<[f64; 2]> {
    value.as_array().expect("a ring").iter().map(point_of).collect()
}

fn same_ring(left: &[[f64; 2]], right: &[[f64; 2]]) -> bool {
    left.len() == right.len() && (0..left.len()).any(|shift| (0..left.len()).all(|index| semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::dist(left[(index + shift) % left.len()], right[index]) < 1e-9))
}

#[semio_framework_async_macros::async_test]
async fn the_cases_the_third_party_oracle_wrote_replay_through_the_tools_to_the_same_numbers() {
    let cases: serde_json::Value = serde_json::from_str((*GESTURE_CASES)).expect("the committed cases");
    let each = |key: &str| cases[key].as_array().unwrap_or_else(|| panic!("cases {key}")).clone();
    for case in each("arcs") {
        let bulge = semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::bulge_through(point_of(&case["start"]), point_of(&case["through"]), point_of(&case["end"])).expect("an arc");
        assert!((bulge - case["bulge"].as_f64().expect("bulge")).abs() < 1e-9, "arc {case}: {bulge}");
    }
    for case in each("projections") {
        let axis = semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_of(point_of(&case["axis"]["start"]), point_of(&case["axis"]["end"]), 0.0);
        let found = semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::project(&axis, point_of(&case["point"]));
        assert!((found.offset - case["offset"].as_f64().expect("offset")).abs() < 1e-9 && (found.distance - case["distance"].as_f64().expect("distance")).abs() < 1e-9, "projection {case}");
        assert_eq!(found.side.signum() as i64, case["side"].as_i64().expect("side"), "side of {case}");
    }
    for case in each("rectangles") {
        let ring = semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::rectangle(point_of(&case["a"]), point_of(&case["b"]));
        assert!(same_ring(&ring, &ring_of(&case["ring"])) && (plane::signed_area(&ring) - case["area"].as_f64().expect("area")).abs() < 1e-9, "rectangle {case}");
    }
    for case in each("counter_clockwise") {
        let ring = semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::counter_clockwise(ring_of(&case["ring"]));
        assert!(same_ring(&ring, &ring_of(&case["expected"])) && (plane::signed_area(&ring) - case["area"].as_f64().expect("area")).abs() < 1e-9, "orientation {case}");
    }
    for case in each("windows") {
        let offset = semio_s_artifact_bim_model_coordination::editor::bim::gestures::opening::fitted_offset(case["length"].as_f64().expect("length"), case["width"].as_f64().expect("width"), case["foot"].as_f64().expect("foot"));
        assert_eq!(offset.map(|value| (value * 1e9).round()), case["offset"].as_f64().map(|value| (value * 1e9).round()), "window {case}");
    }
    for case in each("heights") {
        let elevation = case["elevation"].as_f64().expect("elevation");
        let storey = if elevation == 0.0 { "st-ground" } else { "st-first" };
        let top = elevation + room().storeys[storey].height;
        let mut rig = Rig::on("select", room(), Surface::Section { start: [0.0, 0.0], end: [8.0, 0.0] });
        rig.down(4.0, top);
        let step = rig.up(4.0, case["pointer"].as_f64().expect("pointer"));
        let [semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::SetStoreyHeight(set)] = step.mutations.as_slice() else { panic!("a set-storey-height for {case}, got {:?}", step.mutations) };
        assert!((set.height - case["height"].as_f64().expect("height")).abs() < 1e-9 && set.id == storey, "height {case}: {}", set.height);
    }
    for case in each("rotations") {
        let mut rig = Rig::plan("rotate", room());
        rig.selected = vec!["w-south".into()];
        let (pivot, reference, target) = (point_of(&case["pivot"]), point_of(&case["reference"]), point_of(&case["target"]));
        rig.click(pivot[0], pivot[1]);
        rig.click(reference[0], reference[1]);
        let step = rig.click(target[0], target[1]);
        let [semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::RotateElements(turned)] = step.mutations.as_slice() else { panic!("a rotate-elements for {case}, got {:?}", step.mutations) };
        assert!((turned.angle - case["angle"].as_f64().expect("angle")).abs() < 1e-9, "rotation {case}: {}", turned.angle);
    }
}

//#region 🔖️ModifyPreviews
fn modify_scene() -> ModelSnapshot {
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Phase, Point2, Vertex};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Beam, Slab, Wall};
    let mut snapshot = room();
    let line = |start: (f64, f64), end: (f64, f64)| Axis::Line { start: Point2 { x: start.0, y: start.1 }, end: Point2 { x: end.0, y: end.1 } };
    let wall = |axis: Axis, name: &str| Wall { axis, name: name.into(), ..snapshot.walls["w-south"].clone() };
    let (long, short) = (wall(line((0.0, 3.0), (10.0, 3.0)), "Long"), wall(line((1.0, 4.0), (5.0, 4.0)), "Short"));
    snapshot.walls.cold_insert("w-long".into(), long);
    snapshot.walls.cold_insert("w-short".into(), short);
    snapshot.beams.cold_insert("b-1".into(), Beam { storey: "st-ground".into(), beam_type: "bm-20".into(), axis: Axis::Line { start: Point2 { x: 0.0, y: 2.0 }, end: Point2 { x: 8.0, y: 2.0 } }, top_offset: 0.0, end_top_offset: None, phase: Phase::New, name: "Beam".into() });
    let corner = |x: f64, y: f64| Vertex { point: Point2 { x, y }, bulge: 0.0 };
    snapshot.slabs.cold_insert("sl-1".into(), Slab { storey: "st-ground".into(), slab_type: "sl-200".into(), boundary: vec![corner(0.0, 0.0), corner(8.0, 0.0), corner(8.0, 6.0), corner(0.0, 6.0)], holes: Vec::new(), offset: 0.0, slope: None, phase: Phase::New, name: "Floor".into() });
    snapshot
}

#[derive(Clone, Copy)]
enum Act {
    Move(f64, f64),
    Click(f64, f64),
    Press(f64, f64),
}

#[semio_framework_async_macros::async_test]
async fn every_modify_gesture_previews_live_in_the_plan_the_3d_window_and_the_transient_and_writes_nothing_until_the_last_click() {
    use Act::{Click, Move, Press};
    let scripts: [(&str, Vec<&str>, Vec<Act>); 10] = [
        ("copy", vec!["w-south"], vec![Move(1.0, 1.0), Click(1.0, 1.0), Move(1.0, 4.0)]),
        ("mirror", vec!["w-south"], vec![Move(10.0, -1.0), Click(10.0, -1.0), Move(10.0, 7.0)]),
        ("array", vec!["w-south"], vec![Click(1.0, 2.0), Click(1.0, 3.0), Move(1.0, 5.1)]),
        ("array-radial", vec!["w-south"], vec![Click(4.0, 3.0), Click(5.0, 3.0), Move(4.0, 4.0)]),
        ("offset", vec![], vec![Move(4.0, 0.0), Press(4.0, 0.0), Move(4.0, 1.52)]),
        ("trim", vec![], vec![Move(8.0, 1.5), Press(8.0, 1.5), Move(3.0, 3.0)]),
        ("extend", vec![], vec![Move(8.0, 1.5), Press(8.0, 1.5), Move(4.9, 4.0)]),
        ("align", vec!["w-north"], vec![Move(0.5, 0.0)]),
        ("split", vec![], vec![Move(2.0, 2.0)]),
        ("split", vec![], vec![Move(3.0, 2.0), Press(3.0, 2.0), Move(3.0, 4.0)]),
    ];
    for (index, (utility, selected, acts)) in scripts.into_iter().enumerate() {
        let mut scene = modify_scene();
        if index != 8 {
            scene.beams.cold_clear();
        }
        if index != 9 {
            scene.slabs.cold_clear();
        }
        let mut rig = Rig::plan(utility, scene);
        rig.selected = selected.iter().map(|id| id.to_string()).collect();
        let before = rig.snapshot.clone();
        let mut shown = Vec::new();
        for act in acts {
            let step = match act {
                Move(x, y) => rig.mv(x, y),
                Click(x, y) => rig.click(x, y),
                Press(x, y) => rig.down(x, y),
            };
            assert!(step.mutations.is_empty(), "{utility}: only the closing click writes");
            shown.push(rig.preview.marks.len());
        }
        assert_eq!(rig.snapshot, before, "{utility}: the document stays untouched while the gesture shows");
        assert!(shown.iter().all(|marks| *marks > 0), "{utility}: every step of the gesture shows something, {shown:?}");
        assert_eq!(<semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&rig.preview)).expect("the preview decodes"), rig.preview, "{utility}: the preview survives the window transient");
        assert!(!overlay::plan_records(&rig.snapshot, &rig.selected, utility, &rig.preview, 1.0).is_empty(), "{utility}: the plan paints it");
        let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &rig.snapshot, Clone::clone);
        assert!(!world::preview_items(&rig.snapshot, &inference, &world::config::BimWorldWindowConfig::default(), &rig.preview).is_empty(), "{utility}: the 3D window paints it");
    }
}
//#endregion 🔖️ModifyPreviews
