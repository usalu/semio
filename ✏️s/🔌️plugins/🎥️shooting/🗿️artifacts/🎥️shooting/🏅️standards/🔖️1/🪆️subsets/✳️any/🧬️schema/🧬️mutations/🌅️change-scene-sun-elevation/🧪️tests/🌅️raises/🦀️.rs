//! 🧪️ `change-scene-sun-elevation` fixture — `🌅️raises`.
//!
//! Source of truth is the committed JSON quartet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate` and are
//! asserted by the shared codec-matrix harness, not here.

use crate::mutations::ShootingMutation;
use crate::{ShootingDiff, ShootingSnapshot};
use protocol::{ColdMutation, Mutation};
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🌅️change-scene-sun-elevation/🌅️raises/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🌅️change-scene-sun-elevation/🌅️raises/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🌅️change-scene-sun-elevation/🌅️raises/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🌅️change-scene-sun-elevation/🌅️raises/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🌅️change-scene-sun-elevation/🌅️raises/🎯️outcome/🔣️.json"));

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
    protocol::apply_diff_cold(&step.diff(base).into_parts().0, base).expect("change-scene-sun-elevation diff applies")
}

/// ▶️ `change-scene-sun-elevation` raises the sun above the horizon, in degrees, within a CLOSED
/// ±90 band — the only scene angle that is range-checked.
#[semio_framework_async_macros::async_test]
async fn raises_the_sun_within_the_closed_band() {
    let snapshot = apply(&before(), &mutation());
    assert_eq!(snapshot, expected_after(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: applied state differs from committed after-snapshot");
    assert_eq!(snapshot.scene.sun.elevation, 60.0, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the new elevation is stored verbatim");
    assert_eq!(snapshot.scene.sun.azimuth, before().scene.sun.azimuth, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the compass bearing is a separate field");
    assert_eq!(snapshot.scene.sun.color, before().scene.sun.color, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: raising the sun does not re-tint it");
    assert_eq!(snapshot.scene.material, before().scene.material, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the material block rides along in the cloned scene unchanged");
}

/// ↩️ The inverse re-reads the BASE elevation.
#[semio_framework_async_macros::async_test]
async fn inverse_restores_the_previous_elevation() {
    let base = before();
    let forward = mutation();
    let inverse = forward.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut snapshot = apply(&base, &forward);
    for step in &inverse {
        snapshot = apply(&snapshot, step);
    }
    assert_eq!(snapshot, base, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots and the payload are already canonical: decode→encode is a fixed point.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (label, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: ShootingSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: committed {label} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&mutation())).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str((*MUTATION)).expect("mutation reparses");
    assert_eq!(reencoded, original, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: committed mutation JSON is not canonical");
}

/// 🎯️ Declared `applied` with no diagnostics — and the ±90 band: 90 itself is INSIDE the closed
/// range and applies, while 120 is `mutation.invariant` at Fatal.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds_and_leaving_the_band_is_fatal() {
    let outcome: serde_json::Value = serde_json::from_str((*OUTCOME)).expect("outcome decodes");
    assert_eq!(outcome.get("status").and_then(serde_json::Value::as_str), Some("applied"), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: this fixture declares `applied`");
    assert!(mutation().diff(&before()).messages().is_empty(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: a real raise must raise no diagnostic");

    let at_the_zenith: ShootingMutation = semio_framework_pack_json::from_json_str(r#"{"mutation":"changeSceneSunElevation","newElevation":90.0}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("probe mutation decodes");
    assert!(at_the_zenith.diff(&before()).messages().is_empty(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the band is CLOSED, so exactly 90 is legal");

    let past_the_zenith: ShootingMutation = semio_framework_pack_json::from_json_str(r#"{"mutation":"changeSceneSunElevation","newElevation":120.0}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("probe mutation decodes");
    let rejected = past_the_zenith.diff(&before());
    assert_eq!(rejected.worst_level(), Some(semio_framework_diagnostic::Severity::Fatal), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: leaving the ±90 band must be Fatal");
    assert_eq!(rejected.messages()[0].code.0, "mutation.invariant", "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the range guard's frozen code");
    assert!(rejected.messages()[0].target.is_empty(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: a document-root scalar has no addressable target");
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — it pins the new elevation inside the cloned scene block while the azimuth it is so easily
/// confused with sits beside it at its base value.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let outcome = mutation().diff(&before());
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff decodes");
    assert_eq!(produced, committed, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: produced diff differs from the committed 🔺️diff/🔣️.json");
    assert_eq!(committed["scene"]["sunElevation"], 60.0, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the edited field inside the cloned scene");
    assert!(committed["scene"]["sunAzimuth"].is_null(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the sunAzimuth slot stays null — the delta names only the edited field");
    assert!(committed["scene"]["materialRoughness"].is_null(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: the materialRoughness slot stays null — the delta names only the edited field");
}

/// 🔣️ The committed diff is itself canonical and decodes to `ShootingDiff` — the committed whole-scene block round-trips through `ShootingDiff` unchanged.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: ShootingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("diff re-encodes");
    let original: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff reparses");
    assert_eq!(reencoded, original, "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff straight to `before` yields `after` — the cloned scene block is enough to rebuild the after-snapshot.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: ShootingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "change-scene-sun-elevation/raises-scene-sun-to-60-degrees: committed diff did not carry before to after");
}

/// ⚖️ The inverse rows' diffs sum (`MutationDiff::absorb`) to the negative of this mutation's diff, and replaying them restores the before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}
