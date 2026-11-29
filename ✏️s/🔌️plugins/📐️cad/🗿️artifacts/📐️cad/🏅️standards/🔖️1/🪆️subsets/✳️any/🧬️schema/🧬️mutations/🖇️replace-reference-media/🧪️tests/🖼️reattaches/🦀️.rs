//! 🧪️ `replace-reference-media` fixture — `🖼️reattaches`.
//!
//! Proves the five-field media bundle is replaced atomically — and that a `null` orientation LEAVES the existing one alone rather than clearing it.
//!
//! Source of truth is the committed JSON quartet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate` and are
//! asserted by the shared codec-matrix harness, not here.

use crate::CadMutation;
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use protocol::{ColdMutation, Mutation};

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/📸️snapshot/⬅️before/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/📸️snapshot/⬅️before/🔣️.json").leak());
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/📸️snapshot/➡️after/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/📸️snapshot/➡️after/🔣️.json").leak());
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🦠️mutation/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🦠️mutation/🔣️.json").leak());
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🔺️diff/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🔺️diff/🔣️.json").leak());
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🎯️outcome/🔣️.json")).expect("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🎯️outcome/🔣️.json").leak());

fn before() -> CadSnapshot {
    semio_framework_pack_json::from_json_str(*BEFORE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: before snapshot decodes")
}
fn expected_after() -> CadSnapshot {
    semio_framework_pack_json::from_json_str(*AFTER, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: after snapshot decodes")
}
fn mutation() -> CadMutation {
    semio_framework_pack_json::from_json_str(*MUTATION, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: mutation decodes")
}
fn applied() -> CadSnapshot {
    let base = before();
    protocol::apply_diff_cold(mutation().diff(&base).diff(), &base).expect("replace-reference-media applies to its committed before-snapshot")
}

/// ▶️ `replace-reference-media` rewrites url/kind/scale/opacity together; `origin`, `width_world`, `hidden` and `locked` are placement, not media.
#[semio_framework_async_macros::async_test]
async fn swaps_the_media_bundle_and_leaves_placement_alone() {
    let after = applied();
    let rows = &after.references_by_model_definition_id["spatial.shape"];
    let reference = rows.iter().find(|reference| reference.id == "ref-1").expect("ref-1 survives");
    assert_eq!(reference.source_url, "https://example.test/plan-v2.png", "replace-reference-media must repoint the source url");
    assert_eq!(reference.media_kind, "drawing", "replace-reference-media must rewrite the media kind");
    assert_eq!(reference.scale, Some(2.0), "replace-reference-media must rewrite the uniform scale factor");
    assert_eq!(reference.opacity, Some(0.25), "replace-reference-media must rewrite the opacity");
    assert!(reference.orientation.is_none(), "a null new_orientation leaves the reference's orientation as BASE had it — the patch never clears it");
    assert_eq!((reference.origin, reference.width_world, reference.locked), ([0.0, 0.0, 0.0], 8.0, true), "replace-reference-media must not touch placement fields");
    assert_eq!(after, expected_after(), "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: applied state differs from the committed after-snapshot");
}

/// ↩️ The inverse is a `replace-reference-media` carrying all five BASE media fields.
#[semio_framework_async_macros::async_test]
async fn inverse_reattaches_the_original_plan_bundle() {
    let base = before();
    let inverse = mutation().inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(inverse.len(), 1, "replace-reference-media inverts to exactly one step");
    match &inverse[0] {
        CadMutation::ReplaceReferenceMedia(step) => {
            assert_eq!((step.model_definition_id.as_str(), step.reference_id.as_str()), ("spatial.shape", "ref-1"), "the inverse must address the same reference in the same bucket");
            assert_eq!(step.new_source_url, "https://example.test/plan.png", "the inverse must carry the pre-edit source url");
            assert_eq!(step.new_media_kind, "image", "the inverse must carry the pre-edit media kind");
            assert_eq!((step.new_scale, step.new_opacity), (Some(1.5), Some(0.5)), "the inverse must carry the pre-edit scale and opacity");
            assert!(step.new_orientation.is_none(), "the inverse must carry BASE's absent orientation");
        }
        other => panic!("replace-reference-media must invert to replace-reference-media, got {other:?}"),
    }
    let mut snapshot = applied();
    for step in &inverse {
        snapshot = protocol::apply_diff_cold(step.diff(&snapshot).diff(), &snapshot).expect("replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: inverse step applies");
    }
    assert_eq!(snapshot, base, "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: inverse did not restore the before-snapshot");
}

/// 🔣️ Both committed snapshots and the committed mutation are canonical: decode→encode is a fixed point.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (label, text) in [("before", *BEFORE), ("after", *AFTER)] {
        let decoded: CadSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("snapshot encodes");
        let original: serde_json::Value = serde_json::from_str(text).expect("snapshot reparses");
        assert_eq!(reencoded, original, "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: committed {label} JSON is not canonical");
    }
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&(mutation()))).expect("mutation encodes");
    let original: serde_json::Value = serde_json::from_str(*MUTATION).expect("mutation reparses");
    assert_eq!(reencoded, original, "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome matches what `replace-reference-media`'s own diff builder actually produces.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    let declared: serde_json::Value = serde_json::from_str(*OUTCOME).expect("outcome decodes");
    assert_eq!(declared.get("status").and_then(serde_json::Value::as_str), Some("applied"), "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: this fixture declares an applied outcome");
    let base = before();
    let produced = mutation().diff(&base);
    assert!(produced.messages().is_empty(), "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: declared clean-applied but the diff builder reported {:?}", produced.messages());
    let map = produced.diff().references_by_model_definition_id.as_ref().expect("replace-reference-media fills the references map");
    let rows = map.get("spatial.shape").expect("the addressed bucket is keyed by its model definition id");
    let patch = &rows.modified[0].patch;
    assert_eq!(patch.media_kind.as_deref(), Some("drawing"), "the emitted patch carries the new media kind");
    assert!(patch.width_world.is_none() && patch.origin.is_none() && patch.hidden.is_none() && patch.locked.is_none(), "the emitted patch leaves the placement fields the media bundle does not own untouched");
}

/// 🔺️ The sparse delta `replace-reference-media` produces is exactly the committed diff — the most load-bearing
/// assertion in the fixture, because it pins WHICH fields the mutation may touch, not merely that the
/// end state matches. Here the emitted row shows `orientation` still null — the patch's `orientation: None` means "unchanged", so the media bundle can never CLEAR an orientation.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let base = before();
    let outcome = mutation().diff(&base);
    let produced = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("produced diff encodes");
    let committed: serde_json::Value = serde_json::from_str(*DIFF).expect("committed diff decodes");
    assert_eq!(produced, committed, "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: replace-reference-media must emit one bucket whose row keeps the placement fields and the untouched orientation");
}

/// 🔣️ The committed diff decodes into `CadDiff` and re-encodes byte-for-byte: `CadDiff` has
/// `#[serde(rename_all = "camelCase", default)]` with no `skip_serializing_if`, so EVERY field is on
/// the wire and the untouched ones must be committed as explicit `null`.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: semio_s_artifact_cad_cad_model_diff::CadDiff = semio_framework_pack_json::from_json_str(*DIFF, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes into the artifact's diff type");
    let reencoded = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&decoded)).expect("committed diff re-encodes");
    let original: serde_json::Value = serde_json::from_str(*DIFF).expect("committed diff reparses");
    assert_eq!(reencoded, original, "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff directly to `before` yields `after` — the diff is a complete
/// description of the change `replace-reference-media` makes, not a summary of it.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: semio_s_artifact_cad_cad_model_diff::CadDiff = semio_framework_pack_json::from_json_str(*DIFF, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes into the artifact's diff type");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "replace-reference-media/reattaches-the-shape-reference-to-a-new-plan: committed diff did not carry before to after");
}

/// ⚖️ The concrete inverse's diffs sum to exactly the negative of the forward diff, restoring the committed before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_sums_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}
