//! 🏭️ Deterministic large forms and response sets for work-bound laws; the TypeScript twin `🟦️.ts` builds the same ones from the same numbers.

use crate::schema::definition::FormsDefinition;
use crate::schema::response::{FormsAnswer, FormsResponse};
use crate::FormStep;
use semio_framework_pack_json::{JsonMemberPolicy, Value};
use semio_framework_value::DslValue;

pub fn fixture() -> Value {
    semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🔣️.json"), JsonMemberPolicy::Reject).expect("scale fixture")
}

pub fn at<'a>(value: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(value, |value, key| value.as_object().and_then(|object| object.get(key)).unwrap_or_else(|| panic!("scale fixture lacks {path}")))
}

pub fn count(value: &Value, path: &str) -> usize {
    at(value, path).as_f64().expect(path) as usize
}

fn kinds<'a>(spec: &'a Value) -> Vec<&'a str> {
    at(spec, "kinds").as_array().expect("kinds").iter().filter_map(Value::as_str).collect()
}

fn options(count: usize) -> String {
    (0..count).map(|index| format!(r#"{{"value":"o{index}","label":"Option {index}"}}"#)).collect::<Vec<_>>().join(",")
}

fn question(id: &str, number: usize, kind: &str, choices: usize, condition: Option<&str>) -> String {
    let choices = if matches!(kind, "single" | "multi") { format!(r#","options":[{}]"#, options(choices)) } else { String::new() };
    let condition = condition.map_or_else(String::new, |name| format!(r#","condition":{{"kind":"truthy","expr":{{"kind":"var","name":"{name}"}}}}"#));
    format!(r#"{{"id":"{id}","label":"Question {number}","kind":"{kind}"{choices}{condition}}}"#)
}

fn definition(steps: Vec<String>) -> FormsDefinition {
    semio_framework_pack_json::from_json_str(&format!(r#"{{"steps":[{}]}}"#, steps.join(",")), JsonMemberPolicy::Reject).expect("generated definition")
}

/// 🐘️ A form of `pages` pages; one question per page depends on that page's first one.
pub fn large_form(spec: &Value, pages: usize) -> FormsDefinition {
    let (per_page, choices, every, kinds) = (count(spec, "questionsPerPage"), count(spec, "options"), count(spec, "conditionalEvery"), kinds(spec));
    definition((0..pages).map(|page| {
        let gate = format!("q-{page}-0");
        let questions: Vec<String> = (0..per_page).map(|position| {
            let number = page * per_page + position;
            question(&format!("q-{page}-{position}"), number, kinds[number % kinds.len()], choices, (position == every - 1).then_some(gate.as_str()))
        }).collect();
        format!(r#"{{"id":"page-{page}","title":"Page {page}","blocks":[{}]}}"#, questions.join(","))
    }).collect())
}

pub fn response_form(spec: &Value) -> FormsDefinition {
    let questions: Vec<String> = kinds(spec).iter().enumerate().map(|(position, kind)| question(&format!("q-{position}"), position, kind, count(spec, "options"), None)).collect();
    definition(vec![format!(r#"{{"id":"page-0","title":"Page 0","blocks":[{}]}}"#, questions.join(","))])
}

pub fn response(spec: &Value, index: usize) -> FormsResponse {
    let choice = || DslValue::String(format!("o{}", index % count(spec, "options")));
    let answers = kinds(spec).iter().enumerate().map(|(position, kind)| FormsAnswer {
        question_id: format!("q-{position}"),
        label: format!("Question {position}"),
        kind: kind.to_string(),
        value: match *kind {
            "single" => choice(),
            "multi" => DslValue::Array(vec![choice()]),
            "rating" => DslValue::Number(semio_framework_value::Number::Int((index % 5) as i64 + 1)),
            "boolean" => DslValue::Bool(index % 2 == 0),
            _ => DslValue::String(format!("Answer {index}")),
        },
    }).collect();
    FormsResponse { id: format!("response-{index}"), submitted_at: (count(spec, "firstSubmittedAt") + index * count(spec, "spacing")) as u64, definition_version: "1".into(), answers }
}

pub fn many_responses(spec: &Value) -> Vec<FormsResponse> {
    (0..count(spec, "count")).map(|index| response(spec, index)).collect()
}

pub fn questions(definition: &FormsDefinition) -> usize {
    definition.steps.iter().map(|step: &FormStep| step.blocks.len()).sum()
}
