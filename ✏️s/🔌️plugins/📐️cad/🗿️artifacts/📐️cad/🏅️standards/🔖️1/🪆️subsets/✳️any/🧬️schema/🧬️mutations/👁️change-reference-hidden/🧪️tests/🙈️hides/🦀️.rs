//! 🧪️ `change-reference-hidden` fixture — `🙈️hides`.
//!
//! Proves the `hidden` flag flips without disturbing `locked`, which is a separate mutation's field.
//!
//! Source of truth is the committed JSON quartet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate` and are
//! asserted by the shared codec-matrix harness, not here.

use crate::CadMutation;
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use protocol::{ColdMutation, Mutation};

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/📸️snapshot/⬅️before/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/📸️snapshot/⬅️before/🔣️.json").leak());
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/📸️snapshot/➡️after/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/📸️snapshot/➡️after/🔣️.json").leak());
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🦠️mutation/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🦠️mutation/🔣️.json").leak());
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🔺️diff/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🔺️diff/🔣️.json").leak());
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🎯️outcome/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🎯️outcome/🔣️.json").leak());

fn before() -> CadSnapshot {
    semio_framework_pack_json::from_json_str(*BEFORE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("change-reference-hidden/hides-the-shape-reference: before snapshot decodes")
}
fn expected_after() -> CadSnapshot {
    semio_framework_pack_json::from_json_str(*AFTER, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("change-reference-hidden/hides-the-shape-reference: after snapshot decodes")
}
fn mutation() -> CadMutation {
    semio_framework_pack_json::from_json_str(*MUTATION, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("change-reference-hidden/hides-the-shape-reference: mutation decodes")
}
fn applied() -> CadSnapshot {
    let base = before();
    protocol::apply_diff_cold(mutation().diff(&base).diff(), &base).expect("change-reference-hidden applies to its committed before-snapshot")
}

/// ▶️ `change-reference-hidden` rewrites one boolean of one reference inside one model-definition bucket.
#[semio_framework_async_macros::async_test]
async fn hides_the_reference_without_unlocking_it() {
    let after = applied();
    let rows = &after.references_by_model_definition_id["spatial.shape"];
    let reference = rows.iter().find(|reference| reference.id == "ref-1").expect("ref-1 survives");
    assert!(reference.hidden, "change-reference-hidden must set the addressed reference's hidden flag");
    assert!(reference.locked, "change-reference-hidden must leave the locked flag exactly as BASE had it");
    assert_eq!(reference.width_world, 8.0, "change-reference-hidden must not resize the reference plane");
    assert_eq!(after.references_by_model_definition_id.len(), 1, "change-reference-hidden must not create other model-definition buckets");
    assert_eq!(after, expected_after(), "change-reference-hidden/hides-the-shape-reference: applied state differs from the committed after-snapshot");
}

/// ↩️ The inverse is a `change-reference-hidden` carrying BASE's flag.
#[semio_framework_async_macros::async_test]
async fn inverse_reveals_the_reference_again() {
    let base = before();
    let inverse = mutation().inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(inverse.len(), 1, "change-reference-hidden inverts to exactly one step");
    match &inverse[0] {
        CadMutation::ChangeReferenceHidden(step) => {
            assert_eq!((step.model_definition_id.as_str(), step.reference_id.as_str()), ("spatial.shape", "ref-1"), "the inverse must address the same reference in the same bucket");
            assert!(!step.new_hidden, "the inverse must carry the pre-edit hidden flag");
        }
        other => panic!("change-reference-hidden must invert to change-reference-hidden, got {other:?}"),
    }
    let mut snapshot = applied();
    for step in &inverse {
        snapshot = protocol::apply_diff_cold(step.diff(&snapshot).diff(), &snapshot).expect("change-reference-hidden/hides-the-shape-reference: inverse step applies");
    }
    assert_eq!(snapshot, base, "change-reference-hidden/hides-the-shape-reference: inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots and the committed mutation are canonical: decode→encode is a fixed point.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (label, text) in [("before", *BEFORE), ("after", *AFTER)] {
        let decoded: CadSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "change-reference-hidden/hides-the-shape-reference: committed {label} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&(mutation()))).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str(*MUTATION).expect("mutation reparses");
    assert_eq!(reencoded, original, "change-reference-hidden/hides-the-shape-reference: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome matches what `change-reference-hidden`'s own diff builder actually produces.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    let declared: serde_json::Value = serde_json::from_str(*OUTCOME).expect("outcome decodes");
    assert_eq!(declared.get("status").and_then(serde_json::Value::as_str), Some("applied"), "change-reference-hidden/hides-the-shape-reference: this fixture declares an applied outcome");
    let base = before();
    let produced = mutation().diff(&base);
    assert!(produced.messages().is_empty(), "change-reference-hidden/hides-the-shape-reference: declared clean-applied but the diff builder reported {:?}", produced.messages());
    let map = produced.diff().references_by_model_definition_id.as_ref().expect("change-reference-hidden fills the references map");
    assert_eq!(map.len(), 1, "change-reference-hidden emits only the addressed model-definition bucket");
    let rows = map.get("spatial.shape").expect("the addressed bucket is keyed by its model definition id");
    let patch = &rows.modified[0].patch;
    assert_eq!(patch.hidden, Some(true), "the emitted patch carries the new hidden flag");
    assert!(patch.locked.is_none() && patch.origin.is_none() && patch.width_world.is_none(), "the emitted patch leaves every field the mutation did not address untouched");
}

/// 🔺️ The sparse delta `change-reference-hidden` produces is exactly the committed diff — the most load-bearing
/// assertion in the fixture, because it pins WHICH fields the mutation may touch, not merely that the
/// end state matches. Here the diff carries the WHOLE post-patch row for ONE model-definition bucket — apply merges per key, so the other buckets are untouched by omission.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let base = before();
    let outcome = mutation().diff(&base);
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str(*DIFF).expect("committed diff decodes");
    assert_eq!(produced, committed, "change-reference-hidden/hides-the-shape-reference: change-reference-hidden must emit exactly one bucket, holding the whole post-patch reference row");
}

/// 🔣️ The committed diff decodes into `CadDiff` and re-encodes byte-for-byte: `CadDiff` has
/// `#[serde(rename_all = "camelCase", default)]` with no `skip_serializing_if`, so EVERY field is on
/// the wire and the untouched ones must be committed as explicit `null`.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: semio_s_artifact_cad_cad_model_diff::CadDiff = semio_framework_pack_json::from_json_str(*DIFF, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes into the artifact's diff type");
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("committed diff re-encodes");
    let original: serde_json::Value = serde_json::from_str(*DIFF).expect("committed diff reparses");
    assert_eq!(reencoded, original, "change-reference-hidden/hides-the-shape-reference: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff directly to `before` yields `after` — the diff is a complete
/// description of the change `change-reference-hidden` makes, not a summary of it.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: semio_s_artifact_cad_cad_model_diff::CadDiff = semio_framework_pack_json::from_json_str(*DIFF, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes into the artifact's diff type");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "change-reference-hidden/hides-the-shape-reference: committed diff did not carry before to after");
}

/// ⚖️ The concrete inverse's diffs sum to exactly the negative of the forward diff, restoring the committed before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_sums_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}
