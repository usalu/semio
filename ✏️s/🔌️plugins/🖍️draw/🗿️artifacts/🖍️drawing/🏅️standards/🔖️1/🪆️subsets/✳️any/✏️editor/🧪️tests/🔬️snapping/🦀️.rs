//! 🧲️ Snapping wired into the canvas tool: what counts as a candidate, the incremental index, the suspending
//! modifier and the corrected pointer of move, resize, node and shape gestures.

use super::*;
use crate::snapping::SnapGesture;
use semio_s_artifact_draw_drawing_scene_mounted::candidates::SceneCandidates;
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;

const EVERYWHERE: [f64; 4] = [f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY];

fn square(id: &str, x: f64, y: f64, size: f64) -> DrawingLayerNode {
    let mut layer = filled_path(id, vec![PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + size, y] }, PathSegment::Line { to: [x + size, y + size] }, PathSegment::Line { to: [x, y + size] }, PathSegment::Close]);
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id = id.into();
    layer
}

fn with_scene(document: &DrawingSnapshot, run: impl FnOnce(&PreparedScene)) {
    let scene = prepared(document);
    run(&scene);
    let (scene, mut wallet) = scene.into_parts();
    let mut close = semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(scene);
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close, wallet, 4096);
}

fn candidates(scene: &PreparedScene) -> SceneCandidates {
    let mut candidates = SceneCandidates::default();
    while candidates.advance(scene) > 0 {}
    candidates
}

/// 🗂️ Hands the session a complete index of `document` for what its gesture grabbed, as the mounted scene would.
fn indexed(session: &mut DrawingSession, document: &DrawingSnapshot) {
    let grab = session.tool.context().grab.clone();
    with_scene(document, |scene| {
        let mut gesture = SnapGesture::new(Some(document), grab, true, EVERYWHERE, 0);
        gesture.assemble(scene, &candidates(scene));
        session.snapping.gesture = Some(gesture);
    });
}

fn left_edge_delta(gesture: &SnapGesture, x: f64) -> f64 {
    gesture.index().snap([&[x + 1.0], &[]], None, 6.0, 1.0).delta[0]
}

#[test]
fn moved_and_hidden_layers_are_no_candidates_and_locked_layers_are() {
    let mut hidden = square("hidden", 300.0, 0.0, 10.0);
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut hidden).visible = false;
    let mut locked = square("locked", 400.0, 0.0, 10.0);
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut locked).locked = true;
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Group".to_string().into()).expect("nonempty authored identity"), "Group");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).id = "group".into();
    let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
    body.children.push(square("child", 500.0, 0.0, 10.0));
    let document = DrawingSnapshot { layers: vec![square("moved", 100.0, 0.0, 10.0), square("still", 200.0, 0.0, 10.0), hidden, locked, group].into(), ..Default::default() };
    let mut preparation = LayerGrabPreparation::new(&document, vec!["moved".into(), "group".into()], None);
    while !preparation.advance(&document).unwrap() {}
    let grab = preparation.grab();
    with_scene(&document, |scene| {
        let mut gesture = SnapGesture::new(Some(&document), Some(grab), true, EVERYWHERE, 0);
        gesture.assemble(scene, &candidates(scene));
        assert_eq!(left_edge_delta(&gesture, 200.0), -1.0, "a resting layer");
        assert_eq!(left_edge_delta(&gesture, 400.0), -1.0, "a locked visible layer");
        assert_eq!(left_edge_delta(&gesture, 300.0), 0.0, "a hidden layer");
        assert_eq!(left_edge_delta(&gesture, 100.0), 0.0, "the moved layer");
        assert_eq!(left_edge_delta(&gesture, 500.0), 0.0, "a layer of the moved group");
    });
}

#[test]
fn indexed_candidates_snap_before_the_scene_is_complete_and_nothing_outside_the_region_is_taken() {
    let document = DrawingSnapshot { artboard: Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 1000.0, height: 1000.0 }), layers: vec![square("near", 200.0, 0.0, 10.0), square("far", 5000.0, 0.0, 10.0)].into(), ..Default::default() };
    with_scene(&document, |scene| {
        let mut gesture = SnapGesture::new(Some(&document), None, true, [0.0, 0.0, 1000.0, 1000.0], 0);
        assert_eq!(left_edge_delta(&gesture, 0.0), -1.0, "the artboard from the start");
        assert_eq!(left_edge_delta(&gesture, 200.0), 0.0, "objects only once indexed");
        gesture.assemble(scene, &candidates(scene));
        assert_eq!(left_edge_delta(&gesture, 200.0), -1.0);
        assert_eq!(left_edge_delta(&gesture, 5000.0), 0.0, "outside the taken region");
    });
}

#[test]
fn a_changed_root_is_indexed_again_and_the_others_keep_their_runs() {
    let before = DrawingSnapshot { layers: vec![square("a", 100.0, 0.0, 10.0), square("b", 300.0, 0.0, 10.0)].into(), ..Default::default() };
    let after = DrawingSnapshot { layers: vec![square("a", 100.0, 0.0, 10.0), square("b", 500.0, 0.0, 10.0)].into(), ..Default::default() };
    let mut kept = SceneCandidates::default();
    with_scene(&before, |scene| kept = candidates(scene));
    with_scene(&after, |scene| {
        kept.invalidate(scene, &[1]);
        assert!(!kept.entries().is_empty() && kept.entries().iter().all(|entry| scene.plan.nodes[entry.node].id == "a"), "only the unchanged root stays");
        while kept.advance(scene) > 0 {}
        let mut gesture = SnapGesture::new(Some(&after), None, true, EVERYWHERE, 0);
        gesture.assemble(scene, &kept);
        assert_eq!(left_edge_delta(&gesture, 100.0), -1.0);
        assert_eq!(left_edge_delta(&gesture, 500.0), -1.0);
        assert_eq!(left_edge_delta(&gesture, 300.0), 0.0, "the outdated position");
        assert_eq!(kept.entries().len(), candidates(scene).entries().len(), "no run is indexed twice");
    });
}

#[test]
fn a_moved_layer_snaps_and_the_suspending_modifier_releases_it() {
    let document = DrawingSnapshot { layers: vec![square("a", 0.0, 0.0, 10.0), square("b", 100.0, 0.0, 10.0)].into(), ..Default::default() };
    let mut session = admitted_session("selectDirect", "snap-move");
    prepare_drag(&mut session, &document, [5.0, 5.0]);
    indexed(&mut session, &document);
    session.sample([93.0, 5.0], false, false).unwrap();
    assert_eq!(session.tool.context().cursor, [95.0, 5.0]);
    assert!(!session.preview().guides.is_empty());
    session.snapping.suspended = true;
    session.sample([93.0, 5.0], false, false).unwrap();
    assert_eq!(session.tool.context().cursor, [93.0, 5.0]);
    assert!(session.preview().guides.is_empty());
}

#[test]
fn a_resized_edge_snaps_to_a_neighbour() {
    let document = DrawingSnapshot { layers: vec![square("a", 0.0, 0.0, 40.0), square("b", 100.0, 200.0, 40.0)].into(), ..Default::default() };
    let ids = vec!["a".to_string()];
    let mut cursor = TracePointerJob::new_query(&document, [40.0, 20.0], 0.0, false);
    cursor.retain_selection_bounds(&ids).unwrap();
    finish_cached(&mut cursor, &document);
    let mut query = DrawingPointQuery::new("canvasPointerDown", cursor, false, "replace".into(), false);
    query.drag_start = Some([40.0, 20.0]);
    let mut session = admitted_session("selectDirect", "snap-resize");
    session.press(pointer("selectDirect", [40.0, 20.0])).unwrap();
    session.point_query = Some(query);
    while !session.prepare_grab(&document, &ids, &[]).unwrap() {}
    session.point_query = None;
    indexed(&mut session, &document);
    session.sample([97.0, 20.0], false, false).unwrap();
    assert_eq!(session.tool.context().cursor, [100.0, 20.0]);
}

#[test]
fn a_dragged_node_snaps_to_an_anchor_position() {
    let line = filled_path("line", vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [40.0, 0.0] }]);
    let id = layer_id(&line).to_string();
    let document = DrawingSnapshot { layers: vec![line, square("b", 100.0, 200.0, 40.0)].into(), ..Default::default() };
    let mut session = admitted_session("editNodes", "snap-node");
    session.press(pointer("editNodes", [40.0, 0.0])).unwrap();
    let target = DrawingPathPointTarget { layer_id: id.as_str().into(), index: 1, point: PathPoint::Anchor };
    session.step(canvas_tool::Event::Grab(DrawingGrab::Points { targets: vec![target] })).unwrap();
    indexed(&mut session, &document);
    session.sample([97.0, 50.0], false, false).unwrap();
    assert_eq!(session.tool.context().cursor, [100.0, 50.0]);
}

#[test]
fn a_shape_press_snaps_unless_ctrl_or_meta_is_held() {
    let document = DrawingSnapshot { artboard: Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 1000.0, height: 1000.0 }), ..Default::default() };
    for (ctrl, meta, start) in [(false, false, [0.0, 500.0]), (true, false, [3.0, 500.0]), (false, true, [3.0, 500.0])] {
        let mut session = admitted_session("shapeRect", "snap-shape");
        session.base = Some(base(&document));
        session.press(DrawingPointer { ctrl, meta, ..pointer("shapeRect", [3.0, 500.0]) }).unwrap();
        assert_eq!(session.tool.context().start, start);
    }
}

#[test]
fn a_pointer_move_carries_the_suspending_modifier_to_the_session() {
    let document = DrawingSnapshot { artboard: Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 1000.0, height: 1000.0 }), ..Default::default() };
    let history = semio_plugin::HistoryView::empty();
    let view = semio_plugin::ArtifactView::new(&document, &history);
    let config = semio_plugin::ConfigView { snapshot: &NoConfig {}, window: None };
    for (ctrl, cursor) in [(false, [0.0, 500.0]), (true, [3.0, 500.0])] {
        let mut session = admitted_session("shapeRect", "snap-move-flag");
        session.base = Some(base(&document));
        session.press(pointer("shapeRect", [200.0, 200.0])).unwrap();
        let payload = crate::canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl, meta: false, space: false, shift: false, alt: false, x: 3.0, y: 500.0, width: 0.0, height: 0.0, samples: Vec::new() };
        crate::canvas_pointer_move::handle(&payload, &view, &config, &mut session).unwrap();
        assert_eq!(session.tool.context().cursor, cursor);
    }
}

#[test]
fn a_group_of_1023_layers_prepares_with_every_operand_found() {
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Group".to_string().into()).expect("nonempty authored identity"), "Group");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).id = "group".into();
    let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
    (0..1023).for_each(|at| body.children.push(square(&format!("child-{}", (at * 37) % 1023), at as f64 * 20.0, 0.0, 10.0)));
    let document = DrawingSnapshot { layers: vec![group].into(), ..Default::default() };
    with_scene(&document, |scene| assert_eq!(scene.plan.nodes.len(), 1024));
}

#[test]
fn a_node_reached_with_the_last_of_a_chunk_is_indexed_once() {
    let long = filled_path("long", (0..semio_s_artifact_draw_drawing_scene_mounted::candidates::CANDIDATE_CHUNK - 2).map(|at| if at == 0 { PathSegment::Move { to: [0.0, 0.0] } } else { PathSegment::Line { to: [at as f64, 0.0] } }).collect());
    let document = DrawingSnapshot { layers: vec![long, square("next", 2000.0, 0.0, 10.0), square("last", 3000.0, 0.0, 10.0)].into(), ..Default::default() };
    with_scene(&document, |scene| {
        let candidates = candidates(scene);
        let boxes: Vec<usize> = candidates.entries().iter().filter(|entry| !entry.anchors).map(|entry| entry.node).collect();
        assert_eq!(boxes, vec![0, 1, 2]);
    });
}
