//! ✋️ Neutral gesture-modifier cases, shared with `🟦️.ts`.

use semio_ui_locale::{Locale, Terminology};

use super::*;

#[test]
fn declared_modifiers_become_the_overview_rows_of_the_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let modifiers: Vec<GestureModifierDefinition> = serde_json::from_value(fixture["modifiers"].clone()).unwrap();
    let found: Vec<serde_json::Value> = gesture_modifier_rows(&modifiers)
        .into_iter()
        .map(|row| serde_json::json!({ "controlId": row.control_id, "en": row.label.resolve(Terminology::Native, Locale::En), "de": row.label.resolve(Terminology::Native, Locale::De), "keys": row.keys, "contexts": row.contexts.into_iter().collect::<Vec<_>>() }))
        .collect();
    assert_eq!(serde_json::Value::Array(found), fixture["rows"]);
}
