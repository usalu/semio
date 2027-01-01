//! 🧪️ The canvas tool — hit testing, lasso, drafts, drags and handle transforms as tool transactions — exercised as a child
//! module of the `canvas-pointer-down` command, whose projected bundle stays exactly its `🦀️.rs`.
#[path="../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod scene_funding;
#[path="../🔬️snapping/🦀️.rs"]
mod snapping_wiring;
use super::*;
#[path="🧪️common.rs"]
mod common;
use common::*;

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

fn advance_cached(job:&mut TracePointerJob,document:&DrawingSnapshot)->bool{
 let scene=prepared(document);let borrowed=MountedSceneQuery{scene:&scene,source:semio_s_artifact_draw_drawing_scene::identity::SceneIdentity{instance:710034,base:11,generation:1,revision:[1;32]},build:1};let done=job.advance(document,&borrowed);
 let(scene,mut scene_wallet)=scene.into_parts();let mut close=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(scene);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);done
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

/// 📏️ A constrained layer move keeps the axis it travelled further along, and follows Shift as it is pressed and released.
#[test]
fn shift_locks_a_move_to_its_longer_axis() {
    for (cursor, constrained, expected) in [([30.0,8.0],true,[30.0,0.0]), ([8.0,-30.0],true,[0.0,-30.0]), ([30.0,8.0],false,[30.0,8.0])] {
        assert_eq!(held_delta([0.0,0.0],cursor,constrained),expected);
    }
}

/// 🖌️ Stroke gradient drags keep live stroke geometry and refuse stale paint or placement.
#[test]
fn stroke_gradient_drag_preserves_live_stroke_and_checks_its_authority(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖌️stroke-gradient.json")).unwrap();
 let source:FillStyle=serde_json::from_value(fixture["source"].clone()).unwrap();
 let mut path=stroked_path("Gradient",vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[10.0,0.0]}]);
 layer_base_mut(&mut path).id="gradient".into();
 layer_base_mut(&mut path).attributes.stroke.as_mut().unwrap().paint=Some(source.clone());
 let document=DrawingSnapshot{layers:vec![path].into(),..Default::default()};
 let start:[f64;2]=serde_json::from_value(fixture["press"].clone()).unwrap();let cursor:[f64;2]=serde_json::from_value(fixture["cursor"].clone()).unwrap();
 let ids=vec!["gradient".to_string()];let paths=[TracePath::root(0).unwrap()];
 assert!(drawing_session::gradient_grab(&document,&ids,&paths,start,1.0,DrawingPaintSlot::Fill).is_none());
 assert!(matches!(drawing_session::gradient_grab(&document,&ids,&paths,start,1.0,DrawingPaintSlot::from_options(&["gradient-target:stroke".into()])),Some(DrawingGrab::Gradient{slot:DrawingPaintSlot::Stroke,..})));
 let grab=DrawingGrab::Gradient{layer_id:"gradient".into(),slot:DrawingPaintSlot::Stroke,path:vec![0],source:source.clone(),matrix:[1.0,0.0,0.0,1.0,0.0,0.0],part:GradientPart::End,tolerance:1.0};
 let mut live=document.clone();let stroke=layer_base_mut(live.layers.get_mut(0).unwrap()).attributes.stroke.as_mut().unwrap();
 stroke.width=fixture["concurrentWidth"].as_f64().unwrap();stroke.dash=Some(serde_json::from_value::<Vec<f64>>(fixture["concurrentDash"].clone()).unwrap().into());
 let mutation=drawing_gradient_leaf(&grab,&live,start,cursor).expect("matching live paint");
 let DrawingMutation::ReplaceLayerStroke(ref changed)=mutation else{panic!("stroke replacement expected")};
 let changed=changed.stroke.as_ref().unwrap();assert_eq!(changed.width,fixture["concurrentWidth"].as_f64().unwrap());
 assert_eq!(changed.dash.as_ref().unwrap().iter().copied().collect::<Vec<_>>(),serde_json::from_value::<Vec<f64>>(fixture["concurrentDash"].clone()).unwrap());
 let Some(FillStyle::LinearGradient{x2,y2,..})=&changed.paint else{panic!("gradient expected")};let expected:[f64;2]=serde_json::from_value(fixture["expectedEnd"].clone()).unwrap();assert_eq!([*x2,*y2],expected);
 let original_fill=layer_base(live.layers.get(0).unwrap()).attributes.fill.clone();let inverse=semio_s_artifact_draw_drawing_mutations::inverse_drawing_mutation(&live,&mutation).unwrap();let mut after=live.clone();semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();assert_eq!(layer_base(after.layers.get(0).unwrap()).attributes.fill,original_fill);for op in inverse{semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&op).unwrap();}assert_eq!(after,live);
 let mut fill_doc=live.clone();layer_base_mut(fill_doc.layers.get_mut(0).unwrap()).attributes.fill=Some(source.clone());
 let mut fill_grab=grab.clone();if let DrawingGrab::Gradient{slot,..}=&mut fill_grab{*slot=DrawingPaintSlot::Fill;}
 assert!(matches!(drawing_gradient_leaf(&fill_grab,&fill_doc,start,cursor),Some(DrawingMutation::ReplaceLayerFill(_))));
 let mut wrong_path=grab.clone();if let DrawingGrab::Gradient{path,..}=&mut wrong_path{path[0]=1;}assert!(drawing_gradient_leaf(&wrong_path,&live,start,cursor).is_none());
 let mut changed_paint=live.clone();layer_base_mut(changed_paint.layers.get_mut(0).unwrap()).attributes.stroke.as_mut().unwrap().paint=None;assert!(drawing_gradient_leaf(&grab,&changed_paint,start,cursor).is_none());
 let mut changed_transform=live.clone();layer_base_mut(changed_transform.layers.get_mut(0).unwrap()).transform.x=1.0;assert!(drawing_gradient_leaf(&grab,&changed_transform,start,cursor).is_none());
 let mut locked=live.clone();layer_base_mut(locked.layers.get_mut(0).unwrap()).locked=true;assert!(drawing_gradient_leaf(&grab,&locked,start,cursor).is_none());
 let mut session=admitted_session("selectDirect","");session.press(pointer("selectDirect",start)).unwrap();session.step(canvas_tool::Event::Grab(grab)).unwrap();
 session.step(canvas_tool::Event::PointerMove(DrawingPointerMove{world:cursor,threshold:0.1,constrained:false,centered:false,skewed:false,translating:false})).unwrap();
 assert!(matches!(session.preview().gradient,Some((_,DrawingPaintSlot::Stroke,_))));
 let emit=session.release("canvasPointerUp",pointer("selectDirect",cursor),base(&live)).unwrap().unwrap();
 assert_eq!(emit.artifact_mutations,vec![mutation]);assert!(session.tool.at_rest());
}
