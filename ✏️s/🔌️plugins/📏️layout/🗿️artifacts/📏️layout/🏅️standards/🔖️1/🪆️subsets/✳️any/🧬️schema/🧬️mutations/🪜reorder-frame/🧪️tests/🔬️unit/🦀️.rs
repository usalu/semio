use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_s_artifact_layout_layout_mutations_frames::reorder_frame::ReorderFrame;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use protocol::{ColdMutation, Mutation, MutationDiff};

#[test]
fn reorder_frame_brings_a_frame_forward_and_inverse_sends_it_back() {
    let mut base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut extra = base.pages[0].frames.iter().find(|frame| frame.id() == "frame-1").unwrap().clone();
    let semio_s_artifact_layout_layout_model::Frame::Rect { id, .. } = &mut extra else { panic!("rect") };
    *id = "frame-2".into();
    let pos = base.pages[0].frames.iter().position(|frame| frame.id() == "frame-1").unwrap();
    base.pages[0].frames.insert(pos, extra);
    let ids: Vec<String> = base.pages[0].frames.iter().map(|frame| frame.id().to_string()).collect();
    let mutation = LayoutMutation::ReorderFrame(ReorderFrame { page_id: "page-1".into(), frame_id: "frame-2".into(), to_index: pos + 1 });
    let next = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("forward");
    let next_ids: Vec<String> = next.pages[0].frames.iter().map(|frame| frame.id().to_string()).collect();
    assert_eq!(next_ids[pos], "frame-1");
    assert_eq!(next_ids[pos + 1], "frame-2");
    let mut engine = semio_s_artifact_layout_layout_engine::scene::layout_engine_and_views::LayoutEngine::new();
    let list = semio_s_artifact_layout_layout_engine::scene::layout_engine_and_views::build_display_list_for_page(&mut engine, &next, &next.pages[0], "", &[], None, false);
    let painted: Vec<&str> = list.rects.iter().map(|rect| rect.object_id.as_str()).filter(|id| *id == "frame-1" || *id == "frame-2").collect();
    assert_eq!(painted, vec!["frame-1", "frame-2"]);
    let restored = protocol::apply_diff_cold(mutation.inverse(&base).expect("valid retained mutation inverse fixture")[0].diff(&next).diff(), &next).expect("inverse");
    let restored_ids: Vec<String> = restored.pages[0].frames.iter().map(|frame| frame.id().to_string()).collect();
    assert_eq!(restored_ids, ids);
}

#[test]
fn a_rect_brought_to_the_front_paints_after_the_image() {
    let mut base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mutation = LayoutMutation::ReorderFrame(ReorderFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), to_index: base.pages[0].frames.len() - 1 });
    base = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("front");
    assert_eq!(base.pages[0].frames.last().unwrap().id(), "frame-1");
    let mut engine = semio_s_artifact_layout_layout_engine::scene::layout_engine_and_views::LayoutEngine::new();
    let list = semio_s_artifact_layout_layout_engine::scene::layout_engine_and_views::build_display_list_for_page(&mut engine, &base, &base.pages[0], "", &[], None, false);
    let order = semio_s_artifact_layout_layout_engine::scene::display_list_and_hit_testing::paint_order_ids(&list);
    let image = order.iter().position(|id| id == "frame-image-1").expect("image");
    let rect = order.iter().position(|id| id == "frame-1").expect("rect");
    assert!(rect > image, "{order:?}");
}

#[test]
fn reorder_frame_ignores_the_held_position_and_refuses_past_the_end() {
    let base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let count = base.pages[0].frames.len();
    let front = base.pages[0].frames[count - 1].id().to_string();
    for (to_index, code) in [(count - 1, "mutation.no-op"), (count, "mutation.target-missing")] {
        let mutation = LayoutMutation::ReorderFrame(ReorderFrame { page_id: "page-1".into(), frame_id: front.clone(), to_index });
        let outcome = mutation.diff(&base);
        assert_eq!(outcome.messages()[0].code.0, code);
        assert!(outcome.diff().pages.is_none());
        assert!(mutation.inverse(&base).expect("refusal").is_empty());
    }
}

#[semio_framework_async_macros::async_test]
async fn reorder_frame_of_a_middle_row_inverse_diffs_sum_to_negative_diff() {
    let mut base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut extra = base.pages[0].frames.iter().find(|frame| frame.id() == "frame-1").unwrap().clone();
    let semio_s_artifact_layout_layout_model::Frame::Rect { id, .. } = &mut extra else { panic!("rect") };
    *id = "frame-0".into();
    base.pages[0].frames.insert(0, extra);
    assert!(base.pages[0].frames.len() >= 3, "the moved frame must have neighbours on both sides");
    let mutation = LayoutMutation::ReorderFrame(ReorderFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), to_index: 2 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
}
