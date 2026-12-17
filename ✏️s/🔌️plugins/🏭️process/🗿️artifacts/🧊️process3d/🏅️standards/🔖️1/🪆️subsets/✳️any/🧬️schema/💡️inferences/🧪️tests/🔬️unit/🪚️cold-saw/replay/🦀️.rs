use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,cold_saw_placement_at,cold_saw_rule_context,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id,Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,Stock,StockMaterial,WorkingSolid};

/// 🪚️ Replays the neutral pivoting saw, preserves both steel pieces and refuses unsafe placement.
#[test]
fn cold_saw_replays_certified_bar_and_refuses_obstruction() {
 let contract:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/cold-saw-square-cut.json")).unwrap();
 let min:[f64;3]=serde_json::from_value(contract["stock"]["min"].clone()).unwrap();let max:[f64;3]=serde_json::from_value(contract["stock"]["max"].clone()).unwrap();
 let [width,depth,height]=std::array::from_fn(|i|max[i]-min[i]);let steel=StockMaterial::MildSteel;
 let mut scene=ProcessWorkingScene {stock:Stock {id:"bar".into(),material:Some(steel),solid:WorkingSolid::Box {width,depth,height},pose:Pose {position:std::array::from_fn(|i|min[i]+(max[i]-min[i])*0.5),..Pose::default()},..Stock::default()},steps:vec![]};
 let machine=&contract["machine"];let cut=&contract["cut"];let setting=|key|machine[key].as_f64().unwrap();let pivot:[f64;2]=serde_json::from_value(machine["pivot"].clone()).unwrap();let slot:[f64;2]=serde_json::from_value(machine["slotX"].clone()).unwrap();
 let request=ProcessMeasure::ColdSawCrosscut {blade_radius:setting("bladeRadius"),kerf:setting("kerf"),arm_length:setting("armLength"),spindle_radius:setting("spindleRadius"),spindle_width:setting("spindleWidth"),guard_width:setting("guardWidth"),guard_height:setting("guardHeight"),arm_width:setting("armWidth"),max_width:setting("maxWidth"),max_height:setting("maxHeight"),min_clamp_length:setting("minClampLength"),min_offcut_length:setting("minOffcutLength"),vise_clearance:setting("viseClearance"),jaw_thickness:setting("jawThickness"),jaw_length:cut["clampTo"].as_f64().unwrap()-min[1],slot_width:setting("slotWidth"),slot_clearance:setting("slotClearance"),pivot_height:pivot[1]-min[2],pivot_offset_x:pivot[0]-(min[0]+max[0])*0.5,start_angle:cut["startAngle"].as_f64().unwrap(),end_angle:cut["endAngle"].as_f64().unwrap(),pivot_size:serde_json::from_value(machine["pivotSize"].clone()).unwrap(),slot_x:[slot[0]-pivot[0],slot[1]-pivot[0]],station:0.0};
 let pointer=[min[0]+width*0.5,cut["station"].as_f64().unwrap(),max[2]];
 let (measure,plan)=cold_saw_placement_at(&scene,0,"bar",request.clone(),pointer).unwrap();assert!((cold_saw_rule_context(&plan).stock_height-height).abs()<1e-12);
 let step=|id:&str,input:&str,measure|ProcessStep {id:id.into(),label:id.into(),input:input.into(),enabled:true,origin:None,measure};
 scene.steps.push(step("cut","bar",measure));let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let pieces=tree.leaves().collect::<Vec<_>>();assert_eq!(pieces.len(),2);
 for (i,piece) in pieces.iter().enumerate(){assert_eq!(piece.declared_material(),Some(steel));assert!((piece.volume-contract["expected"]["volumes"][i].as_f64().unwrap()).abs()<1e-12);}
 let prior=replay_tree(&mut replay,&scene,Some(0)).unwrap();prior.require_no_failure().unwrap();assert_eq!(prior.leaves().count(),1);
 scene.steps.clear();scene.stock.material=Some(StockMaterial::Timber);assert!(cold_saw_placement_at(&scene,0,"bar",request.clone(),pointer).is_err());scene.stock.material=Some(steel);scene.stock.pose.angle=0.1;assert!(cold_saw_placement_at(&scene,0,"bar",request.clone(),pointer).is_err());scene.stock.pose.angle=0.0;
 scene.steps.push(step("fixture","bar",ProcessMeasure::PlaceMember {width:0.01,depth:0.01,height:0.01,material:steel,pose:Pose {position:[0.02,0.14,max[2]],..Pose::default()}}));let with_fixture=replay_tree(&mut replay,&scene,None).unwrap();with_fixture.require_no_failure().unwrap();let retained=piece_id("fixture",0);assert!(cold_saw_placement_at(&scene,1,&retained,request,pointer).is_err());
}
