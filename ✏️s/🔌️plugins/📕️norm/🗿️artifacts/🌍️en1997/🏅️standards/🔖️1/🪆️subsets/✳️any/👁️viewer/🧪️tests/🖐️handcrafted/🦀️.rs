//! 🖐️ The handcrafted workspace of the EN 1997 viewer: the viewer workspace against the language-agnostic fixture `🔣️.json`, its registration with the shell hook, the layout the hook chooses for every mode and device class, and the read-only signature windows in English and German.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; shared law: `semio_s_plugin_norm_app_surface::Workspace::{disagreement, app_disagreement}`.

use crate::*;
use semio_plugin::WindowLayoutNode;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::{visual_window_id, workspace_layout_choice, ModeSummary};
use semio_ui_locale::Locale;
use serde_json::Value;

const FIXTURE: &str = include_str!("🔣️.json");
const VARIANT: &str = "en1997";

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

fn shown_in(role: &str, view: &semio_plugin::ViewModel) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let built = <En1997Viewer as ArtifactViewer>::render(&body_of(role), &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, view).expect("viewer assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(built).expect("json")
}

fn body_of(role: &str) -> String {
    semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, false, role)
}

fn shown(role: &str, locale: Locale) -> String {
    shown_in(role, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native))
}

/// 🏷️ The document path and the label of every field row the window `role` shows while the host scrolls to the rows the fixture names.
fn field_rows(window: &Value, role: &str, locale: Locale) -> Vec<(String, String)> {
    let body = body_of(role);
    let mut view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    if let Some(scroll) = window.get("scroll") {
        let key = |name: &str| scroll[name].as_str().expect("key").replace("{body}", &body);
        let number = |name: &str| scroll[name].as_u64().expect("number") as u32;
        let (list, entry) = (key("list"), key("entry"));
        let path = [list.as_str(), entry.as_str()].join(semio_plugin::TREE_WINDOW_PATH_SEPARATOR);
        view.tree_windows.extend([(list, 0, 1), (path, number("offset"), number("rows"))].map(|(node_key, offset, rows)| semio_plugin::TreeWindowRequest { body_key: body.clone(), node_key, open: Some(true), offset, rows }));
    }
    let tree: Value = serde_json::from_str(&shown_in(role, &view)).expect("projection");
    let document = semio_framework_value::ToValue::to_value(&En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    let (prefix, mut rows, mut stack) = (format!("{body}.field."), Vec::new(), vec![&tree]);
    while let Some(node) = stack.pop() {
        if let Some(path) = node["key"].as_str().filter(|_| node["component"]["type"] == "treeItem").and_then(|key| key.strip_prefix(&prefix)).filter(|path| semio_s_plugin_norm_app_surface::get_value_at_path(&document, path).is_ok()) {
            rows.push((path.to_owned(), node["component"]["label"].as_str().expect("label").to_owned()));
        }
        stack.extend(node["children"].as_array().into_iter().flatten());
    }
    rows
}

#[test]
fn the_viewer_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(true).disagreement(&summaries(&fixture())), None);
}

#[test]
fn the_viewer_registers_its_workspace_and_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_en1997_viewer();
    assert_eq!(handcrafted::workspace(true).app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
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
    create_en1997_viewer();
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
            for word in strings(&window["vocabulary"][key]) {
                assert!(text.contains(&word), "{role} in {key} names {word}: {text}");
            }
            for command in ["setField", "insertItem", "removeItem", "applyRemedy"] {
                assert!(!text.contains(command), "the viewer {role} raises no {command}");
            }
        }
    }
}

/// 🏷️ A field row of the viewer carries the name of its quantity in English and German, never the name of the document field.
#[test]
fn every_field_row_of_the_viewer_carries_its_label_in_both_languages() {
    for window in fixture()["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let rows = field_rows(window, role, locale);
            for (path, label) in &rows {
                let meta = semio_s_plugin_norm_app_surface::resolve_field_meta(path, Some(field_meta::en1997_field_meta)).unwrap_or_else(|| panic!("{role}: {path} has a label"));
                assert!(label.starts_with(meta.label(locale)), "{role} in {key}: {path} shows {label}");
                assert_ne!(Some(label.as_str()), path.rsplit('.').next(), "{role} in {key}: {path} shows the name of its document field");
            }
            for expected in window["fieldRows"].as_array().expect("field rows") {
                let (path, name) = (expected["path"].as_str().expect("path"), expected[key].as_str().expect("name"));
                let label = rows.iter().find(|(shown, _)| shown == path).map(|(_, label)| label.as_str()).unwrap_or_else(|| panic!("{role} in {key} shows {path}: {rows:?}"));
                assert!(label.starts_with(name), "{role} in {key}: {path} is called {name}, not {label}");
            }
        }
    }
}
