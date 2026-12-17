use semio_os_kernel::Viewport2d;
use semio_plugin::{AppOperationContext,ArtifactView,ConfigView,HistoryView,MountedOwnerPolicyV1,NoConfig};
use semio_s_artifact_draw_drawing_editor_tool::{CanvasPointerDown,DrawingPointQuery,DrawingSession,TracePointerJob,canvas_pointer_move,canvas_pointer_up,handle};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,DrawingRect,FillStyle,create_drawing_shape_layer_rect,identity::DrawingIdentity,snapshot::DrawingSnapshot,layer_base,affine::drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_mutations::{DrawingMutation,text::apply_drawing_mutation};
use semio_s_artifact_draw_drawing_scene::{draw_scene_funded_turn,draw_scene_funded_close,identity::SceneIdentity,preparation::{DocumentVectorJob,testkit::scene_wallet}};
use semio_s_artifact_draw_drawing_scene_mounted::{MountedSceneQuery,algorithms,limits,paint_limits};
use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedSceneCloseJob,ScenePaintJob};
fn rect(id:&str,x:f64,color:[f64;4])->DrawingLayerNode{
 let mut layer=create_drawing_shape_layer_rect(DrawingIdentity::admit(id.to_string().into()).unwrap(),id);
 let DrawingLayerNode::Shape(shape)=&mut layer else{unreachable!()};
 shape.rect=Some(DrawingRect{x,y:10.0,width:20.0,height:20.0});
 shape.base.attributes.fill=Some(FillStyle::Solid{color});layer
}
fn main(){std::thread::Builder::new().stack_size(32<<20).spawn(run).unwrap().join().unwrap()}
fn run(){
 let raw:Vec<f64>=std::env::args().skip(1).map(|v|v.parse().unwrap()).collect();let points:Vec<[f64;3]>=if raw.is_empty(){vec![[20.0,20.0,0.0],[45.0,20.0,0.0],[50.0,20.0,0.0],[50.0,20.0,1.0],[20.0,20.0,0.0],[45.0,20.0,0.0],[50.0,20.0,0.0],[50.0,20.0,0.0]]}else{assert_eq!(raw.len(),24);raw.chunks_exact(3).map(|v|[v[0],v[1],v[2]]).collect()};
 let document=DrawingSnapshot{layers:vec![rect("lower",10.0,[1.0,0.0,0.0,1.0]),rect("upper",40.0,[0.0,0.0,1.0,1.0])].into(),..Default::default()};
 let original=document.clone();
 let history=HistoryView::empty();let op=AppOperationContext{app_instance_id:7,parent_document_id:"draw-overlap".into(),operation_id:11,generation:13,canonical_base_revision:[17;32],retained:MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,authoring_seed:"draw-overlap".into()};
 let view=ArtifactView::with_operation(&document,&history,op);let config=NoConfig::default();let cfg=ConfigView{snapshot:&config,window:None};let mut wallet=scene_wallet();
 let mut vector=DocumentVectorJob::new(&document,limits(),algorithms()).unwrap();assert!((0..256).any(|_|draw_scene_funded_turn!(vector,4096,wallet).done));let(mut retiring,plan)=vector.into_retirement();draw_scene_funded_close!(retiring,wallet,4096);
 let mut paint=ScenePaintJob::new(plan.unwrap(),0.001,paint_limits());assert!((0..256).any(|_|draw_scene_funded_turn!(paint,4096,wallet).done));let(mut retiring,scene)=paint.into_retirement();draw_scene_funded_close!(retiring,wallet,4096);let scene=scene.unwrap();
 let query=MountedSceneQuery{scene:&scene,source:SceneIdentity{instance:710034,base:11,generation:1,revision:[1;32]},build:1};
 let pick=|point:[f64;2]|{let mut cursor=TracePointerJob::new_query(&document,point,0.1,false);assert!((0..256).any(|_|cursor.advance(&document,&query)));assert!(cursor.failure.is_none()&&!cursor.overflowed);cursor.best.map(|hit|hit.layer_id)};
 assert_eq!(pick([20.0,20.0]).as_deref(),Some("lower"));assert_eq!(pick([45.0,15.0]).as_deref(),Some("upper"));
 let mut committed=None;
 for gesture in 0..2{let events=&points[gesture*4..gesture*4+4];let cancelled=events[3][2]==1.0;assert_eq!(cancelled,gesture==0);assert!(events[..3].iter().all(|v|v[2]==0.0));let start=[events[0][0],events[0][1]];
  let mut session=DrawingSession::new("selectDirect","draw-overlap");session.interaction.ids=vec!["lower".into()];session.window_config.viewport=Viewport2d{x:0.0,y:0.0,zoom:1.0};
  let down=CanvasPointerDown{x:start[0]+100.0,y:start[1]+100.0,width:200.0,height:200.0,..Default::default()};assert!(handle(&down,&view,&cfg,&mut session).unwrap().artifact_mutations.is_empty());
  let mut cursor=TracePointerJob::new_query(&document,start,0.1,false);cursor.retain_selection_bounds(&["lower".into()]).unwrap();assert!((0..256).any(|_|cursor.advance(&document,&query)));assert!(cursor.failure.is_none()&&!cursor.overflowed);assert_eq!(cursor.best.as_ref().map(|hit|hit.layer_id.as_str()),Some("lower"));
  let mut pending=DrawingPointQuery::new("canvasPointerDown",cursor,false,"replace".into(),false);pending.drag_start=Some(start);session.point_query=Some(pending);assert!((0..256).any(|_|session.prepare_grab(&document,&["lower".into()],&[]).unwrap()));let _published=session.point_query.take().unwrap();
  for (event,dx) in [(events[1],25.0),(events[2],30.0)]{let movement=canvas_pointer_move::CanvasPointerMove{shift:false,alt:false,x:event[0]+100.0,y:event[1]+100.0,width:200.0,height:200.0,samples:vec![]};let emit=canvas_pointer_move::handle(&movement,&view,&cfg,&mut session).unwrap();assert!(emit.artifact_mutations.is_empty());assert!(session.point_query.is_none());let preview=session.preview().transformation.expect("move preview");assert_eq!(preview.0,vec!["lower"]);assert_eq!(preview.1,[1.0,0.0,0.0,1.0,dx,0.0]);assert_eq!(document,original);if dx==25.0{assert_eq!(pick([37.0,15.0]),None)}}
  let release=canvas_pointer_up::CanvasPointerUp{shift:false,alt:false,ctrl:false,meta:false,x:events[3][0]+100.0,y:events[3][1]+100.0,width:200.0,height:200.0,cancelled};let emit=canvas_pointer_up::handle(&release,&view,&cfg,&mut session).unwrap();assert_eq!(emit.artifact_mutations.len(),usize::from(!cancelled));assert_eq!(emit.transaction.is_some(),!cancelled);assert!(session.tool.at_rest());assert_eq!(document,original);
  if let [mutation]=emit.artifact_mutations.as_slice(){let DrawingMutation::DragLayers(delta)=mutation else{panic!("wrong mutation")};assert_eq!((delta.dx,delta.dy),(30.0,0.0));assert_eq!(delta.targets.len(),1);assert!(delta.targets[0].eq_str("lower"));let mut changed=document.clone();apply_drawing_mutation(&mut changed,mutation).unwrap();assert!(layer_base(&changed.layers[0]).id.eq_str("lower"));assert!(layer_base(&changed.layers[1]).id.eq_str("upper"));assert_eq!(drawing_transform_to_matrix(&layer_base(&changed.layers[0]).transform),[1.0,0.0,0.0,1.0,30.0,0.0]);assert_eq!(drawing_transform_to_matrix(&layer_base(&changed.layers[1]).transform),[1.0,0.0,0.0,1.0,0.0,0.0]);committed=Some(changed)}
 }
 let changed=committed.unwrap();let mut vector=DocumentVectorJob::new(&changed,limits(),algorithms()).unwrap();assert!((0..256).any(|_|draw_scene_funded_turn!(vector,4096,wallet).done));let(mut retiring,plan)=vector.into_retirement();draw_scene_funded_close!(retiring,wallet,4096);let mut paint=ScenePaintJob::new(plan.unwrap(),0.001,paint_limits());assert!((0..256).any(|_|draw_scene_funded_turn!(paint,4096,wallet).done));let(mut retiring,changed_scene)=paint.into_retirement();draw_scene_funded_close!(retiring,wallet,4096);let changed_scene=changed_scene.unwrap();let after=MountedSceneQuery{scene:&changed_scene,source:SceneIdentity{instance:710034,base:12,generation:1,revision:[2;32]},build:2};let mut cursor=TracePointerJob::new_query(&changed,[45.0,15.0],0.1,false);assert!((0..256).any(|_|cursor.advance(&changed,&after)));assert!(cursor.failure.is_none()&&!cursor.overflowed);assert_eq!(cursor.best.as_ref().map(|hit|hit.layer_id.as_str()),Some("upper"));
 let mut retired=PreparedSceneCloseJob::new(changed_scene);draw_scene_funded_close!(retired,wallet,4096);assert!(retired.terminal_is_empty());let mut retired=PreparedSceneCloseJob::new(scene);draw_scene_funded_close!(retired,wallet,4096);assert!(retired.terminal_is_empty());
 println!(r#"{{"selected":"lower","upper":"upper","start":[20,20],"intermediate":[45,20],"end":[50,20],"preview":[25,30],"cancelled":0,"committed":1,"matrix":[1,0,0,1,30,0],"order":["lower","upper"],"originalOverlapHit":"upper","committedOverlapHit":"upper","previewGapAuthoredHit":null}}"#);
}
