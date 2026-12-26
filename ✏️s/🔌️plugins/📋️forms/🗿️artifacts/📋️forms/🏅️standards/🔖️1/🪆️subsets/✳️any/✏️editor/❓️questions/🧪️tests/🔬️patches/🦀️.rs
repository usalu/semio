use crate::FormQuestion;
use semio_framework_pack_json::Value;
use crate::editor::forms::questions::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn question_patches_match_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../❓️questions/🧪️tests/🧫️fixtures/🔣️patches.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let before: FormQuestion = semio_framework_pack_json::from_json_str(&case["before"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let value = semio_framework_pack_json::parse(&case["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let result = patch_question(&before, case["field"].as_str().unwrap(), &value);
        if let Some(error) = case["error"].as_str() {
            assert_eq!(result.unwrap_err(), error, "{}", case["name"]);
        } else {
            let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&result.unwrap())).unwrap();
            let expected: FormQuestion = semio_framework_pack_json::from_json_str(&case["after"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&expected)).unwrap();
            assert_eq!(actual, expected, "{}", case["name"]);
        }
    }
}

#[test]
fn question_choices_match_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../❓️questions/🧪️tests/🧫️fixtures/🔣️choices.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let before: FormQuestion = semio_framework_pack_json::from_json_str(&case["before"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let value = semio_framework_pack_json::parse(&case["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let result = patch_choice(&before, case["option"].as_str().unwrap(), case["field"].as_str().unwrap(), &value);
        if let Some(error) = case["error"].as_str() { assert_eq!(result.unwrap_err(), error, "{}", case["name"]); }
        else {
            let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&result.unwrap())).unwrap();
            let expected: FormQuestion = semio_framework_pack_json::from_json_str(&case["after"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&expected)).unwrap();
            assert_eq!(actual, expected, "{}", case["name"]);
        }
    }
}

#[test]
fn every_seeded_text_follows_the_authors_language() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️seeds.json")).unwrap();
    for (english, german) in fixture["german"].as_object().unwrap() {
        assert_eq!(localized_seed(english, true), german.as_str().unwrap());
        assert_eq!(&localized_seed(english, false), english);
    }
    for kind in ["text", "longText", "email", "url", "phone", "number", "slider", "boolean", "single", "multi", "ranking", "matrix", "rating", "scale", "note", "date", "time", "dateTime", "signature", "color", "image", "file", "vector"] {
        let mut question = default_question_for_kind(kind, "q".into());
        let english = question.label.clone();
        localize_seed_question(&mut question, true);
        assert_eq!(question.label, fixture["german"][english.as_str()].as_str().unwrap(), "{kind}");
    }
}

#[test]
fn numeric_default_text_is_preserved_through_authoring() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️numeric-default.json")).unwrap();
    let question = default_question_for_kind("number", "q".into());
    for row in rows.as_array().unwrap() {
        let input = row["input"].as_str().unwrap();
        let result = patch_question(&question, "default", &Value::from(input.to_string()));
        if let Some(error) = row["error"].as_str() { assert_eq!(result.unwrap_err(), error, "{input}"); continue; }
        let actual = result.unwrap().default.map(|value| semio_framework_pack_json::to_json_string(&value)).unwrap_or_else(|| "null".into());
        assert_eq!(actual, row["expected"].as_str().unwrap(), "{input}");
    }
}
