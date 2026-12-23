//! 🧪️ `add-layer-asset` fixture — `🖼️declines-to-reattach-an-asset-already-on-the-document`.
//!
//! Source of truth is the committed JSON quintet beside this file (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). The `.op.semio`/`.spr.semio`/`.dsl.semio`/
//! `.pack.semio`/`.patch.semio` encodings are derived from it by `fixtures generate`.
//!
//! The committed asset key already exists, so the add is a diagnosed no-op.

use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, RasterMutation};
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

static BEFORE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️add-layer-asset/🖼️declines/📸️snapshot/⬅️before/🔣️.json"));
static AFTER: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️add-layer-asset/🖼️declines/📸️snapshot/➡️after/🔣️.json"));
static MUTATION: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️add-layer-asset/🖼️declines/🦠️mutation/🔣️.json"));
static DIFF: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️add-layer-asset/🖼️declines/🔺️diff/🔣️.json"));
static OUTCOME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖇️add-layer-asset/🖼️declines/🎯️outcome/🔣️.json"));

fn before() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str((*BEFORE), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes")
}
fn expected_after() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str((*AFTER), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes")
}
fn mutation() -> RasterMutation {
    use semio_framework_value::{FromValue, RetainedCloneGrant};
    use semio_s_artifact_raster_raster_model::{RasterImagePayload, SemioImageSnapshot};
    use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset;
    let value = semio_framework_pack_json::parse(*MUTATION, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation JSON decodes");
    let asset_id = value.get("assetId").and_then(semio_framework_pack_json::Value::as_str).expect("asset id").to_owned();
    let image = value.get("asset").expect("image payload");
    let image = SemioImageSnapshot::from_value(semio_framework_pack_json::to_dsl_value(image)).expect("image decodes");
    let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let asset = RasterImagePayload::from_owned(image, grant).result.expect("image owner admitted").0;
    RasterMutation::AddLayerAsset(AddLayerAsset { asset_id, asset })
}

fn with_mutation<T>(f: impl FnOnce(&RasterMutation) -> T) -> T {
    let mutation = mutation();
    let result = f(&mutation);
    protocol::Mutation::retire_cold(mutation);
    result
}
/// 🧹️ This leaf's committed documents carry a populated `assets` pool, so every snapshot a test
/// materializes reaches the artifact's own retirement seam instead of `RasterOwnedMap`'s
/// fail-closed `Drop`.
fn retire(snapshot: RasterSnapshot) {
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}

/// ▶️ A declined re-attach applies cleanly and leaves the document — and its committed child handle
/// — exactly as committed in `after`.
#[semio_framework_async_macros::async_test]
async fn applies_to_committed_after() {
    let base = before();
    let produced = with_mutation(|mutation| apply_raster_mutation(&base, mutation)).expect("an empty diff still applies cleanly");
    let after = expected_after();
    assert_eq!(produced, after, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: applied state differs from committed after-snapshot");
    assert_eq!(produced.assets, base.assets, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: a declined re-attach must not re-mint the committed content-addressed handle");
    assert_eq!(produced.assets.len(), 1, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: the asset map must not grow a second entry for the same key");
    retire(after);
    retire(produced);
    retire(base);
}

/// ↩️ A declined re-attach has no inverse; the leaf itself still refuses to invert an asset whose original owner is detached.
#[semio_framework_async_macros::async_test]
async fn inverse_refuses_detached_asset() {
    let base = before();
    let inverse = with_mutation(|forward| inverse_raster_mutation(&base, forward)).expect("a no-op is admitted without an inverse");
    assert!(inverse.is_empty(), "a declined re-attach changes nothing to undo, got {inverse:?}");
    let error = with_mutation(|forward| {
        let RasterMutation::AddLayerAsset(payload) = forward else { panic!("the committed mutation attaches an asset") };
        semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::inverse::inverse::<RasterMutation>(payload, &base)
    })
    .expect_err("detached asset has no original owner");
    retire(base);
    assert!(error.to_string().contains("raster.asset-owner-unavailable"), "unexpected inverse refusal: {error}");
}

/// 🔣️ Both committed snapshots are already canonical: decode→encode is a fixed point, and so
/// is the committed mutation payload.
#[semio_framework_async_macros::async_test]
async fn committed_json_is_canonical() {
    for (side, text) in [("before", (*BEFORE)), ("after", (*AFTER))] {
        let decoded: RasterSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&decoded));
        let original = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot reparses");
        retire(decoded);
        assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: committed {side} JSON is not canonical");
    }
    let reencoded = with_mutation(|mutation| semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(mutation)));
    let original = semio_framework_pack_json::parse((*MUTATION), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation reparses");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: committed mutation JSON is not canonical");
}

/// 🎯️ The declared outcome matches what the mutation actually produces: NO-OP with one
/// `mutation.no-op` WARNING — a no-op is never a rejection, the document stays valid.
#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    let outcome = semio_framework_pack_json::parse((*OUTCOME), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("outcome decodes");
    assert_eq!(outcome.get("status").and_then(semio_framework_pack_json::Value::as_str), Some("no-op"), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document declares a no-op outcome");
    let base = before();
    assert!(base.assets.contains_key("cover-art"), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: the before-snapshot must already carry the key, or the no-op guard would not fire");
    let produced = with_mutation(|mutation| <RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(mutation, &base));
    let messages = produced.messages();
    assert_eq!(messages.len(), 1, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: exactly one diagnostic is expected, got {messages:?}");
    assert_eq!(messages[0].code.0, "mutation.no-op", "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: an already-attached asset is reported as a no-op");
    assert_eq!(messages[0].level, semio_framework_diagnostic::Severity::Warning, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: a no-op is a WARNING — an Error would forbid the empty diff from applying");
    let declared = outcome.get("messages").and_then(semio_framework_pack_json::Value::as_array).expect("the declared outcome carries its messages");
    assert_eq!(declared.len(), 1, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: the declared message list must match the emitted one");
    assert_eq!(declared[0].get("code").and_then(semio_framework_pack_json::Value::as_str), Some(messages[0].code.0.as_str()), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: the declared code must match the emitted one");
    assert_eq!(declared[0].get("level").and_then(semio_framework_pack_json::Value::as_str), Some("warning"), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: the declared level must be warn");
    let applied = with_mutation(|mutation| apply_raster_mutation(&base, mutation)).expect("add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: declared no-op but the mutation was rejected");
    retire(applied);
    retire(base);
}

/// 🔺️ The delta this mutation produces is exactly the committed diff: the artifact's `Default`
/// — every field `null`, `assets` explicitly untouched, so the minting path is never entered.
#[semio_framework_async_macros::async_test]
async fn produces_committed_diff() {
    let base = before();
    let produced = with_mutation(|mutation| <RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(mutation, &base));
    retire(base);
    let encoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(produced.diff()));
    let committed = semio_framework_pack_json::parse((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&encoded, &committed), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: produced diff differs from the committed 🔺️diff/🔣️.json");
    assert_eq!(produced.diff(), &RasterDiff::default(), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: a no-op add must produce the artifact's Default diff");
    assert!(produced.diff().assets.is_none(), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: the assets delta is what re-mints a handle — it must stay unwritten");
    assert!(produced.diff().layers.is_none(), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: attaching an asset never edits the layer tree, not even to fix up `imageKey`");
}

/// 🔣️ The committed diff is itself canonical and decodes to the artifact's own diff type.
#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    let decoded: RasterDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let reencoded = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&decoded));
    let original = semio_framework_pack_json::parse((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff reparses");
    assert!(semio_framework_pack_json::value_eq_ignoring_object_order(&reencoded, &original), "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: committed diff JSON is not canonical");
}

/// 🩹 Applying the committed diff directly to `before` yields the committed `after` — the diff is a
/// complete description of the change, not a summary of it.
#[semio_framework_async_macros::async_test]
async fn committed_diff_applies_to_after() {
    let decoded: RasterDiff = semio_framework_pack_json::from_json_str((*DIFF), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed diff decodes");
    let base = before();
    let produced = protocol::apply_diff_cold(&decoded, &base).expect("committed diff applies to the before-snapshot");
    let after = expected_after();
    assert_eq!(produced, after, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: committed diff did not carry before to after");
    assert_eq!(produced.assets, base.assets, "add-layer-asset/declines-to-reattach-an-asset-already-on-the-document: applying the committed diff must not mint a handle either");
    retire(after);
    retire(produced);
    retire(base);
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
