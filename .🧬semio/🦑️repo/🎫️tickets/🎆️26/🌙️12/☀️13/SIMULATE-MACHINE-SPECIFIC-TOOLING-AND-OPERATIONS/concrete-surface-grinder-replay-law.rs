//! 🪨️ Certified calibrated concrete surface grinding replay.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree,surface_grind_placement_at};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,StepOrigin,Stock,StockMaterial,WorkingSolid};
/// 🪨️ Validates witness refusal and the closed, translated capsule removal.
#[test] fn surface_grinding_preserves_the_certified_swath(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/concrete-surface-grinder.json")).unwrap();
 let n=|key:&str|fixture["tool"][key].as_f64().unwrap();
 let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
 let start:[f64;3]=serde_json::from_value(fixture["start"].clone()).unwrap();
 let end:[f64;3]=serde_json::from_value(fixture["end"].clone()).unwrap();
 let support:[[f64;3];2]=serde_json::from_value(fixture["support"]["platform"].clone()).unwrap();
 for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]]{
 let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);let [lo,hi]=stock.map(shift);let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
 let mut scene=ProcessWorkingScene{stock:Stock{id:"stock".into(),material:Some(StockMaterial::Concrete),solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},pose:Pose{position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default()},..Stock::default()},steps:vec![]};
 let request=ProcessMeasure::ConcreteSurfaceGrind{pad_diameter:n("padDiameter"),grind_depth:n("grindDepth"),max_pass_depth:n("maxPassDepth"),feed_travel:n("feedTravel"),minimum_web:n("minimumWeb"),shroud_radius:n("shroudRadius"),shroud_bottom_offset:n("shroudBottomOffset"),shroud_height:n("shroudHeight"),body_size:serde_json::from_value(fixture["tool"]["bodySize"].clone()).unwrap(),body_offset:serde_json::from_value(fixture["tool"]["bodyOffset"].clone()).unwrap(),approach:n("approach"),pad_height:n("padHeight"),start:shift(start),end:shift(end),axis:[0.0,0.0,-1.0],platform_min:shift(support[0]),platform_max:shift(support[1]),supported:true,extraction_confirmed:true};
 let mut refused=request.clone();let ProcessMeasure::ConcreteSurfaceGrind{extraction_confirmed,..}=&mut refused else{unreachable!()};*extraction_confirmed=false;assert!(surface_grind_placement_at(&scene,0,"stock",refused,shift(start)).is_err());
 let mut tilted=request.clone();let ProcessMeasure::ConcreteSurfaceGrind{axis,..}=&mut tilted else{unreachable!()};*axis=[0.1,0.0,-1.0];assert!(surface_grind_placement_at(&scene,0,"stock",tilted,shift(start)).is_err());
 let(measure,plan)=surface_grind_placement_at(&scene,0,"stock",request,shift(start)).unwrap();
 let expected=(n("padDiameter")*(end[0]-start[0])+std::f64::consts::PI*(n("padDiameter")/2.0).powi(2))*n("grindDepth");assert!((plan.removed-expected).abs()<1e-14);assert_eq!(plan.pass_depths.len(),5);assert!((plan.pass_depths[4]-n("grindDepth")).abs()<1e-12);
 scene.steps.push(ProcessStep{id:"grind".into(),label:"Grind".into(),input:"stock".into(),enabled:true,origin:Some(StepOrigin{machine_id:"surfaceGrinder".into(),capability_id:"grind".into()}),measure});
 let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),1);assert!((leaves[0].volume-(dims.into_iter().product::<f64>()-expected)).abs()<1e-10);assert!(replay.kernel().validate_gate_sync(&leaves[0].handle).is_ok());
 }
}
