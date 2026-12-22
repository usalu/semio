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
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::{active_storey, active_view, records, highlights, render, pick, pixel_to_model, PlanPick};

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

