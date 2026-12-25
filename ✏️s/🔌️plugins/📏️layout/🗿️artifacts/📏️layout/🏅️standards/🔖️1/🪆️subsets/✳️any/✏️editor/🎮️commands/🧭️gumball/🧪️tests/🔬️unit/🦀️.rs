#[allow(unused_imports)] use semio_s_artifact_layout_layout_mutations::LayoutMutation;
#[allow(unused_imports)] use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)] use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::gumball::*;
use semio_s_artifact_layout_layout_mutations_frames::drag_frames::DragFrames;
use semio_s_artifact_layout_layout_editor_commands::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_mutations_frames::rotate_frames::RotateFrames;
use semio_s_artifact_layout_layout_mutations_frames::scale_frames::ScaleFrames;
use semio_plugin::HistoryView;

fn views() -> (LayoutSnapshot, LayoutConfig) {
    (semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document(), LayoutConfig::default())
}

fn translate(ids: &[&str], dx: f64, dy: f64) -> TranslateSelection {
    TranslateSelection { ids: ids.iter().map(|id| id.to_string()).collect(), dx, dy, phase: None, reason: None, free: false }
}

fn centre(document: &LayoutSnapshot, id: &str) -> (f64, f64) {
    semio_s_artifact_layout_layout_diff::layout_frame_centre(document.pages[0].frames.iter().find(|frame| frame.id() == id).expect("demo frame").bounds())
}

/// ✋️ A one-shot translate yields ONE parametric `drag-frames` leaf over the literal ids and the offset — no absolute
/// positions, no coalesce key; without command authority it carries no transaction.
#[test]
fn translate_selection_yields_one_drag_frames_leaf() {
    let (document, config) = views();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let emit = handle(&translate(&["frame-1", "frame-1"], 5.0, -2.0), &doc, &cfg).expect("translate");
    assert_eq!(emit.artifact_mutations, vec![LayoutMutation::DragFrames(DragFrames { page_id: "page-1".into(), targets: vec!["frame-1".into()], dx: 5.0, dy: -2.0 })], "one leaf, its targets deduplicated");
    assert_eq!(emit.transaction, None);
}

/// 🔃️ A turn and a scaling record the centroid of the frame centres as their pivot, so the leaf replays on any base.
#[test]
fn rotate_and_scale_record_the_centroid_pivot() {
    let (document, config) = views();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let ((ax, ay), (bx, by)) = (centre(&document, "frame-1"), centre(&document, "frame-text-1"));
    let pivot = ((ax + bx) / 2.0, (ay + by) / 2.0);
    let turned = rotate(&RotateSelection { ids: vec!["frame-1".into(), "frame-text-1".into()], angle: 0.5, phase: None, reason: None }, &doc, &cfg).expect("rotate");
    assert_eq!(turned.artifact_mutations, vec![LayoutMutation::RotateFrames(RotateFrames { page_id: "page-1".into(), targets: vec!["frame-1".into(), "frame-text-1".into()], pivot_x: pivot.0, pivot_y: pivot.1, angle: 0.5 })]);
    let scaled = scale(&ScaleSelection { ids: vec!["frame-1".into()], sx: 2.0, sy: 0.5, phase: None, reason: None }, &doc, &cfg).expect("scale");
    assert_eq!(scaled.artifact_mutations, vec![LayoutMutation::ScaleFrames(ScaleFrames { page_id: "page-1".into(), targets: vec!["frame-1".into()], pivot_x: ax, pivot_y: ay, sx: 2.0, sy: 0.5 })]);
}

/// 🫥️ The identity, a zero factor and a stray commit or abort leave zero trace; an unknown phase is refused untouched.
#[test]
fn identity_and_stray_phases_leave_zero_trace() {
    let (document, config) = views();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    assert!(handle(&translate(&["frame-1"], 0.0, 0.0), &doc, &cfg).expect("identity").artifact_mutations.is_empty());
    assert!(scale(&ScaleSelection { ids: vec!["frame-1".into()], sx: 0.0, sy: 1.0, phase: None, reason: None }, &doc, &cfg).expect("zero factor").artifact_mutations.is_empty());
    for phase in ["commit", "abort"] {
        let payload = TranslateSelection { phase: Some(phase.into()), ..translate(&["frame-1"], 3.0, 0.0) };
        assert!(handle(&payload, &doc, &cfg).expect(phase).artifact_mutations.is_empty(), "{phase} without an open gesture leaves zero trace");
    }
}

/// 🚫️ An unknown phase and a streamed or cancelled phase sent as an app command are refused with a coded fault, never swallowed.
#[test]
fn an_unparsed_phase_is_a_coded_fault() {
    let (document, config) = views();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let hover = TranslateSelection { phase: Some("hover".into()), ..translate(&["frame-1"], 3.0, 0.0) };
    assert_eq!(handle(&hover, &doc, &cfg).err().expect("hover is no phase").code.as_str(), "layout.transform.phase-invalid");
    let payload = TranslateSelection { phase: Some("stream".into()), ..translate(&["frame-1"], 3.0, 0.0) };
    let streamed = command_verb(payload.verb());
    assert_eq!(transform(streamed, &doc, &[], None, None, None).err().expect("a stream is no app command").code.as_str(), "layout.transform.phase-invalid");
}

/// 📄️ The page comes from the frames, never from a window: frames on another page than the first, or than the window's active page, are moved on their own page.
#[test]
fn the_page_is_derived_from_the_frames_not_from_a_window() {
    let (mut document, config) = views();
    let moved = document.pages[0].frames.remove(0);
    let moved_id = moved.id().to_owned();
    document.pages[1].frames.push(moved);
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let emit = handle(&translate(&[moved_id.as_str(), "frame-text-1"], 4.0, 0.0), &doc, &cfg).expect("translate");
    assert_eq!(emit.artifact_mutations, vec![LayoutMutation::DragFrames(DragFrames { page_id: "page-2".into(), targets: vec![moved_id.clone()], dx: 4.0, dy: 0.0 })], "the first frame names the page; frames of other pages stay put");
    let selected = transform(translate(&[], 1.0, 0.0).verb(), &doc, &[moved_id.clone()], None, None, None).expect("selection").emit;
    assert!(matches!(&selected.artifact_mutations[..], [LayoutMutation::DragFrames(drag)] if drag.page_id == "page-2"), "the selection names the page");
}

/// 🔒️ A request whose every target is locked (the frame or its layer) is refused at the tool with zero trace; a mixed
/// request is yielded whole and its leaf skips the locked rest as `mutation.partial`.
#[test]
fn a_locked_frame_and_a_locked_layer_stay_put() {
    let (mut document, config) = views();
    match document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap() {
        semio_s_artifact_layout_layout_model::Frame::Rect { locked, .. } => *locked = Some(true),
        _ => panic!("rect"),
    }
    let history = HistoryView::empty();
    let cfg = ConfigView { snapshot: &config, window: None };
    {
        let doc = ArtifactView::new(&document, &history);
        assert!(handle(&translate(&["frame-1"], 5.0, 0.0), &doc, &cfg).unwrap().artifact_mutations.is_empty());
        assert!(rotate(&RotateSelection { ids: vec!["frame-1".into()], angle: 1.0, phase: None, reason: None }, &doc, &cfg).unwrap().artifact_mutations.is_empty());
        assert!(scale(&ScaleSelection { ids: vec!["frame-1".into()], sx: 2.0, sy: 2.0, phase: None, reason: None }, &doc, &cfg).unwrap().artifact_mutations.is_empty());
        let mixed = handle(&translate(&["frame-1", "frame-text-1"], 3.0, 0.0), &doc, &cfg).unwrap();
        assert_eq!(mixed.artifact_mutations.len(), 1, "a mixed request is yielded whole");
        let outcome = protocol::ColdMutation::diff(&mixed.artifact_mutations[0], &document);
        assert_eq!(outcome.messages().iter().map(|message| (message.code.0.as_str(), message.target.clone())).collect::<Vec<_>>(), vec![("mutation.partial", vec!["frame-1".to_string()])]);
    }
    document.pages[0].layers[0].locked = true;
    match document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap() {
        semio_s_artifact_layout_layout_model::Frame::Rect { locked, .. } => *locked = None,
        _ => panic!("rect"),
    }
    let doc = ArtifactView::new(&document, &history);
    assert!(handle(&translate(&["frame-text-1"], 3.0, 0.0), &doc, &cfg).unwrap().artifact_mutations.is_empty());
}

/// 🧲️ A streamed and a committed gumball drag snap to the page as a Select-tool drag does; a one-shot move stays exact and
/// an axis the handle does not move stays still.
#[test]
fn gumball_drags_snap_like_select_drags() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️snap.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let number = |value: &serde_json::Value| value.as_f64().unwrap();
        let (mut document, _) = views();
        document.pages.truncate(1);
        let page = &mut document.pages[0];
        (page.width, page.height, page.parent_page_id) = (600.0, 800.0, None);
        (page.margins.top, page.margins.right, page.margins.bottom, page.margins.left, page.columns.count) = (0.0, 0.0, 0.0, 0.0, 1);
        page.guides.clear();
        page.layers.clear();
        page.frames = vec![semio_s_artifact_layout_layout_model::Frame::Rect { id: "a".into(), layer_id: "layer".into(), bounds: semio_s_artifact_layout_layout_model::LayoutBounds { x: 100.0, y: 100.0, width: 60.0, height: 40.0, rotation: 0.0 }, locked: None, visible: None, fill: None, stroke: None }];
        document.grid.snap_to_baseline = false;
        let history = HistoryView::empty();
        let doc = ArtifactView::new(&document, &history);
        let phase = case["phase"].as_str().map(str::to_string);
        let payload = TranslateSelection { phase: phase.clone(), ..translate(&["a"], number(&case["delta"][0]), number(&case["delta"][1])) };
        let zoom = case["snapping"].as_bool().unwrap().then_some(1.0);
        let dispatch = transform(payload.verb(), &doc, &[], None, zoom, None).expect("drag");
        let moved = match phase.as_deref() {
            Some("stream") => {
                let state = dispatch.tool.flatten().expect("open gesture");
                semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::transform::layout_transform_tool_drag(&state).expect("drag leaf")
            }
            _ => match &dispatch.emit.artifact_mutations[..] {
                [LayoutMutation::DragFrames(leaf)] => leaf.clone(),
                other => panic!("{other:?}"),
            },
        };
        assert_eq!([moved.dx, moved.dy], [number(&case["expected"][0]), number(&case["expected"][1])], "{case}");
    }
}
