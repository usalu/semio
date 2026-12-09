//! 🖐️ The handcrafted workspace of the EN 1993 viewer against its language-agnostic fixture `🔣️.json`: the same modes as the editor, the windows of every mode and the read-only signature windows.

use crate::create_en1993_viewer;
use crate::handcrafted;
use semio_s_plugin_norm_app_surface::blocks::window_kinds;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("the handcrafted fixture is JSON")
}

fn roles_of(layout: &semio_plugin::WindowLayout) -> Vec<String> {
    window_kinds(&layout.root).iter().map(|kind| kind.trim_start_matches("norm-en1993-").to_owned()).collect()
}

#[test]
fn the_viewer_declares_the_modes_of_the_fixture_and_lays_out_their_windows() {
    let (fixture, app) = (fixture(), create_en1993_viewer());
    assert_eq!(app.default_mode_id, fixture["defaultMode"].as_str().unwrap());
    assert_eq!(app.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), fixture["modes"].as_array().unwrap().iter().map(|mode| mode["id"].as_str().unwrap()).collect::<Vec<_>>());
    for expected in fixture["modes"].as_array().unwrap() {
        let mode = app.modes.iter().find(|mode| mode.id == expected["id"].as_str().unwrap()).expect("mode");
        assert_eq!(mode.label.resolve(Terminology::Native, Locale::De).to_string(), expected["label"]["de"].as_str().unwrap());
        let named = app.named_layouts.iter().find(|layout| Some(&layout.id) == mode.layout_id.as_ref()).expect("desktop layout");
        let wanted: Vec<String> = expected["desktopWindows"].as_array().unwrap().iter().map(|role| role.as_str().unwrap().to_owned()).collect();
        assert_eq!(roles_of(&named.layout), wanted, "{}", mode.id);
    }
}

#[test]
fn the_signature_windows_are_window_kinds_and_the_narrow_layouts_hold_every_window() {
    let (fixture, app) = (fixture(), create_en1993_viewer());
    for window in fixture["signatureWindows"].as_array().unwrap() {
        let kind = app.window_kinds.iter().find(|kind| kind.id == window["id"].as_str().unwrap()).expect("window kind");
        assert_eq!(kind.body_key, window["bodyKey"].as_str().unwrap());
        assert_eq!(kind.label.resolve(Terminology::Native, Locale::En).to_string(), window["label"]["en"].as_str().unwrap());
    }
    let mut all: Vec<String> = fixture["windows"].as_array().unwrap().iter().map(|role| role.as_str().unwrap().to_owned()).collect();
    all.sort();
    for layout in app.named_layouts.iter().filter(|layout| !layout.id.ends_with("-desktop")) {
        let mut roles = roles_of(&layout.layout);
        roles.sort();
        assert_eq!(roles, all, "{}", layout.id);
    }
}

#[test]
fn the_viewer_never_binds_an_edit_command() {
    let app = create_en1993_viewer();
    for edit in ["setField", "setFields", "insertItem", "removeItem", "applyRemedy"] {
        assert!(!app.commands.iter().any(|command| command.id == edit) && !app.actions.iter().any(|action| action.id == edit), "{edit}");
    }
}

#[test]
fn the_viewer_agrees_with_its_registered_workspace_on_modes_default_and_named_layouts() {
    let (workspace, app) = (handcrafted::workspace(true), create_en1993_viewer());
    assert_eq!(workspace.app_disagreement(true, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}
