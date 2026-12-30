//! 🧪️ The canvas tool — hit testing, lasso, drafts, drags and handle transforms as tool transactions — exercised as a child
//! module of the `canvas-pointer-down` command, whose projected bundle stays exactly its `🦀️.rs`.
#[path="../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod scene_funding;
#[path="../🔬️snapping/🦀️.rs"]
mod snapping_wiring;
#[path="../🔬️freehand/🦀️.rs"]
mod freehand_gestures;
#[path="../🔬️crop-canvas/🦀️.rs"]
mod crop_canvas;
use super::*;

#[test]
fn nested_curve_selection_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎯️selection/🔣️.json")).unwrap();
    let segments: Vec<PathSegment> = serde_json::from_value(fixture["segments"].clone()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut path = filled_path("Curve", segments.clone());
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id = "curve".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[1.0,0.0,0.0,1.0]});
        let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Parent")).to_string().into()).expect("nonempty authored identity"), "Parent");
        let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
        let [x,y,scale_x,scale_y,rotation]: [f64;5] = serde_json::from_value(case["parent"].clone()).unwrap();
        body.base.transform = semio_s_artifact_draw_drawing_model::DrawingTransform { x,y,scale_x,scale_y,rotation, shear: 0.0 };
        body.base.visible = case["visible"].as_bool().unwrap_or(true);
        body.base.locked = case["locked"].as_bool().unwrap_or(false);
        body.children.push(path);
        let document = DrawingSnapshot { layers: vec![group].into(), ..Default::default() };
        let point = serde_json::from_value(case["point"].clone()).unwrap();
        let mut query = TracePointerJob::new_query(&document, point, 0.0, case["includeControls"].as_bool().unwrap_or(false));
        finish_cached(&mut query,&document);
        assert_eq!(query.best.as_ref().map(|hit| hit.layer_id.as_str()), if case["selected"] == true { Some("curve") } else { None }, "{}", case["name"]);
    }
}

#[test]
fn point_selection_keeps_the_frontmost_equal_candidate() {
    let mut back = stroked_path("Back", vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [10.0,10.0] }]);
    let mut front = back.clone();
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut back).id = "back".into();
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut front).id = "front".into();
    let document = DrawingSnapshot { layers: vec![back,front].into(), ..Default::default() };
    let mut query = TracePointerJob::new_query(&document,[5.0,5.0],0.0,false);
    finish_cached(&mut query,&document);
    assert_eq!(query.best.unwrap().layer_id,"front");
}

#[test]
fn lasso_samples_yield_and_select_the_polygon_instead_of_its_rectangle() {
    use crate::canvas_pointer_move::CanvasPointerMove;
    let inside=stroked_path("Inside",vec![PathSegment::Move { to: [1.0,1.0] },PathSegment::Line { to: [2.0,2.0] }]);
    let outside=stroked_path("Outside",vec![PathSegment::Move { to: [6.0,6.0] },PathSegment::Line { to: [7.0,7.0] }]);
    let expected=layer_id(&inside).to_string();
    let document=DrawingSnapshot { layers: vec![inside,outside].into(),..Default::default() };
    let mut session= admitted_session("selectLasso","");
    session.window_config.viewport=store::Viewport2d { x:0.0,y:0.0,zoom:1.0 };
    session.press(pointer("selectLasso",[0.0,0.0])).unwrap();
    let movement=CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false,  x:50.0,y:60.0,width:100.0,height:100.0,samples:vec![[60.0,50.0],[50.0,60.0]] };
    assert!(session.advance_lasso_move(&movement).unwrap().is_none());
    assert_eq!(session.tool.context().points.len(),2);
    assert!(session.advance_lasso_move(&movement).unwrap().is_some());
    assert_eq!(session.tool.context().points.iter().copied().collect::<Vec<_>>(),vec![[0.0,0.0],[10.0,0.0],[0.0,10.0]]);
    let polygon=LassoPolygon::from_points(&session.tool.context().points,[0.0,0.0]);
    let mut query=TracePointerJob::new_lasso(&document,polygon);
    finish_cached(&mut query,&document);
    assert_eq!(query.hits.iter().cloned().collect::<Vec<_>>(),vec![expected]);
    session.escape().unwrap();
    assert_eq!(session.preview().phase,DrawingGesturePreviewPhase::Idle);
}

/// 🖱️ A press of `utility` at `world` without modifiers.
/// 🪪️ A session whose identity admission is cancellable, built on this crate's own `DrawingSession`.
fn admitted_session(utility:&str,seed:&str)->DrawingSession{let mut session=DrawingSession::new(utility,seed);session.identity_cancel=Some(semio_framework_job::CancelToken::root_now());session}

fn pointer(utility: &str, world: [f64;2]) -> DrawingPointer {
    DrawingPointer { utility: utility.into(), world, shift: false, alt: false, ctrl: false, meta: false }
}

/// 🧱️ The committed base a test release yields against, under the explicit admitted operation draft identities require.
fn base(document: &DrawingSnapshot) -> DrawingToolBase {
    DrawingToolBase { document: Arc::new(document.clone()), operation: Some(AppOperationContext { app_instance_id: 7, parent_document_id: "drawing-test-document".into(), operation_id: 11, generation: 13, canonical_base_revision: [17; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "drawing-test-author".into() }) }
}

#[test]
fn long_lasso_decimates_within_fixed_capacity() {
    let mut context=DrawingToolContext::default();
    for index in 0..10_000 { append_lasso_point(&mut context,[index as f64,(index as f64/30.0).sin()*20.0],0.1); }
    assert!(!context.points_overflowed);
    assert!(context.points.len()<=DRAWING_GESTURE_PREVIEW_POINT_CAPACITY);
    assert_eq!(context.points[0],[0.0,0.0]);
    let polygon=LassoPolygon::from_points(&context.points,[10_000.0,0.0]);
    assert_eq!(polygon.as_slice().last(),Some(&[10_000.0,0.0]));
}

#[test]
fn shape_identity_is_replay_stable_and_scoped_to_the_durable_app_operation() {
    let operation = AppOperationContext {
        app_instance_id: 7,
        parent_document_id: "drawing-document".into(),
        operation_id: 11,
        generation: 13,
        canonical_base_revision: [17; 32],
        retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,
        authoring_seed: "authoring-seed-test".into(),
    };
    let geometry = [10.0, 20.0, 30.0, 40.0];
    let first = admitted_shape_key("shapeRect", geometry, 3, Some(&operation));
    assert_eq!(first, admitted_shape_key("shapeRect", geometry, 3, Some(&operation)), "replaying the same admitted operation is deterministic");
    assert_ne!(first, admitted_shape_key("shapeRect", geometry, 3, Some(&AppOperationContext { app_instance_id: 8, ..operation.clone() })), "a different live app instance cannot collide at the same document revision and local operation ordinal");
    assert_ne!(first, admitted_shape_key("shapeRect", geometry, 4, Some(&operation)), "a second same-geometry creation in the same document uses its document-local ordinal");
}

#[semio_framework_async_macros::async_test]
async fn trace_pointer_step_consumes_at_most_the_fixed_work_budget() {
    let mut document = semio_s_artifact_draw_drawing_model::default_drawing_document("bounded-trace", None);
    let mut segments = vec![PathSegment::Move { to: [0.0, 0.0] }];
    segments.extend((0..256).map(|index| PathSegment::Line { to: [index as f64, (index%2)as f64*8.0] }));
    document.layers = vec![filled_path("long-path", segments)].into();
    let mut job = TracePointerJob::new(7, &document, [4.0, 4.0]);

    assert!(!advance_cached(&mut job,&document));
    assert_eq!(job.completed_work, TRACE_POINTER_WORK_PER_STEP);
    assert!(!job.work.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn continuation_work_helpers_have_synchronous_compile_shape() {
    let _: fn(&mut TracePointerJob, &DrawingSnapshot, &MountedSceneQuery) -> bool = TracePointerJob::advance;
    let _: fn(Result<ToolStep<DrawingMutation>, ToolRefusal>) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> = drawing_tool_emit;
}

#[test]
fn stale_generation_and_wrong_owner_cannot_take_retained_trace() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("fresh-trace", None);
    let mut session = DrawingSession::default();
    assert!(session.retain_trace_pointer(TracePointerJob::new(11, &document, [0.0, 0.0])).is_ok());
    let base = format!("unbound:{}", document.id);
    assert!(session.take_trace_pointer(0, &document.id, 0, 12, &base).is_none());
    assert!(session.take_trace_pointer(1, &document.id, 0, 11, &base).is_none());
    assert!(session.take_trace_pointer(0, "foreign", 0, 11, &base).is_none());
    assert!(session.take_trace_pointer(0, &document.id, 0, 11, &base).is_some());
}

#[test]
fn wide_admitted_scene_roots_and_groups_keep_pointer_work_bounded() {
    let leaf = filled_path("leaf", vec![PathSegment::Move { to: [0.0, 0.0] }]);
    let mut roots = semio_s_artifact_draw_drawing_model::default_drawing_document("wide-roots", None);
    roots.layers=(0..1024).map(|i|{let mut layer=leaf.clone();semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id=format!("root-{i}").into();layer}).collect();
    let mut roots_job = TracePointerJob::new(8, &roots, [0.0, 0.0]);
    advance_cached(&mut roots_job,&roots);
    assert_eq!(roots_job.completed_work, TRACE_POINTER_WORK_PER_STEP);
    assert!(roots_job.work.len() <= TRACE_POINTER_WORK_PER_STEP + 2);

    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("wide")).to_string().into()).expect("nonempty authored identity"), "wide");
    let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
    body.children=(0..1023).map(|i|{let mut layer=leaf.clone();semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id=format!("child-{i}").into();layer}).collect();
    let mut document = semio_s_artifact_draw_drawing_model::default_drawing_document("wide-group", None);
    document.layers = vec![group].into();
    let mut job = TracePointerJob::new(9, &document, [0.0, 0.0]);
    advance_cached(&mut job,&document);
    assert_eq!(job.completed_work, TRACE_POINTER_WORK_PER_STEP);
    assert!(job.work.len() <= TRACE_POINTER_WORK_PER_STEP + 2);
}

#[test]
fn retained_trace_interruption_cancel_and_repeated_cancel_are_exact() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("retained", None);
    let mut session = DrawingSession::default();
    assert!(session.retain_trace_pointer(TracePointerJob::new(91, &document, [4.0, 5.0])).is_ok());
    assert!(!session.cancel_trace_pointer(0, &document.id, 90));
    assert!(session.cancel_trace_pointer(0, &document.id, 91));
    assert!(!session.cancel_trace_pointer(0, &document.id, 91));
}

#[test]
fn marquee_maximum_plus_one_faults_without_unbounded_growth() {
    let mut document = semio_s_artifact_draw_drawing_model::default_drawing_document("marquee-max", None);
    document.layers = (0..=DRAWING_QUERY_HIT_CAPACITY).map(|index| stroked_path(&format!("hit-{index}"), vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [1.0, 1.0] }])).collect();
    let mut query = TracePointerJob::new_marquee(&document, [-128.0, -128.0], [128.0, 128.0], true);
    let mut turns = 0;
    finish_cached_with(&mut query,&document,|_,done|{if !done{turns+=1;assert!(turns<10_000);}});
    assert!(turns > 1, "the adversarial tree must yield across turns");
    assert!(query.overflowed, "maximum plus one must fault rather than publish a partial selection");
    assert!(query.hits.is_empty(),"failed cache query never exposes partial selection");
}

#[test]
fn a_shape_drag_without_extent_in_one_direction_creates_nothing() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("flat", None);
    for (utility, end, created) in [("shapeRect", [90.0, 10.0], 0), ("shapeRect", [10.0, 90.0], 0), ("shapeEllipse", [90.0, 10.5], 0), ("shapeStar", [90.0, 10.0], 0), ("shapeRect", [10.0, 10.0], 0), ("shapeRect", [90.0, 90.0], 1), ("shapeLine", [90.0, 10.0], 1)] {
        let mut session = admitted_session(utility, "flat-seed");
        session.press(DrawingPointer { ctrl: true, ..pointer(utility, [10.0, 10.0]) }).unwrap();
        let emit = session.release("canvasPointerUp", DrawingPointer { ctrl: true, ..pointer(utility, end) }, base(&document)).unwrap().expect("a shape release settles at once");
        assert_eq!(emit.artifact_mutations.len(), created, "{utility} {end:?}");
    }
}

#[test]
fn a_pen_draft_commits_one_path_layer_as_one_transaction() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("draft", None);
    let mut session = admitted_session("pen", "draft-seed");
    for point in [[0.0,0.0],[10.0,0.0],[10.0,10.0]] { assert!(session.press(pointer("pen",point)).unwrap().artifact_mutations.is_empty()); }
    assert!(session.drafting());
    let emit = session.finish_draft(base(&document)).unwrap();
    assert_eq!(emit.artifact_mutations.len(), 1, "one draft is one create-layer");
    let transaction = emit.transaction.as_ref().expect("the draft commits as one tool transaction");
    assert!(transaction.id.starts_with("tx-") && transaction.tool == "s.draw.drawing@1/*#editor#pen", "{transaction:?}");
    let DrawingMutation::CreateLayer(created) = &emit.artifact_mutations[0] else { panic!("creation") };
    let DrawingLayerNode::Path(path) = &*created.layer else { panic!("a pen draft is a path") };
    assert_eq!(path.segments, vec![PathSegment::Move { to: [0.0,0.0] }, PathSegment::Line { to: [10.0,0.0] }, PathSegment::Line { to: [10.0,10.0] }].into());
    assert!(!emit.effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })), "the pen stays active after its path");
    assert!(session.tool.at_rest());
    let mut single = admitted_session("pen", "");
    single.press(pointer("pen",[0.0,0.0])).unwrap();
    assert!(single.finish_draft(base(&document)).unwrap().artifact_mutations.is_empty(), "one point commits nothing");
}

/// 🖊️ One unsnapped pen press at `from`, dragged to `to` when they differ, then released.
fn pen_stroke(session: &mut DrawingSession, document: &DrawingSnapshot, from: [f64;2], to: [f64;2]) -> Emit<DrawingMutation, NoConfigMutation> {
    let unsnapped=|world| DrawingPointer { ctrl: true, ..pointer("pen",world) };
    session.press(unsnapped(from)).unwrap();
    if from!=to { session.sample(to,false,false).unwrap(); }
    session.release("canvasPointerUp",unsnapped(to),base(document)).unwrap().expect("a pen release settles at once")
}

#[test]
fn a_pen_drag_pulls_symmetric_handles_and_the_first_anchor_closes_the_path() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("draft", None);
    let mut session = admitted_session("pen", "curve-seed");
    pen_stroke(&mut session,&document,[0.0,0.0],[0.0,0.0]);
    pen_stroke(&mut session,&document,[100.0,0.0],[100.0,40.0]);
    assert_eq!(session.tool.context().handles.iter().copied().collect::<Vec<_>>()[1],[[100.0,-40.0],[100.0,40.0]]);
    let emit=pen_stroke(&mut session,&document,[0.0,0.0],[0.0,0.0]);
    let DrawingMutation::CreateLayer(created) = &emit.artifact_mutations[0] else { panic!("closing creates the path") };
    let DrawingLayerNode::Path(path) = &*created.layer else { panic!("a pen draft is a path") };
    assert_eq!(path.segments, vec![PathSegment::Move { to: [0.0,0.0] }, PathSegment::Cubic { ctrl1: [0.0,0.0], ctrl2: [100.0,-40.0], to: [100.0,0.0] }, PathSegment::Cubic { ctrl1: [100.0,40.0], ctrl2: [0.0,0.0], to: [0.0,0.0] }, PathSegment::Close].into());
    assert!(session.tool.at_rest());
}

#[test]
fn backspace_drops_one_pen_anchor_and_escape_drops_the_draft() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("draft", None);
    let mut session = admitted_session("pen", "");
    for point in [[0.0,0.0],[50.0,0.0]] { pen_stroke(&mut session,&document,point,point); }
    assert!(session.remove_draft_anchor().unwrap().artifact_mutations.is_empty());
    assert_eq!(session.tool.context().points.len(),1);
    session.remove_draft_anchor().unwrap();
    assert!(session.tool.at_rest());
    pen_stroke(&mut session,&document,[0.0,0.0],[0.0,0.0]);
    assert!(session.escape().unwrap().artifact_mutations.is_empty());
    assert!(session.tool.at_rest() && session.tool.context().points.is_empty());
}

#[test]
fn a_pen_press_on_a_selected_open_end_continues_that_path() {
    let layer=stroked_path("Open",vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [100.0,0.0] }]);
    let id=layer_id(&layer).to_string();
    let document=DrawingSnapshot { layers: vec![layer].into(),..Default::default() };
    let mut session=admitted_session("pen","");
    session.interaction.ids=vec![id];
    session.base=Some(base(&document));
    pen_stroke(&mut session,&document,[100.0,0.0],[100.0,0.0]);
    pen_stroke(&mut session,&document,[100.0,100.0],[100.0,100.0]);
    let emit=session.finish_draft(base(&document)).unwrap();
    assert_eq!(emit.artifact_mutations.len(),1);
    assert!(matches!(emit.artifact_mutations[0],DrawingMutation::UpdatePathGeometry(_)),"continuing edits the path instead of creating a layer");
    assert!(emit.transaction.is_some());
}

#[test]
fn the_pen_over_a_selected_path_adds_removes_and_converts_anchors() {
    let layer=stroked_path("Edited",vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [100.0,0.0] },PathSegment::Line { to: [100.0,80.0] }]);
    let ids=vec![layer_id(&layer).to_string()];
    let document=DrawingSnapshot { layers: vec![layer].into(),..Default::default() };
    for (point,alt,kind,anchors) in [([50.0,0.0],false,DrawingPenHintKind::Add,4),([100.0,0.0],false,DrawingPenHintKind::Remove,2),([100.0,0.0],true,DrawingPenHintKind::Convert,3)] {
        let mut session=admitted_session("pen","");
        session.interaction.ids=ids.clone();
        session.base=Some(base(&document));
        assert!(session.hover_pen(point,alt));
        assert!(session.preview().pen_hint.is_some_and(|hint|hint.kind==kind && (hint.at[0]-point[0]).hypot(hint.at[1]-point[1])<1e-5),"{kind:?}");
        let emit=session.press(DrawingPointer { alt, ctrl: true, ..pointer("pen",point) }).unwrap();
        let DrawingMutation::UpdatePathGeometry(update)=&emit.artifact_mutations[0] else { panic!("{kind:?} edits the path") };
        assert_eq!(update.segments.len(),anchors,"{kind:?}");
        assert!(emit.transaction.is_some() && session.tool.at_rest());
    }
    let mut session=admitted_session("pen","");
    session.interaction.ids=ids;
    session.base=Some(base(&document));
    assert!(!session.hover_pen([50.0,40.0],false) && !session.hover_pen([0.0,0.0],false),"empty space starts a draft, an open end continues");
}

#[test]
fn the_pen_reaches_arcs_closing_edges_and_every_selected_path() {
    let mut layers=(0..40).map(|row|stroked_path(&format!("Row {row}"),vec![PathSegment::Move { to: [0.0,f64::from(row)*200.0] },PathSegment::Line { to: [100.0,f64::from(row)*200.0] }])).collect::<Vec<_>>();
    layers.push(stroked_path("Arc",vec![PathSegment::Move { to: [300.0,0.0] },PathSegment::Arc { rx: 50.0,ry: 50.0,rotation: 0.0,large_arc: false,sweep: true,to: [400.0,0.0] }]));
    layers.push(stroked_path("Triangle",vec![PathSegment::Move { to: [500.0,0.0] },PathSegment::Line { to: [600.0,0.0] },PathSegment::Line { to: [600.0,80.0] },PathSegment::Close]));
    let ids=layers.iter().map(|layer|layer_id(layer).to_string()).collect::<Vec<_>>();
    let document=DrawingSnapshot { layers: layers.into(),..Default::default() };
    for (point,segments) in [([50.0,7800.0],3),([350.0,-50.0],3),([550.0,40.0],5)] {
        let mut session=admitted_session("pen","");
        session.interaction.ids=ids.clone();
        session.base=Some(base(&document));
        assert!(session.hover_pen(point,false),"{point:?}");
        let emit=session.press(DrawingPointer { ctrl: true, ..pointer("pen",point) }).unwrap();
        let DrawingMutation::UpdatePathGeometry(update)=&emit.artifact_mutations[0] else { panic!("{point:?} edits the path") };
        assert_eq!(update.segments.len(),segments,"{point:?}");
    }
}

#[test]
fn pointing_at_the_first_anchor_of_a_draft_shows_the_close_marker() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("draft", None);
    let mut session = admitted_session("pen", "");
    for point in [[0.0,0.0],[100.0,0.0]] { pen_stroke(&mut session,&document,point,point); }
    session.snapping.suspended=true;
    session.sample([50.0,50.0],false,false).unwrap();
    assert_eq!(session.preview().pen_hint,None);
    session.sample([1.0,1.0],false,false).unwrap();
    assert_eq!(session.preview().pen_hint,Some(DrawingPenHint { kind: DrawingPenHintKind::Close, at: [0.0,0.0] }));
}

#[semio_framework_async_macros::async_test]
async fn pointer_down_tool_inputs_settle_in_one_microstep() {
    let mut sink = Vec::new();
    let mut snapshot = machine::init::<canvas_tool::CanvasTool>((), &mut sink);
    for utility in ["selectMarquee", "shapeRect", "pen", "shapePolygon", "trace"] {
        let mut sink = Vec::new();
        let report = machine::macrostep(&mut snapshot, canvas_tool::Event::PointerDown(pointer(utility, [1.0, 2.0])), &mut sink, &mut machine::NullInspector);
        assert!(report.microsteps <= 1, "{utility} used {} microsteps", report.microsteps);
    }
}

#[test]
fn a_pen_draft_outlives_the_removal_of_the_path_it_continued() {
    let layer=stroked_path("Open",vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [100.0,0.0] }]);
    let id=layer_id(&layer).to_string();
    let document=DrawingSnapshot { layers: vec![layer].into(),..Default::default() };
    let next=DrawingSnapshot::default();
    let mut session=admitted_session("pen","");
    session.interaction.ids=vec![id];
    session.base=Some(base(&document));
    pen_stroke(&mut session,&document,[100.0,0.0],[100.0,0.0]);
    pen_stroke(&mut session,&document,[100.0,100.0],[100.0,100.0]);
    session.rebase(&next);
    assert_eq!(session.notice.as_deref(),Some(session.labels.path_continuation_unavailable.as_str()));
    let emit=session.finish_draft(base(&next)).unwrap();
    assert!(matches!(emit.artifact_mutations.as_slice(),[DrawingMutation::CreateLayer(_)]),"the draft becomes a path of its own");
}

#[test]
fn a_new_layer_lands_inside_the_entered_group_at_the_same_place() {
    let identity=|name:&str|semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity");
    let mut child=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity("Child"),"Child");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).id="child".into();
    let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity("Group"),"Group");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).id="group".into();
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).transform=semio_s_artifact_draw_drawing_model::DrawingTransform { x:100.0,y:40.0,scale_x:2.0,scale_y:2.0,rotation:0.0,shear:0.0 };
    let DrawingLayerNode::Group(body)=&mut group else { unreachable!() };
    body.children.push(child);
    let document=DrawingSnapshot { layers:vec![group].into(),..Default::default() };
    assert_eq!(entered_group(&document,&["group".into()]),None,"a selected top-level group is not entered");
    let selection=vec!["child".to_string()];
    let layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity("New"),"New");
    let mut emit=Emit::mutations(vec![semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None,Some(1),layer)]);
    place_in_entered_group(&document,&selection,&mut emit);
    let DrawingMutation::CreateLayer(created)=&emit.artifact_mutations[0] else { unreachable!() };
    assert_eq!(created.parent_id.as_ref().map(|id|id.to_string_owner()),Some("group".to_string()));
    assert_eq!(created.index,Some(1));
    let transform=&semio_s_artifact_draw_drawing_model::layer_base(&created.layer).transform;
    assert_eq!((transform.x,transform.y,transform.scale_x,transform.scale_y),(-50.0,-20.0,0.5,0.5));
}

#[test]
fn keyboard_shape_creation_lands_in_entered_group() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔷️keyboard-group.json")).unwrap();
    let [scale_x, _, _, scale_y, x, y]: [f64; 6] = serde_json::from_value(fixture["parentMatrix"].clone()).unwrap();
    let expected: [f64; 6] = serde_json::from_value(fixture["expectedLocalMatrix"].clone()).unwrap();
    let identity=|name:&str|semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).unwrap();
    let mut child=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity(fixture["childId"].as_str().unwrap()),"Child");
    layer_base_mut(&mut child).id=fixture["childId"].as_str().unwrap().into();
    let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity(fixture["groupId"].as_str().unwrap()),"Group");
    layer_base_mut(&mut group).transform=semio_s_artifact_draw_drawing_model::DrawingTransform { x, y, scale_x, scale_y, rotation: 0.0, shear: 0.0 };
    let DrawingLayerNode::Group(body)=&mut group else { unreachable!() };
    body.children.push(child);
    let document=DrawingSnapshot { layers:vec![group].into(),..Default::default() };
    let history=semio_plugin::HistoryView::empty();
    let view=ArtifactView::with_operation(&document,&history,base(&document).operation.unwrap());
    let config=NoConfig::default();
    let config_view=ConfigView { snapshot:&config,window:None };
    let mut session=admitted_session("shapeRect","keyboard-shape");
    session.interaction.ids=vec![fixture["childId"].as_str().unwrap().into()];
    let emit=canvas_commit_draft::handle(&canvas_commit_draft::CanvasCommitDraft {},&view,&config_view,&mut session).unwrap();
    let DrawingMutation::CreateLayer(created)=&emit.artifact_mutations[0] else { panic!("shape creation") };
    assert_eq!(created.parent_id.as_ref().map(|id|id.to_string_owner()),Some(fixture["expectedParentId"].as_str().unwrap().to_string()));
    assert_eq!(created.index,Some(fixture["expectedIndex"].as_u64().unwrap() as _));
    let transform = &layer_base(&created.layer).transform;
    assert_eq!(semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(transform), expected);
}

#[test]
fn direct_drag_previews_then_commits_one_parametric_drag_transaction() {
    let path = stroked_path("Moving",vec![PathSegment::Move { to:[0.0,0.0] },PathSegment::Line { to:[10.0,10.0] }]);
    let id = layer_id(&path).to_string();
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Parent")).to_string().into()).expect("nonempty authored identity"), "Parent");
    let DrawingLayerNode::Group(body) = &mut group else { unreachable!() };
    body.base.transform = semio_s_artifact_draw_drawing_model::DrawingTransform { x:100.0,y:200.0,scale_x:2.0,scale_y:4.0,rotation:std::f64::consts::FRAC_PI_2, shear: 0.0 };
    body.children.push(path);
    let document = DrawingSnapshot { layers:vec![group].into(),..Default::default() };
    let before = document.clone();
    let start = [80.0,210.0];
    let end = [88.0,220.0];
    let mut session = admitted_session("selectDirect","drag-seed");
    session.window_config.viewport.zoom = 1.0;
    prepare_drag_from(&mut session,&document,start,std::slice::from_ref(&id));
    assert!(session.tool.matches("dragging"));
    assert!(session.sample(end,false,false).unwrap().artifact_mutations.is_empty(), "a drag tick never publishes");
    assert_eq!(session.preview().transformation,Some((vec![id.clone()],[1.0,0.0,0.0,1.0,8.0,10.0])));
    assert_eq!(session.tool.provisional(), Some(&drag_layers(std::iter::once(id.as_str().into()).collect(),8.0,10.0)), "the open transaction holds the net parametric leaf");
    assert_eq!(document,before);
    let emit = session.release("canvasPointerUp",pointer("selectDirect",end),base(&document)).unwrap().unwrap();
    assert_eq!(emit.artifact_mutations,vec![drag_layers(std::iter::once(id.as_str().into()).collect(),8.0,10.0)]);
    assert!(emit.transaction.as_ref().is_some_and(|transaction|transaction.tool=="s.draw.drawing@1/*#editor#selectDirect"));
    assert!(session.preview().transformation.is_none());
    assert!(session.tool.at_rest());
    let mut after = document.clone();
    semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&emit.artifact_mutations[0]).unwrap();
    let transform = &semio_s_artifact_draw_drawing_model::layer_base(semio_s_artifact_draw_drawing_model::find_drawing_layer(&after,&id).unwrap()).transform;
    assert!((transform.x-5.0).abs()<1e-10);
    assert!((transform.y+2.0).abs()<1e-10);
}

#[test]
fn cancelled_direct_drag_and_subthreshold_click_do_not_mutate() {
    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Moving")).to_string().into()).expect("nonempty authored identity"), "Moving");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid{color:[0.0,0.0,0.0,1.0]});
    let document = DrawingSnapshot { layers:vec![layer].into(),..Default::default() };
    for cancelled in [true,false] {
        let mut session = admitted_session("selectDirect","");
        session.window_config.viewport.zoom = 1.0;
        prepare_drag(&mut session,&document,[0.0,0.0]);
        let emit = if cancelled {
            session.sample([30.0,20.0],false,false).unwrap();
            assert!(session.tool.provisional().is_some(), "the drag is open before the cancel");
            session.cancel()
        } else { session.release("canvasPointerUp",pointer("selectDirect",[1.0,1.0]),base(&document)).unwrap().unwrap() };
        assert!(emit.artifact_mutations.is_empty() && emit.transaction.is_none(), "zero trace");
        assert!(session.preview().transformation.is_none());
        assert!(session.tool.at_rest());
        assert!(session.tool.provisional().is_none());
    }
}

#[test]
fn selection_grab_preparation_drops_unreachable_targets_and_refuses_only_an_empty_locked_grab() {
    for (invalid,alone) in ["locked","hidden","missing","singular"].into_iter().flat_map(|invalid| [(invalid,false),(invalid,true)]) {
        let mut first=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut first).id="first".into();
        let mut second=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut second).id="second".into();
        let mut parent=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Parent")).to_string().into()).expect("nonempty authored identity"), "Parent");
        let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut parent);
        base.locked=invalid=="locked";
        base.visible=invalid!="hidden";
        base.transform.scale_x=if invalid=="singular" {0.0} else {2.0};
        if let DrawingLayerNode::Group(group)=&mut parent { group.children.push(second); }
        let document=DrawingSnapshot { layers:vec![first,parent].into(),..Default::default() };
        let other=if invalid=="missing" {"gone"} else {"second"};
        let mut preparation=LayerGrabPreparation::new(&document,if alone {vec![other.into()]} else {vec!["first".into(),other.into()]},None);
        let before=document.clone();
        let mut outcome=Ok(false);
        for _ in 0..8 { outcome=preparation.advance(&document); if !matches!(outcome,Ok(false)) {break;} }
        let refused=invalid=="singular" || alone && invalid!="missing";
        assert_eq!(outcome.is_err(),refused,"{invalid} alone={alone}");
        if !refused {
            assert_eq!(preparation.targets.len(),usize::from(!alone),"{invalid} alone={alone}");
            assert!(preparation.blocked || preparation.found<preparation.ids.len());
        }
        assert_eq!(document,before);
    }
}

#[test]
fn a_running_drag_goes_on_with_what_another_author_left_within_reach() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👥️concurrent-edits/🔣️.json")).unwrap();
    let identity=|name:&str|semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity");
    for case in fixture["cases"].as_array().unwrap() {
        let mut first=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity("First"),"First");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut first).id="first".into();
        let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity("Group"),"Group");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).id="group".into();
        let document=DrawingSnapshot { layers:vec![first.clone(),group.clone()].into(),..Default::default() };
        let mut next=document.clone();
        match case["change"].as_str().unwrap() {
            "delete-first" => next.layers=vec![group.clone()].into(),
            "lock-first" | "hide-first" => {
                let mut changed=first.clone();
                let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut changed);
                base.locked=case["change"]=="lock-first";
                base.visible=case["change"]!="hide-first";
                next.layers=vec![changed,group.clone()].into();
            }
            "reparent-second" => {
                let mut outer=group.clone();
                let DrawingLayerNode::Group(body)=&mut outer else { unreachable!() };
                body.children.push(first.clone());
                next.layers=vec![outer].into();
            }
            "delete-all" => next.layers=Vec::new().into(),
            _ => {}
        }
        let mut session=admitted_session("selectDirect","rebase-seed");
        session.base=Some(base(&document));
        session.press(pointer("selectDirect",[0.0,0.0])).unwrap();
        session.step(canvas_tool::Event::Grab(DrawingGrab::Layers { targets:["first","group"].into_iter().map(Into::into).collect(), handle:None })).unwrap();
        session.rebase(&next);
        let kept=match session.tool.context().grab.as_ref() { Some(DrawingGrab::Layers { targets, .. }) if session.tool.matches("dragging") => targets.len(), _ => 0 };
        assert_eq!(kept,case["kept"].as_u64().unwrap() as usize,"{}",case["name"]);
        let expected=match case["notice"].as_str() { Some("partly") => Some(session.labels.selection_partly_unavailable.as_str()), Some("all") => Some(session.labels.selection_unavailable.as_str()), _ => None };
        assert_eq!(session.notice.as_deref(),expected,"{}",case["name"]);
    }
}

#[test]
fn selection_drag_leaf_moves_equal_world_displacements_under_distinct_parents() {
    let mut a=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("A")).to_string().into()).expect("nonempty authored identity"), "A");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut a).id="a".into();
    let mut b=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("B")).to_string().into()).expect("nonempty authored identity"), "B");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut b).id="b".into();
    let mut parent=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Parent")).to_string().into()).expect("nonempty authored identity"), "Parent");
    let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut parent);
    base.transform.rotation=std::f64::consts::FRAC_PI_2;
    base.transform.scale_x=2.0;
    if let DrawingLayerNode::Group(group)=&mut parent { group.children.push(b); }
    let mut document=DrawingSnapshot { layers:vec![a,parent].into(),..Default::default() };
    let before=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&document);
    let mut preparation=LayerGrabPreparation::new(&document,vec!["a".into(),"b".into()],None);
    let mut complete=false;
    for _ in 0..8 { if preparation.advance(&document).unwrap() {complete=true;break;} }
    assert!(complete);
    let DrawingGrab::Layers { targets, handle: None }=preparation.grab() else { panic!("a layer grab") };
    assert_eq!(targets.iter().map(|id|id.to_string_owner()).collect::<Vec<_>>(),vec!["a".to_string(),"b".to_string()]);
    let leaf=drawing_grab_leaf(&DrawingGrab::Layers { targets, handle: None },[0.0,0.0],[12.0,8.0],false,false).unwrap();
    semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document,&leaf).unwrap();
    let after=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&document);
    assert_eq!(before.len(), after.len(), "the drag keeps the scene node count");
    for (before,after) in before.iter().zip(after) {
        assert!((after.transform[4]-before.transform[4]-12.0).abs()<1e-10);
        assert!((after.transform[5]-before.transform[5]-8.0).abs()<1e-10);
    }
}

/// 👯️ Alt pressed or released during a move drag switches the preview between copying and moving, and the release follows.
#[test]
fn alt_during_a_move_drag_switches_the_preview_to_a_copy_and_back() {
    let path=stroked_path("Copied",vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [10.0,10.0] }]);
    let document=DrawingSnapshot { layers: vec![path].into(),..Default::default() };
    let mut session=admitted_session("selectDirect","copy-seed");
    session.window_config.viewport.zoom=1.0;
    prepare_drag(&mut session,&document,[5.0,5.0]);
    for alt in [false,true,false,true] {
        session.sample([45.0,5.0],false,alt).unwrap();
        let preview=session.preview();
        assert_eq!(preview.duplicate,alt);
        assert!(preview.transformation.is_some_and(|(_,matrix)|matrix[4]==40.0),"the dragged shape follows the pointer either way");
    }
}

#[test]
fn a_mod_drag_on_a_side_handle_shears_the_selection_in_one_transaction() {
    let layer=stroked_path("Sheared",vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [100.0,0.0] },PathSegment::Line { to: [100.0,50.0] },PathSegment::Line { to: [0.0,50.0] },PathSegment::Close]);
    let ids=vec![layer_id(&layer).to_string()];
    let document=DrawingSnapshot { layers: vec![layer].into(),..Default::default() };
    let mut session=admitted_session("selectDirect","skew-seed");
    session.window_config.viewport.zoom=1.0;
    session.press(pointer("selectDirect",[50.0,0.0])).unwrap();
    let mut query=DrawingPointQuery::new("canvasPointerDown",TracePointerJob::new_query(&document,[50.0,0.0],0.0,false),false,"replace".into(),false);
    query.cursor.retain_selection_bounds(&ids).unwrap();
    finish_cached(&mut query.cursor,&document);
    query.drag_start=Some([50.0,0.0]);
    session.point_query=Some(query);
    while !session.prepare_grab(&document,&ids,&[]).unwrap() {}
    session.point_query=None;
    session.snapping.suspended=true;
    session.sample([75.0,0.0],false,false).unwrap();
    assert!(session.preview().transformation.is_some_and(|(_,matrix)|matrix[2]<0.0 && matrix[0]==1.0),"the preview shears");
    let release=DrawingPointer { ctrl: true, ..pointer("selectDirect",[75.0,0.0]) };
    let emit=session.release("canvasPointerUp",release,base(&document)).unwrap().expect("a drag release settles at once");
    assert!(matches!(emit.artifact_mutations.as_slice(),[DrawingMutation::UpdateLayerTransform(_)]));
    assert!(emit.transaction.is_some());
}

/// 📐️ `mod` on a side handle shears with snapping off; anywhere else it only suspends snapping and the drag is unchanged.
#[test]
fn the_snap_modifier_shears_side_handles_and_otherwise_only_suspends_snapping() {
    let moving=stroked_path("Moving",vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Line { to: [100.0,0.0] },PathSegment::Line { to: [100.0,50.0] },PathSegment::Line { to: [0.0,50.0] },PathSegment::Close]);
    let ids=vec![layer_id(&moving).to_string()];
    let document=DrawingSnapshot { layers: vec![moving].into(),..Default::default() };
    for (start,end,held,expected) in [([100.0,25.0],[150.0,25.0],false,"scale"),([100.0,25.0],[100.0,45.0],true,"skew"),([100.0,50.0],[150.0,75.0],true,"scale"),([25.0,0.0],[75.0,0.0],true,"drag")] {
        let mut session=admitted_session("selectDirect","modifier-seed");
        session.window_config.viewport.zoom=1.0;
        session.press(pointer("selectDirect",start)).unwrap();
        let mut query=DrawingPointQuery::new("canvasPointerDown",TracePointerJob::new_query(&document,start,0.0,false),false,"replace".into(),false);
        query.cursor.retain_selection_bounds(&ids).unwrap();
        finish_cached(&mut query.cursor,&document);
        query.drag_start=Some(start);
        session.point_query=Some(query);
        while !session.prepare_grab(&document,&ids,&[]).unwrap() {}
        session.point_query=None;
        session.snapping.suspended=held;
        session.sample(end,false,false).unwrap();
        assert!(!held || session.preview().guides.is_empty(),"{expected}: no snapping while mod is held");
        let release=DrawingPointer { ctrl: held, ..pointer("selectDirect",end) };
        let emit=session.release("canvasPointerUp",release,base(&document)).unwrap().expect("a drag release settles at once");
        let actual=match emit.artifact_mutations.as_slice() {
            [DrawingMutation::ScaleLayers(_)]=>"scale",
            [DrawingMutation::UpdateLayerTransform(_)]=>"skew",
            [DrawingMutation::DragLayers(_)]=>"drag",
            _=>"other",
        };
        assert_eq!(actual,expected);
    }
}

fn prepare_drag(session: &mut DrawingSession, document: &DrawingSnapshot, start: [f64;2]) {
    prepare_drag_from(session,document,start,&[]);
}

/// ✋️ A press at `start` with the layers `selected`: a selected leaf inside a group keeps the pick inside that group.
fn prepare_drag_from(session: &mut DrawingSession, document: &DrawingSnapshot, start: [f64;2], selected: &[String]) {
    session.press(pointer(&session.active_utility_id.clone(),start)).unwrap();
    let mut query=DrawingPointQuery::new("canvasPointerDown",TracePointerJob::new_query(document,start,0.0,false),false,"replace".into(),false);
    finish_cached(&mut query.cursor,document);
    query.drag_start=Some(start);
    session.point_query=Some(query);
    for _ in 0..1000 {
        if session.prepare_grab(document,selected,&[]).unwrap() { session.point_query=None; return; }
    }
    panic!("Grab preparation did not complete");
}

#[test]
fn repeated_pen_and_polygon_drafts_keep_distinct_layers_and_transactions() {
    for utility in ["pen","shapePolygon"] {
        let mut document=DrawingSnapshot::default();
        let (mut ids,mut transactions)=(std::collections::HashSet::new(),std::collections::HashSet::new());
        let mut session= admitted_session(utility,"draft-seed");
        for round in 0..3 {
            for point in [[0.0,0.0],[10.0,0.0],[10.0,10.0]] { session.press(pointer(utility,point)).unwrap(); }
            let emit=session.finish_draft(DrawingToolBase { document: Arc::new(document.clone()), operation: Some(AppOperationContext { app_instance_id: 1, parent_document_id: "draft".into(), operation_id: round+1, generation: 1, canonical_base_revision: [round as u8; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "draft-seed".into() }) }).unwrap();
            let DrawingMutation::CreateLayer(created)=&emit.artifact_mutations[0] else {panic!("Expected creation")};
            assert!(ids.insert(layer_id(&created.layer).to_string()),"{utility} reused a completed draft id");
            assert!(transactions.insert(emit.transaction.clone().expect("one transaction per draft").id),"{utility} reused a transaction id");
            for mutation in emit.artifact_mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document,&mutation).unwrap();}
        }
        assert_eq!(document.layers.len(),3);
    }
}


#[test]
fn selected_handle_previews_are_ephemeral_and_release_one_parametric_leaf() {
    let layer=filled_path("Box",vec![PathSegment::Move {to:[10.0,20.0]},PathSegment::Line {to:[110.0,20.0]},PathSegment::Line {to:[110.0,100.0]},PathSegment::Line {to:[10.0,100.0]},PathSegment::Close]);
    let id=layer_id(&layer).to_string();
    let document=DrawingSnapshot {layers:vec![layer].into(),..Default::default()};
    let before=document.clone();
    for (start,end,kind) in [([110.0,100.0],[210.0,180.0],"scale-layers"),([60.0,-8.0],[128.0,60.0],"rotate-layers")] {
        for cancel in [false,true] {
            let mut cursor=TracePointerJob::new_query(&document,start,0.0,false);
            cursor.retain_selection_bounds(&[id.clone()]).unwrap();
            finish_cached(&mut cursor,&document);
            assert_eq!(cursor.selection_bounds,Some([10.0,20.0,100.0,80.0]));
            let mut query=DrawingPointQuery::new("canvasPointerDown",cursor,false,"replace".into(),false);
            query.drag_start=Some(start);
            let mut session= admitted_session("selectDirect","");
            session.window_config.viewport.zoom=1.0;
            session.press(pointer("selectDirect",start)).unwrap();
            session.point_query=Some(query);
            while !session.prepare_grab(&document,&[id.clone()],&[]).unwrap() {}
            assert!(matches!(session.tool.context().grab,Some(DrawingGrab::Layers { handle: Some(_), .. })));
            session.sample(end,false,false).unwrap();
            let preview=session.preview().transformation.unwrap();
            let plan=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_plan(&document);
            let scene=semio_s_artifact_draw_drawing_scene::view::nodes(&plan,Some(&preview)).unwrap();
            assert_eq!(scene[0].transform,preview.1);
            assert_eq!(document,before);
            let emit=if cancel {session.cancel()} else {session.release("canvasPointerUp",pointer("selectDirect",end),base(&document)).unwrap().unwrap()};
            assert!(session.preview().transformation.is_none());
            assert!(session.tool.at_rest());
            if cancel {assert!(emit.artifact_mutations.is_empty());} else {
                assert_eq!(emit.artifact_mutations.len(),1);
                assert!(match kind {"scale-layers"=>matches!(emit.artifact_mutations[0],DrawingMutation::ScaleLayers(_)),_=>matches!(emit.artifact_mutations[0],DrawingMutation::RotateLayers(_))},"{kind}");
                let mut after=document.clone();
                semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&emit.artifact_mutations[0]).unwrap();
                let actual=semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&semio_s_artifact_draw_drawing_model::layer_base(&after.layers[0]).transform);
                for index in 0..6 {assert!((actual[index]-preview.1[index]).abs()<1e-10);}
            }
        }
    }
}

#[test]
fn point_selection_reaches_the_painted_path_behind_a_concave_frame() {
    let points=[[0.0,0.0],[100.0,0.0],[100.0,100.0],[80.0,100.0],[80.0,20.0],[0.0,20.0]];
    let mut segments=points.into_iter().enumerate().map(|(i,to)|if i==0{PathSegment::Move {to}}else{PathSegment::Line {to}}).collect::<Vec<_>>();
    segments.push(PathSegment::Close);
    let mut frame=filled_path("Red Frame",segments);
    let mut back=filled_path("Orange",vec![PathSegment::Move {to:[10.0,30.0]},PathSegment::Line {to:[40.0,30.0]},PathSegment::Line {to:[40.0,80.0]},PathSegment::Line {to:[10.0,80.0]},PathSegment::Close]);
    for layer in [&mut frame,&mut back]{semio_s_artifact_draw_drawing_model::layer_base_mut(layer).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[1.0,0.0,0.0,1.0]});}
    let expected=layer_id(&back).to_string();
    let document=DrawingSnapshot {layers:vec![back,frame].into(),..Default::default()};
    let mut query=TracePointerJob::new_query(&document,[20.0,50.0],1.0,false);
    finish_cached(&mut query,&document);
    assert_eq!(query.best.unwrap().layer_id,expected);
}

#[test]
fn primitive_picking_uses_painted_contours() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️geometry/🎯️picking/🔷️shapes/🔣️.json")).unwrap();
    for sample in fixture.as_array().unwrap() {
        let kind=sample["kind"].as_str().unwrap();
        let mut shape=semio_s_artifact_draw_drawing_model::DrawingShapeBody {base:semio_s_artifact_draw_drawing_model::default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("shape")).to_string().into()).expect("nonempty authored identity"), "shape"),shape_kind:kind.into(),rect:None,ellipse:None,circle:None,line:None,polygon:None};
        shape.base.transform=semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(serde_json::from_value(sample["matrix"].clone()).unwrap());
        let geometry=sample["geometry"].clone();
        match kind {
            "rect"=>shape.rect=Some(serde_json::from_value(geometry).unwrap()),
            "ellipse"=>shape.ellipse=Some(serde_json::from_value(geometry).unwrap()),
            "circle"=>shape.circle=Some(serde_json::from_value(geometry).unwrap()),
            "line"=>shape.line=Some(serde_json::from_value(geometry).unwrap()),
            "polygon"=>shape.polygon=Some(serde_json::from_value(geometry).unwrap()),
            _=>unreachable!(),
        }
        shape.base.attributes.fill=sample["fill"].as_bool().unwrap().then_some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[1.0,0.0,0.0,1.0]});
        shape.base.attributes.stroke=if kind=="line"{Some(semio_s_artifact_draw_drawing_model::StrokeStyle{color:[0.0,0.0,0.0,1.0],width:sample["radius"].as_f64().unwrap()*2.0,cap:semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Butt,join:semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Miter,dash:None,paint:None,miter_limit:None,dash_offset:None,align:None,start_arrow:None,end_arrow:None})}else{None};
        let document=DrawingSnapshot {layers:vec![DrawingLayerNode::Shape(shape)].into(),..Default::default()};
        let mut query=TracePointerJob::new_query(&document,serde_json::from_value(sample["point"].clone()).unwrap(),sample["radius"].as_f64().unwrap(),false);
        finish_cached(&mut query,&document);
        assert_eq!(query.best.is_some(),sample["expected"].as_bool().unwrap(),"{}",sample["name"]);
        assert!(!query.overflowed);
    }
}

#[test]
fn compound_path_picking_uses_the_authored_fill_rule() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎨️fill/🌀️rule/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let segments=semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::path::parse_editable_svg_path(row["path"].as_str().unwrap()).unwrap();
        let mut layer=filled_path("Compound",segments);
        let attributes=&mut semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes;
        attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[0.0,0.0,0.0,1.0]});
        attributes.fill_rule=semio_s_artifact_draw_drawing_model::fill_rule::FillRule::parse(row["rule"].as_str().unwrap()).unwrap();
        let document=DrawingSnapshot {layers:vec![layer].into(),..Default::default()};
        let mut query=TracePointerJob::new_query(&document,[50.0,50.0],0.0,false);
        finish_cached(&mut query,&document);
        assert!(!query.overflowed);
        assert_eq!(query.best.is_some(),row["hit"].as_bool().unwrap(),"{}",row["name"]);
    }
}

#[test]
fn node_marquee_collects_snapshot_bound_anchors_in_bounded_steps() {
    let mut segments=vec![PathSegment::Move {to:[0.0,0.0]}];
    for index in 1..5000 {segments.push(PathSegment::Line {to:[index as f64,0.0]});}
    let geometry=points::geometry_id(&segments).unwrap();
    let mut path=filled_path("Path",segments);semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="path".into();
    let document=DrawingSnapshot {layers:vec![path].into(),..Default::default()};
    let mut query=TracePointerJob::new_marquee(&document,[4.0,-1.0],[6.0,1.0],false);
    query.node_area=true;query.node_editing=true;query.selected_ids=["path".into()].into();
    let mut steps=0;
    let mut work=query.completed_work;finish_cached_with(&mut query,&document,|query,_|{assert!(query.completed_work-work<=TRACE_POINTER_WORK_PER_STEP);work=query.completed_work;steps+=1;});
    assert!(steps>1);assert!(!query.overflowed);
    assert_eq!(query.hits.iter().cloned().collect::<Vec<_>>(),(4..=6).map(|index|points::point_id("path",&geometry,index,PathPoint::Anchor).unwrap()).collect::<Vec<_>>());
}

#[test]
fn empty_node_press_starts_marquee_without_changing_point_selection() {
    let path=filled_path("Path",vec![PathSegment::Move {to:[0.0,0.0]},PathSegment::Line {to:[10.0,0.0]}]);
    let id=layer_id(&path).to_string();let document=DrawingSnapshot {layers:vec![path].into(),..Default::default()};
    let mut session= admitted_session("editNodes","");
    session.press(pointer("editNodes",[-20.0,-20.0])).unwrap();
    let mut cursor=TracePointerJob::new_query(&document,[-20.0,-20.0],1.0,false);cursor.node_editing=true;cursor.selected_ids=[id.clone()].into();finish_cached(&mut cursor,&document);
    let mut query=DrawingPointQuery::new("canvasPointerDown",cursor,false,"replace".into(),false);query.drag_start=Some([-20.0,-20.0]);session.point_query=Some(query);
    assert!(session.prepare_grab(&document,&[id],&[]).unwrap());assert!(session.node_marquee.is_some());assert!(session.tool.matches("marqueeing"));assert!(session.point_query.as_ref().unwrap().node_selection.is_none());
    session.escape().unwrap();assert!(session.node_marquee.is_none());assert!(session.tool.at_rest());
}

#[test]
fn node_publication_uses_merged_point_targets_and_actual_json_byte_limit() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎯️point-publication/🔣️.json")).unwrap();
    let ids:Vec<String>=serde_json::from_value(fixture["ids"].clone()).unwrap();
    let document=DrawingSnapshot::default();
    let mut cursor=TracePointerJob::new_marquee(&document,[0.0,0.0],[1.0,1.0],false);
    cursor.hits.try_push("discarded-candidate".into()).unwrap();
    let mut query=DrawingPointQuery::new("canvasPointerUp",cursor,false,"replace".into(),true);
    query.node_selection=Some(ids.clone());query.preserve_selection=true;
    for _ in &ids {assert!(matches!(query.publication_step(),DrawingQueryPublication::Pending));}
    let DrawingQueryPublication::Complete(targets)=query.publication_step() else {panic!("Expected complete point publication")};
    assert_eq!(serde_json::from_str::<serde_json::Value>(&targets).unwrap(),fixture["targets"]);
    let mut query=DrawingPointQuery::new("canvasPointerUp",TracePointerJob::new_query(&document,[0.0,0.0],0.0,false),false,"replace".into(),false);
    let oversized=format!("{}:{}:0:anchor","\"".repeat(5000),"0".repeat(64));
    assert!(oversized.len()<DRAWING_QUERY_TARGET_BYTES);
    query.node_selection=Some(vec![oversized]);
    assert!(matches!(query.publication_step(),DrawingQueryPublication::Fault));
}

#[test]
fn node_marquee_rejects_overflow_and_excludes_hidden_or_locked_ancestors() {
    let segments=(0..=DRAWING_QUERY_HIT_CAPACITY).map(|index|if index==0 {PathSegment::Move {to:[0.0,0.0]}}else {PathSegment::Line {to:[index as f64,0.0]}}).collect();
    let mut path=filled_path("Many",segments);semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="path".into();
    let document=DrawingSnapshot {layers:vec![path].into(),..Default::default()};
    let mut query=TracePointerJob::new_marquee(&document,[-1.0,-1.0],[1000.0,1.0],false);query.node_area=true;query.node_editing=true;query.selected_ids=["path".into()].into();
    finish_cached(&mut query,&document);
    assert!(query.overflowed);assert!(query.hits.is_empty());
    for (visible,locked) in [(false,false),(true,true),(true,false)] {
        let mut path=filled_path("Child",vec![PathSegment::Move {to:[0.0,0.0]}]);semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="path".into();
        let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group")).to_string().into()).expect("nonempty authored identity"), "Group");
        if let DrawingLayerNode::Group(group)=&mut group {group.base.visible=visible;group.base.locked=locked;group.children.push(path);}
        let document=DrawingSnapshot {layers:vec![group].into(),..Default::default()};
        let mut query=TracePointerJob::new_marquee(&document,[-1.0,-1.0],[1.0,1.0],false);query.node_area=true;query.node_editing=true;query.selected_ids=["path".into()].into();
        finish_cached(&mut query,&document);
        assert!(!query.overflowed);assert_eq!(query.hits.len(),usize::from(visible&&!locked));
    }
}

fn stroked_path(name:&str,segments:Vec<PathSegment>)->DrawingLayerNode{let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((name)).to_string().into()).expect("nonempty authored identity"), name,segments.into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.stroke=Some(semio_s_artifact_draw_drawing_model::StrokeStyle{color:[0.0,0.0,0.0,1.0],width:1.0,cap:semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Butt,join:semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Miter,dash:None,paint:None,miter_limit:None,dash_offset:None,align:None,start_arrow:None,end_arrow:None});layer}
fn filled_path(name:&str,segments:Vec<PathSegment>)->DrawingLayerNode{let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((name)).to_string().into()).expect("nonempty authored identity"), name,segments.into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid{color:[0.0,0.0,0.0,1.0]});layer}
fn prepared(document:&DrawingSnapshot)->scene_funding::Funded<semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>{
 let mut vector=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(document,semio_s_artifact_draw_drawing_scene_mounted::limits(),semio_s_artifact_draw_drawing_scene_mounted::algorithms()).unwrap();let mut scene_wallet=scene_test_work();while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(vector,4096,scene_wallet).done{}let(mut close,plan)=vector.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);
 let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_mounted::paint_limits());while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,4096,scene_wallet).done{}let(mut close,scene)=paint.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);scene_funding::Funded::from_parts(scene.unwrap(),scene_wallet)
}
fn advance_cached(job:&mut TracePointerJob,document:&DrawingSnapshot)->bool{
 let scene=prepared(document);let borrowed=MountedSceneQuery{scene:&scene,source:semio_s_artifact_draw_drawing_scene::identity::SceneIdentity{instance:710034,base:11,generation:1,revision:[1;32]},build:1};let done=job.advance(document,&borrowed);
 let(scene,mut scene_wallet)=scene.into_parts();let mut close=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(scene);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);done
}

/// 🗂️ Query continuations borrow one genuinely prepared immutable scene until its owner closes.
fn finish_cached(job:&mut TracePointerJob,document:&DrawingSnapshot){finish_cached_with(job,document,|_,_|{});}
fn finish_cached_with(job:&mut TracePointerJob,document:&DrawingSnapshot,mut observe:impl FnMut(&TracePointerJob,bool)){
 let scene=prepared(document);let borrowed=MountedSceneQuery{scene:&scene,source:semio_s_artifact_draw_drawing_scene::identity::SceneIdentity{instance:710034,base:11,generation:1,revision:[1;32]},build:1};loop{let done=job.advance(document,&borrowed);observe(job,done);if done{break;}}let(scene,mut scene_wallet)=scene.into_parts();let mut close=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(scene);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);assert!(close.terminal_is_empty());
}

fn admitted_shape_key(utility:&str,geometry:[f64;4],ordinal:usize,operation:Option<&AppOperationContext>)->String{let mut observer=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1024*1024,&mut observer);semio_s_artifact_draw_drawing_io::text::identity::creation::shape_identity(utility,geometry,ordinal,operation.expect("explicit fixture operation"),&mut control).unwrap().into_key().to_string_owner()}

fn scene_test_work()->scene_funding::Wallet{let v:serde_json::Value=serde_json::from_str(include_str!("../../../🧬️schema/🎬️scene/🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&v["stock"];scene_funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize*8,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize*8,maximum_release_bytes:v["release"].as_u64().unwrap()as usize*8,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}

#[test]
fn a_finished_trace_commits_one_trace_layer_of_its_source_and_no_source_commits_nothing() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("trace", None);
    let mut session = admitted_session("trace", "trace-seed");
    session.press(pointer("trace", [3.0, 4.0])).unwrap();
    let emit = session.traced(base(&document), Some("image-asset".into())).unwrap();
    assert_eq!(emit.artifact_mutations.len(), 1, "one trace is one create-layer");
    let DrawingMutation::CreateLayer(created) = &emit.artifact_mutations[0] else { panic!("creation") };
    let DrawingLayerNode::Trace(trace) = &*created.layer else { panic!("a trace press creates a trace layer") };
    assert_eq!(trace.source_key.to_string_owner(), "image-asset");
    assert!(emit.transaction.as_ref().is_some_and(|transaction| transaction.tool == "s.draw.drawing@1/*#editor#trace"), "{:?}", emit.transaction);
    let mut sourceless = admitted_session("trace", "");
    sourceless.press(pointer("trace", [3.0, 4.0])).unwrap();
    assert!(sourceless.traced(base(&document), None).unwrap().artifact_mutations.is_empty(), "no image source yields nothing");
}

/// 🔎️ A trace continuation that cannot continue says why (a silent `Emit::default()` made a trace press after an image import vanish without a trace): a continuation whose base revision is not the document's or whose retained job vanished with its abandoned session ends and queues a fresh press of its own operation at its press point (an import's late store publication moves the revision between steps), and names `drawing.trace.stale-document` only when it carries no press point, one for another utility names `drawing.trace.utility-changed`.
#[test]
fn an_abandoned_trace_continuation_is_a_named_fault_not_a_silent_nothing() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("trace-continuation", None);
    let history = semio_plugin::HistoryView::empty();
    let operation = base(&document).operation.expect("admitted operation");
    let view = ArtifactView::with_operation(&document, &history, operation.clone());
    let config = NoConfig::default();
    let config_view = ConfigView { snapshot: &config, window: None };
    let payload = CanvasPointerDown { pressure: None, x: 1.0, y: 1.0, width: 10.0, height: 10.0, generation: Some(1), base_revision: Some("0".repeat(64)), app_instance_id: Some(operation.app_instance_id), parent_document_id: Some(operation.parent_document_id.to_string()), operation_id: Some(operation.operation_id), ..Default::default() };
    let mut session = admitted_session("trace", "trace-seed");
    session.window_transient.trace_pointer_generation = 1;
    let stale = handle(&payload, &view, &config_view, &mut session).err().expect("a stale base without a press point is refused by name");
    assert!(format!("{stale:?}").contains("drawing.trace.stale-document"), "{stale:?}");
    let rebound = CanvasPointerDown { world_x: Some(1.0), world_y: Some(1.0), ..payload.clone() };
    let mut restarted = admitted_session("trace", "trace-seed");
    restarted.window_transient.trace_pointer_generation = 1;
    let outcome = handle(&rebound, &view, &config_view, &mut restarted).expect("a document that moved on since the press restarts the trace instead of abandoning it");
    assert!(outcome.artifact_mutations.is_empty() && outcome.transaction.is_none(), "a restart commits nothing itself");
    assert_fresh_press(&outcome, &mut restarted, &view, &config_view);
    let live = semio_s_artifact_draw_drawing_editor_interaction::drawing_document_revision(&view).to_string();
    let lost = CanvasPointerDown { base_revision: Some(live), operation_id: Some(operation.operation_id), ..rebound.clone() };
    let mut abandoned = admitted_session("trace", "trace-seed");
    abandoned.window_transient.trace_pointer_generation = 1;
    let outcome = handle(&lost, &view, &config_view, &mut abandoned).expect("a continuation whose retained job vanished with its abandoned session restarts");
    assert_fresh_press(&outcome, &mut abandoned, &view, &config_view);
    let mut missing = admitted_session("trace", "trace-seed");
    missing.window_transient.trace_pointer_generation = 1;
    let unrecoverable = CanvasPointerDown { world_x: None, world_y: None, ..lost.clone() };
    let fault = handle(&unrecoverable, &view, &config_view, &mut missing).err().expect("a lost job without a press point is refused by name");
    assert!(format!("{fault:?}").contains("drawing.trace.job-lost"), "{fault:?}");
    let mut moved = admitted_session("selectDirect", "trace-seed");
    moved.window_transient.trace_pointer_generation = 1;
    let utility = handle(&payload, &view, &config_view, &mut moved).err().expect("a changed utility is refused by name");
    assert!(format!("{utility:?}").contains("drawing.trace.utility-changed"), "{utility:?}");
}

/// 🔁️ A restart is exactly one queued FRESH trace press (no continuation identity, no retained job, no published trace progress) that, handled in its own session, arms the press of a new operation.
fn assert_fresh_press(restart: &Emit<DrawingMutation, NoConfigMutation>, session: &mut DrawingSession, view: &ArtifactView<'_, DrawingSnapshot>, config_view: &ConfigView<'_, NoConfig>) {
    assert!(session.trace_pointer.is_none() && session.window_transient.trace_pointer_generation == 0 && session.window_transient.trace_pointer_pending_work == 0, "the restart leaves no retained trace job or published progress");
    let [Effect::DispatchAction { action, args: Some(args), .. }] = restart.effects.as_slice() else { panic!("a restart queues exactly one press: {:?}", restart.effects) };
    assert_eq!(action, "canvasPointerDown");
    assert!(!format!("{args:?}").contains("generation") && !format!("{args:?}").contains("baseRevision"), "the queued press carries no continuation identity: {args:?}");
    let press = CanvasPointerDown { pressure: None, x: 1.0, y: 1.0, width: 10.0, height: 10.0, ..Default::default() };
    let mut fresh = admitted_session("trace", "trace-seed");
    let _ = handle(&press, view, config_view, &mut fresh);
    assert!(fresh.tool.matches("pressing"), "a fresh press arms the trace press of its own operation");
}

/// 🔷️ Every shape drag of the shared fixture commits exactly its declared primitive, with its declared geometry, as one `create-layer` transaction, and a sub-pixel drag commits nothing.
#[test]
fn shape_drags_commit_the_fixture_primitive_with_its_geometry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔷️shape-drags/🔣️.json")).unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let utility = case["utility"].as_str().unwrap();
        let (start, end) = (point(&case["start"]), point(&case["end"]));
        let document = DrawingSnapshot::default();
        let mut session = admitted_session(utility, "shape-seed");
        session.press(pointer(utility, start)).unwrap();
        session.sample(end, false, false).unwrap();
        let emit = session.release("canvasPointerUp", pointer(utility, end), base(&document)).unwrap();
        let mutations = emit.as_ref().map_or(0, |emit| emit.artifact_mutations.len());
        if !case["commits"].as_bool().unwrap() {
            assert_eq!(mutations, 0, "{name}: a sub-pixel drag commits nothing");
            continue;
        }
        let emit = emit.expect(name);
        assert_eq!(mutations, 1, "{name}: one drag is one create-layer");
        assert!(emit.transaction.as_ref().is_some_and(|transaction| transaction.tool == format!("s.draw.drawing@1/*#editor#{utility}")), "{name}: {:?}", emit.transaction);
        let DrawingMutation::CreateLayer(created) = &emit.artifact_mutations[0] else { panic!("{name}: creation") };
        let DrawingLayerNode::Shape(shape) = &*created.layer else { panic!("{name}: a shape drag is a shape layer") };
        assert!(shape.shape_kind == case["shapeKind"].as_str().unwrap(), "{name}");
        let expected: Vec<f64> = case["geometry"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        let actual = match case["shapeKind"].as_str().unwrap() {
            "rect" => { let rect = shape.rect.as_ref().expect(name); vec![rect.x, rect.y, rect.width, rect.height] }
            "ellipse" => { let ellipse = shape.ellipse.as_ref().expect(name); vec![ellipse.cx, ellipse.cy, ellipse.rx, ellipse.ry] }
            _ => { let line = shape.line.as_ref().expect(name); vec![line.x1, line.y1, line.x2, line.y2] }
        };
        assert_eq!(actual, expected, "{name}");
        assert!(session.tool.at_rest(), "{name}");
    }
}

/// 🖱️ One whole drag of `utility` with the release modifiers `shift` and `alt`.
fn drag(session: &mut DrawingSession, document: &DrawingSnapshot, utility: &str, start: [f64; 2], end: [f64; 2], shift: bool, alt: bool) -> Option<Emit<DrawingMutation, NoConfigMutation>> {
    session.press(pointer(utility, start)).unwrap();
    session.sample(end, shift, alt).unwrap();
    session.release("canvasPointerUp", DrawingPointer { shift, alt, ..pointer(utility, end) }, base(document)).unwrap()
}

/// 🆕️ The one layer a committed gesture created.
fn created_layer(emit: Option<Emit<DrawingMutation, NoConfigMutation>>) -> DrawingLayerNode {
    let emit = emit.expect("the gesture commits");
    let [DrawingMutation::CreateLayer(created)] = &emit.artifact_mutations[..] else { panic!("one gesture is one create-layer") };
    (*created.layer).clone()
}

fn path_segments(layer: &DrawingLayerNode) -> Vec<PathSegment> {
    let DrawingLayerNode::Path(path) = layer else { panic!("a path layer") };
    path.segments.iter().cloned().collect()
}

/// ✍️ One pencil stroke from `start` over `samples` to `end`, with Ctrl held when `ctrl`.
fn stroke(session: &mut DrawingSession, document: &DrawingSnapshot, start: [f64; 2], samples: Vec<[f64; 2]>, end: [f64; 2], ctrl: bool) -> Option<Emit<DrawingMutation, NoConfigMutation>> {
    session.press(DrawingPointer { ctrl, ..pointer("pencil", start) }).unwrap();
    session.sketch(samples).unwrap();
    session.release("canvasPointerUp", DrawingPointer { ctrl, ..pointer("pencil", end) }, base(document)).unwrap()
}

#[test]
fn shift_and_alt_drags_draw_into_the_fixture_box() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✍️tool-gestures/🔣️.json")).unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let utility = case["utility"].as_str().unwrap();
        let (from, to) = (point(&case["corners"][0]), point(&case["corners"][1]));
        let document = DrawingSnapshot::default();
        let mut session = admitted_session(utility, "gesture-seed");
        session.window_config.snap_to_objects = false;
        let layer = created_layer(drag(&mut session, &document, utility, point(&case["start"]), point(&case["end"]), case["shift"].as_bool().unwrap(), case["alt"].as_bool().unwrap()));
        let (x, y, width, height) = (from[0].min(to[0]), from[1].min(to[1]), (to[0] - from[0]).abs(), (to[1] - from[1]).abs());
        let close = |actual: &[f64], expected: &[f64]| actual.iter().zip(expected).for_each(|(a, b)| assert!((a - b).abs() < 1e-9, "{name}: {actual:?} {expected:?}"));
        match &layer {
            DrawingLayerNode::Shape(shape) => match utility {
                "shapeRect" => { let rect = shape.rect.as_ref().expect(name); close(&[rect.x, rect.y, rect.width, rect.height], &[x, y, width, height]); }
                "shapeEllipse" => { let ellipse = shape.ellipse.as_ref().expect(name); close(&[ellipse.cx, ellipse.cy, ellipse.rx, ellipse.ry], &[x + width / 2.0, y + height / 2.0, width / 2.0, height / 2.0]); }
                _ => { let line = shape.line.as_ref().expect(name); close(&[line.x1, line.y1, line.x2, line.y2], &[from[0], from[1], to[0], to[1]]); }
            },
            _ => {
                let expected = semio_s_artifact_draw_drawing_geometry::generators::generator_segments(utility, from, to, Default::default()).expect(name);
                assert_eq!(path_segments(&layer), expected, "{name}");
            }
        }
        assert!(session.tool.at_rest(), "{name}");
    }
}

#[test]
fn a_pencil_stroke_is_one_path_from_press_to_release() {
    let document = DrawingSnapshot::default();
    let mut session = admitted_session("pencil", "pencil-seed");
    session.window_config.snap_to_objects = false;
    let samples = (1..40).map(|index| [10.0 + f64::from(index) * 4.0, 20.0]).collect();
    let segments = path_segments(&created_layer(stroke(&mut session, &document, [10.0, 20.0], samples, [170.0, 20.0], false)));
    assert!(matches!(segments.first(), Some(PathSegment::Move { to }) if *to == [10.0, 20.0]), "{segments:?}");
    assert!(matches!(segments.last(), Some(PathSegment::Cubic { to, .. }) if *to == [170.0, 20.0]), "{segments:?}");
    assert!(session.tool.at_rest());
}

#[test]
fn a_clicked_or_escaped_pencil_commits_nothing() {
    let document = DrawingSnapshot::default();
    let mut session = admitted_session("pencil", "pencil-seed");
    session.press(pointer("pencil", [10.0, 20.0])).unwrap();
    let click = session.release("canvasPointerUp", pointer("pencil", [10.0, 20.0]), base(&document)).unwrap();
    assert_eq!(click.map_or(0, |emit| emit.artifact_mutations.len()), 0);
    session.press(pointer("pencil", [10.0, 20.0])).unwrap();
    session.sketch(vec![[60.0, 20.0], [90.0, 40.0]]).unwrap();
    session.escape().unwrap();
    let escaped = session.release("canvasPointerUp", pointer("pencil", [90.0, 40.0]), base(&document)).unwrap();
    assert_eq!(escaped.map_or(0, |emit| emit.artifact_mutations.len()), 0);
    assert!(session.tool.at_rest());
}

#[test]
fn pencil_ends_snap_to_objects_unless_ctrl_is_held() {
    let mut drawn = admitted_session("shapeRect", "target-seed");
    drawn.window_config.snap_to_objects = false;
    let target = created_layer(drag(&mut drawn, &DrawingSnapshot::default(), "shapeRect", [100.0, 100.0], [200.0, 200.0], false, false));
    let document = DrawingSnapshot { layers: vec![target].into(), ..Default::default() };
    for (ctrl, start, end) in [(false, [100.0, 100.0], [302.0, 200.0]), (true, [102.0, 101.0], [302.0, 199.0])] {
        let mut session = admitted_session("pencil", "pencil-seed");
        let samples = vec![[150.0, 60.0], [250.0, 130.0]];
        let segments = path_segments(&created_layer(stroke(&mut session, &document, [102.0, 101.0], samples, [302.0, 199.0], ctrl)));
        assert!(matches!(segments.first(), Some(PathSegment::Move { to }) if *to == start), "{ctrl}: {segments:?}");
        assert!(matches!(segments.last(), Some(PathSegment::Cubic { to, .. }) if *to == end), "{ctrl}: {segments:?}");
    }
}

#[test]
fn freehand_tools_stay_active_after_every_stroke() {
    let document = DrawingSnapshot::default();
    let switches = |emit: &Emit<DrawingMutation, NoConfigMutation>| emit.effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. }));
    for utility in ["pencil", "brush"] {
        let mut session = admitted_session(utility, "stay-seed");
        session.window_config.keep_tool_active = false;
        session.window_config.snap_to_objects = false;
        for index in 0..3 {
            let y = 20.0 + f64::from(index) * 40.0;
            session.press(pointer(utility, [10.0, y])).unwrap();
            session.sketch(vec![[50.0, y + 5.0], [90.0, y]]).unwrap();
            let emit = session.release("canvasPointerUp", pointer(utility, [130.0, y]), base(&document)).unwrap().expect("a stroke commits");
            assert_eq!(emit.artifact_mutations.len(), 1, "{utility} {index}");
            assert!(!switches(&emit), "{utility} {index}");
        }
    }
    let mut pen = admitted_session("pen", "stay-pen");
    pen.window_config.keep_tool_active = false;
    for index in 0..3 {
        let x = f64::from(index) * 100.0;
        for point in [[x, 0.0], [x + 40.0, 0.0], [x + 40.0, 40.0]] {
            pen.press(pointer("pen", point)).unwrap();
        }
        let emit = pen.finish_draft(base(&document)).unwrap();
        assert!(emit.artifact_mutations.len() == 1 && !switches(&emit), "pen {index}");
    }
}

#[test]
fn a_creation_returns_to_select_unless_the_tool_is_kept_active() {
    for keep in [false, true] {
        let mut session = admitted_session("shapeStar", "keep-seed");
        session.window_config.keep_tool_active = keep;
        let emit = drag(&mut session, &DrawingSnapshot::default(), "shapeStar", [10.0, 20.0], [90.0, 100.0], false, false).expect("the drag commits");
        assert_eq!(emit.effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })), !keep, "{keep}");
        assert!(!emit.effects.is_empty(), "{keep}: the created layer is still selected");
    }
}

#[test]
fn a_shared_gesture_is_bounded_and_a_drag_shares_only_its_matrix() {
    let long:Vec<[f64;2]>=(0..10_000).map(|index|[f64::from(index),0.04]).collect();
    let single=presence_outline(&[long.clone()]);
    assert!(single.outline.len()<=DRAWING_PRESENCE_POINTS*2 && single.breaks.is_empty());
    assert_eq!(&single.outline[..2],&[0.0,0.0]);
    assert_eq!(&single.outline[single.outline.len()-2..],&[9_999.0,0.0]);
    let many=presence_outline(&vec![long;DRAWING_PRESENCE_CONTOURS+8]);
    assert!(many.outline.len()<=DRAWING_PRESENCE_POINTS*2);
    assert_eq!(many.breaks.len(),DRAWING_PRESENCE_CONTOURS-1);
    assert_eq!(presence_outline(&[]),DrawingSharedGesture::default());
    let path=stroked_path("Moving",vec![PathSegment::Move { to:[0.0,0.0] },PathSegment::Line { to:[10.0,10.0] }]);
    let document=DrawingSnapshot { layers:vec![path].into(),..Default::default() };
    let mut session=admitted_session("selectDirect","share-seed");
    session.window_config.viewport.zoom=1.0;
    assert_eq!(session.shared_gesture(),DrawingSharedGesture::default());
    prepare_drag(&mut session,&document,[5.0,5.0]);
    session.sample([8.0,9.0],false,false).unwrap();
    assert_eq!(session.shared_gesture(),DrawingSharedGesture { transform:vec![1.0,0.0,0.0,1.0,3.0,4.0], ..Default::default() });
    session.cancel();
    assert_eq!(session.shared_gesture(),DrawingSharedGesture::default());
}

#[test]
fn a_finger_presses_with_the_wider_radius_of_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/👆️pointer-type.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut session=admitted_session("selectDirect","touch-seed");
        session.touch=row["pointer"]=="touch";
        assert_eq!(session.pick_pixels(),row["radius"].as_f64().unwrap(),"{}",row["name"]);
    }
}

#[test]
fn the_group_box_and_the_placement_match_the_shared_geometry_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👥️concurrent-edits/📐️geometry.json")).unwrap();
    let matrix=|value:&serde_json::Value|<[f64;6]>::try_from(serde_json::from_value::<Vec<f64>>(value.clone()).unwrap()).unwrap();
    let close=|actual:&[f64],expected:&[f64],name:&serde_json::Value|for (a,b) in actual.iter().zip(expected) { assert!((a-b).abs()<1e-9,"{name}: {a} {b}"); };
    for case in fixture["boxes"].as_array().unwrap() {
        let points:Vec<[f64;2]>=serde_json::from_value(case["points"].clone()).unwrap();
        let expected:Vec<[f64;2]>=serde_json::from_value(case["corners"].clone()).unwrap();
        close(&transformed_box(points,matrix(&case["matrix"])).unwrap().concat(),&expected.concat(),&case["name"]);
    }
    for case in fixture["placements"].as_array().unwrap() {
        let inverse=semio_s_artifact_draw_drawing_geometry::inverse(matrix(&case["group"])).unwrap();
        close(&semio_s_artifact_draw_drawing_geometry::multiply(inverse,matrix(&case["layer"])),&matrix(&case["local"]),&case["name"]);
    }
}

/// ✋️ Space carries a running shape drag: its start travels with the pointer, and resizing goes on once Space is up.
#[test]
fn space_moves_the_shape_being_drawn_and_releasing_it_resizes_again() {
    let mut session = admitted_session("shapeRect","");
    session.press(DrawingPointer { ctrl: true, ..pointer("shapeRect",[0.0,0.0]) }).unwrap();
    session.sample([40.0,30.0],false,false).unwrap();
    session.translating = true;
    session.sample([50.0,50.0],false,false).unwrap();
    assert_eq!((session.tool.context().start,session.tool.context().cursor),([10.0,20.0],[50.0,50.0]));
    session.translating = false;
    session.sample([70.0,60.0],false,false).unwrap();
    assert_eq!((session.tool.context().start,session.tool.context().cursor),([10.0,20.0],[70.0,60.0]));
}

/// 📏️ A constrained layer move keeps the axis it travelled further along, and follows Shift as it is pressed and released.
#[test]
fn shift_locks_a_move_to_its_longer_axis() {
    for (cursor, constrained, expected) in [([30.0,8.0],true,[30.0,0.0]), ([8.0,-30.0],true,[0.0,-30.0]), ([30.0,8.0],false,[30.0,8.0])] {
        assert_eq!(held_delta([0.0,0.0],cursor,constrained),expected);
    }
}
