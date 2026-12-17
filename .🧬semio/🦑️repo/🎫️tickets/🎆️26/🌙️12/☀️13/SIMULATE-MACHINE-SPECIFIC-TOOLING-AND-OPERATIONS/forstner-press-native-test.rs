//! 🪚️ Forstner exact replay on a certified translated timber box.
use semio_s_artifact_process_process3d_inferences::{forstner_bore_plan_at,replay_tree,ProcessKernelReplay};
use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure,ProcessStep,ProcessWorkingScene,Pose,Stock,StockMaterial,WorkingSolid};

/// 🪚️ The blind flat floor and spur remove the analytically certified volume.
#[test]
fn forstner_replay_flat_floor_and_spur_at_origin_and_translation() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/forstner-press.json")).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let settings=&fixture["settings"];let value=|k:&str|settings[k].as_f64().unwrap();
 for shift in [[0.0,0.0,0.0],[5.5,-4.7,2.0]] {
  let entry=std::array::from_fn(|i|datum[i]+shift[i]);let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let position=std::array::from_fn(|i|(min[i]+max[i])*0.5+shift[i]);
  let mut scene=ProcessWorkingScene{stock:Stock{id:"timber".into(),material:Some(StockMaterial::Timber),solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},pose:Pose{position,..Pose::default()},..Stock::default()},steps:Vec::new()};
  let measure=ProcessMeasure::ForstnerBore {radius:value("radius"),flat_depth:value("flatDepth"),spur_radius:value("spurRadius"),spur_depth:value("spurDepth"),clearance:value("clearance"),quill_travel:value("quillTravel"),projection:value("projection"),chuck_radius:value("chuckRadius"),chuck_height:value("chuckHeight"),edge_web:value("edgeWeb"),bottom_web:value("bottomWeb"),entry};
  let plan=forstner_bore_plan_at(&scene,0,"timber",&measure).unwrap();assert!((plan.volume-fixture["nominal"]["volume"].as_f64().unwrap()).abs()<1e-14);let mut invalid=measure.clone();let ProcessMeasure::ForstnerBore{entry:ref mut bad,..}=invalid else{unreachable!()};bad[0]=min[0]+shift[0];assert!(forstner_bore_plan_at(&scene,0,"timber",&invalid).is_err());
  scene.steps.push(ProcessStep{id:"forstner".into(),input:"timber".into(),label:"Forstner".into(),enabled:true,origin:None,measure});let mut kernel=ProcessKernelReplay::new();let tree=replay_tree(&mut kernel,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),1);let expected=dims[0]*dims[1]*dims[2]-plan.volume;assert!((leaves[0].volume-expected).abs()<1e-10);
 }
}
