#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use crate::editor::bim::transient::*;
use protocol::os_spr::protocol_laws::{assert_mutation_inverse_sum_law};
use protocol::{ColdMutation, Mutation, OpBinary, OpText};
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};

fn busy() -> BimWindowTransient {
    BimWindowTransient { engagement_input: "Living".into(), pointer_generation: 4, preview: Preview::of(vec![Mark::path(&[[0.0, 0.0], [3.0, 0.5]], false, Style::Ghost), Mark::label([1.5, 0.25], "3.00 m")]), gesture: GestureStage { utility: "wall".into(), stage: 1 }, entered_group: "g-core".into(), step_generation: 4, entry_generation: 2, ..BimWindowTransient::default() }
}

#[semio_framework_async_macros::async_test]
async fn the_transient_defaults_to_nothing_typed() {
    assert_eq!(BimWindowTransient::default(), BimWindowTransient { engagement_input: String::new(), pointer_generation: 0, preview: Preview::default(), gesture: GestureStage::default(), entered_group: String::new(), step_generation: 0, entry_generation: 0, ..BimWindowTransient::default() });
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

/// 🎞️ Executes `writes` in order, each on the root `captured` picks among the initial one and the roots published by then, and answers the publications with the root an undisturbed window would hold.
fn executed(writes: &[fn(&BimWindowTransient) -> (BimWindowTransient, bool)], undisturbed: bool) -> (Vec<BimWindowTransient>, BimWindowTransient) {
    let initial = BimWindowTransient::default();
    let mut held = initial.clone();
    let publications = writes
        .iter()
        .zip(1u64..)
        .map(|(write, tick)| {
            let captured = if undisturbed { held.clone() } else { initial.clone() };
            let (next, stepped) = write(&captured);
            let ended = next.preview.marks.is_empty() && stepped;
            let publication = next.stamped(&captured, stepped, ended, tick);
            held = publication.clone().over(&held);
            publication
        })
        .collect();
    (publications, held)
}

fn orders(count: usize) -> Vec<Vec<usize>> {
    if count == 0 {
        return vec![Vec::new()];
    }
    orders(count - 1).into_iter().flat_map(|order| (0..count).map(move |place| { let mut next = order.clone(); next.insert(place, count - 1); next })).collect()
}

fn in_every_order(writes: &[fn(&BimWindowTransient) -> (BimWindowTransient, bool)]) -> BimWindowTransient {
    let (publications, _) = executed(writes, false);
    let (_, expected) = executed(writes, true);
    for order in orders(writes.len()) {
        let landed = order.iter().fold(BimWindowTransient::default(), |base, index| publications[*index].clone().over(&base));
        assert_eq!((&landed.gesture, &landed.engagement_input, &landed.preview.marks), (&expected.gesture, &expected.engagement_input, &expected.preview.marks), "order {order:?}");
    }
    expected
}

fn moved(captured: &BimWindowTransient, to: f64) -> (BimWindowTransient, bool) {
    (BimWindowTransient { preview: Preview::of(vec![Mark::path(&[[0.0, 0.0], [to, 0.0]], false, Style::Ghost)]), ..captured.clone() }, false)
}

fn first_move(captured: &BimWindowTransient) -> (BimWindowTransient, bool) {
    moved(captured, 1.0)
}

fn second_move(captured: &BimWindowTransient) -> (BimWindowTransient, bool) {
    moved(captured, 2.0)
}

fn click(captured: &BimWindowTransient) -> (BimWindowTransient, bool) {
    (BimWindowTransient { gesture: GestureStage { utility: "wall".into(), stage: 1 }, preview: Preview::of(vec![Mark::label([0.0, 0.0], "placed")]), ..captured.clone() }, true)
}

fn typed(captured: &BimWindowTransient) -> (BimWindowTransient, bool) {
    (BimWindowTransient { engagement_input: "3.5".into(), ..captured.clone() }, false)
}

fn escape(captured: &BimWindowTransient) -> (BimWindowTransient, bool) {
    (BimWindowTransient { gesture: GestureStage { utility: "wall".into(), stage: 0 }, preview: Preview::default(), ..captured.clone() }, true)
}

#[semio_framework_async_macros::async_test]
async fn a_click_and_the_moves_around_it_land_the_same_in_every_order() {
    let landed = in_every_order(&[first_move, click, second_move]);
    assert_eq!(landed.gesture.stage, 1);
}

#[semio_framework_async_macros::async_test]
async fn a_typed_length_survives_the_moves_and_leaves_the_click_alone() {
    let landed = in_every_order(&[click, first_move, typed, second_move]);
    assert_eq!((landed.gesture.stage, landed.engagement_input.as_str()), (1, "3.5"));
}

#[semio_framework_async_macros::async_test]
async fn an_escape_in_between_is_not_undone_by_an_older_click_or_move() {
    let landed = in_every_order(&[click, first_move, escape, typed]);
    assert_eq!(landed.gesture.stage, 0);
    assert!(landed.preview.marks.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn two_windows_merge_on_their_own_roots() {
    let (plan_side, plan_held) = executed(&[click, first_move], false);
    let (section_side, section_held) = executed(&[second_move, escape], false);
    let plan_landed = plan_side.iter().rev().fold(BimWindowTransient::default(), |base, publication| publication.clone().over(&base));
    let section_landed = section_side.iter().rev().fold(BimWindowTransient::default(), |base, publication| publication.clone().over(&base));
    assert_eq!((plan_landed.gesture.stage, plan_landed.preview.marks), (plan_held.gesture.stage, plan_held.preview.marks));
    assert_eq!((section_landed.gesture.stage, section_landed.preview.marks), (section_held.gesture.stage, section_held.preview.marks));
}

fn arm(captured: &BimWindowTransient) -> (BimWindowTransient, bool) {
    (BimWindowTransient { engagement_input: String::new(), gesture: GestureStage::default(), preview: Preview::default(), ..captured.clone() }, true)
}

#[semio_framework_async_macros::async_test]
async fn an_ended_entry_line_stays_empty_when_the_typed_write_lands_late() {
    for ending in [escape, arm] {
        assert_eq!(in_every_order(&[typed, ending]).engagement_input, "");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_tool_change_leaves_no_ghost_behind() {
    let landed = in_every_order(&[first_move, arm]);
    assert!(landed.preview.marks.is_empty() && landed.gesture == GestureStage::default());
}

#[semio_framework_async_macros::async_test]
async fn an_escape_at_rest_clears_a_hover_that_looked_already_gone() {
    assert!(in_every_order(&[click, escape, second_move, escape]).preview.marks.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn only_the_drawing_windows_hold_a_transient() {
    for kind in [plan::WINDOW_KIND_ID, world::WINDOW_KIND_ID, section::WINDOW_KIND_ID, sheet::WINDOW_KIND_ID] {
        assert!(holds(kind), "{kind}");
    }
    assert!(!holds(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::WINDOW_KIND_ID));
    assert!(!holds(""));
}

#[semio_framework_async_macros::async_test]
async fn a_tool_change_hides_the_ghost_of_every_window_and_no_later_one() {
    let held = BimWindowTransient { preview: Preview::of(vec![Mark::label([0.0, 0.0], "old")]), pointer_generation: 3, ..BimWindowTransient::default() };
    assert!(held.clone().shown(4).marks.is_empty(), "published before the tool change");
    assert_eq!(held.clone().shown(3).marks, held.preview.marks, "published after it");
}

#[semio_framework_async_macros::async_test]
async fn outline_cursor_is_window_local_and_merges_independently() {
    let before = busy();
    let mut paged = before.clone();
    paged.outline_anchor = "plan:revision:7".into();
    paged.outline_offset = 64;
    paged.outline_generation = before.outline_generation + 1;
    let paged = paged.stamped(&before, false, false, 9);
    assert_eq!(paged.outline_offset("plan:revision:7"), 64);
    assert_eq!(paged.outline_offset("section:revision:7"), 0);
    assert_eq!(paged.pointer_generation, before.pointer_generation);
    assert_eq!(paged.preview, before.preview);
    assert_eq!(paged.gesture, before.gesture);
    let mut later_pointer = before.clone();
    later_pointer.pointer_generation = 10;
    later_pointer.preview = Preview::default();
    let merged = later_pointer.over(&paged);
    assert_eq!(merged.outline_offset("plan:revision:7"), 64);
    assert_eq!(merged.pointer_generation, 10);
    let stale = before.clone().over(&paged);
    assert_eq!(stale.outline_offset("plan:revision:7"), 64);
    assert_eq!(paged.outline_generation, 9);
}

#[semio_framework_async_macros::async_test]
async fn outline_cursor_matches_language_neutral_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("outline-cursor.json")).expect("cursor vectors");
    for case in vectors["cases"].as_array().expect("cases") {
        let transient = BimWindowTransient { outline_anchor: case["anchor"].as_str().unwrap().into(), outline_offset: case["offset"].as_u64().unwrap(), ..BimWindowTransient::default() };
        assert_eq!(transient.outline_offset(case["query"].as_str().unwrap()) as u64, case["expected"].as_u64().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn outline_and_surface_pointer_merge_in_both_orders() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("outline-pointer.json")).expect("pointer vectors");
    for case in vectors["cases"].as_array().expect("cases") {
        let before = BimWindowTransient::default();
        let mut page = before.clone();
        page.outline_offset = case["page"]["outlineOffset"].as_u64().unwrap();
        page.outline_generation = 1;
        let page = page.stamped(&before, false, false, 1);
        let mut pointer = before.clone();
        pointer.preview.surface = case["pointer"]["surface"].as_bool().unwrap();
        let pointer = pointer.stamped(&before, false, false, 2);
        let mut held = before;
        for step in case["order"].as_array().unwrap() {
            held = if step.as_str().unwrap() == "page" { page.clone().over(&held) } else { pointer.clone().over(&held) };
        }
        assert_eq!(held.outline_offset, case["expected"]["outlineOffset"].as_u64().unwrap());
        assert_eq!(held.preview.surface, case["expected"]["surface"].as_bool().unwrap());
        assert!(!held.shown(3).surface);
    }
}
