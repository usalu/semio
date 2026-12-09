use crate::handcrafted::{self, Cx, BODY_ACTIONS, BODY_FATIGUE, BODY_MATRIX, BODY_RELIABILITY};
use semio_plugin::TreeWindows;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_ui_locale::Locale;

const FIXTURE: &str = include_str!("🔣️.json");

fn expected() -> Vec<ModeSummary> {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture is json");
    let text = |item: &serde_json::Value| item.as_str().map(str::to_owned).unwrap_or_default();
    let list = |item: &serde_json::Value| item.as_array().map(|items| items.iter().map(text).collect::<Vec<_>>()).unwrap_or_default();
    value["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: text(&mode["id"]), windows: list(&mode["windows"]), signature: list(&mode["signature"]) }).collect()
}

fn render(body: &str, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = En1990Snapshot::example(AnnexChoice::De);
    let report = semio_s_artifact_norm_en1990_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
    let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = handcrafted::render(body, &Cx { controller: None, locale }, &document, &report, &TreeWindows::for_body(&view, body)).expect("signature window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("signature window projects")
}

#[test]
fn the_viewer_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(true).disagreement(&expected()), None);
}

#[test]
fn the_viewer_declares_the_fixture_modes_and_windows() {
    let modes = expected();
    let app = crate::create_en1990_viewer();
    assert_eq!(app.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>());
    for window in modes.iter().flat_map(|mode| &mode.windows) {
        let id = semio_s_plugin_norm_app_surface::visual_window_id("en1990", window);
        assert!(app.window_kinds.iter().any(|kind| kind.id == id), "window kind {id}");
    }
}

#[test]
fn the_viewer_windows_speak_both_languages_and_never_carry_a_command() {
    for (body, en, de) in [(BODY_ACTIONS, "Permanent actions", "Ständige Einwirkungen"), (BODY_MATRIX, "Combination", "Kombination"), (BODY_RELIABILITY, "Consequence class CC", "Schadensfolgeklasse CC"), (BODY_FATIGUE, "Spectrum bins", "Kollektivklassen")] {
        let english = render(body, Locale::En);
        assert!(english.contains(en), "{body} en");
        assert!(render(body, Locale::De).contains(de), "{body} de");
        assert!(!english.contains("setField") && !english.contains("insertItem") && !english.contains("removeItem"), "{body} reads only");
    }
}

#[test]
fn the_app_definition_and_the_shell_hook_agree_with_the_workspace() {
    let app = crate::create_en1990_viewer();
    assert_eq!(handcrafted::workspace(true).app_disagreement(true, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
