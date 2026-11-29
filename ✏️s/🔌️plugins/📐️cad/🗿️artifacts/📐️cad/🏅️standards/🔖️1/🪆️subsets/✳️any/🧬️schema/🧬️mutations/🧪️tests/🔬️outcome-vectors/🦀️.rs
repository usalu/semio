//! 🧪️ Outcome vectors: every committed no-op and rejected cad mutation vector replayed through the production `CadMutation`.
//!
//! The vectors are the language-agnostic `(before, mutation, outcome, diff, after)` quintets under
//! `🧪️tests/🧫️fixtures/🧬️mutations/<kind>/<scenario>/`, decided from the specification by
//! `GET-CAD-WORKING-END-TO-END/stubs-gen-outcome-fixtures.py` and replayed independently by the Python
//! reference in `🧪️tests/📐️mutate-cad-1/🐍️.py`. The applied vectors keep their per-leaf modules.

use crate::CadMutation;
use protocol::ColdMutation;
use semio_framework_diagnostic::Severity;
use semio_framework_pack_json::{from_json_str, parse, JsonMemberPolicy, Value};
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_s_artifact_cad_cad_model_diff::CadDiff;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("committed vector file {} is readable: {error}", path.display()))
}

fn json_of<T: semio_framework_value::ToValue>(value: &T) -> Value {
    semio_framework_pack_json::from_dsl_value(&value.to_value())
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value.and_then(Value::as_array).map(|entries| entries.iter().filter_map(|entry| entry.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn assert_vector(directory: &Path) {
    let label = format!("{}/{}", directory.parent().and_then(Path::file_name).and_then(|name| name.to_str()).unwrap_or("?"), directory.file_name().and_then(|name| name.to_str()).unwrap_or("?"));
    let outcome = parse(&read(&directory.join("🎯️outcome/🔣️.json")), JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{label}: outcome decodes: {error:?}"));
    let status = outcome.get("status").and_then(Value::as_str).unwrap_or_else(|| panic!("{label}: the outcome declares a status"));
    if status == "applied" {
        return;
    }
    let before_text = read(&directory.join("📸️snapshot/⬅️before/🔣️.json"));
    let after_text = read(&directory.join("📸️snapshot/➡️after/🔣️.json"));
    let before: CadSnapshot = from_json_str(&before_text, JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{label}: before snapshot decodes: {error:?}"));
    let after: CadSnapshot = from_json_str(&after_text, JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{label}: after snapshot decodes: {error:?}"));
    let mutation: CadMutation = from_json_str(&read(&directory.join("🦠️mutation/🔣️.json")), JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{label}: mutation decodes: {error:?}"));
    assert_eq!(json_of(&before), parse(&before_text, JsonMemberPolicy::Reject).expect("before json"), "{label}: committed before JSON is not canonical");
    assert_eq!(after, before, "{label}: a {status} vector must not move the document");
    let produced = <CadMutation as ColdMutation<CadSnapshot>>::diff(&mutation, &before);
    assert_eq!(produced.diff(), &CadDiff::default(), "{label}: a {status} mutation must carry an empty diff");
    let applied = protocol::apply_diff_cold(produced.diff(), &before).unwrap_or_else(|error| panic!("{label}: an empty diff still applies cleanly: {error:?}"));
    assert_eq!(applied, before, "{label}: the empty diff moved the document");
    let messages = produced.messages();
    assert_eq!(messages.len(), 1, "{label}: exactly one diagnostic is expected, got {messages:?}");
    match status {
        "no-op" => {
            assert_eq!(messages[0].code.0, "mutation.no-op", "{label}");
            assert_eq!(messages[0].level, Severity::Warning, "{label}: a no-op is a Warning");
            let declared = outcome.get("messages").and_then(Value::as_array).expect("declared messages");
            assert_eq!(declared.len(), 1, "{label}");
            assert_eq!(declared[0].get("code").and_then(Value::as_str), Some("mutation.no-op"), "{label}");
            let committed = parse(&read(&directory.join("🔺️diff/🔣️.json")), JsonMemberPolicy::Reject).expect("committed diff");
            assert_eq!(json_of(produced.diff()), committed, "{label}: produced diff differs from the committed all-null diff");
        }
        "rejected" => {
            assert_eq!(outcome.get("code").and_then(Value::as_str), Some(messages[0].code.0.as_str()), "{label}: the committed outcome must name the emitted code");
            let expected_level = if messages[0].code.0 == "mutation.target-missing" { Severity::Error } else { Severity::Fatal };
            assert_eq!(messages[0].level, expected_level, "{label}: the declared code's level");
            assert_eq!(strings(outcome.get("path")), messages[0].target, "{label}: the declared path must be the emitted target");
            assert!(!directory.join("🔺️diff/🔣️.json").exists(), "{label}: a refusal ships no diff");
            assert!(directory.join("🔺️diff/🚫️.absent").is_file(), "{label}: the absent-diff marker must exist");
        }
        other => panic!("{label}: undeclared status {other:?}"),
    }
}

/// 🔁️ Every committed no-op and rejected vector is what the production mutation answers.
#[semio_framework_async_macros::async_test]
async fn committed_no_op_and_rejected_vectors_match_production() {
    let mut replayed = (0usize, 0usize);
    for kind in std::fs::read_dir(root()).expect("fixture root").flatten().map(|entry| entry.path()).filter(|path| path.is_dir()) {
        for scenario in std::fs::read_dir(&kind).expect("kind directory").flatten().map(|entry| entry.path()).filter(|path| path.join("🎯️outcome/🔣️.json").is_file()) {
            let status = parse(&read(&scenario.join("🎯️outcome/🔣️.json")), JsonMemberPolicy::Reject).expect("outcome").get("status").and_then(Value::as_str).map(str::to_string).expect("status");
            assert_vector(&scenario);
            match status.as_str() {
                "no-op" => replayed.0 += 1,
                "rejected" => replayed.1 += 1,
                _ => {}
            }
        }
    }
    assert!(replayed.0 >= 15 && replayed.1 >= 16, "expected every declared no-op and rejected vector, replayed {replayed:?}");
}
