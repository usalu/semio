//! 🧪️ `set-cell-pins` fixture — `🧳️pins-two-cells-beside-a-restriction`.
//!
//! `set-cell-pins`: the packed row pins two cells and leaves the restriction of a third.
//!
//! Source of truth is the committed JSON quintet beside this file; the Rust builder that produced it
//! is `🧪️tests/🔬️unit`'s own `fixture_base`/`fixture_vectors`, so a fixture can never disagree with
//! the mutation it claims to encode.

use crate::diff::Grid3dDiff;
use crate::mutations::{inverse_grid3d_mutation, Grid3dMutation};
use crate::schema::snapshot::Grid3dSnapshot;
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧳️set-cell-pins/🧳️pins-two-cells-beside-a-restriction/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧳️set-cell-pins/🧳️pins-two-cells-beside-a-restriction/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧳️set-cell-pins/🧳️pins-two-cells-beside-a-restriction/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧳️set-cell-pins/🧳️pins-two-cells-beside-a-restriction/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧳️set-cell-pins/🧳️pins-two-cells-beside-a-restriction/🎯️outcome/🔣️.json"));

fn before() -> Grid3dSnapshot {
    semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes")
}
fn expected_after() -> Grid3dSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes")
}
fn mutation() -> Grid3dMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}

/// ▶️ The mutation carries `before` to exactly the committed `after`.
#[test]
fn applies_to_committed_after() {
    let mut snapshot = before();
    vcs::apply_mutation(&snapshot, &mutation()).map(|(applied_state, _)| { snapshot = applied_state; }).expect("set-cell-pins applies to its committed before-snapshot");
    assert_eq!(snapshot, expected_after(), "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: applied state differs from the committed after-snapshot");
}

/// ↩️ Applying the mutation then its inverse restores `before` exactly — row POSITION included.
#[test]
fn inverse_restores_before() {
    let base = before();
    let mutation = mutation();
    let inverse = inverse_grid3d_mutation(&base, &mutation).expect("valid retained mutation inverse fixture");
    let mut snapshot = base.clone();
    vcs::apply_mutation(&snapshot, &mutation).map(|(applied_state, _)| { snapshot = applied_state; }).expect("forward applies");
    for step in inverse.iter().rev() {
        vcs::apply_mutation(&snapshot, step).map(|(applied_state, _)| { snapshot = applied_state; }).expect("inverse step applies");
    }
    assert_eq!(snapshot, base, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: the inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots are already canonical: decode→encode is a fixed point.
#[test]
fn committed_json_is_canonical() {
    for (side, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: Grid3dSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: committed {side} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&mutation())).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str((*MUTATION)).expect("mutation reparses");
    assert_eq!(reencoded, original, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome — status AND every diagnostic this mutation's own diff builder raises.
#[test]
fn declared_outcome_holds() {
    let outcome: serde_json::Value = serde_json::from_str((*OUTCOME)).expect("outcome decodes");
    let status = outcome.get("status").and_then(serde_json::Value::as_str).expect("outcome carries a status");
    let declared: Vec<(String, String)> = outcome
        .get("messages")
        .and_then(serde_json::Value::as_array)
        .map(|rows| rows.iter().map(|row| (row["level"].as_str().unwrap_or_default().to_string(), row["code"].as_str().unwrap_or_default().to_string())).collect())
        .unwrap_or_default();
    let raised = <Grid3dMutation as protocol::ColdMutation<Grid3dSnapshot>>::diff(&mutation(), &before());
    let produced: Vec<(String, String)> = raised
        .messages()
        .iter()
        .map(|message| {
            let level = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&message.level)).expect("severity encodes");
            (level.as_str().unwrap_or_default().to_string(), message.code.0.clone())
        })
        .collect();
    assert_eq!(produced, declared, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: raised diagnostics differ from the committed 🎯️outcome messages");
    let mut snapshot = before();
    let applied = vcs::apply_mutation(&snapshot, &mutation()).map(|(applied_state, _)| { snapshot = applied_state; }).is_ok();
    match status {
        "applied" => {
            assert!(applied, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: declared applied but the mutation was rejected");
            assert_ne!(snapshot, before(), "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: declared applied but the snapshot came back unchanged");
        }
        "rejected" => assert_eq!(snapshot, before(), "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: a rejected mutation must leave the snapshot untouched"),
        other => panic!("set-cell-pins/🧳️pins-two-cells-beside-a-restriction: unknown outcome status {other:?}"),
    }
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — the assertion that pins
/// WHICH lanes this kind is allowed to touch, not merely that the end state matches.
#[test]
fn produces_committed_diff() {
    let raised = <Grid3dMutation as protocol::ColdMutation<Grid3dSnapshot>>::diff(&mutation(), &before());
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(raised.diff())).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff decodes");
    assert_eq!(produced, committed, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: produced diff differs from the committed 🔺️diff/🔣️.json");
}

/// 🔣️ The committed diff is itself canonical and decodes to this artifact's own diff type.
#[test]
fn committed_diff_is_canonical() {
    let decoded: Grid3dDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("diff re-encodes");
    let original: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff reparses");
    assert_eq!(reencoded, original, "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: committed diff JSON is not canonical");
}

/// 🩹️ Applying the committed diff directly to `before` yields the committed `after` — the diff is a
/// COMPLETE description of what this kind changed, not a summary of it.
#[test]
fn committed_diff_applies_to_after() {
    let decoded: Grid3dDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "set-cell-pins/🧳️pins-two-cells-beside-a-restriction: committed diff did not carry before to after");
}

/// ➕️ The concrete inverse operations' diffs sum to exactly the negative of the forward diff (law L3).
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}
