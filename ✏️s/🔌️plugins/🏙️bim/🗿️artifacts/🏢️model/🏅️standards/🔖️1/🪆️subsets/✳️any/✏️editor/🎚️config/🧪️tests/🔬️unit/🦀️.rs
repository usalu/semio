//! 🧪️ The app config: the choices follow the language-neutral fixture, and the config and its mutation pass the laws of every persisted configuration.

use super::*;

const FIXTURE: &str = include_str!("../🗂️fixtures/🔣️.json");

#[test]
fn the_choices_follow_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    let mut config = BimConfig::default();
    for step in fixture["steps"].as_array().expect("steps") {
        let text = |name: &str| step[name].as_str().expect("text").to_string();
        config = config.choosing(&text("tool"), &text("option"), &text("value"));
        let expected: Vec<(String, String)> = step["entries"].as_array().expect("entries").iter().map(|pair| (pair[0].as_str().expect("key").to_string(), pair[1].as_str().expect("value").to_string())).collect();
        assert_eq!(config.entries(), expected);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_config_obeys_the_configuration_laws() {
    let base = BimConfig::default().choosing("wall", "type", "wt-240");
    let next = base.choosing("wall", "location", "exterior");
    crate::render::window_config::assert_window_config_laws(&base, &BimConfigMutation::Replace(Replace { config: next })).await;
}
