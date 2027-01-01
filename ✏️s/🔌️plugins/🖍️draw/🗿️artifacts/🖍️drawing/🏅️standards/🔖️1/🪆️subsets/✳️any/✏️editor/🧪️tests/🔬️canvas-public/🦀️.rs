//! 🧪️ Canvas gestures exercised through the public session interface.
use super::*;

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
