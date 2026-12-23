use crate::{FormExpr, FormStep};
use crate::editor::forms::questions::visibility::*;
use semio_framework_pack_json::{from_json_str, parse, to_json_string, JsonMemberPolicy};
use semio_framework_test_fixtures::fixture_text;
use serde_json::Value;

fn vectors() -> Value { serde_json::from_str(fixture_text!("../../../✏️editor/❓️questions/🫥️visibility/🧪️tests/🧫️fixtures/🔣️.json")).unwrap() }

fn form(vectors: &Value, conditions: &serde_json::Map<String, Value>) -> Vec<FormStep> {
    let mut steps = vectors["steps"].clone();
    let apply = |node: &mut Value| { if let Some(condition) = conditions.get(node["id"].as_str().unwrap()) { if !condition.is_null() { node["condition"] = condition.clone(); } } };
    for step in steps.as_array_mut().unwrap() {
        apply(step);
        for block in step["blocks"].as_array_mut().unwrap() { apply(block); }
    }
    from_json_str(&steps.to_string(), JsonMemberPolicy::Reject).unwrap()
}

fn target(value: &Value) -> ConditionTarget<'_> {
    match value["question"].as_str() { Some(id) => ConditionTarget::Question(id), None => ConditionTarget::Step(value["step"].as_str().unwrap()) }
}

fn target_id(value: &Value) -> String { value["question"].as_str().or_else(|| value["step"].as_str()).unwrap().into() }

fn expression(value: &Value) -> Option<FormExpr> { from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap() }

fn json(expr: &Option<FormExpr>) -> Value { serde_json::from_str(&to_json_string(expr)).unwrap() }

#[test]
fn rule_edits_match_shared_vectors() {
    let vectors = vectors();
    for case in vectors["edits"].as_array().unwrap() {
        let steps = form(&vectors, &[(target_id(&case["target"]), case["before"].clone())].into_iter().collect());
        let value = parse(&case["value"].to_string(), JsonMemberPolicy::Reject).unwrap();
        let result = patch_condition(&steps, target(&case["target"]), case["path"].as_str().unwrap(), case["action"].as_str().unwrap(), &value);
        match case["error"].as_str() {
            Some(error) => assert_eq!(result.unwrap_err(), error, "{}", case["name"]),
            None => assert_eq!(result.unwrap(), expression(&case["after"]), "{}", case["name"]),
        }
    }
}

#[test]
fn diagnostics_match_shared_vectors() {
    let vectors = vectors();
    for case in vectors["issues"].as_array().unwrap() {
        let steps = form(&vectors, &[(target_id(&case["target"]), case["condition"].clone())].into_iter().collect());
        let found: Vec<Value> = condition_issues(&steps, target(&case["target"])).into_iter().map(|issue| serde_json::json!({"path": issue.path, "code": issue.code, "question": issue.question})).collect();
        assert_eq!(Value::Array(found), case["issues"], "{}", case["name"]);
    }
}

#[test]
fn sentences_read_in_both_languages() {
    let vectors = vectors();
    let steps = form(&vectors, &Default::default());
    for case in vectors["sentences"].as_array().unwrap() {
        let condition = expression(&case["condition"]);
        assert_eq!(condition_sentence(&steps, condition.as_ref(), false), case["en"].as_str().unwrap());
        assert_eq!(condition_sentence(&steps, condition.as_ref(), true), case["de"].as_str().unwrap());
        if let Some(condition) = condition { assert_eq!(rule_expr(&parse_rule(&condition)), condition); }
    }
}

#[test]
fn renamed_choices_are_followed() {
    let vectors = vectors();
    for case in vectors["renames"].as_array().unwrap() {
        let steps = form(&vectors, case["conditions"].as_object().unwrap());
        let changed: serde_json::Map<String, Value> = renamed_option_conditions(&steps, case["question"].as_str().unwrap(), case["old"].as_str().unwrap(), case["new"].as_str().unwrap())
            .into_iter().map(|(target, condition)| (match target { ConditionTarget::Question(id) | ConditionTarget::Step(id) => id.to_owned() }, json(&Some(condition)))).collect();
        assert_eq!(Value::Object(changed), case["changed"], "{}", case["name"]);
    }
}
