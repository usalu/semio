//! 🧪️ The shared walkthrough fixtures run against the Rust viewer.
use super::{describe_condition, move_viewer, question_offsets, screen_at, screen_count, Screen};
use crate::schema::definition::FormsDefinition;
use crate::{FormExpr, FormQuestion};
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚶️walkthrough.json")).expect("walkthrough fixture") }
fn typed<T: semio_framework_value::FromValue>(value: &Value) -> T { semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture record") }
fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] { value[key].as_array().expect(key) }

#[test]
fn screens() {
    let fixture = fixture();
    let definition: FormsDefinition = typed(&fixture["definition"]);
    let names: Vec<String> = (0..screen_count(&definition))
        .map(|index| match screen_at(&definition, index) {
            Screen::Welcome => "welcome".to_string(),
            Screen::Step(step) => format!("step:{}", definition.steps[step].id),
            Screen::Thanks => "thanks".to_string(),
        })
        .collect();
    assert_eq!(serde_json::json!(names), fixture["screens"]);
    assert_eq!(screen_count(&FormsDefinition::default()), 0);
}

#[test]
fn conditions_in_words() {
    let fixture = fixture();
    let definition: FormsDefinition = typed(&fixture["definition"]);
    for entry in list(&fixture, "conditions") {
        let expr: FormExpr = typed(&entry["expr"]);
        assert_eq!(describe_condition(&definition, &expr, false), entry["en"].as_str().expect("en"));
        assert_eq!(describe_condition(&definition, &expr, true), entry["de"].as_str().expect("de"));
    }
}

#[test]
fn long_choice_lists_and_row_lists_are_shown_in_chunks() {
    for entry in list(&fixture(), "units") {
        let mut raw = entry["question"].clone();
        for (field, key) in [("options", "options"), ("rows", "rows")] {
            if let Some(count) = entry[field].as_u64() {
                raw[key] = serde_json::json!((0..count).map(|index| serde_json::json!({ "value": format!("v{index}"), "label": format!("L{index}") })).collect::<Vec<_>>());
            }
        }
        let question: FormQuestion = typed(&raw);
        assert_eq!(serde_json::json!(question_offsets(&question)), entry["expect"]);
    }
}

#[test]
fn position_changes() {
    for entry in list(&fixture(), "positions") {
        let pair = |value: &Value| (value[0].as_u64().expect("screen") as u32, value[1].as_u64().expect("page") as u32);
        let request = &entry["request"];
        let moved = move_viewer(pair(&entry["before"]), request["screen"].as_str(), request["page"].as_str(), request["value"].as_str());
        assert_eq!(moved, pair(&entry["after"]), "{}", entry["name"]);
    }
}
