//! 🧪️ The shared scoring vectors.

use super::{is_correct, question_results, score, FormsQuestionResult, FormsScore};
use crate::schema::definition::FormsDefinition;
use crate::schema::response::FormsAnswer;
use semio_framework_test_fixtures::fixture_text;
const _: &[u8] = include_bytes!("🧫️fixtures/🔣️.json");

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn exact_numbers_do_not_score_as_neighbors() {
    use semio_framework_value::{DslValue, Number};
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../📨️response/📊️report/💯️scoring/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut definition: FormsDefinition = decode(&fixture["definition"]);
    let question = definition.steps.iter().flat_map(|step| &step.blocks).find(|block| block.id == "sum").unwrap();
    let value = |entry: &serde_json::Value| {
        let text = entry["value"].as_str().unwrap();
        DslValue::Number(match entry["kind"].as_str().unwrap() { "int" => Number::Int(text.parse().unwrap()), "uint" => Number::UInt(text.parse().unwrap()), _ => Number::Float(text.parse().unwrap()) })
    };
    for case in fixture["exactNumbers"].as_array().unwrap() {
        let (left, right) = (value(&case["left"]), value(&case["right"]));
        let expected = case["correct"].as_bool().unwrap();
        for (entry, number) in [(&case["left"], &left), (&case["right"], &right)] {
            if entry["kind"] != "float" {
                let text = entry["value"].as_str().unwrap();
                assert_eq!(crate::schema::definition::correct_text(question, number), text);
                assert_eq!(crate::schema::definition::parse_correct(question, text).as_ref(), Some(number));
            }
        }
        assert_eq!(is_correct("number", &left, &right), expected, "{case}");
        assert_eq!(is_correct("vector", &DslValue::Array(vec![left.clone()]), &DslValue::Array(vec![right.clone()])), expected, "{case}");
        assert_eq!(is_correct("matrix", &DslValue::Object(vec![("n".into(), left)]), &DslValue::Object(vec![("n".into(), right)])), expected, "{case}");
    }
    assert!(!is_correct("number", &DslValue::float(f64::NAN), &DslValue::float(f64::NAN)));
    assert!(is_correct("number", &DslValue::float(f64::INFINITY), &DslValue::float(f64::INFINITY)));
    let question = definition.steps.iter_mut().flat_map(|step| &mut step.blocks).find(|block| block.id == "sum").unwrap();
    question.score.as_mut().unwrap().correct = DslValue::Number(Number::UInt(9_007_199_254_740_993));
    let answers = vec![FormsAnswer { question_id: "sum".into(), label: "Sum".into(), kind: "number".into(), value: DslValue::Number(Number::UInt(9_007_199_254_740_992)) }];
    assert_eq!(score(&definition, &answers).unwrap().points, 0);
    assert!(!question_results(&definition, &answers)[0].correct);
}

#[test]
fn shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../📨️response/📊️report/💯️scoring/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let definition: FormsDefinition = decode(&fixture["definition"]);
    for case in fixture["cases"].as_array().unwrap() {
        let answers: Vec<FormsAnswer> = case["answers"].as_object().unwrap().iter().map(|(id, value)| FormsAnswer { question_id: id.clone(), label: id.clone(), kind: "text".into(), value: decode(value) }).collect();
        let expected: FormsScore = decode(&case["expected"]);
        assert_eq!(score(&definition, &answers), Some(expected), "{}", case["name"]);
        let results: Vec<FormsQuestionResult> = case["results"].as_array().unwrap().iter().map(decode).collect();
        assert_eq!(question_results(&definition, &answers), results, "{}", case["name"]);
    }
    assert_eq!(score(&definition, &[]), None);
}

#[test]
fn unkeyed_questions_do_not_penalize_responses() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../📨️response/📊️report/💯️scoring/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let fixture = &fixture["unkeyed"];
    let definition: FormsDefinition = decode(&fixture["definition"]);
    for case in fixture["cases"].as_array().unwrap() {
        let answers: Vec<FormsAnswer> = case["answers"].as_object().unwrap().iter().map(|(id,value)| FormsAnswer { question_id:id.clone(), label:id.clone(), kind:"text".into(), value:decode(value) }).collect();
        let expected = if case["expected"].is_null() { None } else { Some(decode::<FormsScore>(&case["expected"])) };
        assert_eq!(score(&definition,&answers), expected, "{}", case["name"]);
        let results: Vec<FormsQuestionResult> = case["results"].as_array().unwrap().iter().map(decode).collect();
        assert_eq!(question_results(&definition,&answers),results,"{}",case["name"]);
    }
}

#[test]
fn duplicate_answers_use_the_first_value() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../📨️response/📊️report/💯️scoring/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let definition: FormsDefinition = decode(&fixture["unkeyed"]["definition"]);
    for case in fixture["duplicateAnswers"].as_array().unwrap() {
        let answers: Vec<FormsAnswer> = case["answers"].as_array().unwrap().iter().map(|item| FormsAnswer { question_id: item["questionId"].as_str().unwrap().into(), label: String::new(), kind: "text".into(), value: decode(&item["value"]) }).collect();
        let expected = if case["expected"].is_null() { None } else { Some(decode::<FormsScore>(&case["expected"])) };
        assert_eq!(score(&definition, &answers), expected, "{}", case["name"]);
        let results: Vec<FormsQuestionResult> = case["results"].as_array().unwrap().iter().map(decode).collect();
        assert_eq!(question_results(&definition, &answers), results, "{}", case["name"]);
    }
}
