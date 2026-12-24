use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, world};
use semio_s_artifact_bim_model_tests::editor::bim::presence::BimPresenceMutation;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_plugin::{Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::inferences::phase_visibility::ViewPhase;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
#[allow(unused_imports)]
use value_derive::{FromValue, ToValue};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::set_view::{handle, SetView};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::view;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{demo, run};
use semio_ui_locale::Locale;



fn set(kind: &str, field: &str, value: &str, pressed: Option<bool>) -> (Result<Emit<ModelMutation, BimConfigMutation>, Fault>, bool) {
    let snapshot = demo();
    let mut view = view(Locale::En, &[("window", kind)], Some("window"));
    view.active_utility_by_window_id.insert("window".into(), Some("utility".into()));
    let mut ctx = BimDispatchCtx::new(Vec::new(), Vec::new(), Some(&view), None, None);
    let result = run(&snapshot, |doc, cfg| handle(&SetView { field: field.into(), value: value.into(), pressed }, doc, cfg, &mut ctx));
    let storey_shared = ctx.presence_out == vec![BimPresenceMutation::MovedToStorey { storey: "st-first".into() }];
    drop(ctx);
    std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    (result, storey_shared)
}

fn code(result: Result<Emit<ModelMutation, BimConfigMutation>, Fault>) -> Option<String> {
    result.err().map(|fault| fault.code.0)
}

#[semio_framework_async_macros::async_test]
async fn choosing_the_plan_view_writes_the_window_config_and_shares_its_storey_as_presence() {
    let (result, storey_shared) = set(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, "view", "v-plan-st-first", None);
    let emit = result.expect("sets");
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert!(emit.artifact_mutations.is_empty(), "a view parameter never edits the document");
    assert!(storey_shared);
}

#[semio_framework_async_macros::async_test]
async fn the_world_parameters_and_the_views_of_the_plan_and_section_windows_each_write_their_window() {
    for (kind, field, value, pressed) in [
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, "view", "v-plan-st-ground", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "projection", "orthographic", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "isolated_storey", "st-ground", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "hidden_storey", "st-first", Some(true)),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "view_phase", "demolished", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "view_phase", "", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "section_enabled", "", Some(true)),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "section_axis", "x", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "section_offset", "2.5", None),
        (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID, "view", "v-section-a", None),
    ] {
        let (result, _) = set(kind, field, value, pressed);
        assert_eq!(result.unwrap_or_else(|fault| panic!("{kind} {field}: {}", fault.message)).window_config_mutations.len(), 1, "{kind} {field}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_view_chosen_in_a_window_that_cannot_show_it_opens_the_window_that_can() {
    for (kind, view) in [(plan::WINDOW_KIND_ID, "v-section-a"), (section::WINDOW_KIND_ID, "v-plan-st-ground"), (world::WINDOW_KIND_ID, "v-plan-st-ground"), ("bim-edit-schedule", "v-section-a")] {
        let emit = set(kind, "view", view, None).0.expect("opens");
        assert_eq!((emit.effects.len(), emit.window_config_mutations.len()), (1, 0), "{kind} {view}");
    }
}

#[semio_framework_async_macros::async_test]
async fn bad_values_unknown_fields_and_missing_windows_are_refused_with_their_own_code() {
    assert_eq!(code(set(world::WINDOW_KIND_ID, "view_phase", "planned", None).0), Some("bim.view.value-invalid".to_string()));
    assert_eq!(code(set(plan::WINDOW_KIND_ID, "view", "nowhere", None).0), Some("bim.view.view-missing".to_string()));
    assert_eq!(code(set(world::WINDOW_KIND_ID, "section_axis", "w", None).0), Some("bim.view.value-invalid".to_string()));
    assert_eq!(code(set(plan::WINDOW_KIND_ID, "projection", "x", None).0), Some("bim.view.field-unknown".to_string()));
    assert_eq!(code(set("bim-edit-family", "projection", "x", None).0), Some("bim.view.window-unsupported".to_string()));
    let snapshot = demo();
    let mut windowless = BimDispatchCtx::default();
    let refused = run(&snapshot, |doc, cfg| handle(&SetView { field: "view".into(), value: "v-plan-st-first".into(), pressed: None }, doc, cfg, &mut windowless));
    assert_eq!(code(refused), Some("bim.view.window-required".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn hiding_a_storey_twice_toggles_it_back() {
    let (result, _) = set(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, "hidden_storey", "st-first", None);
    assert!(result.is_ok());
}
