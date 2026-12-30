//! 🖐️ The handcrafted workspace of the VDI 3805 viewer: the viewer definition against the language-agnostic fixture `🔣️.json`, the registered shell-hook answer and the read-only signature windows in English and German.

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
    let definition = create_vdi3805_viewer();
    assert_eq!(handcrafted::workspace().app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture) {
        for role in &mode.windows {
            assert!(declared.contains(&format!("norm-vdi3805-{role}")), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), 9);
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("vdi3805-")), "no shared dock layout is declared");
    assert_eq!(definition.window_kinds.len(), 6);
}

#[test]
fn every_signature_window_speaks_the_vocabulary_in_english_and_german_and_raises_no_document_command() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = fixture();
    let document = Vdi3805Snapshot::default();
    let report = semio_s_artifact_norm_vdi3805_inferences::evaluate(&document);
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

#[test]
fn the_viewer_renders_every_signature_window_by_its_body_key() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = Vdi3805Snapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    for role in handcrafted::SIGNATURE_ROLES {
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(
            <Vdi3805Viewer as ArtifactViewer>::render(&Surface::View.body_key(role), &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)).expect("viewer assembly"),
        )
        .expect("json");
        assert!(!json.contains("Unknown body") && json.contains(&Surface::View.body_key(role)), "{role} renders: {json}");
    }
}

#[test]
fn the_viewer_keeps_the_selection_of_every_sheet() {
    handcrafted::sheet_selection::assert_every_row_is_kept(|snapshot| <Vdi3805Viewer as ArtifactViewer>::interaction_topology(&ArtifactView::new(snapshot, &semio_plugin::HistoryView::empty()), &ConfigView { snapshot: &NoConfig::default(), window: None }).expect("topology"));
}
