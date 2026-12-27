//! 🧪️ The shared walkthrough fixtures run against the Rust viewer.
use super::{describe_condition, move_viewer, question_chunks, QuestionChunk, screen_at, screen_count, Screen};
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
        let chunks: Vec<_> = question_chunks(&question).into_iter().map(|chunk| match chunk { QuestionChunk::Control(offset) => serde_json::json!({"kind":"control","offset":offset}), QuestionChunk::Columns(offset) => serde_json::json!({"kind":"columns","offset":offset}) }).collect();
        assert_eq!(serde_json::json!(chunks), entry["expect"]);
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

#[test]
fn image_choice_chunks_fit_the_node_budget() {
    let source: Value = serde_json::from_str(include_str!("../../../✍️answering/🧪️tests/🧫️fixtures/🔣️image-source.json")).unwrap();
    for entry in list(&fixture(), "imagePages") {
        let count = entry["long"].as_u64().unwrap() + entry["short"].as_u64().unwrap();
        let options: Vec<_> = (0..count).map(|index| serde_json::json!({"value": index.to_string(), "label": index.to_string(), "src": if index < entry["long"].as_u64().unwrap() { &source[entry["source"].as_str().unwrap_or("source")] } else { &source["smallSource"] }})).collect();
        let question: FormQuestion = typed(&serde_json::json!({"id":"images", "label":"Images", "kind":entry["kind"], "appearance":"images", "options":options}));
        let offsets: Vec<_> = question_chunks(&question).into_iter().map(|chunk| match chunk { QuestionChunk::Control(offset) => offset, QuestionChunk::Columns(_) => unreachable!() }).collect();
        assert_eq!(serde_json::json!(offsets), entry["expect"]);
    }
}

#[test]
fn resource_choice_chunks_follow_rendered_page_sizes() {
    let fixture: Value = serde_json::from_str(include_str!("../../../✍️answering/🧪️tests/🧫️fixtures/🖼️multiple-resources.json")).unwrap();
    let source = format!("{}{}{}", fixture["sourcePrefix"].as_str().unwrap(), fixture["sourceRepeat"].as_str().unwrap().repeat(fixture["sourceRepeatCount"].as_u64().unwrap() as usize), fixture["sourceSuffix"].as_str().unwrap());
    let options: Vec<_> = fixture["options"].as_array().unwrap().iter().map(|option| {
        let mut option = option.clone();
        option["src"] = Value::String(source.clone());
        option
    }).collect();
    let question: FormQuestion = typed(&serde_json::json!({"id":"gallery", "label":"Gallery", "kind":"multi", "appearance":"images", "options":options}));
    assert_eq!(super::question_chunks_for(&question, false), vec![QuestionChunk::Control(0), QuestionChunk::Control(2)]);
    assert_eq!(super::question_chunks_for(&question, true), vec![QuestionChunk::Control(0)]);
}
