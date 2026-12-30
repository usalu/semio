//! 🖐️ The handcrafted workspace of the DIN 4108 viewer: the viewer workspace against the language-agnostic fixture `🔣️.json`, its registration with the shell hook, the layout the hook chooses for every mode and device class, and the read-only signature windows in English and German.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; shared law: `semio_s_plugin_norm_app_surface::Workspace::{disagreement, app_disagreement}`.

use crate::*;
use semio_plugin::WindowLayoutNode;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::{visual_window_id, workspace_layout_choice, ModeSummary};
use semio_ui_locale::Locale;
use serde_json::Value;

const FIXTURE: &str = include_str!("🔣️.json");
const VARIANT: &str = "din4108";

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect()
}

fn summaries(fixture: &Value) -> Vec<ModeSummary> {
    fixture["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: mode["id"].as_str().expect("id").to_owned(), windows: strings(&mode["windows"]), signature: strings(&mode["signature"]) }).collect()
}

fn device(name: &str) -> DeviceClass {
    match name {
        "tablet" => DeviceClass::Tablet,
        "mobile" => DeviceClass::Mobile,
        _ => DeviceClass::Desktop,
    }
}

fn kinds_of(node: &WindowLayoutNode, out: &mut Vec<String>) {
    match node {
        WindowLayoutNode::Window { window_kind_id, .. } => out.push(window_kind_id.clone()),
        WindowLayoutNode::Stack { children, .. } | WindowLayoutNode::Split { children, .. } => children.iter().for_each(|child| kinds_of(child, out)),
    }
}

fn shown(role: &str, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = Din4108Snapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let built = <Din4108Viewer as ArtifactViewer>::render(&semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, true, role), &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)).expect("viewer assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(built).expect("json")
}

#[test]
fn the_viewer_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(false).disagreement(&summaries(&fixture())), None);
}

#[test]
fn the_viewer_registers_its_workspace_and_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_din4108_viewer();
    assert_eq!(handcrafted::workspace(false).app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    assert_eq!(definition.modes.iter().map(|mode| mode.id.clone()).collect::<Vec<_>>(), summaries(&fixture).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture) {
        for role in &mode.signature {
            assert!(declared.contains(&visual_window_id(VARIANT, role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), definition.modes.len() * strings(&fixture["devices"]).len());
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with(&format!("{VARIANT}-"))), "no shared dock layout is declared");
}

#[test]
fn the_shell_hook_chooses_the_layout_of_every_mode_and_device_with_the_signature_and_the_checks() {
    let fixture = fixture();
    create_din4108_viewer();
    for mode in summaries(&fixture) {
        for name in strings(&fixture["devices"]) {
            let (id, layout) = workspace_layout_choice(VARIANT, true, &mode.id, device(&name)).unwrap_or_else(|| panic!("the hook answers {} {name}", mode.id));
            assert_eq!(id, format!("{VARIANT}-{}-{name}", mode.id));
            let mut found = Vec::new();
            kinds_of(&layout.root, &mut found);
            for role in &mode.signature {
                assert!(found.contains(&visual_window_id(VARIANT, role)), "{} {name} holds {role}", mode.id);
            }
            assert!(found.contains(&visual_window_id(VARIANT, "checks")), "{} {name} keeps the checks", mode.id);
            for kind in &found {
                assert!(mode.windows.iter().any(|role| &visual_window_id(VARIANT, role) == kind), "{} {name} only holds fixture windows, not {kind}", mode.id);
            }
        }
    }
    let default = fixture["defaultMode"].as_str().expect("default");
    assert_eq!(workspace_layout_choice(VARIANT, true, "unknown-mode", DeviceClass::Mobile).map(|(id, _)| id), Some(format!("{VARIANT}-{default}-mobile")));
}

/// 🏷️ The compound names of the fields and lists below `value`, such as `thermalBridges`.
fn compound_names(value: &serde_json::Value, names: &mut std::collections::BTreeSet<String>) {
    match value {
        serde_json::Value::Object(entries) => entries.iter().for_each(|(name, inner)| {
            if name.contains(char::is_uppercase) {
                names.insert(name.clone());
            }
            compound_names(inner, names);
        }),
        serde_json::Value::Array(rows) => rows.iter().for_each(|row| compound_names(row, names)),
        _ => {}
    }
}

/// 📖️ The texts a reader sees in a rendered window: labels, descriptions, titles and plain text rows.
fn shown_texts(value: &serde_json::Value, texts: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(entries) => {
            let plain = entries.get("type").and_then(|kind| kind.as_str()) == Some("text");
            texts.extend(entries.iter().filter(|(key, _)| ["label", "description", "title"].contains(&key.as_str()) || plain && key.as_str() == "value").filter_map(|(_, text)| text.as_str()).map(str::to_owned));
            entries.values().for_each(|inner| shown_texts(inner, texts));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| shown_texts(item, texts)),
        _ => {}
    }
}

/// 🙈️ The visible texts of the window `role` name no field by its internal name.
fn assert_no_internal_name(role: &str, rendered: &str) {
    let mut names = std::collections::BTreeSet::new();
    compound_names(&serde_json::from_str(include_str!("../../../🖼️assets/🎬️demo/🔣️.json")).expect("the demo document"), &mut names);
    let mut texts = Vec::new();
    shown_texts(&serde_json::from_str(rendered).expect("the window is JSON"), &mut texts);
    assert!(texts.len() > 5, "{role}: {texts:?}");
    let wrong: Vec<&String> = texts.iter().filter(|text| text.contains("[id=") || text.split(|sign: char| !sign.is_alphanumeric()).any(|word| names.contains(word))).collect();
    assert!(wrong.is_empty(), "{role}: {wrong:?}");
}

#[test]
fn every_signature_window_speaks_both_languages_and_raises_no_document_command() {
    let fixture = fixture();
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        let english = shown(role, Locale::En);
        let german = shown(role, Locale::De);
        assert!(!english.contains("Unknown body") && !german.contains("Unknown body"), "{role} renders");
        assert_ne!(english, german, "{role} differs between the locales");
        for (key, text) in [("en", &english), ("de", &german)] {
            assert_no_internal_name(role, text);
            for word in strings(&window["vocabulary"][key]) {
                assert!(text.contains(&word), "{role} in {key} names {word}: {text}");
            }
            for command in ["setField", "insertItem", "removeItem", "applyRemedy"] {
                assert!(!text.contains(command), "the viewer {role} raises no {command}");
            }
        }
    }
}
