//! 🧪️ `change-scene-sun-intensity` fixture — `💡️dims`.
//!
//! Source of truth is the committed JSON quartet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate` and are
//! asserted by the shared codec-matrix harness, not here.

use crate::mutations::ShootingMutation;
use crate::{ShootingDiff, ShootingSnapshot};
use protocol::{ColdMutation, Mutation};
use semio_framework_test_fixtures::fixture_text;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-scene-sun-intensity/💡️dims/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-scene-sun-intensity/💡️dims/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-scene-sun-intensity/💡️dims/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-scene-sun-intensity/💡️dims/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-scene-sun-intensity/💡️dims/🎯️outcome/🔣️.json"));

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
    protocol::apply_diff_cold(&step.diff(base).into_parts().0, base).expect("change-scene-sun-intensity diff applies")
}

/// ▶️ `change-scene-sun-intensity` sets the KEY light's strength absolutely — it is not a factor
/// applied to the old value — and never touches the ambient fill.
#[semio_framework_async_macros::async_test]
async fn sets_the_key_light_strength_absolutely() {
    let snapshot = apply(&before(), &mutation());
    assert_eq!(snapshot, expected_after(), "change-scene-sun-intensity/dims-scene-sun-to-half: applied state differs from committed after-snapshot");
    assert_eq!(snapshot.scene.sun.intensity, 1.2, "change-scene-sun-intensity/dims-scene-sun-to-half: the payload value replaces the old strength outright");
    assert_eq!(snapshot.scene.ambient.intensity, before().scene.ambient.intensity, "change-scene-sun-intensity/dims-scene-sun-to-half: the ambient fill has its own mutation");
    assert!(snapshot.scene.sun.enabled, "change-scene-sun-intensity/dims-scene-sun-to-half: dimming is not disabling");
    assert_eq!(snapshot.scene.background, before().scene.background, "change-scene-sun-intensity/dims-scene-sun-to-half: the scene background rides along in the cloned scene unchanged");
}

/// ↩️ The inverse re-reads the BASE intensity.
#[semio_framework_async_macros::async_test]
async fn inverse_restores_the_previous_intensity() {
    let base = before();
    let forward = mutation();
    let inverse = forward.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut snapshot = apply(&base, &forward);
    for step in &inverse {
        snapshot = apply(&snapshot, step);
    }
    assert_eq!(snapshot, base, "change-scene-sun-intensity/dims-scene-sun-to-half: inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots and the payload are already canonical: decode→encode is a fixed point.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (label, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: ShootingSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "change-scene-sun-intensity/dims-scene-sun-to-half: committed {label} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&mutation())).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str((*MUTATION)).expect("mutation reparses");
    assert_eq!(reencoded, original, "change-scene-sun-intensity/dims-scene-sun-to-half: committed mutation JSON is not canonical");
}

/// 🎯️ Declared `applied` with no diagnostics — and the non-negativity invariant: intensity is
/// bounded BELOW at zero (zero itself is legal) and unbounded above.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds_and_a_negative_intensity_is_fatal() {
    let outcome: serde_json::Value = serde_json::from_str((*OUTCOME)).expect("outcome decodes");
    assert_eq!(outcome.get("status").and_then(serde_json::Value::as_str), Some("applied"), "change-scene-sun-intensity/dims-scene-sun-to-half: this fixture declares `applied`");
    assert!(mutation().diff(&before()).messages().is_empty(), "change-scene-sun-intensity/dims-scene-sun-to-half: a real dim must raise no diagnostic");

    let extinguished: ShootingMutation = semio_framework_pack_json::from_json_str(r#"{"mutation":"changeSceneSunIntensity","newIntensity":0.0}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("probe mutation decodes");
    assert!(extinguished.diff(&before()).messages().is_empty(), "change-scene-sun-intensity/dims-scene-sun-to-half: zero is a legal intensity, the guard rejects only NEGATIVE values");

    let negative: ShootingMutation = semio_framework_pack_json::from_json_str(r#"{"mutation":"changeSceneSunIntensity","newIntensity":-1.0}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("probe mutation decodes");
    let rejected = negative.diff(&before());
    assert_eq!(rejected.worst_level(), Some(semio_framework_diagnostic::Severity::Fatal), "change-scene-sun-intensity/dims-scene-sun-to-half: a negative intensity must be Fatal");
    assert_eq!(rejected.messages()[0].code.0, "mutation.invariant", "change-scene-sun-intensity/dims-scene-sun-to-half: the non-negativity guard's frozen code");
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — it pins the KEY light's new strength and — crucially — the ambient fill's untouched strength in
/// the same block, the only place those two identically-named payload fields are distinguishable.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let outcome = mutation().diff(&before());
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff decodes");
    assert_eq!(produced, committed, "change-scene-sun-intensity/dims-scene-sun-to-half: produced diff differs from the committed 🔺️diff/🔣️.json");
    assert_eq!(committed["scene"]["sunIntensity"], 1.2, "change-scene-sun-intensity/dims-scene-sun-to-half: the SUN's intensity is the edited field");
    assert!(committed["scene"]["ambientIntensity"].is_null(), "change-scene-sun-intensity/dims-scene-sun-to-half: the ambientIntensity slot stays null — the delta names only the edited field");
    assert!(committed["scene"]["sunEnabled"].is_null(), "change-scene-sun-intensity/dims-scene-sun-to-half: the sunEnabled slot stays null — the delta names only the edited field");
}

/// 🔣️ The committed diff is itself canonical and decodes to `ShootingDiff` — the committed whole-scene block round-trips through `ShootingDiff` unchanged.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: ShootingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("diff re-encodes");
    let original: serde_json::Value = serde_json::from_str((*DIFF)).expect("committed diff reparses");
    assert_eq!(reencoded, original, "change-scene-sun-intensity/dims-scene-sun-to-half: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff straight to `before` yields `after` — the cloned scene block is enough to rebuild the after-snapshot.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: ShootingDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "change-scene-sun-intensity/dims-scene-sun-to-half: committed diff did not carry before to after");
}

/// ⚖️ The inverse rows' diffs sum (`MutationDiff::absorb`) to the negative of this mutation's diff, and replaying them restores the before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}
