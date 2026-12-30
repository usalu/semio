//! 🖐️ The handcrafted workspace of the ISO 16757 viewer: the viewer definition against the language-agnostic fixture `🔣️.json`, the registered shell-hook answer and the read-only signature windows in English and German.

use crate::handcrafted::{self, Context, Surface};
use crate::*;
use semio_plugin::TreeWindows;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_ui_locale::Locale;
use serde_json::Value;

const FIXTURE: &str = include_str!("🔣️.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect()
}

fn summaries(fixture: &Value) -> Vec<ModeSummary> {
    fixture["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: mode["id"].as_str().expect("id").to_owned(), windows: strings(&mode["windows"]), signature: strings(&mode["signature"]) }).collect()
}

#[test]
fn the_workspace_agrees_with_the_fixture() {
    assert_eq!(handcrafted::workspace().disagreement(&summaries(&fixture())), None);
}

#[test]
fn the_viewer_definition_agrees_with_the_workspace_and_the_registered_shell_hook() {
    let fixture = fixture();
    let definition = create_iso16757_viewer();
    assert_eq!(handcrafted::workspace().app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture) {
        for role in &mode.windows {
            assert!(declared.contains(&format!("norm-iso16757-{role}")), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), 9);
}

#[test]
fn every_signature_window_speaks_the_vocabulary_in_english_and_german_and_raises_no_document_command() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = fixture();
    let document = Iso16757Snapshot::reference_fixture();
    let report = semio_s_artifact_norm_iso16757_inferences::evaluate(&document);
    let picked: Vec<String> = Vec::new();
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let windows = TreeWindows::unhosted();
            let node = handcrafted::render(role, &Context { surface: Surface::View, document: &document, report: &report, picked: &picked, locale, windows: &windows }).expect("render");
            let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
            for word in strings(&window["vocabulary"][key]) {
                assert!(shown.contains(&word), "{role} in {key} names {word}: {shown}");
            }
            for command in ["setField", "insertItem", "removeItem"] {
                assert!(!shown.contains(command), "the viewer {role} raises no {command}");
            }
        }
    }
}

#[path = "../../../🖐️handcrafted/🧪️tests/🗺️kept-selection/🦀️.rs"]
mod kept_selection;

#[semio_framework_async_macros::async_test]
async fn the_viewer_keeps_the_selection_of_every_row() {
    use semio_plugin::{ArtifactView, ArtifactViewer, ConfigView, HistoryView, NoConfig};
    kept_selection::assert_every_selection_is_kept(Surface::View, |document| {
        Iso16757Viewer::interaction_topology(&ArtifactView::new(document, &HistoryView::empty()), &ConfigView { snapshot: &NoConfig::default(), window: None }).expect("topology")
    })
    .await;
}
