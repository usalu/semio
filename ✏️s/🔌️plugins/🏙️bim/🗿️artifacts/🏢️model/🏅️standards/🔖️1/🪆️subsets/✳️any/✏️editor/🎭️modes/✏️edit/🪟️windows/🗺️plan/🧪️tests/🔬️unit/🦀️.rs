use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::kit::{canvas_surface, meta_record, path, path_record, text_record, Paint};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::render::plan::{canvas_point, plan_point};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanLinework, PlanVertex};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
#[allow(unused_imports)]
use semio_framework_geometry::bulge::BulgeSeg;
#[allow(unused_imports)]
use semio_framework_geometry::Point;
#[allow(unused_imports)]
use semio_plugin::DslValue;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::BimPlanWindowConfig;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::{active_storey, active_view, records, highlights, render, pick, pixel_to_model, empty_plan, static_layer, static_layer_over, PlanPick};

fn demo() -> (ModelSnapshot, ModelInference) {
    let snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    (snapshot, inference)
}

fn ground() -> BimPlanWindowConfig {
    BimPlanWindowConfig { view: "v-plan-st-ground".into(), ..BimPlanWindowConfig::default() }
}

#[semio_framework_async_macros::async_test]
async fn the_active_view_falls_back_to_the_first_plan_and_names_its_storey() {
    let (snapshot, _) = demo();
    assert_eq!(active_storey(&snapshot, &BimPlanWindowConfig::default()).as_deref(), Some("st-ground"));
    assert_eq!(active_storey(&snapshot, &BimPlanWindowConfig { view: "v-plan-st-first".into(), ..BimPlanWindowConfig::default() }).as_deref(), Some("st-first"));
    assert_eq!(active_view(&snapshot, &BimPlanWindowConfig { view: "v-section-a".into(), ..BimPlanWindowConfig::default() }), active_view(&snapshot, &BimPlanWindowConfig::default()), "a section is no plan: the window falls back");
    assert_eq!(active_view(&snapshot, &ground()).as_deref(), Some("v-plan-st-ground"));
    assert_eq!(active_storey(&ModelSnapshot::default(), &ground()), None);
    assert_eq!(active_view(&ModelSnapshot::default(), &ground()), None);
}

#[semio_framework_async_macros::async_test]
async fn a_model_without_storeys_states_its_empty_state_with_three_starts_in_both_languages() {
    for labels in [&BimLabels::NATIVE_EN, &BimLabels::NATIVE_DE] {
        let record = empty_plan(&ModelSnapshot::default(), labels);
        let state = record.get("emptyState").expect("the empty state");
        assert_eq!(state.get("message").and_then(DslValue::as_str), Some(labels.empty_plan.as_str()));
        let actions = state.get("actions").and_then(DslValue::as_array).expect("the starts");
        let named: Vec<(&str, &str)> = actions.iter().filter_map(|row| Some((row.get("action")?.as_str()?, row.get("label")?.as_str()?))).collect();
        assert_eq!(named, [("createEntity", labels.action_start_ground_floor.as_str()), ("loadExample", labels.action_load_example.as_str()), ("openArtifactFile", labels.action_open_file.as_str())]);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_kept_empty_layer_gives_way_as_soon_as_the_model_has_a_plan_view() {
    let labels = &BimLabels::NATIVE_EN;
    let empty = std::sync::Arc::new(static_layer(&ModelSnapshot::default(), &ModelInference::default(), &ground(), labels));
    let (snapshot, inference) = demo();
    let drawn = static_layer_over(Some(empty.clone()), &snapshot, &inference, &ground(), labels);
    assert_ne!(drawn, empty);
    assert_eq!(*drawn, static_layer(&snapshot, &inference, &ground(), labels), "nothing of the empty state is left");
}

#[semio_framework_async_macros::async_test]
async fn the_plan_paints_the_linework_of_its_view() {
    let (snapshot, inference) = demo();
    let plan = &inference.view_linework["v-plan-st-ground"].lines;
    let painted = records(plan, "select");
    assert_eq!(painted.len(), 1 + plan.regions.len() + plan.polylines.len() + plan.texts.len());
    assert!(plan.regions.iter().any(|region| region.element == "w-south"), "the cut south wall is poché");
    assert!(render(&snapshot, &inference, &ground(), &[], &[], "select", 1, &BimLabels::NATIVE_EN, semio_plugin::Locale::En).is_ok());
}

#[semio_framework_async_macros::async_test]
async fn selection_and_hover_are_drawn_over_the_unchanged_layer_and_selected_wins() {
    let (_, inference) = demo();
    let plan = &inference.view_linework["v-plan-st-ground"].lines;
    let ids = ["w-south".to_string()];
    let owned = plan.regions.iter().filter(|r| r.element == "w-south").count() + plan.polylines.iter().filter(|l| l.element == "w-south").count();
    let texts = plan.texts.iter().filter(|t| t.element == "w-south").count();
    assert!(highlights(plan, &[], &[]).is_empty(), "nothing marked, nothing drawn over");
    assert_eq!(highlights(plan, &ids, &[]).len(), owned + texts);
    assert_eq!(highlights(plan, &[], &ids).len(), owned);
    assert_eq!(highlights(plan, &ids, &ids).len(), owned + texts, "selected wins over hovered, never both");
    let base: Vec<String> = records(plan, "select").iter().map(semio_framework_pack_json::to_json_string).collect();
    assert!(highlights(plan, &ids, &[]).iter().all(|record| !base.contains(&semio_framework_pack_json::to_json_string(record))), "a highlight record has its own id and paint");
}

#[semio_framework_async_macros::async_test]
async fn a_pointer_press_picks_the_wall_under_it() {
    let (_, inference) = demo();
    let plan = &inference.view_linework["v-plan-st-ground"].lines;
    assert_eq!(pick(plan, (4.0, 0.0), 0.05).as_deref(), Some("w-south"));
    assert_eq!(pick(plan, (4.0, 3.0), 0.05), None);
}

#[semio_framework_async_macros::async_test]
async fn a_press_just_beside_a_wall_on_a_grid_line_picks_the_wall_and_farther_out_the_grid_line() {
    let (_, inference) = demo();
    let mut plan = inference.view_linework["v-plan-st-ground"].lines.clone();
    let wall = plan.regions.iter().find(|region| region.element == "w-south").expect("the demo cuts its south wall");
    let half = wall.outer.iter().map(|vertex| vertex.y.abs()).fold(f64::INFINITY, f64::min);
    let mut grid = plan.polylines[0].clone();
    grid.element = "g-a".into();
    grid.closed = false;
    grid.vertices.truncate(2);
    for (vertex, x) in grid.vertices.iter_mut().zip([-2.0, 20.0]) {
        (vertex.x, vertex.y, vertex.bulge) = (x, 0.0, 0.0);
    }
    plan.polylines = vec![grid];
    let index = PlanPick::of(&plan);
    for (at, expected) in [((4.0, -half - 0.02), Some("w-south")), ((4.0, 0.0), Some("w-south")), ((-1.5, 0.05), Some("g-a")), ((-1.5, 3.0), None)] {
        assert_eq!(pick(&plan, at, half + 0.1).as_deref(), expected, "the scan at {at:?}");
        assert_eq!(index.at(at, half + 0.1).0.as_deref(), expected, "the index at {at:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn pixels_map_to_model_metres_and_back_through_the_mirror() {
    let viewport = store::Viewport2d { x: 1.0, y: -2.0, zoom: 20.0 };
    let (x, y) = pixel_to_model(&viewport, 400.0, 300.0, 800.0, 600.0);
    assert!((x - 1.0).abs() < 1e-9 && (y - 2.0).abs() < 1e-9);
    let (x, y) = pixel_to_model(&viewport, 420.0, 280.0, 800.0, 600.0);
    assert!((x - 2.0).abs() < 1e-9 && (y - 3.0).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn the_pick_index_picks_what_the_scan_of_the_plan_picks() {
    let (_, inference) = demo();
    for (view, linework) in &inference.view_linework {
        let plan = &linework.lines;
        let index = PlanPick::of(plan);
        for tolerance in [0.02, 0.08, 0.5] {
            for step_x in -10..=50 {
                for step_y in -10..=40 {
                    let at = (step_x as f64 * 0.2 + 0.007, step_y as f64 * 0.2 - 0.011);
                    assert_eq!(index.at(at, tolerance).0, pick(plan, at, tolerance), "{view} at {at:?} within {tolerance}");
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_area_picks_the_smallest_element_first_a_hole_is_outside_and_a_wall_edge_on_a_slab_stays_the_wall() {
    let (_, inference) = demo();
    let mut plan = inference.view_linework["v-plan-st-ground"].lines.clone();
    plan.regions.retain(|region| region.element == "w-south");
    let line = plan.polylines[0].clone();
    let square = |element: &str, low: f64, high: f64| {
        let mut ring = line.clone();
        ring.element = element.into();
        ring.closed = true;
        let mut corner = ring.vertices[0].clone();
        corner.bulge = 0.0;
        ring.vertices = [(low, low), (high, low), (high, high), (low, high)].iter().map(|(x, y)| { let (mut vertex, at) = (corner.clone(), semio_s_artifact_bim_model_plan_linework::render::plan::canvas_point(*x, *y)); (vertex.x, vertex.y) = (at[0], at[1]); vertex }).collect();
        ring
    };
    plan.polylines = vec![square("slab-1", 1.0, 9.0), square("slab-1", 6.0, 8.0), square("r-1", 2.0, 5.0)];
    let index = PlanPick::of(&plan);
    assert_eq!(index.areas((3.0, 3.0)), ["r-1", "slab-1"], "the room over the slab first, the slab underneath");
    assert_eq!(index.areas((5.5, 5.5)), ["slab-1"]);
    assert!(index.areas((7.0, 7.0)).is_empty(), "a hole of the slab is outside it");
    assert_eq!(index.at((4.0, 0.0), 0.1).0.as_deref(), Some("w-south"), "a line or edge within reach is picked before any area");
}

#[semio_framework_async_macros::async_test]
async fn plan_outline_publishes_visible_pick_targets_and_selection() {
    let (snapshot, inference) = demo();
    let labels = &BimLabels::NATIVE_EN;
    let scene = |config: &BimPlanWindowConfig| semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::Canvas2dScene>(&render(&snapshot, &inference, config, &["w-south".into()], &[], "select", 1, labels, semio_plugin::Locale::En).expect("plan")).expect("scene");
    let shown = scene(&ground()).selection_outline_json.expect("outline");
    let shown: serde_json::Value = serde_json::from_str(&shown).expect("outline JSON");
    let row = shown["rows"].as_array().expect("rows").iter().find(|row| row["id"] == "w-south").expect("wall row");
    assert_eq!(row["selected"], true);
    assert_eq!(row["granularity"], "wall");
    let hidden = scene(&BimPlanWindowConfig { hidden_elements: vec!["w-south".into()], ..ground() }).selection_outline_json.expect("other rows");
    let hidden: serde_json::Value = serde_json::from_str(&hidden).expect("outline JSON");
    assert!(!hidden["rows"].as_array().unwrap().iter().any(|row| row["id"] == "w-south"));
}
