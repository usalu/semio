//! 🎛️ Drawing editor unit laws over selection edits: group and layer drag, created layers, initial framing, text edits, select all, transform handles and node drag.

#[path="../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod scene_funding;
use super::*;
use semio_s_artifact_draw_drawing_editor_interaction as interaction;

#[semio_framework_async_macros::async_test]
async fn selected_group_and_layer_drag_preserves_selection_and_one_history_edit() {
    for cancelled in [true,false] {
        let (mut app,mut meta)=inline_selection_app().await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id=Some("selectDirect".into());
        let mut child=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Child")).to_string().into()).expect("nonempty authored identity"), "Child");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).id="child".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[1.0,0.0,0.0,1.0]});
        let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group")).to_string().into()).expect("nonempty authored identity"), "Group");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).id="group".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).transform.scale_x=2.0;
        if let DrawingLayerNode::Group(body)=&mut group { body.children.push(child); }
        let mut other=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Other")).to_string().into()).expect("nonempty authored identity"), "Other");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut other).id="other".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut other).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[0.0,0.0,1.0,1.0]});
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut other).transform.x=400.0;
        let before=DrawingSnapshot { id:"selection-drag".into(),layers:vec![group,other].into(),..Default::default() };
        load_drawing_fixture(&mut app,&before).await;
        settled(&mut app,DrawingCommand::SetCamera(set_camera::SetCamera { camera:store::Viewport2d { x:0.0,y:0.0,zoom:1.0 } }),&meta).await;
        let ids=vec!["group".to_string(),"child".to_string(),"other".to_string()];
        let targets=serde_json::to_string(&ids.iter().map(|id|serde_json::json!({"granularity":DRAWING_INTERACTION_GRANULARITY,"id":id})).collect::<Vec<_>>()).unwrap();
        let admission=semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"domainId":DRAWING_INTERACTION_DOMAIN,"targets":targets,"merge":"replace","method":"pick"}))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
        let selected=selected_strokes(&app).await;
        assert_eq!(selected.len(),3);
        settled(&mut app,DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x:420.0,y:320.0,width:800.0,height:600.0,..Default::default() }),&meta).await;
        assert_eq!(selected_strokes(&app).await,selected);
        settled(&mut app,DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x:450.0,y:340.0,width:800.0,height:600.0,samples:vec![] }),&meta).await;
        assert_eq!(app.snapshot().unwrap(),before);
        let scene=canvas_scene(rendered_drawing_canvas(&mut app,None,meta.view_state.as_ref().unwrap()).await.unwrap());
        let records:Vec<serde_json::Value>=serde_json::from_str(&scene.folded_layers_json()).unwrap();
        for (id,x,scale) in [("child",30.0,2.0),("other",430.0,1.0)] {
            let node=records.iter().find(|node|node["id"]==id).unwrap();
            assert_eq!(node["transform"][0].as_f64(),Some(scale),"interior drag preserves scale");
            assert!((node["transform"][4].as_f64().unwrap()-x).abs()<1e-10);
            assert!((node["transform"][5].as_f64().unwrap()-20.0).abs()<1e-10);
        }
        let (_,receipt)=settled(&mut app,DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x:450.0,y:340.0,width:800.0,height:600.0,shift:false,ctrl:false,meta:false,cancelled }),&meta).await;
        if cancelled {
            assert_eq!(app.snapshot().unwrap(),before);
            assert!(app.history_snapshot().await.expect("history").upserts.iter().all(|row|row.transaction.is_none()),"a cancelled drag leaves zero trace");
        } else {
            assert_one_artifact_publication(&receipt);
            let rows=app.history_snapshot().await.expect("history").upserts.into_iter().filter(|row|row.transaction.is_some()).collect::<Vec<_>>();
            assert_eq!(rows.len(),1,"one drag is one transaction row: {rows:?}");
            let transaction=rows[0].transaction.as_ref().unwrap();
            assert!(transaction.id.starts_with("tx-") && transaction.tool=="s.draw.drawing@1/*#editor#selectDirect","{transaction:?}");
            assert!(rows[0].op_lines.len()==1 && rows[0].op_lines[0].starts_with("drag-layers"),"one relative drag leaf: {:?}",rows[0].op_lines);
            assert_eq!(rows[0].label.resolve(semio_ui_locale::Terminology::Native,semio_ui_locale::Locale::En),"Drag 2 layers by (30, 20)");
            assert_eq!(rows[0].label.resolve(semio_ui_locale::Terminology::Native,semio_ui_locale::Locale::De),"2 Ebenen um (30; 20) ziehen");
            let after=app.snapshot().unwrap();
            assert!((semio_s_artifact_draw_drawing_model::layer_base(&after.layers[0]).transform.x-30.0).abs()<1e-10);
            assert!((semio_s_artifact_draw_drawing_model::layer_base(&after.layers[1]).transform.x-430.0).abs()<1e-10);
            assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(semio_s_artifact_draw_drawing_model::find_drawing_layer(&after,"child").unwrap()).transform.x,0.0);
            artifact_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
            assert_eq!(app.snapshot().unwrap(),before);
            artifact_laws::settle_history_verb(&mut app.0, "redo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
            assert_eq!(app.snapshot().unwrap(),after);
        }
        assert_eq!(selected_strokes(&app).await,selected);
    }
}

#[semio_framework_async_macros::async_test]
async fn created_layers_are_painted_and_selected_for_immediate_editing() {
    let (mut app,meta)=inline_selection_app().await;
    for kind in ["shape:rect","shape:ellipse","shape:line","shape:polygon","text"] {
        settled(&mut app,DrawingCommand::AddLayer(add_layer::AddLayer {kind:kind.into()}),&meta).await;
        let snapshot=app.snapshot().unwrap();
        let layer=snapshot.layers.last().unwrap();
        let base=semio_s_artifact_draw_drawing_model::layer_base(layer);
        assert_eq!(selected_strokes(&app).await,vec![base.id.clone()]);
        let scene=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&snapshot);
        let node=scene.iter().find(|node|node.id==base.id).unwrap();
        assert!(node.fill.is_some() || node.stroke.as_ref().is_some_and(|stroke|stroke.width>0.0));
    }
}

#[test]
fn drawing_canvas_initial_framing_uses_world_bounds_and_respects_restored_navigation() {
    let layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Off origin")).to_string().into()).expect("nonempty authored identity"), "Off origin",vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to: [-20.0,-30.0] },semio_s_artifact_draw_drawing_model::PathSegment::Line { to: [80.0,70.0] }].into());
    let mut document = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot { layers: vec![layer].into(),artboard: None,..Default::default() };
    let mut config = canvas_window::config::DrawingCanvasWindowConfig::default();
    let preview = DrawingGesturePreview::default();
    let mut producer=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&document,geometry_session::limits(),geometry_session::algorithms()).unwrap();let mut scene_wallet=scene_test_work();
    while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(producer,4096,scene_wallet).done{}
    let plan=producer.result().unwrap();
    let(mut vector_close,unused)=producer.into_retirement();assert!(unused.is_none());semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(vector_close,scene_wallet,1);
    let mut paint=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan,0.001,geometry_session::paint_limits());
    while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(paint,4096,scene_wallet).done{}
    let(mut close,prepared)=paint.into_retirement();
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);
    let plan=prepared.unwrap();
    let view=semio_plugin::ViewModel::new(semio_plugin::Locale::En,semio_plugin::Terminology::Native);
    let scene = canvas_scene_of_tree(semio_plugin::built_to_component_tree(canvas_window::render::<geometry_session::LaneSegment>(Some(&plan),1,&document,&config,&preview,DRAWING_DEFAULT_UTILITY,&[],&[],&[],None,None,&view).unwrap()));
    assert_eq!(scene.framing.as_ref().unwrap().bounds,[-20.0,-30.0,80.0,70.0]);
    document.artboard = Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 1024.0,height: 1024.0 });
    let scene = canvas_scene_of_tree(semio_plugin::built_to_component_tree(canvas_window::render::<geometry_session::LaneSegment>(Some(&plan),1,&document,&config,&preview,DRAWING_DEFAULT_UTILITY,&[],&[],&[],None,None,&view).unwrap()));
    assert_eq!(scene.framing.as_ref().unwrap().bounds,[-20.0,-30.0,1024.0,1024.0]);
    config.framed = true;
    config.viewport = store::Viewport2d { x: 777.0,y: -333.0,zoom: 2.0 };
    let scene = canvas_scene_of_tree(semio_plugin::built_to_component_tree(canvas_window::render::<geometry_session::LaneSegment>(Some(&plan),1,&document,&config,&preview,DRAWING_DEFAULT_UTILITY,&[],&[],&[],None,None,&view).unwrap()));
    assert!(scene.framing.is_none());
    assert_eq!((scene.camera_x,scene.camera_y,scene.zoom),(777.0,-333.0,2.0));
    let mut close=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(plan);
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(close,scene_wallet,4096);
}

#[semio_framework_async_macros::async_test]
async fn text_content_and_size_each_undo_as_one_selection_edit() {
    for (field, value) in [("textContent", "Grüße 🌍\n123"), ("textSize", "36")] {
        let mut app = drawing_app().await;
        let mut first = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
        let mut second = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut first).id = "first".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut second).id = "second".into();
        let DrawingLayerNode::Text(text) = &mut second else { unreachable!() };
        text.content = "Different".into();
        text.size = 18.0;
        let before = DrawingSnapshot { id: "text-history".into(), layers: vec![first, second].into(), ..Default::default() };
        let mut after = before.clone();
        for layer in &mut after.layers {
            let DrawingLayerNode::Text(text) = layer else { unreachable!() };
            if field == "textContent" { text.content = value.into(); } else { text.size = 36.0; }
        }
        load_drawing_fixture(&mut app, &before).await;
        artifact_laws::assert_undo_redo_round_trip(&mut app.0, DrawingCommand::PatchLayers(patch_layers::PatchLayers { abort:None,index:None, layer_ids: vec!["first".into(), "second".into()], field: field.into(), value: value.into() }), |app| app.snapshot().unwrap(), before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn select_all_discovers_unvisited_layers_and_prunes_deleted_selection() {
    let (mut app, meta) = inline_selection_app().await;
    let first = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
    let second = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
    let ids = vec![layer_id(&first).to_string(), layer_id(&second).to_string()];
    let snapshot = DrawingSnapshot { id: "select-all-topology".into(), layers: vec![first, second].into(), ..Default::default() };
    load_drawing_fixture(&mut app, &snapshot).await;
    let admission=semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "selectAll", None, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("Select All admission");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("Select All publication");
    assert_eq!(selected_strokes(&app).await, ids);
    assert_eq!(app.snapshot().unwrap(), snapshot, "selection must not edit the drawing");
    settled(&mut app, DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: ids[0].clone() }), &meta).await;
    assert_eq!(selected_strokes(&app).await, vec![ids[1].clone()]);
    settled(&mut app, DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: ids[1].clone() }), &meta).await;
    assert!(selected_strokes(&app).await.is_empty());
    let admission=semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "selectAll", None, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("empty Select All admission");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("empty Select All publication");
    assert!(selected_strokes(&app).await.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn transform_handles_render_and_commit_once_through_the_registered_editor() {
    for handle in [4_usize,8_usize] {
        for (cancelled,shift,alt) in [(false,false,false),(true,false,false),(false,true,true),(true,true,true)] {
            let (mut app,mut meta)=inline_selection_app().await;
            std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id=Some("selectDirect".into());
            let mut child=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Transform target")).to_string().into()).expect("nonempty authored identity"), "Transform target");
            semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).id="child".into();
            let mut parent=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Affine parent")).to_string().into()).expect("nonempty authored identity"), "Affine parent");
            semio_s_artifact_draw_drawing_model::layer_base_mut(&mut parent).transform=semio_s_artifact_draw_drawing_model::DrawingTransform {x:20.0,y:30.0,scale_x:2.0,scale_y:3.0,rotation:0.3,shear:0.5};
            let DrawingLayerNode::Group(group)=&mut parent else {unreachable!()};
            group.children.push(child);
            let before=DrawingSnapshot {id:"handle-gesture".into(),layers:vec![parent].into(),..Default::default()};
            load_drawing_fixture(&mut app,&before).await;
            settled(&mut app,DrawingCommand::SetCamera(set_camera::SetCamera {camera:store::Viewport2d {x:0.0,y:0.0,zoom:1.0}}),&meta).await;
            let targets=serde_json::to_string(&[serde_json::json!({"granularity":DRAWING_INTERACTION_GRANULARITY,"id":"child"})]).unwrap();
            let admission=semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"domainId":DRAWING_INTERACTION_DOMAIN,"targets":targets,"merge":"replace","method":"pick"}))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
            semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
            let scene=canvas_scene(rendered_drawing_canvas(&mut app,None,meta.view_state.as_ref().unwrap()).await.unwrap());
            let records:Vec<serde_json::Value>=serde_json::from_str(&scene.folded_layers_json()).unwrap();
            assert_eq!(records.iter().filter(|row|row["id"].as_str().is_some_and(|id|id.starts_with("overlay:transform-handle:"))).count(),9);
            let mut producer=semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob::new(&before,semio_s_artifact_draw_drawing_scene_mounted::limits(),semio_s_artifact_draw_drawing_scene_mounted::algorithms()).unwrap();let mut scene_wallet=scene_test_work();
            while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(producer,4096,scene_wallet).done{}let(mut cleanup,plan)=producer.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,scene_wallet,4096);
            let mut producer=semio_s_artifact_draw_drawing_scene_paint::scene::ScenePaintJob::new(plan.unwrap(),0.001,semio_s_artifact_draw_drawing_scene_paint::scene::PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000});
            while !semio_s_artifact_draw_drawing_scene::draw_scene_funded_turn!(producer,4096,scene_wallet).done{}let(mut cleanup,prepared)=producer.into_retirement();semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,scene_wallet,4096);let prepared=prepared.unwrap();
            let [x,y,r,b]=semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(&prepared,&["child".into()]).unwrap().unwrap();let bounds=[x,y,r-x,b-y];
            let mut cleanup=semio_s_artifact_draw_drawing_scene_paint::scene::PreparedSceneCloseJob::new(prepared);semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(cleanup,scene_wallet,4096);
            let start=semio_s_artifact_draw_drawing_geometry::handles::handle_points(bounds,1.0)[handle];
            let center=[bounds[0]+bounds[2]*0.5,bounds[1]+bounds[3]*0.5];
            let end=if handle==8 {[center[0]-(start[1]-center[1]),center[1]+start[0]-center[0]]} else {[start[0]+30.0,start[1]+20.0]};
            let expected=semio_s_artifact_draw_drawing_geometry::handles::handle_matrix(handle,bounds,start,end,shift,alt).unwrap();
            settled(&mut app,DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,x:start[0]+400.0,y:start[1]+300.0,width:800.0,height:600.0,..Default::default()}),&meta).await;
            settled(&mut app,DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false,shift:!shift,alt:!alt,x:end[0]+400.0,y:end[1]+300.0,width:800.0,height:600.0,samples:vec![]}),&meta).await;
            let (_,moved)=settled(&mut app,DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift, alt, x:end[0]+400.0,y:end[1]+300.0,width:800.0,height:600.0,samples:vec![]}),&meta).await;
            assert!(!moved.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
            assert_eq!(app.snapshot().unwrap(),before);
            let (_,released)=settled(&mut app,DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt, x:end[0]+400.0,y:end[1]+300.0,width:800.0,height:600.0,shift,ctrl:false,meta:false,cancelled}),&meta).await;
            if cancelled {assert_eq!(app.snapshot().unwrap(),before);} else {
                assert_one_artifact_publication(&released);
                let after=app.snapshot().unwrap();
                let original=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&before)[0].transform;
                let actual=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&after)[0].transform;
                let wanted=semio_s_artifact_draw_drawing_geometry::multiply(expected,original);
                for index in 0..6 {assert!((actual[index]-wanted[index]).abs()<1e-9);}
                artifact_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
                assert_eq!(app.snapshot().unwrap(),before);
                artifact_laws::settle_history_verb(&mut app.0, "redo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
                assert_eq!(app.snapshot().unwrap(),after);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn node_drag_previews_without_mutation_and_commits_one_undoable_edit() {
    for cancelled in [true,false] {
        let (mut app,mut meta)=inline_selection_app().await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id=Some("editNodes".into());
        let source=vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[0.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Cubic {ctrl1:[10.0,20.0],ctrl2:[30.0,20.0],to:[40.0,0.0]}];
        let mut path=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Curve")).to_string().into()).expect("nonempty authored identity"), "Curve",source.clone().into());
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="curve".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).transform.scale_x=2.0;
        let before=DrawingSnapshot {id:"node-drag".into(),layers:vec![path].into(),..Default::default()};
        load_drawing_fixture(&mut app,&before).await;
        settled(&mut app,DrawingCommand::SetCamera(set_camera::SetCamera {camera:store::Viewport2d {x:0.0,y:0.0,zoom:1.0}}),&meta).await;
        let targets=serde_json::to_string(&vec![serde_json::json!({"granularity":DRAWING_INTERACTION_GRANULARITY,"id":"curve"})]).unwrap();
        let admission=semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"domainId":DRAWING_INTERACTION_DOMAIN,"targets":targets,"merge":"replace","method":"pick"}))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
        artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
        settled(&mut app,DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,x:421.0,y:321.0,width:800.0,height:600.0,..Default::default()}),&meta).await;
        let selected=app.interaction_state().await.selection[DRAWING_POINT_DOMAIN].ids.clone();
        assert_eq!(selected.len(),1);
        let selected_point=interaction::points::parse_point_id(&selected[0]).unwrap();
        assert_eq!((selected_point.layer_id,selected_point.index,selected_point.point),("curve",1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control1));
        assert_eq!(selected_point.geometry,interaction::points::geometry_id(&source).unwrap());
        settled(&mut app,DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false,x:441.0,y:331.0,width:800.0,height:600.0,shift:false,alt:false,samples:vec![]}),&meta).await;
        assert_eq!(app.snapshot().unwrap(),before);
        let scene=canvas_scene(rendered_drawing_canvas(&mut app,None,meta.view_state.as_ref().unwrap()).await.unwrap());
        let records:Vec<serde_json::Value>=serde_json::from_str(&scene.folded_layers_json()).unwrap();
        let node=records.iter().find(|node|node["id"]=="curve").unwrap();
        assert_eq!(node["segments"][1]["ctrl1"],serde_json::json!([20.0,30.0]));
        assert!(records.iter().any(|node|node["id"].as_str().is_some_and(|id|id.starts_with("overlay:node:"))));
        assert!(records.iter().any(|node|node["id"]=="overlay:node:curve:selected-controls" && node["segments"].as_array().is_some_and(|segments|!segments.is_empty())));
        let (_,receipt)=settled(&mut app,DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None,x:441.0,y:331.0,width:800.0,height:600.0,shift:false,alt:false,ctrl:false,meta:false,cancelled}),&meta).await;
        if cancelled {assert_eq!(app.snapshot().unwrap(),before);assert_eq!(app.interaction_state().await.selection[DRAWING_POINT_DOMAIN].ids,selected);} else {
            assert_one_artifact_publication(&receipt);
            let after=app.snapshot().unwrap();
            let DrawingLayerNode::Path(path)=&after.layers[0] else {panic!("Expected path")};
            let rebound=app.interaction_state().await.selection[DRAWING_POINT_DOMAIN].ids.clone();
            assert_eq!(rebound.len(),1);
            assert_ne!(rebound,selected);
            assert_eq!(interaction::points::parse_point_id(&rebound[0]).unwrap().geometry,interaction::points::geometry_id(&path.segments).unwrap());
            assert_eq!(path.segments[1],semio_s_artifact_draw_drawing_model::PathSegment::Cubic {ctrl1:[20.0,30.0],ctrl2:[30.0,20.0],to:[40.0,0.0]});
            artifact_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;assert_eq!(app.snapshot().unwrap(),before);
            artifact_laws::settle_history_verb(&mut app.0, "redo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;assert_eq!(app.snapshot().unwrap(),after);
        }
        assert_eq!(selected_strokes(&app).await,vec!["curve".to_string()]);
    }
}

fn scene_test_work()->scene_funding::Wallet{let v:serde_json::Value=serde_json::from_str(include_str!("../../../../🧬️schema/🎬️scene/🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();let v=&v["stock"];scene_funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant{maximum_items:v["items"].as_u64().unwrap()as usize,maximum_copy_bytes:v["copy"].as_u64().unwrap()as usize,maximum_capacity_bytes:v["capacity"].as_u64().unwrap()as usize,maximum_release_bytes:v["release"].as_u64().unwrap()as usize,maximum_depth:v["depth"].as_u64().unwrap()as usize},2_000_000)}

/// 🧱️ A filled rectangle with the id `id` at `x`.
fn block(id: &str, x: f64) -> DrawingLayerNode {
    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"), id);
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id = id.into();
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] });
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).transform.x = x;
    layer
}

fn group_of(id: &str, children: Vec<DrawingLayerNode>) -> DrawingLayerNode {
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"), id);
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut group).id = id.into();
    if let DrawingLayerNode::Group(body) = &mut group { body.children = children.into_iter().collect(); }
    group
}

#[semio_framework_async_macros::async_test]
async fn grouping_selects_the_group_and_ungrouping_its_former_children() {
    let (mut app, meta) = selecting_app(vec![block("left", 0.0), block("right", 200.0)]).await;
    let command = |operation: &str, ids: &[&str]| DrawingCommand::EditSelection(edit_selection::EditSelection { operation: operation.into(), ids: ids.iter().map(|id| (*id).into()).collect(), value: String::new() });
    settled(&mut app, command("group", &["left", "right"]), &meta).await;
    let snapshot = app.snapshot().unwrap();
    let group = semio_s_artifact_draw_drawing_model::layer_base(snapshot.layers.first().unwrap()).id.to_string_owner();
    assert_eq!(selected_strokes(&app).await, [group]);
    settled(&mut app, command("ungroup", &[]), &meta).await;
    assert_eq!(selected_strokes(&app).await, ["left", "right"]);
}

/// 🎯️ Law: a command that makes a group, mask, boolean or outline selects what it made, and its opposite selects the parts.
#[semio_framework_async_macros::async_test]
async fn a_command_that_makes_or_takes_apart_selects_the_result() {
    let edit = |operation: &str, ids: &[&str]| DrawingCommand::EditSelection(edit_selection::EditSelection { operation: operation.into(), ids: ids.iter().map(|id| (*id).into()).collect(), value: String::new() });
    let layer_ids = |app: &DrawingAppFixture| app.snapshot().unwrap().layers.iter().map(|layer| semio_s_artifact_draw_drawing_model::layer_base(layer).id.to_string_owner()).collect::<Vec<_>>();
    let union = DrawingCommand::CombineBoolean(semio_s_artifact_draw_drawing_editor_commands::combine_boolean::CombineBoolean { operation: "union".into(), ids: Vec::new() });
    let flatten = DrawingCommand::FlattenBoolean(semio_s_artifact_draw_drawing_editor_commands::flatten_boolean::FlattenBoolean { ids: Vec::new() });
    let (mut app, meta) = selecting_app(vec![block("left", 0.0), block("right", 200.0)]).await;
    for (step, command, parts) in [
        ("make a mask of two shapes", edit("makeClippingMask", &["left", "right"]), false),
        ("release it", edit("releaseClippingMask", &[]), false),
        ("make a mask of the group", edit("makeClippingMask", &[]), false),
        ("release it again", edit("releaseClippingMask", &[]), false),
        ("ungroup", edit("ungroup", &[]), true),
        ("group", edit("group", &[]), false),
        ("ungroup again", edit("ungroup", &[]), true),
        ("union", union, false),
        ("flatten the boolean", flatten, false),
        ("release the compound path", edit("releaseCompound", &[]), true),
        ("combine the paths", edit("combinePaths", &[]), false),
    ] {
        settled(&mut app, command, &meta).await;
        let (mut selected, mut layers) = (selected_strokes(&app).await, layer_ids(&app));
        selected.sort();
        layers.sort();
        assert_eq!(selected, layers, "{step}: everything on the board is what was made");
        assert_eq!(layers.len(), if parts { 2 } else { 1 }, "{step}");
    }

    let (mut app, meta) = selecting_app(vec![group_of("g", vec![block("inner", 0.0)]), block("other", 200.0)]).await;
    for operation in ["makeClippingMask", "releaseClippingMask"] {
        settled(&mut app, edit(operation, &["g"]), &meta).await;
        assert_eq!(selected_strokes(&app).await, ["g"], "{operation} from the menu of a layer that was not selected");
    }

    for filled in [false, true] {
        let mut stroked = block("stroked", 0.0);
        let attributes = &mut semio_s_artifact_draw_drawing_model::layer_base_mut(&mut stroked).attributes;
        attributes.stroke = Some(semio_s_artifact_draw_drawing_model::StrokeStyle { color: [0.0, 0.0, 0.0, 1.0], width: 2.0, cap: semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Butt, join: semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Miter, dash: None, paint: None, miter_limit: None, dash_offset: None, align: None, start_arrow: None, end_arrow: None });
        if !filled {
            attributes.fill = None;
        }
        let (mut app, meta) = selecting_app(vec![stroked]).await;
        let outline = DrawingCommand::OutlineStroke(semio_s_artifact_draw_drawing_editor_commands::outline_stroke::OutlineStroke { ids: vec!["stroked".into()] });
        settled(&mut app, outline, &meta).await;
        let made = layer_ids(&app).pop().expect("the outline");
        assert_eq!(selected_strokes(&app).await, [made], "filled={filled}: the outline is selected");
    }
}

async fn selecting_app(layers: Vec<DrawingLayerNode>) -> (DrawingAppFixture, semio_plugin::ActionMeta) {
    let (mut app, mut meta) = inline_selection_app().await;
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
    load_drawing_fixture(&mut app, &DrawingSnapshot { id: "click-rules".into(), layers: layers.into_iter().collect(), ..Default::default() }).await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    (app, meta)
}

async fn click(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, shift: bool, ctrl: bool) -> Vec<String> {
    settled(app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 405.0, y: 305.0, width: 800.0, height: 600.0, shift, ctrl, ..Default::default() }), meta).await;
    settled(app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 405.0, y: 305.0, width: 800.0, height: 600.0, shift, ctrl, meta: false, cancelled: false }), meta).await;
    selected_strokes(app).await
}

/// 🪆️ A click takes the top-level group, Ctrl/Cmd reaches the leaf, a double-click enters one level and Escape leaves it.
#[semio_framework_async_macros::async_test]
async fn click_double_click_and_escape_walk_the_group_depth() {
    let (mut app, meta) = selecting_app(vec![group_of("outer", vec![group_of("inner", vec![block("leaf", 0.0)])])]).await;
    assert_eq!(click(&mut app, &meta, false, false).await, ["outer"]);
    for expected in ["inner", "leaf"] {
        settled(&mut app, DrawingCommand::CanvasDoubleClick(canvas_double_click::CanvasDoubleClick { x: 405.0, y: 305.0, width: 800.0, height: 600.0 }), &meta).await;
        assert_eq!(selected_strokes(&app).await, [expected]);
    }
    for expected in [vec!["inner"], vec!["outer"], vec![]] {
        settled(&mut app, DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {}), &meta).await;
        assert_eq!(selected_strokes(&app).await, expected);
    }
    assert_eq!(click(&mut app, &meta, false, true).await, ["leaf"]);
}

/// ➕️ Shift adds and removes; Ctrl/Cmd without Shift replaces instead of subtracting.
#[semio_framework_async_macros::async_test]
async fn shift_click_toggles_and_ctrl_click_replaces() {
    let (mut app, meta) = selecting_app(vec![block("near", 0.0), block("far", 200.0)]).await;
    assert_eq!(click(&mut app, &meta, false, false).await, ["near"]);
    assert_eq!(click(&mut app, &meta, true, false).await, Vec::<String>::new());
    assert_eq!(click(&mut app, &meta, true, false).await, ["near"]);
    assert_eq!(click(&mut app, &meta, false, true).await, ["near"]);
}

/// ⌨️ Tab and Shift+Tab step through the siblings, topmost first, and edit nothing.
#[semio_framework_async_macros::async_test]
async fn tab_steps_through_siblings_without_editing() {
    let (mut app, meta) = selecting_app(vec![block("bottom", 200.0), block("middle", 0.0), block("top", 400.0)]).await;
    let before = app.snapshot().unwrap();
    assert_eq!(click(&mut app, &meta, false, false).await, ["middle"]);
    settled(&mut app, DrawingCommand::GestureNext(gesture_next::GestureNext {}), &meta).await;
    assert_eq!(selected_strokes(&app).await, ["bottom"]);
    for expected in ["middle", "top"] {
        settled(&mut app, DrawingCommand::GesturePrevious(gesture_previous::GesturePrevious {}), &meta).await;
        assert_eq!(selected_strokes(&app).await, [expected]);
    }
    assert_eq!(app.snapshot().unwrap(), before);
}

/// ⌨️ A hidden or locked parent cannot trap Tab on its inaccessible children.
#[semio_framework_async_macros::async_test]
async fn tab_leaves_a_parent_hidden_or_locked_after_child_selection() {
    for locked in [true,false] {
        let (mut app,meta)=selecting_app(vec![block("bottom",200.0),group_of("group",vec![block("a",0.0),block("b",50.0)]),block("top",400.0)]).await;
        assert_eq!(click(&mut app,&meta,false,true).await,["a"]);
        let command=if locked {DrawingCommand::ToggleLayerLocked(semio_s_artifact_draw_drawing_editor_commands::toggle_layer_locked::ToggleLayerLocked {ids:vec!["group".into()]})}
            else {DrawingCommand::ToggleLayerVisible(semio_s_artifact_draw_drawing_editor_commands::toggle_layer_visible::ToggleLayerVisible {ids:vec!["group".into()]})};
        settled(&mut app,command,&meta).await;
        let before=app.snapshot().unwrap();
        settled(&mut app,DrawingCommand::GestureNext(gesture_next::GestureNext {}),&meta).await;
        assert_eq!(selected_strokes(&app).await,["top"]);
        assert_eq!(app.snapshot().unwrap(),before);
    }
}

/// 📋️ Both duplicate entry points select the admitted copy and keep one undo boundary.
#[semio_framework_async_macros::async_test]
async fn duplicate_selects_the_copy_and_undo_redo_restores_the_document() {
    for layer_command in [false,true] {
        let (mut app,meta)=selecting_app(vec![block("source",0.0)]).await;
        assert_eq!(click(&mut app,&meta,false,false).await,["source"]);
        let before=app.snapshot().unwrap();
        let command=if layer_command {DrawingCommand::DuplicateLayer(semio_s_artifact_draw_drawing_editor_commands::duplicate_layer::DuplicateLayer {layer_id:"source".into()})}
            else {DrawingCommand::EditSelection(edit_selection::EditSelection {operation:"duplicate".into(),ids:Vec::new(),value:String::new()})};
        settled(&mut app,command,&meta).await;
        let after=app.snapshot().unwrap();assert_eq!(after.layers.len(),2);
        let copy=after.layers.iter().map(|layer|semio_s_artifact_draw_drawing_model::layer_base(layer).id.to_string_owner()).find(|id|id!="source").unwrap();
        assert_eq!(selected_strokes(&app).await,[copy]);
        artifact_laws::settle_history_verb(&mut app.0,"undo",meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await;
        assert_eq!(app.snapshot().unwrap(),before);
        artifact_laws::settle_history_verb(&mut app.0,"redo",meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await;
        assert_eq!(app.snapshot().unwrap(),after);
    }
}

/// 🧵️ Duplicating separate text and guide roots keeps the copied pair connected through undo and redo.
#[semio_framework_async_macros::async_test]
async fn duplicate_text_and_path_rebinds_the_copy_in_one_history_step() {
    let identity=|id:&str|semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).unwrap();
    let mut path=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity("guide"),"Guide",vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[0.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line {to:[20.0,0.0]}].into());
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="guide".into();
    let mut text=semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("text"),"Text");
    let DrawingLayerNode::Text(body)=&mut text else {unreachable!()};body.base.id="text".into();body.path=Some(semio_s_artifact_draw_drawing_model::text_path::DrawingTextPath {layer_id:"guide".into(),start_offset:2.0,..Default::default()});
    let (mut app,meta)=selecting_app(vec![path,text]).await;let before=app.snapshot().unwrap();
    settled(&mut app,DrawingCommand::EditSelection(edit_selection::EditSelection {operation:"duplicate".into(),ids:vec!["guide".into(),"text".into()],value:String::new()}),&meta).await;
    let after=app.snapshot().unwrap();assert_eq!(after.layers.len(),4);
    let copied_path=after.layers.iter().find_map(|node|match node {DrawingLayerNode::Path(path) if !path.base.id.eq_str("guide")=>Some(path.base.id.to_string_owner()),_=>None}).unwrap();
    let copied_text=after.layers.iter().find_map(|node|match node {DrawingLayerNode::Text(text) if !text.base.id.eq_str("text")=>Some(text),_=>None}).unwrap();
    assert!(copied_text.path.as_ref().unwrap().layer_id.eq_str(&copied_path));assert_eq!(copied_text.path.as_ref().unwrap().start_offset,2.0);
    artifact_laws::settle_history_verb(&mut app.0,"undo",meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await;assert_eq!(app.snapshot().unwrap(),before);
    artifact_laws::settle_history_verb(&mut app.0,"redo",meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await;assert_eq!(app.snapshot().unwrap(),after);
}

/// 👯️ Alt held on release leaves the original and places one selected copy, as one undo step.
#[semio_framework_async_macros::async_test]
async fn an_alt_drag_duplicates_in_one_history_edit() {
    let (mut app, meta) = selecting_app(vec![block("source", 0.0)]).await;
    let before = app.snapshot().unwrap();
    settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 405.0, y: 305.0, width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: true, x: 445.0, y: 335.0, width: 800.0, height: 600.0, samples: vec![] }), &meta).await;
    settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: true, x: 445.0, y: 335.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
    let after = app.snapshot().unwrap();
    assert_eq!(after.layers.len(), 2);
    let moved = after.layers.iter().map(|layer| { let base = semio_s_artifact_draw_drawing_model::layer_base(layer); [base.transform.x, base.transform.y] }).collect::<Vec<_>>();
    assert!(moved.contains(&[0.0, 0.0]) && moved.contains(&[40.0, 30.0]), "{moved:?}");
    let selected = selected_strokes(&app).await;
    assert!(selected.len() == 1 && selected[0] != "source", "{selected:?}");
    artifact_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().unwrap(), before);
}
