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
