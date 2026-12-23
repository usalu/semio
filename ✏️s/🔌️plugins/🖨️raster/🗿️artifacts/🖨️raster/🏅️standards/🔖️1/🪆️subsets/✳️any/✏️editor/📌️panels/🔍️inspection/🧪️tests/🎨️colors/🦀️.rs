//! 🧪️ The colour rows projected from the neutral colour cases in both languages.
use super::*;

#[test]
fn colour_rows_offer_both_colours_their_commands_and_the_swatches() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎨️colors/🔣️.json")).unwrap();
    let defaults: Vec<&str> = fixture["swatches"].as_array().unwrap().iter().map(|color| color.as_str().unwrap()).collect();
    assert_eq!(defaults, DEFAULT_SWATCHES);
    let field = |name: &str| fixture["config"][name].as_str().unwrap().to_string();
    let config = RasterConfig { brush_color: field("foreground"), secondary_color: field("background"), recent_colors: field("recent"), ..Default::default() };
    for (locale, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
        let mut projected = serde_json::Map::new();
        let mut text = String::new();
        for row in rows(&config, labels).unwrap().into_iter().chain(swatches(&config, labels, usize::MAX).unwrap()) {
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(row)).unwrap();
            text.push_str(&json);
            let mut pending = vec![serde_json::from_str::<serde_json::Value>(&json).unwrap()];
            while let Some(node) = pending.pop() {
                pending.extend(node["children"].as_array().into_iter().flatten().cloned());
                if let Some(key) = node["key"].as_str() {
                    projected.insert(key.to_string(), node.clone());
                }
            }
        }
        for (_, label) in fixture["labels"][locale].as_object().unwrap() {
            assert!(text.contains(label.as_str().unwrap()), "{locale}: {label}");
        }
        for case in fixture["inputs"].as_array().unwrap() {
            let node = &projected[&format!("{ROOT}.{}", case["key"].as_str().unwrap())];
            assert_eq!(node["component"]["value"], case["value"], "{case}");
            let bindings = node["bindings"].as_array().unwrap();
            assert_eq!(bindings.len(), case["triggers"].as_array().unwrap().len(), "{case}");
            for (binding, trigger) in bindings.iter().zip(case["triggers"].as_array().unwrap()) {
                assert_eq!((&binding["action"]["name"], &binding["trigger"]), (&case["action"], trigger), "{case}");
            }
        }
        for case in fixture["activations"].as_array().unwrap() {
            let node = &projected[&format!("{ROOT}.{}", case["key"].as_str().unwrap())];
            assert_eq!(node["component"]["target"]["activation"], case["action"], "{case}");
        }
    }
}
