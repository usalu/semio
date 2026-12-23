//! 🧪️ `change-layer-adjustment-kind` fixture — `📈️switches-the-tone-layer-from-levels-to-curves`.
//!
//! Source of truth is the committed JSON quintet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate`.
//!
//! 🎚️ `adjustment_kind` exists ONLY on `RasterLayerNode::Adjustment`, so this fixture pins the
//! `Adjustment` arm of the diff builder's four-way match; the sibling `Pixel` layer in the same
//! document is the one that would have taken the "is not an adjustment layer" error branch.

use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, RasterMutation};
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_model::find_layer;
use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎚️change-layer-adjustment-kind/📈️switches/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎚️change-layer-adjustment-kind/📈️switches/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎚️change-layer-adjustment-kind/📈️switches/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎚️change-layer-adjustment-kind/📈️switches/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎚️change-layer-adjustment-kind/📈️switches/🎯️outcome/🔣️.json"));

fn before() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes")
}
fn expected_after() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes")
}
fn retire(document: RasterSnapshot) {
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}
fn mutation() -> RasterMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}

/// ▶️ Switching `tone` from `levels` to `curves` carries `before` to exactly the committed `after`.
#[semio_framework_async_macros::async_test]
async fn applies_to_committed_after() {
    let produced = apply_raster_mutation(&before(), &mutation()).expect("change-layer-adjustment-kind applies to its committed before-snapshot");
    let expected = expected_after();
    assert_eq!(produced, expected, "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: applied state differs from committed after-snapshot");
    let Some(RasterLayerNode::Adjustment { adjustment_kind, params, .. }) = find_layer(&produced.layers, "tone") else { panic!("change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: tone must still be an adjustment layer") };
    assert_eq!(adjustment_kind, "curves", "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the adjustment kind must be the payload's");
    assert_eq!(params.len(), 2, "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the new kind holds its own defaults and none of the old parameters");
    retire(produced);
    retire(expected);
}

/// ↩️ `change-layer-adjustment-kind` is its own inverse partner: the undo step carries the base's
/// prior `adjustment_kind` and parameter values, and only ever exists because `base` really holds an `Adjustment`.
#[semio_framework_async_macros::async_test]
async fn inverse_restores_before() {
    let base = before();
    let forward = mutation();
    let inverse = inverse_raster_mutation(&base, &forward).expect("valid retained mutation inverse fixture");
    let [RasterMutation::ChangeLayerAdjustmentKind(restore)] = inverse.as_slice() else {
        panic!("change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the inverse must be exactly one change-layer-adjustment-kind step, got {inverse:?}")
    };
    assert_eq!(restore.layer_id, "tone", "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the inverse must re-address the same layer");
    assert_eq!(restore.new_adjustment_kind, "levels", "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the inverse must carry the base's own prior kind");
    let mut snapshot = apply_raster_mutation(&base, &forward).expect("forward applies");
    for step in &inverse {
        let restored = apply_raster_mutation(&snapshot, step).expect("inverse step applies");
        retire(std::mem::replace(&mut snapshot, restored));
    }
    assert_eq!(snapshot, base, "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: inverse did not restore the before-snapshot");
    retire(snapshot);
    retire(base);
}

/// 🔣️ Both committed snapshots are already canonical: decode→encode is a fixed point, and so
/// is the committed mutation payload.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (side, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: RasterSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&decoded));
        let original = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot reparses");
        assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: committed {side} JSON is not canonical");
        retire(decoded);
    }
    let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&mutation()));
    let original = semio_framework_pack_json::parse((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation reparses");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome matches what the mutation actually produces: an `Adjustment` target
/// whose kind genuinely differs, so no `mutation.no-op` warning and no `mutation.target-missing`.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    let outcome = semio_framework_pack_json::parse((*OUTCOME), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("outcome decodes");
    assert_eq!(outcome.get("status").and_then(semio_framework_pack_json::Value::as_str), Some("applied"), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves declares an applied outcome");
    assert!(matches!(find_layer(&before().layers, "tone"), Some(RasterLayerNode::Adjustment { .. })), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the target must really be an adjustment layer");
    let produced = <RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(&mutation(), &before());
    assert!(produced.messages().is_empty(), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: a genuinely different kind on an adjustment layer raises no diagnostic, got {:?}", produced.messages());
    let applied = apply_raster_mutation(&before(), &mutation()).expect("change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: declared applied but the mutation was rejected");
    retire(applied);
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — it pins that
/// `adjustmentKind` and `adjustmentParameters` are the only patch fields this verb writes.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let produced = <RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(&mutation(), &before());
    let encoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(produced.diff()));
    let committed = semio_framework_pack_json::parse((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&encoded, &committed), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: produced diff differs from the committed 🔺️diff/🔣️.json");
    let delta = produced.diff().layers.as_ref().expect("change-layer-adjustment-kind writes a layers delta");
    assert_eq!(delta.modified.len(), 1, "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: exactly one layer is patched");
    assert_eq!(delta.modified[0].id, "tone", "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the patch must address the adjustment layer, not its pixel sibling");
    assert_eq!(delta.modified[0].patch.adjustment_kind.as_deref(), Some("curves"), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: the patch must carry the new kind");
    assert_eq!(
        (delta.modified[0].patch.width, delta.modified[0].patch.height),
        (None, None),
        "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: width/height are rejected outright on an Adjustment — the patch must leave them unset"
    );
}

/// 🔣️ The committed diff is itself canonical and decodes to the artifact's own diff type.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: RasterDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&decoded));
    let original = semio_framework_pack_json::parse((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff reparses");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff directly to `before` yields the committed `after` — the diff is a
/// complete description of the change, not a summary of it.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: RasterDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    let expected = expected_after();
    assert_eq!(produced, expected, "change-layer-adjustment-kind/switches-the-tone-layer-from-levels-to-curves: committed diff did not carry before to after");
    retire(produced);
    retire(expected);
}

/// ⚖️ The concrete inverse's diffs sum to exactly the negative of the forward diff, restoring the committed before-snapshot.
#[semio_framework_async_macros::async_test]
async fn inverse_sums_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
