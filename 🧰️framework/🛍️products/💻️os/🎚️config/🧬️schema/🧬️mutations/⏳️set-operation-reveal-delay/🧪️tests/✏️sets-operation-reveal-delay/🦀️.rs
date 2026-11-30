//! 🧪️ `set-operation-reveal-delay` fixture — `✏️sets-operation-reveal-delay`.
//!
//! Setting the operation-reveal-delay on untouched preferences changes exactly that preference and nothing else.
//!
//! 🎚️ `UiPreferencesDiff` is a sparse diff: the committed `🔺️diff` names only the preference this leaf touches. Source of truth is the committed JSON quintet in
//! `../../🧫️fixtures/✏️sets-operation-reveal-delay/`.

use semio_os_kernel::ColdMutation;
use semio_os_kernel::ColdMutationDiff;
use semio_os_kernel::ColdDiffAlgebra;
use crate::opening_config::mutations::UiPreferencesConfigMutation;
use crate::opening_config::{UiPreferences, UiPreferencesDiff};
use semio_framework_test_fixtures::fixture_path;

static BEFORE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/🧬️mutations/⏳️set-operation-reveal-delay/✏️sets-operation-reveal-delay/📸️snapshot/⬅️before/🔣️.json")).expect("fixture"));
static AFTER: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/🧬️mutations/⏳️set-operation-reveal-delay/✏️sets-operation-reveal-delay/📸️snapshot/➡️after/🔣️.json")).expect("fixture"));
static MUTATION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/🧬️mutations/⏳️set-operation-reveal-delay/✏️sets-operation-reveal-delay/🦠️mutation/🔣️.json")).expect("fixture"));
static DIFF: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/🧬️mutations/⏳️set-operation-reveal-delay/✏️sets-operation-reveal-delay/🔺️diff/🔣️.json")).expect("fixture"));
static BOUNDS_FIXTURE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/🎨️ui-preferences/⏳️operation-reveal-delay/🔣️.json")).expect("fixture"));
static OUTCOME: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/🧬️mutations/⏳️set-operation-reveal-delay/✏️sets-operation-reveal-delay/🎯️outcome/🔣️.json")).expect("fixture"));

fn before() -> UiPreferences {
    semio_framework_pack_json::from_json_str(BEFORE.as_str(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before preferences decode")
}
fn expected_after() -> UiPreferences {
    semio_framework_pack_json::from_json_str(AFTER.as_str(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after preferences decode")
}
fn mutation() -> UiPreferencesConfigMutation {
    semio_framework_pack_json::from_json_str(MUTATION.as_str(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("set-operation-reveal-delay mutation decodes")
}
fn json_value<T: semio_framework_value::ToValue>(value: &T) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(value)).expect("canonical JSON parses in the independent serde_json oracle")
}

/// ▶️ Setting the operation-reveal-delay writes it into the record and leaves every other preference as it was.
#[test]
fn applies_to_committed_after() {
    let base = before();
    let outcome = <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::diff(&mutation(), &base);
    let applied = protocol::apply_diff_cold(outcome.diff(), &base).expect("set-operation-reveal-delay applies to its committed before-preferences");
    assert_eq!(applied, expected_after(), "set-operation-reveal-delay/sets-operation-reveal-delay: the applied preferences differ from the committed after-snapshot");
}

/// 🎯️ The declared outcome is `applied` with no diagnostics: the operation-reveal-delay was not set before.
#[test]
fn declared_outcome_holds() {
    let declared: serde_json::Value = serde_json::from_str(OUTCOME.as_str()).expect("outcome decodes");
    assert_eq!(declared.get("status").and_then(serde_json::Value::as_str), Some("applied"), "set-operation-reveal-delay/sets-operation-reveal-delay: this fixture declares a applied outcome");
    let produced = <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::diff(&mutation(), &before());
    assert!(produced.messages().is_empty(), "set-operation-reveal-delay/sets-operation-reveal-delay: a changed preference emits no diagnostics");
}

/// 🔺️ The produced sparse diff is the committed `🔺️diff`.
#[test]
fn produces_committed_diff() {
    let outcome = <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::diff(&mutation(), &before());
    let committed: serde_json::Value = serde_json::from_str(DIFF.as_str()).expect("committed diff decodes");
    assert_eq!(json_value(outcome.diff()), committed, "set-operation-reveal-delay/sets-operation-reveal-delay: produced diff differs from the committed 🔺️diff");
    let decoded: UiPreferencesDiff = semio_framework_pack_json::from_json_str(DIFF.as_str(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes as UiPreferencesDiff");
    assert_eq!(protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies"), expected_after(), "set-operation-reveal-delay/sets-operation-reveal-delay: the committed diff does not carry before to after");
}

/// ↩️ The inverse restores the committed before-preferences.
#[test]
fn inverse_restores_before() {
    let base = before();
    let forward = <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::diff(&mutation(), &base);
    let mut snapshot = protocol::apply_diff_cold(forward.diff(), &base).expect("forward set-operation-reveal-delay applies");
    for step in <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::inverse(&mutation(), &base).expect("valid retained mutation inverse fixture") {
        let undo = <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::diff(&step, &snapshot);
        snapshot = protocol::apply_diff_cold(undo.diff(), &snapshot).expect("set-operation-reveal-delay inverse step applies");
    }
    assert_eq!(snapshot, base, "set-operation-reveal-delay/sets-operation-reveal-delay: the inverse did not restore the before-preferences");
}

/// 🔣️ The committed preference records and payload are canonical: decode → encode is a fixed point.
#[test]
fn committed_json_is_canonical() {
    for (label, text) in [("before", BEFORE.as_str()), ("after", AFTER.as_str())] {
        let decoded: UiPreferences = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("preferences decode");
        let original: serde_json::Value = serde_json::from_str(text).expect("preferences reparse");
        assert_eq!(json_value(&decoded), original, "set-operation-reveal-delay/sets-operation-reveal-delay: committed {label} JSON is not canonical");
    }
    let original: serde_json::Value = serde_json::from_str(MUTATION.as_str()).expect("payload reparses");
    assert_eq!(json_value(&mutation()), original, "set-operation-reveal-delay/sets-operation-reveal-delay: committed payload JSON is not canonical");
}

/// ➕️ The concrete inverse's diffs sum to the negative of the forward diff (L3).
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}

/// ⏳️ The mutation admits exactly the values the schema's range and step admit (the shared `⏳️operation-reveal-delay` fixture) and refuses the rest with an error that changes nothing.
#[test]
fn admits_only_the_schema_declared_range() {
    let fixture: serde_json::Value = serde_json::from_str(BOUNDS_FIXTURE.as_str()).expect("bounds fixture decodes");
    for row in fixture["mutations"].as_array().expect("mutation rows") {
        let id = row["id"].as_str().expect("row id");
        let payload = serde_json::json!({ "mutation": "setOperationRevealDelay", "operationRevealDelay": row["operationRevealDelay"] }).to_string();
        let requested: UiPreferencesConfigMutation = semio_framework_pack_json::from_json_str(&payload, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("row decodes as a mutation");
        let produced = <UiPreferencesConfigMutation as protocol::ColdMutation<UiPreferences>>::diff(&requested, &UiPreferences::default());
        if row["admitted"].as_bool().expect("admitted flag") {
            assert_ne!(produced.worst_level(), Some(semio_framework_diagnostic::Severity::Error), "set-operation-reveal-delay/{id}: an admitted value raises no error");
        } else {
            assert_eq!(produced.worst_level(), Some(semio_framework_diagnostic::Severity::Error), "set-operation-reveal-delay/{id}: an out-of-range value is refused");
            assert_eq!(protocol::apply_diff_cold(produced.diff(), &UiPreferences::default()).expect("refused diff applies"), UiPreferences::default(), "set-operation-reveal-delay/{id}: a refusal changes nothing");
        }
    }
}

/// ⏳️ The bounds a settings row is drawn from are the schema's own, equal to the shared fixture's, and a stored value resolves exactly as the TypeScript twin resolves it.
#[test]
fn resolves_stored_values_against_the_schema_bounds_like_the_typescript_twin() {
    let fixture: serde_json::Value = serde_json::from_str(BOUNDS_FIXTURE.as_str()).expect("bounds fixture decodes");
    let bounds = super::operation_reveal_delay_bounds();
    let declared = &fixture["bounds"];
    assert_eq!((u64::from(bounds.default), u64::from(bounds.minimum), u64::from(bounds.maximum), u64::from(bounds.step)), (declared["default"].as_u64().unwrap(), declared["minimum"].as_u64().unwrap(), declared["maximum"].as_u64().unwrap(), declared["step"].as_u64().unwrap()));
    for row in fixture["resolution"].as_array().expect("resolution rows") {
        let stored = row["stored"].as_i64().map(|stored| u32::try_from(stored.max(0)).unwrap_or(u32::MAX));
        assert_eq!(u64::from(super::resolve_operation_reveal_delay(stored)), row["delay"].as_u64().expect("delay"), "{}", row["id"]);
    }
}

/// 🗣️ The settings row's label and description are the schema's own English and German copy.
#[test]
fn offers_the_schema_copy_in_both_languages() {
    use super::{operation_reveal_delay_description, operation_reveal_delay_label};
    assert_eq!(operation_reveal_delay_label(false), "Operation reveal delay");
    assert_eq!(operation_reveal_delay_label(true), "Einblendeverzögerung für Vorgänge");
    assert!(operation_reveal_delay_description(false).starts_with("Milliseconds an operation must run"));
    assert!(operation_reveal_delay_description(true).starts_with("Millisekunden, die ein Vorgang laufen muss"));
}
