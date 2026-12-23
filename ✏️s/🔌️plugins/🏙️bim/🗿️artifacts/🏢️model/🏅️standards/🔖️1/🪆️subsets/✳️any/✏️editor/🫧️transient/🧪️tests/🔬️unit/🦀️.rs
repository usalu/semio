#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use crate::editor::bim::transient::*;
use protocol::os_spr::protocol_laws::{assert_mutation_inverse_sum_law};
use protocol::{ColdMutation, Mutation, OpBinary, OpText};
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};

fn busy() -> BimWindowTransient {
    BimWindowTransient { engagement_input: "Living".into(), pointer_generation: 4, preview: Preview::of(vec![Mark::path(&[[0.0, 0.0], [3.0, 0.5]], false, Style::Ghost), Mark::label([1.5, 0.25], "3.00 m")]), gesture: GestureStage { utility: "wall".into(), stage: 1 }, entered_group: "g-core".into() }
}

#[semio_framework_async_macros::async_test]
async fn the_transient_defaults_to_nothing_typed() {
    assert_eq!(BimWindowTransient::default(), BimWindowTransient { engagement_input: String::new(), pointer_generation: 0, preview: Preview::default(), gesture: GestureStage::default(), entered_group: String::new() });
}

#[semio_framework_async_macros::async_test]
async fn the_transient_round_trips_through_text_and_pack() {
    let transient = busy();
    assert_eq!(BimWindowTransient::parse_dsl(&transient.print_dsl()).expect("text"), transient);
    assert_eq!(BimWindowTransient::decode_pack(&transient.encode_pack()).expect("pack"), transient);
}

#[semio_framework_async_macros::async_test]
async fn the_mutation_round_trips_through_the_op_codecs() {
    let mutation = BimWindowTransientMutation::Snapshot { transient: busy() };
    assert_eq!(BimWindowTransientMutation::parse_op(&mutation.print_op()).expect("op text"), mutation);
    assert_eq!(BimWindowTransientMutation::decode_op(&mutation.encode_op().expect("encode")).expect("op binary"), mutation);
}

#[semio_framework_async_macros::async_test]
async fn the_diff_names_only_the_fields_that_differ() {
    let base = BimWindowTransient { engagement_input: "Living".into(), ..BimWindowTransient::default() };
    let outcome = BimWindowTransientMutation::Snapshot { transient: BimWindowTransient { pointer_generation: 1, ..base.clone() } }.diff(&base);
    assert_eq!(outcome.diff(), &BimWindowTransientDiff { pointer_generation: Some(1), ..BimWindowTransientDiff::default() });
}


#[semio_framework_async_macros::async_test]
async fn a_preview_is_compared_structurally_and_an_equal_one_changes_no_slot() {
    let base = busy();
    assert_eq!(base.preview, base.clone().preview);
    let outcome = BimWindowTransientMutation::Snapshot { transient: base.clone() }.diff(&base);
    assert_eq!(outcome.diff(), &BimWindowTransientDiff::default());
    let moved = BimWindowTransient { preview: Preview::of(vec![Mark::path(&[[0.0, 0.0], [3.5, 0.5]], false, Style::Ghost)]), ..base.clone() };
    let outcome = BimWindowTransientMutation::Snapshot { transient: moved.clone() }.diff(&base);
    assert_eq!(outcome.diff(), &BimWindowTransientDiff { preview: Some(moved.preview), ..BimWindowTransientDiff::default() });
}

#[semio_framework_async_macros::async_test]
async fn a_gesture_step_counts_only_for_its_own_tool() {
    let gesture = busy().gesture;
    assert_eq!(gesture.of("wall"), 1);
    assert_eq!(gesture.of("door"), 0);
}
