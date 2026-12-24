//! 🧪️ `change-analysis-settings` fixture — `✅️applies`.
//!
//! Source of truth is the committed JSON quartet of this scenario.

use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::inverse_fem2d_mutation_cold;
use semio_s_artifact_fem_2d_mutations::central_apply::apply_fem2d_mutation;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;

static BEFORE: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/✅️applies/📸️snapshot/⬅️before/🔣️.json");
static AFTER: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/✅️applies/📸️snapshot/➡️after/🔣️.json");
static MUTATION: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/✅️applies/🦠️mutation/🔣️.json");
static DIFF: std::sync::LazyLock<String> = semio_s_fem_test_support::fixture!("../../../../../📈️analysis/🧪️tests/🧫️fixtures/🧬️mutations/🩹️change-analysis-settings/✅️applies/🔺️diff/🔣️.json");

fn decoded<T: semio_framework_value::FromValue>(text: &str) -> T {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture decodes")
}

/// 🔣️ Every committed document is already canonical.
#[test]
fn committed_json_is_canonical() {
    let pairs = [
        (BEFORE.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem2dSnapshotValue>(&BEFORE))),
        (AFTER.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem2dSnapshotValue>(&AFTER))),
        (MUTATION.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem2dMutation>(&MUTATION))),
        (DIFF.as_str(), semio_framework_value::ToValue::to_value(&decoded::<Fem2dDiff>(&DIFF))),
    ];
    for (text, reencoded) in pairs {
        assert_eq!(reencoded, decoded::<semio_framework_value::DslValue>(text));
    }
}

/// ▶️ The mutation carries `before` to the committed `after` with the committed diff, and its inverse restores `before`.
#[test]
fn applies_and_inverts() {
    let before: Fem2dSnapshotValue = decoded(&BEFORE);
    let mutation: Fem2dMutation = decoded(&MUTATION);
    let outcome = <Fem2dMutation as protocol::ColdMutation<Fem2dSnapshotValue>>::diff(&mutation, &before);
    assert_eq!(semio_framework_value::ToValue::to_value(outcome.diff()), decoded::<semio_framework_value::DslValue>(&DIFF));
    assert_eq!(protocol::apply_diff_cold(&decoded::<Fem2dDiff>(&DIFF), &before).expect("committed diff applies"), decoded(&AFTER));
    let inverse = inverse_fem2d_mutation_cold(&before, &mutation).expect("inverse");
    let mut snapshot = before.clone();
    apply_fem2d_mutation(&mut snapshot, &mutation).expect("forward applies");
    assert_eq!(snapshot, decoded(&AFTER));
    for step in &inverse {
        apply_fem2d_mutation(&mut snapshot, step).expect("inverse applies");
    }
    assert_eq!(snapshot, before);
}

/// ⚖️ The inverse steps' diffs sum to the negative of the forward diff.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_negative_diff() {
    semio_s_artifact_fem_2d_mutations::cold_laws::assert_cold_mutation_inverse_sum_law(&decoded::<Fem2dMutation>(&MUTATION), &decoded::<Fem2dSnapshotValue>(&BEFORE)).await;
}
