//! 🧪️ Every code of the engine has words in English and German, and the shared sentences match.

use super::*;
use neural_engine::{ColdRetire, FAULT_CODES};
use semio_framework_value::FromValue;

fn parsed(source: &str) -> Json {
    json::parse(source, json::JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn every_code_has_english_and_german_words() {
    let words = parsed(WORDS);
    let codes = words.get("codes").unwrap();
    for entry in FAULT_CODES.iter().map(|code| codes.get(code).unwrap_or_else(|| panic!("{code} has no words"))).chain(words.get("unknown")) {
        for locale in ["en", "de"] {
            assert!(!entry.get(locale).and_then(Json::as_str).unwrap().is_empty());
        }
    }
    assert_eq!(codes.as_object().unwrap().iter().count(), FAULT_CODES.len());
}

#[test]
fn every_shared_fault_reads_as_its_sentences() {
    let fixture = parsed(include_str!("🧫️fixtures/🔣️.json"));
    for case in fixture.get("cases").unwrap().as_array().unwrap() {
        let fault = Dictionary::from_value(json::to_dsl_value(case.get("fault").unwrap())).unwrap();
        for locale in ["en", "de"] {
            assert_eq!(flow_error_text(&fault, locale).as_deref(), case.get(locale).and_then(Json::as_str), "{:?}", case.get("id"));
        }
        assert_eq!(flow_error_text(&fault, "fr"), None);
        fault.retire_cold();
    }
}
