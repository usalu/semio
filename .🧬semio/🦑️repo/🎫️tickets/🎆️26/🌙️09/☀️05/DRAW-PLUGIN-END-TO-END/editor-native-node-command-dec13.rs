use semio_os_kernel::Viewport2d;
use semio_plugin::{AppOperationContext,ArtifactView,ConfigView,HistoryView,MountedOwnerPolicyV1,NoConfig};
use semio_s_artifact_draw_drawing_editor_tool::{CanvasPointerDown,DrawingPointQuery,DrawingSession,TracePointerJob,canvas_pointer_move,canvas_pointer_up,handle};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,PathSegment,create_drawing_path_layer,identity::DrawingIdentity,snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_mutations::{DrawingMutation,text::apply_drawing_mutation};
use semio_s_artifact_draw_drawing_scene::{draw_scene_funded_turn,draw_scene_funded_close,identity::SceneIdentity,preparation::{DocumentVectorJob,testkit::scene_wallet}};
use semio_s_artifact_draw_drawing_scene_mounted::{MountedSceneQuery,algorithms,limits,paint_limits};
use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedSceneCloseJob,ScenePaintJob};

fn main() {
    let values:Vec<f64>=std::env::args().skip(1).map(|item|item.parse().unwrap()).collect();
    let browser=!values.is_empty();
    let input=if browser { values } else { vec![200.0,200.0,121.0,121.0,131.0,126.0,141.0,131.0,141.0,131.0] };
    let [width,height,press_x,press_y,first_x,first_y,last_x,last_y,release_x,release_y]:[f64;10]=input.try_into().unwrap();
    let world=[press_x-width*0.5,press_y-height*0.5];
    let source=vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Cubic{ctrl1:[10.0,20.0],ctrl2:[30.0,20.0],to:[40.0,0.0]}];
    let mut layer=create_drawing_path_layer(DrawingIdentity::admit("curve".to_string().into()).unwrap(),"Curve",source.clone().into());
    let transform=&mut semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).transform;
    transform.scale_x=2.0;
    if browser {
        transform.x=-29.0;
        transform.y=-20.0;
    }
    let document=DrawingSnapshot{layers:vec![layer].into(),..Default::default()};
    let history=HistoryView::empty();
    let op=AppOperationContext{app_instance_id:7,parent_document_id:"draw-node-cmd".into(),operation_id:11,generation:13,canonical_base_revision:[17;32],retained:MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,authoring_seed:"draw-node-command".into()};
    let view=ArtifactView::with_operation(&document,&history,op);
    let config=NoConfig::default();
    let cfg=ConfigView{snapshot:&config,window:None};
    let mut wallet=scene_wallet();
    let mut vector=DocumentVectorJob::new(&document,limits(),algorithms()).unwrap();
    assert!((0..256).any(|_|draw_scene_funded_turn!(vector,4096,wallet).done));
    let(mut retire,plan)=vector.into_retirement();
    draw_scene_funded_close!(retire,wallet,4096);
    let mut paint=ScenePaintJob::new(plan.unwrap(),0.001,paint_limits());
    assert!((0..256).any(|_|draw_scene_funded_turn!(paint,4096,wallet).done));
    let(mut retire,scene)=paint.into_retirement();
    draw_scene_funded_close!(retire,wallet,4096);
    let scene=scene.unwrap();
    let query=MountedSceneQuery{scene:&scene,source:SceneIdentity{instance:710034,base:11,generation:1,revision:[1;32]},build:1};
    let mut receipt=None;
    for cancelled in [false,true] {
        let mut session=DrawingSession::new("editNodes","draw-node-command");
        session.window_config.viewport=Viewport2d{x:0.0,y:0.0,zoom:1.0};
        let click=CanvasPointerDown{x:press_x,y:press_y,width,height,..Default::default()};
        assert!(handle(&click,&view,&cfg,&mut session).unwrap().artifact_mutations.is_empty());
        let mut cursor=TracePointerJob::new_query(&document,world,6.0,false);
        cursor.node_editing=true;
        cursor.retain_selection_bounds(&["curve".into()]).unwrap();
        assert!((0..256).any(|_|cursor.advance(&document,&query)));
        assert!(cursor.failure.is_none() && !cursor.overflowed);
        let mut target=DrawingPointQuery::new("canvasPointerDown",cursor,false,"replace".into(),false);
        target.drag_start=Some(world);
        session.point_query=Some(target);
        assert!(session.prepare_grab(&document,&["curve".into()],&[]).unwrap());
        for [x,y] in [[first_x,first_y],[last_x,last_y]] {
            let movement=canvas_pointer_move::CanvasPointerMove{shift:false,alt:false,x,y,width,height,samples:vec![]};
            assert!(canvas_pointer_move::handle(&movement,&view,&cfg,&mut session).unwrap().artifact_mutations.is_empty());
        }
        assert!(session.tool.provisional().is_some());
        let release=canvas_pointer_up::CanvasPointerUp{shift:false,alt:false,ctrl:false,meta:false,x:release_x,y:release_y,width,height,cancelled};
        let emit=canvas_pointer_up::handle(&release,&view,&cfg,&mut session).unwrap();
        assert_eq!(emit.artifact_mutations.len(),usize::from(!cancelled));
        assert_eq!(emit.transaction.is_some(),!cancelled);
        assert!(session.tool.at_rest());
        if let [mutation]=emit.artifact_mutations.as_slice() {
            let DrawingMutation::DragPathPoints(delta)=mutation else {panic!("Wrong mutation")};
            assert_eq!((delta.dx,delta.dy),(20.0,10.0));
            assert_eq!(delta.targets.len(),1);
            let target=&delta.targets[0];
            assert!(target.layer_id.eq_str("curve"));
            assert_eq!((target.index,target.point),(1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control1));

            let mut changed=document.clone();
            apply_drawing_mutation(&mut changed,mutation).unwrap();
            let DrawingLayerNode::Path(changed)=&changed.layers[0] else {panic!("Missing path")};
            assert_eq!(changed.segments[1],PathSegment::Cubic{ctrl1:[20.0,30.0],ctrl2:[30.0,20.0],to:[40.0,0.0]});
            let PathSegment::Cubic{ctrl1:from,..}=source[1] else {unreachable!()};
            let PathSegment::Cubic{ctrl1:to,..}=changed.segments[1] else {unreachable!()};
            receipt=Some((target.index,[delta.dx,delta.dy],from,to));

        }
    }
    let mut retire=PreparedSceneCloseJob::new(scene);
    draw_scene_funded_close!(retire,wallet,4096);
    assert!(retire.terminal_is_empty());
    let (index,world,from,to)=receipt.unwrap();
    println!(r#"{{"id":"curve","target":{{"index":{index},"point":"control1"}},"world":{world:?},"from":{from:?},"to":{to:?},"committed":1,"cancelled":0}}"#);
}
