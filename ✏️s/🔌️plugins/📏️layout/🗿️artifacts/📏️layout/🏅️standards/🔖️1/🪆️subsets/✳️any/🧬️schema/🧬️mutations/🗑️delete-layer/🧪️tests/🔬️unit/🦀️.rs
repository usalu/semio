use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_s_artifact_layout_layout_mutations_frames::delete_layer::DeleteLayer;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::{Layer, snapshot::LayoutSnapshot, io::text::snapshot::snapshot_wire_codec::default_document};
use protocol::{ColdMutation, Mutation, MutationDiff};

fn base() -> LayoutSnapshot {
    let mut base = default_document();
    for (id, locked) in [("layer-mid", true), ("layer-top", false)] {
        base.pages[0].layer_ids.push(id.into());
        base.pages[0].layers.push(Layer { id: id.into(), name: id.into(), visible: true, locked, object_ids: Vec::new() });
    }
    base
}

fn delete(id: &str) -> LayoutMutation {
    LayoutMutation::DeleteLayer(DeleteLayer { page_id: "page-1".into(), id: id.into() })
}

#[semio_framework_async_macros::async_test]
async fn deleting_a_locked_middle_layer_is_undone_to_its_position_and_flags() {
    let base = base();
    let mutation = delete("layer-mid");
    let mut restored = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("remove");
    assert!(restored.pages[0].layers.iter().all(|layer| layer.id != "layer-mid"));
    for step in mutation.inverse(&base).expect("inverse").into_iter().rev() {
        restored = protocol::apply_diff_cold(step.diff(&restored).diff(), &restored).expect("inverse step");
    }
    assert_eq!(restored, base);
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
}

#[test]
fn deleting_a_missing_or_occupied_layer_is_refused_without_an_inverse() {
    let mut base = base();
    base.pages[0].frames.push(semio_s_artifact_layout_layout_model::Frame::Rect { id: "frame-held".into(), layer_id: "layer-top".into(), bounds: semio_s_artifact_layout_layout_model::LayoutBounds { x: 0.0, y: 0.0, width: 1.0, height: 1.0, rotation: 0.0 }, locked: None, visible: None, fill: None, stroke: None });
    for (id, code) in [("layer-absent", "mutation.target-missing"), ("layer-top", "mutation.invariant")] {
        let outcome = delete(id).diff(&base);
        assert_eq!(outcome.messages()[0].code.0, code, "{id}");
        assert_eq!(protocol::apply_diff_cold(outcome.diff(), &base).expect("unchanged"), base);
        assert!(delete(id).inverse(&base).expect("refusal").is_empty());
    }
}
