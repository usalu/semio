//! 🧪️ `change-layer-content`: the committed vector with its undo, the sparse diff and every shared case against a layer that holds text.

use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, semio_image_from_rgba8, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, RasterMutation};

const BEFORE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/📸️snapshot/⬅️before/🔣️.json");
const AFTER: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/📸️snapshot/➡️after/🔣️.json");
const MUTATION: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/🦠️mutation/🔣️.json");
const DIFF: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔤️change-layer-content/🧱️rasterizes/🔺️diff/🔣️.json");
const CASES: &str = include_str!("🧫️fixtures/🔣️.json");

fn decode<T: semio_framework_value::FromValue>(json: &str) -> T {
    semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture decodes")
}

fn replay(state: &RasterSnapshot, step: &RasterMutation) -> RasterSnapshot {
    apply_raster_mutation(state, step).expect("a refused mutation is an empty diff")
}

/// 🖼️ The snapshot with the assets the fixtures name, added the way a command adds them.
fn with_assets(snapshot: RasterSnapshot, keys: &[&str]) -> RasterSnapshot {
    keys.iter().fold(snapshot, |state, key| {
        let asset = <semio_s_artifact_raster_raster_model::RasterImagePayload as semio_framework_value_native_owned::owned::NativeReceiveMap<std::sync::Arc<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>>>::from_native(std::sync::Arc::new(semio_image_from_rgba8(1, 1, vec![0; 4])));
        replay(&state, &RasterMutation::AddLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset { asset_id: (*key).to_string(), asset }))
    })
}

/// ↩️ Undo replays the inverse steps last first, as the store does.
fn undo(state: RasterSnapshot, inverse: &[RasterMutation]) -> RasterSnapshot {
    inverse.iter().rev().fold(state, |state, step| replay(&state, step))
}

#[semio_framework_async_macros::async_test]
async fn the_committed_vector_applies_and_inverts() {
    let base = with_assets(decode(BEFORE), &["image-base"]);
    let after: RasterSnapshot = decode(AFTER);
    let mutation: RasterMutation = decode(MUTATION);
    let produced = replay(&base, &mutation);
    assert_eq!(produced.layers, after.layers);
    let inverse = inverse_raster_mutation(&base, &mutation).expect("inverse");
    assert_eq!(undo(produced, &inverse), base);
}

#[semio_framework_async_macros::async_test]
async fn the_sparse_diff_is_the_committed_one() {
    let base = with_assets(decode(BEFORE), &["image-base"]);
    let expected: RasterDiff = decode(DIFF);
    assert_eq!(<RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(&decode(MUTATION), &base).diff(), &expected);
}

#[semio_framework_async_macros::async_test]
async fn inverse_sums_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&decode::<RasterMutation>(MUTATION), &with_assets(decode(BEFORE), &["image-base"])).await;
}

#[semio_framework_async_macros::async_test]
async fn every_shared_case_applies_or_is_refused_and_undoes() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("cases decode");
    let keys: Vec<&str> = fixture["assets"].as_array().expect("assets").iter().filter_map(|key| key.as_str()).collect();
    let mut start: serde_json::Value = serde_json::from_str(BEFORE).expect("before decodes");
    let layer = &mut start["layers"][0];
    for (key, value) in fixture["base"].as_object().expect("base") {
        layer[key] = value.clone();
    }
    let base = with_assets(decode(&start.to_string()), &keys);
    for case in fixture["cases"].as_array().expect("cases") {
        let mut step = case.clone();
        let outcome = step["outcome"].clone();
        let members = step.as_object_mut().expect("case");
        members.remove("name");
        members.remove("outcome");
        members.insert("mutation".into(), "changeLayerContent".into());
        members.insert("layerId".into(), fixture["layerId"].clone());
        let mutation: RasterMutation = decode(&step.to_string());
        let produced = replay(&base, &mutation);
        if outcome == "refused" {
            assert_eq!(produced, base, "{}", case["name"]);
            continue;
        }
        let Some(RasterLayerNode::Pixel { content, .. }) = find_layer(&produced.layers, "caption") else { panic!("caption stays a pixel layer") };
        assert_eq!(content.is_some(), !case["content"].is_null(), "{}", case["name"]);
        let inverse = inverse_raster_mutation(&base, &mutation).expect("inverse");
        assert_eq!(undo(produced, &inverse), base, "{}", case["name"]);
    }
}
