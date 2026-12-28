//! 📄️ Unit tests of shell-docs; the work package moves the tests of its sources here.

use crate::{key_event_matches_chord, resolve_tool_shortcut_id_v1};
use semio_ui_wgpu_input::{KeyAction, PointerModifiers};

const TOOL_SHORTCUT_FIXTURE: &str = include_str!("../../../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json");

fn fixture_event(event: &serde_json::Value, accelerator_as_platform: bool) -> (KeyAction, PointerModifiers, bool) {
    let flag = |name: &str| event.get(name).and_then(serde_json::Value::as_bool).unwrap_or(false);
    let key = event["key"].as_str().expect("event key");
    let action = if key == " " { KeyAction::Space(false) } else { KeyAction::Char(key.to_owned()) };
    let apple = semio_renderer_wgpu_host_base::host_platform_uses_meta();
    let accelerator = flag("ctrlKey") || flag("metaKey");
    let (ctrl, meta) = if accelerator_as_platform { (accelerator && !apple, accelerator && apple) } else { (flag("ctrlKey"), flag("metaKey")) };
    (action, PointerModifiers { shift: flag("shiftKey"), ctrl, alt: flag("altKey"), meta, repeat: false, physical: None }, flag("isComposing"))
}

fn focus_blocks(focus: &str) -> bool {
    matches!(focus, "input" | "textarea" | "contenteditable" | "textbox" | "combobox")
}

#[test]
fn mode_tool_shortcuts_follow_the_language_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(TOOL_SHORTCUT_FIXTURE).expect("fixture parses");
    let tools = fixture["app"]["tools"].as_array().expect("tools");
    let keys_of = |id: &str| tools.iter().find(|tool| tool["id"] == id).and_then(|tool| tool["keys"].as_str());
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(cases.len() >= 20);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let mode = fixture["app"]["modes"].as_array().unwrap().iter().find(|mode| mode["id"] == case["mode"]);
        let mode_tools: Vec<(&str, Option<&str>)> = mode.map(|mode| mode["tools"].as_array().unwrap().iter().filter_map(|id| id.as_str()).map(|id| (id, keys_of(id))).collect()).unwrap_or_default();
        let (action, modifiers, composing) = fixture_event(&case["event"], false);
        let blocked = composing || focus_blocks(case["focus"].as_str().unwrap());
        let resolved = resolve_tool_shortcut_id_v1(mode_tools, &action, &modifiers, blocked);
        assert_eq!(resolved, case["expected"].as_str(), "{name}");
    }
}

#[test]
fn tool_shortcut_chords_agree_with_an_independent_reference_matcher() {
    let fixture: serde_json::Value = serde_json::from_str(TOOL_SHORTCUT_FIXTURE).expect("fixture parses");
    let rows = fixture["chords"].as_array().expect("chords");
    assert!(!rows.is_empty());
    for row in rows {
        let chord = row["chord"].as_str().unwrap();
        let (action, modifiers, _) = fixture_event(&row["event"], chord.split('+').any(|part| part == "mod"));
        let reference = {
            let parts: Vec<&str> = chord.split('+').collect();
            let (key, declared) = parts.split_last().unwrap();
            let apple = semio_renderer_wgpu_host_base::host_platform_uses_meta();
            let want = |name: &str| declared.contains(&name);
            let pressed = (modifiers.shift, modifiers.alt, modifiers.ctrl, modifiers.meta);
            let expected = (want("shift"), want("alt"), want("mod") && !apple || want("ctrl"), want("mod") && apple || want("meta"));
            let typed = match &action {
                KeyAction::Char(text) => text.to_ascii_lowercase(),
                KeyAction::Space(_) => "space".to_owned(),
                other => panic!("unexpected action {other:?}"),
            };
            pressed == expected && typed == *key
        };
        assert_eq!(key_event_matches_chord(&action, &modifiers, chord), reference, "chord {chord}");
        assert_eq!(reference, row["matches"].as_bool().unwrap(), "chord {chord} against the fixture");
    }
}

#[test]
fn menu_actions_preserve_the_mounted_id_for_direct_and_staged_dispatch() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/📂️context-menus-and-drops/window-menu.json")).unwrap();
    for window in fixture["windows"].as_array().unwrap() {
        let id = window["id"].as_str().unwrap();
        let action = window["action"].as_str().unwrap();
        for (verb, staged) in [(action, false), ("resize", true)] {
            let item = crate::window_menu_descriptor("editor.input", id, verb, staged);
            assert_eq!(item.controller_id, "editor.input");
            assert_eq!(item.action, if staged { "shell.openActionPane" } else { verb });
            let args = item.args.unwrap();
            assert_eq!(args.get("windowId").and_then(|value| value.as_str()), Some(id));
            assert_eq!(args.get("actionId").and_then(|value| value.as_str()), staged.then_some(verb));
        }
    }
}
