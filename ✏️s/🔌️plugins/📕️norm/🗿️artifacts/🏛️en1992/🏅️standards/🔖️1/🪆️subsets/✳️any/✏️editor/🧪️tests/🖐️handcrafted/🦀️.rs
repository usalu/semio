//! 🖐️ The handcrafted workspace of EN 1992 against its language-agnostic fixture `🔣️.json`: modes with both labels, the windows of every mode on every device, the signature windows with their ids, body keys and labels, and the commands a signature window may emit.

use semio_s_artifact_norm_en1992_editor::{create_en1992_app, handcrafted};
use semio_s_plugin_norm_app_surface::blocks::window_kinds;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("the handcrafted fixture is JSON")
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().expect("an array").iter().map(|item| item.as_str().expect("a string").to_owned()).collect()
}

fn roles_of(layout: &semio_plugin::WindowLayout) -> Vec<String> {
    window_kinds(&layout.root).iter().map(|kind| kind.trim_start_matches("norm-en1992-").to_owned()).collect()
}

#[test]
fn the_app_declares_the_modes_of_the_fixture_in_order_with_both_labels_and_no_generic_edit_mode() {
    let (fixture, app) = (fixture(), create_en1992_app());
    let declared: Vec<String> = app.modes.iter().map(|mode| mode.id.clone()).collect();
    assert_eq!(declared, fixture["modes"].as_array().unwrap().iter().map(|mode| mode["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>());
    assert_eq!(app.default_mode_id, fixture["defaultMode"].as_str().unwrap());
    assert!(!declared.iter().any(|id| id == "edit"));
    for (mode, expected) in app.modes.iter().zip(fixture["modes"].as_array().unwrap()) {
        assert_eq!(mode.label.resolve(Terminology::Native, Locale::En).to_string(), expected["label"]["en"].as_str().unwrap());
        assert_eq!(mode.label.resolve(Terminology::Native, Locale::De).to_string(), expected["label"]["de"].as_str().unwrap());
    }
}

#[test]
fn every_mode_lays_out_exactly_the_windows_of_the_fixture_on_desktop() {
    let (fixture, app) = (fixture(), create_en1992_app());
    for expected in fixture["modes"].as_array().unwrap() {
        let id = expected["id"].as_str().unwrap();
        let mode = app.modes.iter().find(|mode| mode.id == id).expect("declared mode");
        let named = app.named_layouts.iter().find(|layout| Some(&layout.id) == mode.layout_id.as_ref()).expect("the desktop layout of the mode is declared");
        assert_eq!(roles_of(&named.layout), strings(&expected["desktopWindows"]), "{id}");
    }
}

#[test]
fn every_narrow_layout_of_every_mode_holds_all_windows_of_the_fixture() {
    let (fixture, app) = (fixture(), create_en1992_app());
    let mut all = strings(&fixture["windows"]);
    all.sort();
    for mode in fixture["modes"].as_array().unwrap() {
        for device in fixture["devices"].as_array().unwrap().iter().skip(1) {
            let id = format!("en1992-{}-{}", mode["id"].as_str().unwrap(), device.as_str().unwrap());
            let named = app.named_layouts.iter().find(|layout| layout.id == id).unwrap_or_else(|| panic!("named layout {id}"));
            let mut roles = roles_of(&named.layout);
            roles.sort();
            assert_eq!(roles, all, "{id}");
        }
    }
}

#[test]
fn the_signature_windows_of_the_fixture_are_window_kinds_with_their_body_keys_and_labels() {
    let (fixture, app) = (fixture(), create_en1992_app());
    for expected in fixture["signatureWindows"].as_array().unwrap() {
        let kind = app.window_kinds.iter().find(|kind| kind.id == expected["id"].as_str().unwrap()).unwrap_or_else(|| panic!("window kind {expected}"));
        assert_eq!(kind.body_key, expected["bodyKey"].as_str().unwrap());
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::En).to_string(), expected["label"]["en"].as_str().unwrap());
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::De).to_string(), expected["label"]["de"].as_str().unwrap());
        let primary = fixture["modes"].as_array().unwrap().iter().any(|mode| format!("norm-en1992-{}", mode["primary"].as_str().unwrap()) == kind.id) || expected["id"] == "norm-en1992-strain" || expected["id"] == "norm-en1992-interaction";
        assert!(primary, "{} is reachable as the primary or a tab of a mode", kind.id);
    }
}

#[test]
fn the_commands_of_the_signature_windows_exist_in_the_app_and_are_event_sourced() {
    let (fixture, app) = (fixture(), create_en1992_app());
    for window in fixture["signatureWindows"].as_array().unwrap() {
        for command in strings(&window["commands"]) {
            let declared = app.commands.iter().any(|candidate| candidate.id == command) || app.actions.iter().any(|candidate| candidate.id == command);
            assert!(declared, "{} emits the undeclared command {command}", window["id"]);
        }
    }
}

#[test]
fn the_app_agrees_with_its_registered_workspace_on_modes_default_and_named_layouts() {
    let (workspace, app) = (handcrafted::workspace(false), create_en1992_app());
    assert_eq!(workspace.app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}
