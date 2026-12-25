//! 🧪️ `change-analysis-settings` fixture — `🚫️denies`.
//!
//! Source of truth is the committed JSON quartet of this scenario.

use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::inverse_fem3d_mutation_cold;
use semio_s_artifact_fem_3d_mutations::central_apply::apply_fem3d_mutation;
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dDiff;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;

static BEFORE: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/🚫️denies/📸️snapshot/⬅️before/🔣️.json");
static AFTER: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/🚫️denies/📸️snapshot/➡️after/🔣️.json");
static MUTATION: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/🚫️denies/🦠️mutation/🔣️.json");
static OUTCOME: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/🚫️denies/🎯️outcome/🔣️.json");

fn decoded<T: semio_framework_value::FromValue>(text: &str) -> T {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture decodes")
}

/// 🔣️ Every committed document is already canonical.
#[test]
fn committed_json_is_canonical() {
    let pairs = [
        (BEFORE.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem3dSnapshotValue>(&BEFORE))),
        (AFTER.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem3dSnapshotValue>(&AFTER))),
        (MUTATION.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem3dMutation>(&MUTATION))),
    ];
    for (text, reencoded) in pairs {
        assert_eq!(reencoded, decoded::<semio_framework_value::DslValue>(text));
    }
}

/// 🚨️ The refusal raises the declared diagnostic, carries an empty diff and leaves the document untouched.
#[test]
fn refuses_with_the_declared_diagnostic() {
    let before: Fem3dSnapshotValue = decoded(&BEFORE);
    let mutation: Fem3dMutation = decoded(&MUTATION);
    let outcome: semio_framework_value::DslValue = decoded(&OUTCOME);
    let produced = <Fem3dMutation as protocol::ColdMutation<Fem3dSnapshotValue>>::diff(&mutation, &before);
    assert_eq!(produced.diff(), &Fem3dDiff::default());
    let message = produced.messages().first().expect("diagnostic");
    assert_eq!(outcome.get("code").and_then(semio_framework_value::DslValue::as_str), Some(message.code.0.as_str()));
    let path: Vec<String> = outcome.get("path").and_then(semio_framework_value::DslValue::as_array).expect("path").iter().map(|entry| entry.as_str().expect("segment").to_string()).collect();
    assert_eq!(path, message.target);
    assert!(inverse_fem3d_mutation_cold(&before, &mutation).expect("inverse admission").is_empty());
    assert_eq!(BEFORE.as_str(), AFTER.as_str());
}
