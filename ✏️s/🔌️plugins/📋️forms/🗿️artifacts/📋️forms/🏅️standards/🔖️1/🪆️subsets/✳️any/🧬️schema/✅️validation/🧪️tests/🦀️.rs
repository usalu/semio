use crate::standards::v1::subsets::any::schema::validation::{answer_error, initial_answer, pattern::compile_pattern, step_errors};
use semio_framework_artifact_playbook_playbook::{effective_values, eval_playbook_expr, visible_blocks, PlaybookExpr, PlaybookStep, PlaybookValues};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::DslValue;

fn parsed<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn answers(value: &serde_json::Value) -> PlaybookValues {
    value.as_object().unwrap().iter().map(|(key, value)| (key.clone(), parsed::<DslValue>(value))).collect()
}

fn fixture(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn answer_validation_matches_shared_vectors() {
    let fixture = fixture(fixture_text!("../../../../../🧪️tests/🧫️fixtures/✅️validation/🔣️answers.json"));
    for case in fixture["cases"].as_array().unwrap() {
        let actual = answer_error(&parsed(&case["question"]), &parsed(&case["value"]));
        assert_eq!(actual.as_ref().map(|error| error.code.as_str()), case["error"].as_str(), "{}", case["name"]);
        let bound = actual.and_then(|error| error.bound).map(|bound| serde_json::Value::from(&bound));
        assert_eq!(bound, case.get("bound").cloned(), "{}", case["name"]);
    }
}

#[test]
fn a_question_starts_unanswered_without_a_default() {
    let slider = parsed(&serde_json::json!({"id": "q", "label": "q", "kind": "slider", "min": 2}));
    assert_eq!(initial_answer(&slider), DslValue::Null);
    let boolean = parsed(&serde_json::json!({"id": "q", "label": "q", "kind": "boolean", "default": false}));
    assert_eq!(initial_answer(&boolean), DslValue::Bool(false));
}

#[test]
fn patterns_match_the_platform_oracle_vectors() {
    let fixture = fixture(fixture_text!("../../../../../🧪️tests/🧫️fixtures/✅️validation/🔣️patterns.json"));
    for case in fixture["matches"].as_array().unwrap() {
        let pattern = case["pattern"].as_str().unwrap();
        let compiled = compile_pattern(pattern).unwrap_or_else(|| panic!("{pattern}"));
        for (input, expected) in case["inputs"].as_array().unwrap().iter().zip(case["expected"].as_array().unwrap()) {
            assert_eq!(compiled.matches(input.as_str().unwrap()), expected.as_bool().unwrap(), "{pattern} {input}");
        }
    }
    for group in ["refused", "overBounds"] {
        for pattern in fixture[group].as_array().unwrap() {
            assert!(compile_pattern(pattern.as_str().unwrap()).is_none(), "{pattern}");
        }
    }
}

#[test]
fn visibility_matches_shared_vectors() {
    let fixture = fixture(fixture_text!("../../../../../🧪️tests/🧫️fixtures/✅️validation/🔣️visibility.json"));
    for case in fixture["expressions"].as_array().unwrap() {
        let expr: PlaybookExpr = parsed(&case["expr"]);
        let values = answers(&case["values"]);
        assert_eq!(eval_playbook_expr(&expr, &values).as_bool(), case["result"].as_bool(), "{}", case["name"]);
        values.retire_cold();
    }
    let steps: Vec<PlaybookStep> = fixture["steps"].as_array().unwrap().iter().map(parsed).collect();
    for scenario in fixture["scenarios"].as_array().unwrap() {
        let values = answers(&scenario["values"]);
        let effective = effective_values(&steps, &values);
        let expected = answers(&scenario["effective"]);
        assert_eq!(*effective, expected, "{}", scenario["name"]);
        for step in &steps {
            let shown: Vec<&str> = visible_blocks(step, &effective).iter().map(|block| block.id.as_str()).collect();
            assert_eq!(serde_json::json!(shown), scenario["shown"][step.id.as_str()], "{}", scenario["name"]);
        }
        let errors: Vec<String> = steps.iter().flat_map(|step| step_errors(step, &effective)).map(|error| error.question_id).collect();
        assert_eq!(serde_json::json!(errors), scenario["errors"], "{}", scenario["name"]);
        values.retire_cold();
        expected.retire_cold();
    }
}
