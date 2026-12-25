//! 🧪️ The fixtures the renderer's theme scope reads too.

use super::adjusted;

#[test]
fn the_same_accents_are_adjusted_as_in_the_renderer() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎨️ThemeScopeHost/🧫️fixtures/🔣️.json")).expect("fixtures");
    for case in cases.as_array().expect("cases") {
        let text = |key: &str| case[key].as_str().expect("text");
        assert_eq!(adjusted(text("input"), text("background")), case["expect"]["adjusted"].as_bool().expect("flag"), "{}", case["name"]);
    }
}
