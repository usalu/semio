//! 🧪️ Every arrangement applied to the default document: the result, a still valid document and one inverse that restores it.

use crate::arrange_page::ArrangePage;
use crate::flag_selection::FlagSelection;
use crate::nudge_selection::NudgeSelection;
use crate::order_selection::OrderSelection;
use crate::selection_scope::Arranged;
use protocol::{ColdDiffAlgebra as _, ColdMutation as _, ColdMutationDiff as _, Mutation};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{derive_page_layers, Frame, LayoutBounds, LayoutRect};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

/// 🟦️ A rectangle frame `[x, y, w, h, rotation]` on `layer_id`.
pub(crate) fn rect(id: &str, layer_id: &str, at: [f64; 5], locked: bool, hidden: bool) -> Frame {
    Frame::Rect { id: id.into(), layer_id: layer_id.into(), bounds: LayoutBounds { x: at[0], y: at[1], width: at[2], height: at[3], rotation: at[4] }, locked: locked.then_some(true), visible: hidden.then_some(false), fill: None, stroke: None }
}

/// 🔤️ A text frame at `y` of the default story, threading into `next`.
fn text(document: &LayoutSnapshot, id: &str, layer_id: &str, y: f64, next: Option<&str>) -> Frame {
    Frame::Text { id: id.into(), layer_id: layer_id.into(), bounds: LayoutBounds { x: 10.0, y, width: 100.0, height: 50.0, rotation: 0.0 }, locked: None, visible: None, story_id: document.stories[0].id.clone(), thread_next: next.map(str::to_string), columns: 1, inset: LayoutRect { x: 0.0, y: 0.0, width: 100.0, height: 50.0 }, wrap_mode: "box".into(), vertical_align: None }
}

/// 📄️ The default document with the frames of its first page replaced by what `frames` builds for that page's first layer.
pub(crate) fn document(width: f64, height: f64, frames: impl FnOnce(&LayoutSnapshot, &str) -> Vec<Frame>) -> LayoutSnapshot {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let layer_id = document.pages[0].layers[0].id.clone();
    let frames = frames(&document, &layer_id);
    let page = &mut document.pages[0];
    (page.width, page.height, page.parent_page_id, page.overrides, page.frames) = (width, height, None, Vec::new(), frames);
    derive_page_layers(page);
    semio_s_artifact_layout_layout_model::validation::validate_document(&document).expect("test document");
    document
}

/// ▶️ Applies the mutations of one step, checks the result and that their inverses, newest first, restore the start.
pub(crate) fn applied(start: &LayoutSnapshot, mutations: &[LayoutMutation]) -> LayoutSnapshot {
    let mut document = start.clone();
    let mut inverses = Vec::new();
    for mutation in mutations {
        inverses.push(mutation.inverse(&document).expect("inverse"));
        let next = protocol::apply_diff_cold(mutation.diff(&document).diff(), &document).expect("applies");
        assert_ne!(next, document, "{mutation:?} changed nothing");
        document = next;
    }
    semio_s_artifact_layout_layout_model::validation::validate_document(&document).expect("valid result");
    let mut restored = document.clone();
    for step in inverses.iter().rev().flat_map(|steps| steps.iter().rev()) {
        restored = protocol::apply_diff_cold(step.diff(&restored).diff(), &restored).expect("inverse applies");
    }
    assert_eq!(&restored, start, "one undo step restores the start");
    document
}

fn ids(document: &LayoutSnapshot) -> Vec<&str> {
    document.pages[0].frames.iter().map(Frame::id).collect()
}

fn selection(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

fn four() -> LayoutSnapshot {
    document(200.0, 100.0, |_, layer| vec![rect("a", layer, [0.0, 0.0, 10.0, 10.0, 0.0], false, false), rect("b", layer, [20.0, 0.0, 10.0, 10.0, 0.0], false, false), rect("c", layer, [40.0, 0.0, 10.0, 10.0, 0.0], true, false), rect("d", layer, [60.0, 0.0, 10.0, 10.0, 0.0], false, true)])
}

#[test]
fn a_nudge_moves_what_may_move_by_one_or_ten_units() {
    let start = four();
    for (direction, large, expected) in [("left", false, (-1.0, 0.0)), ("down", true, (0.0, 10.0))] {
        let arranged = crate::nudge_selection::apply(&NudgeSelection { direction: direction.into(), large }, &start, &selection(&["a", "c", "d"])).unwrap();
        assert!(arranged.skipped, "the locked and the hidden frame are noticed");
        let next = applied(&start, &arranged.mutations);
        for (at, frame) in next.pages[0].frames.iter().enumerate() {
            let before = start.pages[0].frames[at].bounds();
            let delta = if frame.id() == "a" { expected } else { (0.0, 0.0) };
            assert_eq!((frame.bounds().x, frame.bounds().y), (before.x + delta.0, before.y + delta.1), "{}", frame.id());
        }
    }
    assert!(crate::nudge_selection::apply(&NudgeSelection { direction: "up".into(), large: false }, &start, &[]).is_err());
}

#[test]
fn restacking_keeps_the_order_of_the_selection_and_skips_locked_frames() {
    let start = four();
    for (to, selected, expected) in [("front", ["a", "b"], ["c", "d", "a", "b"]), ("back", ["b", "d"], ["b", "a", "c", "d"]), ("forward", ["a", "b"], ["c", "a", "b", "d"]), ("backward", ["b", "c"], ["b", "a", "c", "d"])] {
        let arranged = crate::order_selection::apply(&OrderSelection { to: to.into() }, &start, &selection(&selected)).unwrap();
        assert_eq!(ids(&applied(&start, &arranged.mutations)), expected, "{to}");
    }
    assert!(crate::order_selection::apply(&OrderSelection { to: "front".into() }, &start, &selection(&["d"])).unwrap().skipped);
}

#[test]
fn restacking_a_multi_selection_lands_each_frame_in_one_mutation() {
    let start = document(200.0, 100.0, |_, layer| ["a", "b", "c", "d", "e"].iter().map(|id| rect(id, layer, [0.0, 0.0, 10.0, 10.0, 0.0], false, false)).collect());
    let restack = |to: &str, selected: &[&str]| crate::order_selection::apply(&OrderSelection { to: to.into() }, &start, &selection(selected)).unwrap().mutations;
    for (to, expected) in [("front", ["a", "c", "e", "b", "d"]), ("back", ["b", "d", "a", "c", "e"]), ("forward", ["a", "c", "b", "e", "d"]), ("backward", ["b", "a", "d", "c", "e"])] {
        let mutations = restack(to, &["b", "d"]);
        assert_eq!(mutations.len(), 2, "{to}");
        assert_eq!(ids(&applied(&start, &mutations)), expected, "{to}");
    }
    assert!(restack("front", &["e"]).is_empty());
    assert!(restack("forward", &["d", "e"]).is_empty());
    assert!(restack("back", &["a"]).is_empty());
}

#[test]
fn flags_change_only_what_differs_and_unlock_or_show_reach_the_page_without_a_selection() {
    let start = four();
    let page = start.pages[0].id.clone();
    let flag = |flag: &str, selected: &[&str]| crate::flag_selection::apply(&FlagSelection { flag: flag.into() }, &start, &selection(selected), &page);
    let locked = applied(&start, &flag("lock", &["a", "c"]).unwrap().mutations);
    assert_eq!(locked.pages[0].frames.iter().map(Frame::locked).collect::<Vec<_>>(), [true, false, true, false]);
    assert!(applied(&start, &flag("hide", &["a"]).unwrap().mutations).pages[0].frames[0].visible() == false);
    assert!(applied(&start, &flag("unlock", &[]).unwrap().mutations).pages[0].frames.iter().all(|frame| !frame.locked()));
    assert!(applied(&start, &flag("show", &[]).unwrap().mutations).pages[0].frames.iter().all(Frame::visible));
    assert!(flag("hide", &[]).is_err());
}

#[test]
fn duplicates_thread_among_themselves_select_the_copies_and_repeat_the_offset() {
    let start = document(300.0, 300.0, |document, layer| vec![text(document, "head", layer, 10.0, Some("tail")), text(document, "tail", layer, 80.0, None)]);
    let mint = |id: &str| Ok(format!("{id}-copy"));
    let (arranged, run) = crate::duplicate_selection::apply(&start, &selection(&["head", "tail"]), None, mint).unwrap();
    assert_eq!(arranged.select, ["head-copy", "tail-copy"]);
    let once = applied(&start, &arranged.mutations);
    let thread = |document: &LayoutSnapshot, id: &str| document.pages[0].frames.iter().find_map(|frame| match frame { Frame::Text { id: held, thread_next, .. } if held == id => Some(thread_next.clone()), _ => None }).unwrap();
    assert_eq!(thread(&once, "head-copy").as_deref(), Some("tail-copy"));
    assert_eq!(thread(&once, "head").as_deref(), Some("tail"));
    assert_eq!(thread(&once, "tail-copy"), None);
    let position = |document: &LayoutSnapshot, id: &str| document.pages[0].frames.iter().find(|frame| frame.id() == id).map(|frame| (frame.bounds().x, frame.bounds().y)).unwrap();
    assert_eq!(position(&once, "head-copy"), (22.0, 22.0));
    let moved = applied(&once, &crate::nudge_selection::apply(&NudgeSelection { direction: "right".into(), large: true }, &once, &arranged.select).unwrap().mutations);
    let (again, _) = crate::duplicate_selection::apply(&moved, &arranged.select, Some(&run), mint).unwrap();
    assert_eq!(position(&applied(&moved, &again.mutations), "head-copy-copy"), (44.0, 34.0));
    let (alone, _) = crate::duplicate_selection::apply(&start, &selection(&["head"]), None, mint).unwrap();
    assert_eq!(thread(&applied(&start, &alone.mutations), "head-copy"), None, "a thread leaving the selection is cut");
}

#[test]
fn pages_are_duplicated_moved_and_deleted_and_the_last_one_stays() {
    let start = document(300.0, 300.0, |document, layer| vec![text(document, "head", layer, 10.0, Some("tail")), text(document, "tail", layer, 80.0, None)]);
    let first = start.pages[0].id.clone();
    let run = |document: &LayoutSnapshot, operation: &str, page: &str| crate::arrange_page::apply(&ArrangePage { operation: operation.into(), page_id: Some(page.into()) }, document, |prefix, key| Ok(format!("{prefix}-{key}-copy")));
    let (arranged, focus) = run(&start, "duplicate", &first).unwrap();
    let two = applied(&start, &arranged.mutations);
    let copy = focus.unwrap();
    assert_eq!(two.pages[1].id, copy);
    assert_eq!(two.pages.len(), start.pages.len() + 1);
    assert_eq!(two.pages[1].frames.iter().map(Frame::id).collect::<Vec<_>>(), ["frame-head-copy", "frame-tail-copy"]);
    assert!(matches!(&two.pages[1].frames[0], Frame::Text { thread_next: Some(next), .. } if next == "frame-tail-copy"));
    let moved = applied(&two, &run(&two, "move-up", &copy).unwrap().0.mutations);
    assert_eq!(moved.pages[0].id, copy);
    let deleted: Arranged = run(&two, "delete", &copy).unwrap().0;
    assert_eq!(applied(&two, &deleted.mutations).pages.len(), start.pages.len());
    let refusal = |document: &LayoutSnapshot, operation: &str, page: &str| format!("{:?}", run(document, operation, page).err().expect(operation));
    assert!(refusal(&two, "move-up", &first).contains("layout.page.at-start"));
    let mut single = start.clone();
    single.pages.truncate(1);
    assert!(refusal(&single, "delete", &first).contains("layout.page.last"));
    assert!(refusal(&single, "move-down", &first).contains("layout.page.at-end"));
}

#[test]
fn zoom_steps_keep_the_camera_centre() {
    let camera = semio_s_artifact_layout_layout_model::LayoutCamera { x: 12.0, y: -3.0, zoom: 2.0 };
    for (id, zoom) in [("zoomIn", 2.5), ("zoomOut", 1.6), ("zoomActual", 1.0)] {
        let next = crate::zoom_view::zoomed(&camera, id);
        assert_eq!((next.x, next.y, next.zoom), (12.0, -3.0, zoom), "{id}");
    }
}

#[test]
fn frames_are_walked_in_reading_order_skipping_locked_and_hidden_ones() {
    let start = document(200.0, 100.0, |_, layer| {
        vec![rect("low", layer, [0.0, 60.0, 10.0, 10.0, 0.0], false, false), rect("right", layer, [80.0, 10.0, 10.0, 10.0, 0.0], false, false), rect("locked", layer, [40.0, 10.0, 10.0, 10.0, 0.0], true, false), rect("left", layer, [0.0, 10.0, 10.0, 10.0, 0.0], false, false), rect("hidden", layer, [0.0, 0.0, 10.0, 10.0, 0.0], false, true)]
    });
    let page = start.pages[0].id.clone();
    let step = |selected: &[&str], forward: bool| crate::select_frame::step(&start, &selection(selected), &page, forward).unwrap().select;
    assert_eq!(crate::select_frame::reading_order(&start, &start.pages[0]), ["left", "right", "low"]);
    assert_eq!(step(&[], true), ["left"]);
    assert_eq!(step(&[], false), ["low"]);
    assert_eq!(step(&["left"], true), ["right"]);
    assert_eq!(step(&["low"], true), ["left"]);
    assert_eq!(step(&["left"], false), ["low"]);
    assert_eq!(step(&["left", "right"], true), ["low"]);
    assert_eq!(step(&["locked"], true), ["left"]);
    let empty = document(200.0, 100.0, |_, _| Vec::new());
    assert!(format!("{:?}", crate::select_frame::step(&empty, &[], &page, true).err()).contains("layout.page.nothing-selectable"));
}
