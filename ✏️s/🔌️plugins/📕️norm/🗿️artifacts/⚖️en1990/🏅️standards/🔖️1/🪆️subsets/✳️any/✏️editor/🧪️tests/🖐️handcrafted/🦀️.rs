use crate::handcrafted::{self, Cx, BODY_ACTIONS, BODY_FATIGUE, BODY_MATRIX, BODY_RELIABILITY};
use semio_plugin::TreeWindows;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;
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
    let document = En1990Snapshot::example(AnnexChoice::De);
    let report = semio_s_artifact_norm_en1990_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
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
    let app = crate::create_en1990_app();
    assert_eq!(app.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>());
    assert_eq!(app.default_mode_id, modes[0].id);
    for mode in &modes {
        for window in &mode.windows {
            let id = semio_s_plugin_norm_app_surface::visual_window_id("en1990", window);
            assert!(app.window_kinds.iter().any(|kind| kind.id == id), "window kind {id} of mode {} is declared", mode.id);
        }
    }
    for (role, body) in value["signatureBodies"].as_object().expect("bodies") {
        let id = semio_s_plugin_norm_app_surface::visual_window_id("en1990", role);
        assert_eq!(app.window_kinds.iter().find(|kind| kind.id == id).map(|kind| kind.body_key.as_str()), body.as_str());
    }
}

#[test]
fn every_signature_window_speaks_the_norm_in_english_and_german() {
    for (body, en, de) in [
        (BODY_ACTIONS, "Permanent actions", "Ständige Einwirkungen"),
        (BODY_MATRIX, "Combination", "Kombination"),
        (BODY_RELIABILITY, "Consequence class CC", "Schadensfolgeklasse CC"),
        (BODY_FATIGUE, "spectrum", "Kollektiv"),
    ] {
        assert!(render(body, Some(crate::CONTROLLER_ID), Locale::En).contains(en), "{body} en");
        assert!(render(body, Some(crate::CONTROLLER_ID), Locale::De).contains(de), "{body} de");
    }
}

#[test]
fn the_editing_windows_commit_through_the_event_sourced_commands_and_the_read_only_ones_do_not() {
    for (body, command, path) in [(BODY_RELIABILITY, "setField", "consequenceClass"), (BODY_RELIABILITY, "setField", "reliabilityClass"), (BODY_RELIABILITY, "insertItem", "factorOverrides"), (BODY_ACTIONS, "setField", "permanents[id="), (BODY_FATIGUE, "insertItem", "fatigueSpectra")] {
        let editing = render(body, Some(crate::CONTROLLER_ID), Locale::En);
        assert!(editing.contains(command) && editing.contains(path), "{body} {command} {path}");
        let reading = render(body, None, Locale::En);
        assert!(!reading.contains("setField") && !reading.contains("insertItem") && !reading.contains("removeItem"), "{body} reads only");
    }
}

#[test]
fn the_reliability_target_and_verdict_follow_annex_b() {
    use crate::handcrafted::reliability_panel::{target_beta, verdict};
    use semio_s_plugin_norm_compliance::CheckStatus;
    assert_eq!(target_beta(2, 50.0).map(|beta| (beta * 10.0).round() / 10.0), Some(3.8));
    assert_eq!(target_beta(4, 50.0), None);
    assert_eq!(verdict(4.0, Some(3.8)), CheckStatus::Pass);
    assert_eq!(verdict(3.0, Some(3.8)), CheckStatus::Fail);
    assert_eq!(verdict(3.0, None), CheckStatus::UnverifiedBasis);
}

#[test]
fn the_app_definition_and_the_shell_hook_agree_with_the_workspace() {
    let app = crate::create_en1990_app();
    assert_eq!(handcrafted::workspace(false).app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
