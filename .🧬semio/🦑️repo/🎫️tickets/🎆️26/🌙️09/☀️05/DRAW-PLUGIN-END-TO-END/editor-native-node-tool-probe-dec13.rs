use semio_s_artifact_draw_drawing_editor_tool::{canvas_tool,DrawingTool,DrawingPointer,DrawingPointerMove,DrawingGrab,DrawingRelease,DrawingToolBase};
use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::DrawingPathPointTarget;
use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::sync::Arc;
use semio_s_artifact_draw_drawing_model::{PathSegment,DrawingLayerNode,create_drawing_path_layer};
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_editor_tool::drawing_tool_emit;
fn pointer(world:[f64;2])->DrawingPointer { DrawingPointer {utility:"editNodes".into(),world,shift:false,alt:false,ctrl:false,meta:false} }
fn main(){
 let mut tool=DrawingTool::start("editNodes","native-node");
 tool.send(canvas_tool::Event::PointerDown(pointer([80.0,210.0]))).unwrap();
 tool.send(canvas_tool::Event::Grab(DrawingGrab::Points{targets:vec![DrawingPathPointTarget{layer_id:"a".into(),index:0,point:PathPoint::Anchor}]})).unwrap();
 tool.send(canvas_tool::Event::PointerMove(DrawingPointerMove{world:[88.0,220.0],threshold:1.0,constrained:false,centered:false})).unwrap();
 match tool.provisional().unwrap(){DrawingMutation::DragPathPoints(leaf)=>{assert_eq!((leaf.dx,leaf.dy),(8.0,10.0));assert_eq!(leaf.targets.len(),1)}, _=>panic!("wrong provisional mutation")}
 let layer=create_drawing_path_layer(DrawingIdentity::admit("a".to_string().into()).unwrap(),"a",vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[10.0,10.0]}].into());
 let document=DrawingSnapshot{layers:vec![layer].into(),..Default::default()};
 let base=DrawingToolBase{document:Arc::new(document.clone()),operation:None};
 let result=tool.send(canvas_tool::Event::PointerUp(DrawingRelease{identity:None,pointer:pointer([90.0,222.0]),threshold:1.0,base})).unwrap();
 let emit=drawing_tool_emit(Ok(result)).unwrap();assert_eq!(emit.artifact_mutations.len(),1);assert!(emit.transaction.is_some());
 match &emit.artifact_mutations[0]{DrawingMutation::DragPathPoints(leaf)=>assert_eq!((leaf.dx,leaf.dy),(10.0,12.0)),_=>panic!("wrong final mutation")}
 let mut after=document;semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&emit.artifact_mutations[0]).unwrap();
 let DrawingLayerNode::Path(path)=&after.layers[0] else {panic!("path missing")};assert_eq!(path.segments[0],PathSegment::Move{to:[10.0,12.0]});assert!(tool.at_rest());
 let mut cancel=DrawingTool::start("editNodes","native-cancel");cancel.send(canvas_tool::Event::PointerDown(pointer([80.0,210.0]))).unwrap();cancel.send(canvas_tool::Event::Grab(DrawingGrab::Points{targets:vec![DrawingPathPointTarget{layer_id:"a".into(),index:0,point:PathPoint::Anchor}]})).unwrap();cancel.send(canvas_tool::Event::PointerMove(DrawingPointerMove{world:[88.0,220.0],threshold:1.0,constrained:false,centered:false})).unwrap();assert!(cancel.provisional().is_some());let cancelled=drawing_tool_emit(cancel.send(canvas_tool::Event::Escape)).unwrap();assert!(cancelled.artifact_mutations.is_empty()&&cancelled.transaction.is_none()&&cancel.at_rest());
 println!("NODE_TOOL_OK initial=(80,210) sample=(88,220) release=(90,222) mutation=(10,12) anchor=(10,12) cancel=empty");
}
