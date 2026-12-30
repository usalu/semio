//! 🛡️ `change-block-field` fixture — `🧪️refuses-a-minimum-above-the-maximum`: a minimum of 150 over a maximum of 100 breaks the
//! question's own range, a Fatal `mutation.invariant` the replay of a history edit reports until the user edits it again.

use crate::mutations::{inverse_form_mutation, FormMutation};
use crate::{replace_forms_steps, FormStep, FormsDiff, FormsSnapshot};
use crate::mutations::apply::{apply_form_edit_mutation};
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-block-field/🧪️refuses/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-block-field/🧪️refuses/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-block-field/🧪️refuses/🦠️mutation/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-block-field/🧪️refuses/🎯️outcome/🔣️.json"));

fn mutation() -> FormMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}
fn expected_after() -> FormsSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes")
}

/// 🌱 The committed `⬅️before`, its composed children resolved to the scene its own `definition.steps` lists.
fn before() -> FormsSnapshot {
    let mut snapshot: FormsSnapshot = semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes");
    let document: serde_json::Value = serde_json::from_str((*BEFORE)).expect("before reparses");
    let steps: Vec<FormStep> = semio_framework_pack_json::from_json_str(&document["definition"]["steps"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed scene decodes");
    replace_forms_steps(&mut snapshot, steps);
    snapshot
}

/// 🔣️ Both committed snapshots and the committed mutation are already canonical.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (label, text) in [("before", (*BEFORE)), ("after", (*AFTER)), ("mutation", (*MUTATION))] {
        let reencoded = if label == "mutation" { semio_framework_pack_json::to_json_string(&mutation()) } else { semio_framework_pack_json::to_json_string(&semio_framework_pack_json::from_json_str::<FormsSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes")) };
        let reencoded: serde_json::Value = serde_json::from_str(&reencoded).expect("re-encodes");
        assert_eq!(reencoded, serde_json::from_str::<serde_json::Value>(text).expect("reparses"), "change-block-field/refuses-a-minimum-above-the-maximum: committed {label} JSON is not canonical");
    }
}

/// ▶️ The refused or redundant edit leaves the document at exactly the committed `after`, minting neither composed handle.
#[semio_framework_async_macros::async_test]
async fn applies_to_committed_after() {
    let base = before();
    let snapshot = apply_form_edit_mutation(&base, &mutation()).expect("an identity diff still applies cleanly");
    assert_eq!(snapshot, expected_after(), "change-block-field/refuses-a-minimum-above-the-maximum: applied state differs from committed after-snapshot");
    assert_eq!((&snapshot.structure.child_id, &snapshot.results.child_id), (&base.structure.child_id, &base.results.child_id), "an unapplied edit must not re-mint the structure/results handles");
    let produced = <FormMutation as protocol::ColdMutation<FormsSnapshot>>::diff(&mutation(), &base);
    assert_eq!(produced.diff(), &FormsDiff::default(), "an unapplied change-block-field carries the identity diff");
}

/// 🎯️ The declared outcome — status, code and path — is exactly what the diff builder emits, at the declared level.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    let outcome: serde_json::Value = serde_json::from_str((*OUTCOME)).expect("outcome decodes");
    let produced = <FormMutation as protocol::ColdMutation<FormsSnapshot>>::diff(&mutation(), &before());
    let messages = produced.messages();
    assert_eq!(messages.len(), 1, "exactly one diagnostic is expected, got {messages:?}");
    let declared = outcome.get("code").or_else(|| outcome["messages"][0].get("code")).and_then(serde_json::Value::as_str);
    assert_eq!(declared, Some(messages[0].code.0.as_str()), "the declared code must match the emitted one");
    assert_eq!((messages[0].code.0.as_str(), messages[0].level), ("mutation.invariant", semio_framework_diagnostic::Severity::Fatal));
    let declared_path: Vec<String> = outcome.get("path").and_then(serde_json::Value::as_array).map(|path| path.iter().map(|entry| entry.as_str().expect("path segments are strings").to_string()).collect()).unwrap_or_default();
    assert_eq!(declared_path, messages[0].target, "the declared path must match the emitted target");
    let semantics = <FormMutation as protocol::SemanticMutation<FormsSnapshot>>::semantics(&mutation());
    assert_eq!((semantics.verb, semantics.entity, semantics.kind, semantics.record), ("change", "block-field", "change-block-field", "ChangedBlockField"));
}

/// ↩️ A mutation that changes nothing has no inverse: the framework admits inverse steps only for an admitted mutation
/// that takes part in the history.
#[semio_framework_async_macros::async_test]
async fn inverse_restores_before() {
    let base = before();
    let mutation = mutation();
    assert_eq!(<FormMutation as protocol::ColdMutation<FormsSnapshot>>::diff(&mutation, &base).diff(), &crate::FormsDiff::default(), "change-block-field/refuses-a-minimum-above-the-maximum: the forward diff is the identity");
    let inverse = crate::mutations::inverse_form_mutation(&base, &mutation).expect("valid retained mutation inverse fixture");
    assert!(inverse.is_empty(), "change-block-field/refuses-a-minimum-above-the-maximum: a mutation that changes nothing has no inverse, got {inverse:?}");
}

/// ↩️ A mutation that changes nothing has no inverse: the framework admits inverse steps only for an admitted mutation
/// that takes part in the history.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    let base = before();
    let mutation = mutation();
    assert_eq!(<FormMutation as protocol::ColdMutation<FormsSnapshot>>::diff(&mutation, &base).diff(), &crate::FormsDiff::default(), "change-block-field/refuses-a-minimum-above-the-maximum: the forward diff is the identity");
    let inverse = crate::mutations::inverse_form_mutation(&base, &mutation).expect("valid retained mutation inverse fixture");
    assert!(inverse.is_empty(), "change-block-field/refuses-a-minimum-above-the-maximum: a mutation that changes nothing has no inverse, got {inverse:?}");
}
