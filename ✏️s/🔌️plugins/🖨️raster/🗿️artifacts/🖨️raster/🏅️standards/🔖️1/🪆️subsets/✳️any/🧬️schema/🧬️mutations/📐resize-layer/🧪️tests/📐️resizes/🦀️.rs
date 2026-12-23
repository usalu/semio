//! 🧪️ `resize-layer` fixture — `📐️resizes-the-canvas-layer-to-256-by-128`.
//!
//! Source of truth is the committed JSON quintet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate`.
//!
//! 📐 `width`/`height` exist ONLY on `RasterLayerNode::Pixel`, so this fixture pins the `Pixel`
//! arm of the diff builder's five-way match — and a deliberately NON-square target, so a builder
//! that silently swapped the two extents could not pass.

use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, RasterMutation};
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_model::find_layer;
use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📐resize-layer/📐️resizes/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📐resize-layer/📐️resizes/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📐resize-layer/📐️resizes/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📐resize-layer/📐️resizes/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/📐resize-layer/📐️resizes/🎯️outcome/🔣️.json"));

fn before() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes")
}
fn expected_after() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes")
}
fn mutation() -> RasterMutation {
    semio_framework_pack_json::from_json_str((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}

/// ▶️ Resizing `canvas` to 256x128 carries `before` to exactly the committed `after`.
#[semio_framework_async_macros::async_test]
async fn applies_to_committed_after() {
    let produced = apply_raster_mutation(&before(), &mutation()).expect("resize-layer applies to its committed before-snapshot");
    assert_eq!(produced, expected_after(), "resize-layer/resizes-the-canvas-layer-to-256-by-128: applied state differs from committed after-snapshot");
    let Some(RasterLayerNode::Pixel { width, height, transform, .. }) = find_layer(&produced.layers, "canvas") else { panic!("resize-layer/resizes-the-canvas-layer-to-256-by-128: canvas must still be a pixel layer") };
    assert_eq!((*width, *height), (Some(256), Some(128)), "resize-layer/resizes-the-canvas-layer-to-256-by-128: the extent must be the payload's, width first");
    assert_eq!((transform.a, transform.d), (1.0, 1.0), "resize-layer/resizes-the-canvas-layer-to-256-by-128: resizing the PIXEL EXTENT must not touch the transform's scale");
}

/// ↩️ The point inverse restores original pixel content, including genuinely absent dimensions.
#[semio_framework_async_macros::async_test]
async fn inverse_restores_before() {
    let base = before();
    let forward = mutation();
    let inverse = inverse_raster_mutation(&base, &forward).expect("valid retained mutation inverse fixture");
    let [RasterMutation::ChangeLayerPixels(restore)] = inverse.as_slice() else { panic!("resize-layer/resizes-the-canvas-layer-to-256-by-128: the inverse must be exactly one pixel-content step, got {inverse:?}") };
    assert_eq!(restore.layer_id, "canvas", "resize-layer/resizes-the-canvas-layer-to-256-by-128: the inverse must re-address the same layer");
    assert_eq!((restore.content.width, restore.content.height), (Some(512), Some(512)), "resize-layer/resizes-the-canvas-layer-to-256-by-128: the inverse must carry the base's own prior extent");
    let mut snapshot = apply_raster_mutation(&base, &forward).expect("forward applies");
    for step in &inverse {
        snapshot = apply_raster_mutation(&snapshot, step).expect("inverse step applies");
    }
    assert_eq!(snapshot, base, "resize-layer/resizes-the-canvas-layer-to-256-by-128: inverse did not restore the before-snapshot");
}

#[test]
fn inverse_preserves_absent_intrinsic_dimensions(){
 let fixture=semio_framework_pack_json::parse(include_str!("optional.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let original=fixture.get("before").unwrap();
 let mut base=before();let layer=base.layers.iter_mut().find(|layer|semio_s_artifact_raster_raster_model::layer_node_id(layer)=="canvas").unwrap();let RasterLayerNode::Pixel{width,height,..}=layer else{unreachable!()};*width=original.get("width").and_then(semio_framework_pack_json::Value::as_u64).map(|n|n as u32);*height=original.get("height").and_then(semio_framework_pack_json::Value::as_u64).map(|n|n as u32);
 let forward=mutation();let inverse=inverse_raster_mutation(&base,&forward).unwrap();let[RasterMutation::ChangeLayerPixels(restore)]=inverse.as_slice()else{panic!("optional intrinsic dimensions require the pixel-content inverse")};assert_eq!(restore.content.width,None);assert_eq!(restore.content.height,None);
 let mut restored=apply_raster_mutation(&base,&forward).unwrap();for step in &inverse{let next=apply_raster_mutation(&restored,step).unwrap();semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(restored);restored=next;}assert_eq!(restored,base);
 semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(restored);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);for operation in inverse{semio_s_artifact_raster_raster_mutations::retire_raster_mutation(operation);}
}

/// 🔣️ Both committed snapshots are already canonical: decode→encode is a fixed point, and so
/// is the committed mutation payload.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (side, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: RasterSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&decoded));
        let original = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot reparses");
        assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "resize-layer/resizes-the-canvas-layer-to-256-by-128: committed {side} JSON is not canonical");
    }
    let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&mutation()));
    let original = semio_framework_pack_json::parse((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation reparses");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "resize-layer/resizes-the-canvas-layer-to-256-by-128: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome matches what the mutation actually produces: both extents are
/// non-zero, so the `mutation.invariant` fatal is not taken, and they genuinely differ, so the
/// `mutation.no-op` warning is not either.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    let outcome = semio_framework_pack_json::parse((*OUTCOME), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("outcome decodes");
    assert_eq!(outcome.get("status").and_then(semio_framework_pack_json::Value::as_str), Some("applied"), "resize-layer/resizes-the-canvas-layer-to-256-by-128 declares an applied outcome");
    let produced = <RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(&mutation(), &before());
    assert!(produced.messages().is_empty(), "resize-layer/resizes-the-canvas-layer-to-256-by-128: a positive, genuinely-new extent on a pixel layer raises no diagnostic, got {:?}", produced.messages());
    assert!(apply_raster_mutation(&before(), &mutation()).is_ok(), "resize-layer/resizes-the-canvas-layer-to-256-by-128: declared applied but the mutation was rejected");
}

/// 🔺️ The sparse delta this mutation produces is exactly the committed diff — `width` and
/// `height` together, and nothing else.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let produced = <RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(&mutation(), &before());
    let encoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(produced.diff()));
    let committed = semio_framework_pack_json::parse((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&encoded, &committed), "resize-layer/resizes-the-canvas-layer-to-256-by-128: produced diff differs from the committed 🔺️diff/🔣️.json");
    let delta = produced.diff().layers.as_ref().expect("resize-layer writes a layers delta");
    assert_eq!(delta.modified.len(), 1, "resize-layer/resizes-the-canvas-layer-to-256-by-128: exactly one layer is patched");
    assert_eq!((delta.modified[0].patch.width, delta.modified[0].patch.height), (Some(256), Some(128)), "resize-layer/resizes-the-canvas-layer-to-256-by-128: the patch must carry both extents, unswapped");
    assert_eq!(delta.modified[0].patch.adjustment_kind, None, "resize-layer/resizes-the-canvas-layer-to-256-by-128: `adjustmentKind` is rejected outright on a Pixel — the patch must leave it unset");
}

/// 🔣️ The committed diff is itself canonical and decodes to the artifact's own diff type.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: RasterDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&decoded));
    let original = semio_framework_pack_json::parse((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff reparses");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "resize-layer/resizes-the-canvas-layer-to-256-by-128: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff directly to `before` yields the committed `after` — the diff is a
/// complete description of the change, not a summary of it.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: RasterDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let produced = protocol::apply_diff_cold(&decoded, &before()).expect("committed diff applies to the before-snapshot");
    assert_eq!(produced, expected_after(), "resize-layer/resizes-the-canvas-layer-to-256-by-128: committed diff did not carry before to after");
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
