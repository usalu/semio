//! 🔐️ Exposes the shared test context of the Terrain editor library tests.

use crate as artifact;

#[path = "../🧰️context/🦀️.rs"]
pub mod context;

#[test]
fn the_editor_declares_every_listed_shortcut_once() {
    let listed: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/⌨️shortcuts/🔣️.json")).unwrap();
    let definition = super::create_gis3d_app();
    for case in listed.as_array().unwrap() {
        let keys = case["keys"].as_str().unwrap();
        let bound: Vec<_> = definition.keybindings.iter().filter(|binding| binding.keys == keys).collect();
        assert_eq!(bound.len(), 1, "{keys}");
        assert_eq!(bound[0].action.action, case["action"].as_str().unwrap(), "{keys}");
        let args = bound[0].action.args.as_ref().map(|args| serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(args)).unwrap());
        assert_eq!(args.unwrap_or(serde_json::Value::Null), case["args"], "{keys}");
    }
}

/// 🎨️ Everything the command panel offers can be run from there: an input that no form asks for is never a required one.
#[test]
fn the_palette_offers_only_what_a_person_can_fill_in() {
    let definition = super::create_gis3d_app();
    let actions = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window).into_iter().map(|action| (action.id.clone(), action.in_palette, action.args.clone())).collect::<Vec<_>>());
    let commands = definition.commands.iter().map(|command| (command.id.clone(), command.in_palette, command.args.clone()));
    for (id, _, args) in actions.chain(commands).filter(|(_, in_palette, _)| *in_palette) {
        for arg in args.iter().filter(|arg| arg.required && arg.default.is_none()) {
            assert!(!matches!(arg.presentation, Some(semio_plugin::ArgPresentation::Hidden)), "{id} needs {} and no form asks for it", arg.id);
        }
    }
}
