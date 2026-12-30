//! ⚖️ The shared evidence cases against the native command.
use super::*;

fn cases() -> serde_json::Value { serde_json::from_str(include_str!("🔣️cases.json")).expect("evidence cases") }

#[test]
fn the_words_are_read_as_the_shared_cases_say() {
    for case in cases()["arguments"].as_array().unwrap() {
        let words: Vec<String> = serde_json::from_value(case["words"].clone()).unwrap();
        let expected = (case["native"] == true).then(|| Request { language: case["language"].as_str().map(str::to_owned) });
        assert_eq!(Request::parse(&words), expected, "{words:?}");
    }
}

#[test]
fn an_answer_prints_as_the_shared_cases_say() {
    for case in cases()["answers"].as_array().unwrap() {
        assert_eq!(render(case["body"].as_str().unwrap().as_bytes()), case["output"].as_str().map(str::to_owned), "{}", case["name"]);
    }
}

#[test]
fn every_language_has_a_progress_notice() {
    assert_eq!(progress(None), LANGUAGES.map(|id| progress(Some(id))).join("\n"));
}
