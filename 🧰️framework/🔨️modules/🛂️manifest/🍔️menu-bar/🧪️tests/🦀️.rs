//! 🍔️ Neutral menu-bar cases, shared with `🟦️.ts`.

use super::*;

#[test]
fn menus_follow_the_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let entries: Vec<MenuBarEntry> = case["entries"].as_array().unwrap().iter().map(|entry| MenuBarEntry { id: entry["id"].as_str().unwrap(), category: entry["category"].as_str().unwrap() }).collect();
        let menus: Vec<serde_json::Value> = menu_bar(&entries).iter().map(|menu| serde_json::json!({ "id": menu.layout.id, "en": menu.layout.en, "de": menu.layout.de, "sections": menu.sections })).collect();
        assert_eq!(serde_json::Value::Array(menus), case["expected"], "{}", case["name"]);
    }
}
