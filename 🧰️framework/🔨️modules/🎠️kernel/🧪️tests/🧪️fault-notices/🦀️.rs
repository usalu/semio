use super::*;
use serde_json::{json, Value};

#[test]
fn every_corpus_fault_resolves_to_its_notice_framework_first() {
    let corpus: Value = serde_json::from_str(include_str!("../../../🛂️manifest/🧪️tests/🧫️fixtures/🧫️fault-notices/🔣️.json")).unwrap();
    for row in corpus["resolutions"].as_array().unwrap() {
        let id = row.get("appNotices").unwrap_or(&corpus["appNotices"]);
        let table = corpus["tables"].as_array().unwrap().iter().find(|table| &table["id"] == id).unwrap();
        let notices: Vec<crate::FaultNoticeDefinition> = serde_json::from_value(table["notices"].clone()).unwrap();
        let declared = &row["fault"];
        let mut fault = Fault::new(FaultOrigin::App, declared["code"].as_str().unwrap().to_string(), declared["message"].as_str().unwrap_or(""));
        for (name, value) in declared["params"].as_object().into_iter().flatten() {
            fault = fault.with_param(name.clone(), value.as_str().unwrap());
        }
        fault.causes = declared["causes"].as_array().into_iter().flatten().map(|cause| FaultCause { retained_progress:None, message: String::new(), code: Some(FaultCode::new(cause["code"].as_str().unwrap().to_string())) }).collect();
        let terminology = semio_ui_locale::Terminology::parse(row["terminology"].as_str().unwrap()).unwrap();
        let locale = semio_ui_locale::Locale::parse(row["locale"].as_str().unwrap()).unwrap();
        let actual = fault_notice(&fault, &notices, terminology, locale).map_or(Value::Null, |notice| json!({"code": notice.code, "text": notice.text}));
        assert_eq!(actual, row["expected"], "{}", row["id"]);
    }
}

#[test]
fn a_fault_worded_in_both_languages_is_told_in_those_words() {
    let corpus: Value = serde_json::from_str(include_str!("../../../🛂️manifest/🧪️tests/🧫️fixtures/🧫️fault-notices/🔣️.json")).unwrap();
    for row in corpus["worded"].as_array().unwrap() {
        let mut fault = Fault::new(FaultOrigin::App, "app.command.invalid-payload".to_string(), "");
        for (name, value) in row["params"].as_object().unwrap() {
            fault = fault.with_param(name.clone(), value.as_str().unwrap());
        }
        let locale = semio_ui_locale::Locale::parse(row["locale"].as_str().unwrap()).unwrap();
        let actual = fault_notice(&fault, &[], semio_ui_locale::Terminology::ALL[0], locale).map_or(Value::Null, |notice| json!({"code": notice.code, "text": notice.text}));
        assert_eq!(actual, row["expected"], "{}", row["id"]);
    }
}
