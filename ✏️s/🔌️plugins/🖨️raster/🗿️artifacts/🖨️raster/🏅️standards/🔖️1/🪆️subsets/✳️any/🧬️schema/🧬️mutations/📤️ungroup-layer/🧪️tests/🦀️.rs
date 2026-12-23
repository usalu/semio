//! 🧪️ `ungroup-layer`: the committed vector, and concurrent edits replayed in both arrival orders with the undo of the ungroup.

use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{layer_node_id, layer_transform, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, RasterMutation};

const BEFORE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/📸️snapshot/⬅️before/🔣️.json");
const AFTER: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/📸️snapshot/➡️after/🔣️.json");
const MUTATION: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/🦠️mutation/🔣️.json");
const DIFF: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/🔺️diff/🔣️.json");
const CASES: &str = include_str!("🧫️fixtures/🔣️.json");

fn before() -> RasterSnapshot {
    semio_framework_pack_json::from_json_str(BEFORE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("before snapshot decodes")
}

fn mutation() -> RasterMutation {
    semio_framework_pack_json::from_json_str(MUTATION, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes")
}

fn replay(state: &RasterSnapshot, step: &RasterMutation) -> RasterSnapshot {
    apply_raster_mutation(state, step).expect("a refused mutation is an empty diff")
}

/// ↩️ Undo replays the inverse steps last first, as the store does.
fn undo(state: RasterSnapshot, inverse: &[RasterMutation]) -> RasterSnapshot {
    inverse.iter().rev().fold(state, |state, step| replay(&state, step))
}

fn outline(layers: &[RasterLayerNode]) -> String {
    layers.iter().map(|layer| {
        let transform = layer_transform(layer);
        let inner = match layer {
            RasterLayerNode::Group { children, .. } => format!("[{}]", outline(children)),
            _ => String::new(),
        };
        format!("{}({},{}){inner}", layer_node_id(layer), transform.x, transform.y)
    }).collect::<Vec<_>>().join(" ")
}

#[semio_framework_async_macros::async_test]
async fn the_committed_vector_applies_and_inverts() {
    let base = before();
    let after: RasterSnapshot = semio_framework_pack_json::from_json_str(AFTER, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("after snapshot decodes");
    let produced = replay(&base, &mutation());
    assert_eq!(produced, after);
    let inverse = inverse_raster_mutation(&base, &mutation()).expect("inverse");
    assert_eq!(undo(produced, &inverse), base);
}

#[semio_framework_async_macros::async_test]
async fn the_sparse_diff_is_the_committed_one() {
    let expected: RasterDiff = semio_framework_pack_json::from_json_str(DIFF, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("diff decodes");
    assert_eq!(<RasterMutation as protocol::ColdMutation<RasterSnapshot>>::diff(&mutation(), &before()).diff(), &expected);
}

#[semio_framework_async_macros::async_test]
async fn inverse_sums_to_the_negative_diff() {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation(), &before()).await;
}

#[semio_framework_async_macros::async_test]
async fn concurrent_edits_keep_every_layer_in_both_arrival_orders() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("cases decode");
    assert_eq!(outline(&before().layers), fixture["start"].as_str().expect("start"));
    for case in fixture["cases"].as_array().expect("cases") {
        let peer: RasterMutation = semio_framework_pack_json::from_json_str(&case["peer"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("peer mutation decodes");
        let base = before();
        let inverse = inverse_raster_mutation(&base, &mutation()).expect("inverse");
        let merged = replay(&replay(&base, &mutation()), &peer);
        assert_eq!(outline(&merged.layers), case["ungroupFirst"]["merged"].as_str().expect("merged"), "{}", case["name"]);
        assert_eq!(outline(&undo(merged, &inverse).layers), case["ungroupFirst"]["undone"].as_str().expect("undone"), "{}", case["name"]);
        let moved = replay(&before(), &peer);
        let inverse = inverse_raster_mutation(&moved, &mutation()).expect("inverse");
        let merged = replay(&moved, &mutation());
        assert_eq!(outline(&merged.layers), case["peerFirst"]["merged"].as_str().expect("merged"), "{}", case["name"]);
        assert_eq!(outline(&undo(merged, &inverse).layers), case["peerFirst"]["undone"].as_str().expect("undone"), "{}", case["name"]);
    }
}
