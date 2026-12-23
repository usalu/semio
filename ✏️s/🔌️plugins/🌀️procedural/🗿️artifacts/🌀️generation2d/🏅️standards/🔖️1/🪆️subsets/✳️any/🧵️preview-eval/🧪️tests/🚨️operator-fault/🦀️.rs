//! 🚨️ A faulted reply keeps the operator's own message in both languages.

use super::*;

#[test]
fn operator_faults_match_the_shared_fixture() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let reply = semio_framework_value::DslValue::object([("message".to_string(), semio_framework_value::DslValue::String(row["message"].as_str().unwrap().to_string()))]);
        let fault = preview_eval_operator_fault(&reply);
        assert_eq!(fault.code.0, PREVIEW_EVAL_OPERATOR_FAULT);
        assert_eq!(fault.param("en"), row["en"].as_str(), "{row}");
        assert_eq!(fault.param("de"), row["de"].as_str(), "{row}");
    }
}
