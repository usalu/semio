use crate::handcrafted::{self, Cx, BODY_IMPOSED, BODY_SNOW, BODY_THERMAL, BODY_WIND};
use semio_plugin::TreeWindows;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_ui_locale::Locale;

const FIXTURE: &str = include_str!("🔣️.json");

fn expected() -> (Vec<ModeSummary>, serde_json::Value) {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture is json");
    let text = |item: &serde_json::Value| item.as_str().map(str::to_owned).unwrap_or_default();
    let list = |item: &serde_json::Value| item.as_array().map(|items| items.iter().map(text).collect::<Vec<_>>()).unwrap_or_default();
    let modes = value["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: text(&mode["id"]), windows: list(&mode["windows"]), signature: list(&mode["signature"]) }).collect();
    (modes, value)
}

fn render(body: &str, controller: Option<&'static str>, locale: Locale) -> String {
    let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
    let document = En1991Snapshot::example(AnnexChoice::De);
    let report = semio_s_artifact_norm_en1991_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
    let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = handcrafted::render(body, &Cx { controller, locale }, &document, &report, &TreeWindows::for_body(&view, body)).expect("signature window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the signature window")
}

#[test]
fn the_workspace_agrees_with_the_language_agnostic_fixture() {
    let (modes, _) = expected();
    assert_eq!(handcrafted::workspace(false).disagreement(&modes), None);
}

#[test]
fn the_app_declares_the_fixture_modes_windows_and_bodies() {
    let (modes, value) = expected();
    let app = crate::create_en1991_app();
    assert_eq!(app.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>());
    assert_eq!(app.default_mode_id, modes[0].id);
    for mode in &modes {
        for window in &mode.windows {
            let id = semio_s_plugin_norm_app_surface::visual_window_id("en1991", window);
            assert!(app.window_kinds.iter().any(|kind| kind.id == id), "window kind {id} of mode {} is declared", mode.id);
        }
    }
    for (role, body) in value["signatureBodies"].as_object().expect("bodies") {
        let id = semio_s_plugin_norm_app_surface::visual_window_id("en1991", role);
        assert_eq!(app.window_kinds.iter().find(|kind| kind.id == id).map(|kind| kind.body_key.as_str()), body.as_str());
    }
}

#[test]
fn every_signature_window_speaks_the_norm_in_english_and_german() {
    for (body, en, de) in [(BODY_IMPOSED, "Use categories", "Nutzungskategorien"), (BODY_SNOW, "Ground snow load", "Bodenschneelast"), (BODY_WIND, "Wind zone", "Windzone"), (BODY_THERMAL, "Air temperatures", "Lufttemperaturen")] {
        assert!(render(body, Some(crate::CONTROLLER_ID), Locale::En).contains(en), "{body} en");
        assert!(render(body, Some(crate::CONTROLLER_ID), Locale::De).contains(de), "{body} de");
    }
}

#[test]
fn the_editing_windows_commit_through_the_event_sourced_commands_and_the_read_only_ones_do_not() {
    for (body, command, path) in [(BODY_IMPOSED, "setField", "floors[id="), (BODY_IMPOSED, "insertItem", "floors"), (BODY_SNOW, "setField", "roofs[id="), (BODY_WIND, "setField", "windFaces[id="), (BODY_WIND, "setField", "terrainCategory"), (BODY_THERMAL, "setField", "tMax"), (BODY_THERMAL, "insertItem", "thermalSections")] {
        let editing = render(body, Some(crate::CONTROLLER_ID), Locale::En);
        assert!(editing.contains(command) && editing.contains(path), "{body} {command} {path}");
        let reading = render(body, None, Locale::En);
        assert!(!reading.contains("setField") && !reading.contains("insertItem") && !reading.contains("removeItem"), "{body} reads only");
    }
}

#[test]
fn the_pressure_coefficient_interpolates_over_the_loaded_area() {
    use crate::handcrafted::wind_zones::cpe_over_area;
    assert_eq!(cpe_over_area(1.4, 0.8, 0.5), 1.4);
    assert_eq!(cpe_over_area(1.4, 0.8, 10.0), 0.8);
    assert!((cpe_over_area(1.4, 0.8, 3.16227766) - 1.1).abs() < 1e-6);
}

#[test]
fn the_imposed_categories_step_through_the_table_of_the_annex() {
    use crate::handcrafted::imposed_categories::neighbours;
    let document = En1991Snapshot::example(AnnexChoice::De);
    assert_eq!(neighbours(&document, "B1"), (Some("A3".to_owned()), Some("B2".to_owned())));
    assert_eq!(neighbours(&document, "A1").0, None);
}

#[test]
fn the_app_definition_and_the_shell_hook_agree_with_the_workspace() {
    let app = crate::create_en1991_app();
    assert_eq!(handcrafted::workspace(false).app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
