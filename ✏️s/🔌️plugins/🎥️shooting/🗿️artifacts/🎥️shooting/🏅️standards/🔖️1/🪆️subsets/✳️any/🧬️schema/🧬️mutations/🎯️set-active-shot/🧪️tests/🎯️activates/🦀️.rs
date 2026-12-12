//! 🧪️ `set-active-shot` fixture — `🎯️activates`.
//!
//! Source of truth is the committed JSON quartet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate` and are
//! asserted by the shared codec-matrix harness, not here.

use crate::mutations::ShootingMutation;
use crate::{ShootingDiff, ShootingSnapshot};
use protocol::{ColdMutation, Mutation};
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯️set-active-shot/🎯️activates/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯️set-active-shot/🎯️activates/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯️set-active-shot/🎯️activates/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯️set-active-shot/🎯️activates/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯️set-active-shot/🎯️activates/🎯️outcome/🔣️.json"));

fn before() -> ShootingSnapshot {
    semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes")
}
fn expected_after() -> ShootingSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes")
}
fn mutation() -> ShootingMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}
fn apply(base: &ShootingSnapshot, step: &ShootingMutation) -> ShootingSnapshot {
    protocol::apply_diff_cold(&step.diff(base).into_parts().0, base).expect("set-active-shot diff applies")
}

/// ▶️ `set-active-shot` writes the document-root `activeShotId` scalar — no collection delta at all
/// — and leaves the sibling `activeAssetId` cursor exactly where it was.
#[semio_framework_async_macros::async_test]
async fn moves_only_the_active_shot_cursor() {
    let snapshot = apply(&before(), &mutation());
    assert_eq!(snapshot, expected_after(), "set-active-shot/activates-shot-close: applied state differs from committed after-snapshot");
    assert_eq!(snapshot.active_shot_id, "shot-close", "set-active-shot/activates-shot-close: the cursor must name the requested shot");
    assert_eq!(snapshot.active_asset_id, before().active_asset_id, "set-active-shot/activates-shot-close: the active-asset cursor is a separate mutation's business");
    assert_eq!(snapshot.shots, before().shots, "set-active-shot/activates-shot-close: no shot record is touched");
    assert_eq!(snapshot.scene, before().scene, "set-active-shot/activates-shot-close: the scene is untouched");
}

/// ↩️ The inverse re-reads the BASE cursor: a non-empty `activeShotId` comes back as `Some(..)`,
/// which is why the round trip lands exactly on the before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_restores_the_previous_cursor() {
    let base = before();
    let forward = mutation();
    let inverse = forward.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut snapshot = apply(&base, &forward);
    for step in &inverse {
        snapshot = apply(&snapshot, step);
    }
    assert_eq!(snapshot, base, "set-active-shot/activates-shot-close: inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots and the payload are already canonical: decode→encode is a fixed point.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (label, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: ShootingSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "set-active-shot/activates-shot-close: committed {label} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&mutation())).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str((*MUTATION)).expect("mutation reparses");
    assert_eq!(reencoded, original, "set-active-shot/activates-shot-close: committed mutation JSON is not canonical");
}

/// 🎯️ Declared `applied` with no diagnostics — plus this leaf's two distinctive guards: an unknown
/// id is `mutation.target-missing`, while a `null` `shot_id` is legal and CLEARS the cursor to `""`.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds_and_a_null_shot_id_clears_the_cursor() {
    let outcome: serde_json::Value = serde_json::from_str((*OUTCOME)).expect("outcome decodes");
    assert_eq!(outcome.get("status").and_then(serde_json::Value::as_str), Some("applied"), "set-active-shot/activates-shot-close: this fixture declares `applied`");
    assert!(mutation().diff(&before()).messages().is_empty(), "set-active-shot/activates-shot-close: activating a real shot must raise no diagnostic");

    let ghost: ShootingMutation = semio_framework_pack_json::from_json_str(r#"{"mutation":"setActiveShot","shotId":"shot-ghost"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("probe mutation decodes");
    let rejected = ghost.diff(&before());
    assert_eq!(rejected.worst_level(), Some(semio_framework_diagnostic::Severity::Error), "set-active-shot/activates-shot-close: activating an unknown shot is an Error");
    assert_eq!(rejected.messages()[0].code.0, "mutation.target-missing", "set-active-shot/activates-shot-close: the existence guard's frozen code");

    let cleared: ShootingMutation = semio_framework_pack_json::from_json_str(r#"{"mutation":"setActiveShot","shotId":null}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("probe mutation decodes");
    let empty = apply(&before(), &cleared);
    assert_eq!(empty.active_shot_id, "", "set-active-shot/activates-shot-close: a null `shot_id` is the legal \"no active shot\" state, stored as the empty string");
    assert!(cleared.diff(&before()).messages().is_empty(), "set-active-shot/activates-shot-close: clearing a set cursor is a real change, not a no-op");
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — it proves the cursor move is a bare document-root scalar: `activeShotId` filled, and ALL THREE
/// collection slots null — a cursor move can never smuggle a collection edit.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let outcome = mutation().diff(&before());
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff decodes");
    assert_eq!(produced, committed, "set-active-shot/activates-shot-close: produced diff differs from the committed 🔺️diff/🔣️.json");
    assert_eq!(committed["activeShotId"], "shot-close", "set-active-shot/activates-shot-close: the scalar slot carries the new cursor");
    assert!(committed["assets"].is_null() && committed["shots"].is_null() && committed["savedCameras"].is_null(), "set-active-shot/activates-shot-close: no collection delta is opened at all");
    assert!(committed["activeAssetId"].is_null(), "set-active-shot/activates-shot-close: the sibling asset cursor slot stays null");
}

/// 🔣️ The committed diff is itself canonical and decodes to `ShootingDiff` — the committed scalar delta round-trips through `ShootingDiff` unchanged.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: ShootingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("diff re-encodes");
    let original: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff reparses");
    assert_eq!(reencoded, original, "set-active-shot/activates-shot-close: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff straight to `before` yields `after` — the single scalar is enough to rebuild the after-snapshot.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: ShootingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "set-active-shot/activates-shot-close: committed diff did not carry before to after");
}

/// ⚖️ The inverse rows' diffs sum (`MutationDiff::absorb`) to the negative of this mutation's diff, and replaying them restores the before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}
