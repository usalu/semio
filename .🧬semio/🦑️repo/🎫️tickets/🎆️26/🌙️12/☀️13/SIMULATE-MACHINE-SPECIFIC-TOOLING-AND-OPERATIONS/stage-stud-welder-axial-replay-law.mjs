export const replayLaw = `
/// 🔗️ Replays the witnessed stud as a distinct member and derives its joint transactionally.
#[test]
fn stud_welder_replays_joint_and_undoes_it(){
 use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree,stud_welder_placement_at};
 use semio_s_artifact_process_process3d_model::snapshot::{piece_id,Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,StepOrigin,Stock,StockMaterial,WorkingSolid};
 let f:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/stud-welder-axial-contact.json")).unwrap();
 let bounds:[[f64;3];2]=serde_json::from_value(f["base"]["bounds"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();
 let table:[[f64;3];2]=serde_json::from_value(f["fixture"]["table"].clone()).unwrap();let clamp:[[f64;3];2]=serde_json::from_value(f["fixture"]["clamp"].clone()).unwrap();
 let n=|section:&str,key:&str|f[section][key].as_f64().unwrap();let v=|key:&str|serde_json::from_value::<[f64;3]>(f["machine"][key].clone()).unwrap();let pair=|key:&str|serde_json::from_value::<[f64;2]>(f["machine"][key].clone()).unwrap();
 let dims:[f64;3]=std::array::from_fn(|i|bounds[1][i]-bounds[0][i]);
 for shift in [[0.0;3],[4.1,-3.3,1.3]]{
  let moved=|p:[f64;3]|std::array::from_fn(|i|p[i]+shift[i]);let stock=Stock{id:"steel".into(),label:"Steel".into(),solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},pose:Pose{position:moved(std::array::from_fn(|i|(bounds[0][i]+bounds[1][i])*0.5)),..Pose::default()},material:Some(StockMaterial::MildSteel)};
  let measure=ProcessMeasure::StudWelderAxial{radius:n("stud","radius"),length:n("stud","length"),fusion_radius:n("fusion","radius"),base_penetration:n("fusion","basePenetration"),stud_penetration:n("fusion","studPenetration"),min_bottom_web:n("fusion","minBottomWeb"),current_amps:n("fusion","currentAmps"),duration_seconds:n("fusion","durationSeconds"),rated_current:pair("ratedCurrent"),rated_duration:pair("ratedDuration"),minimum_edge:n("machine","minimumEdge"),ferrule_inner:n("machine","ferruleInner"),ferrule_outer:n("machine","ferruleOuter"),ferrule_height:n("machine","ferruleHeight"),approach:n("machine","approach"),settle:n("machine","settle"),arc_lift:n("machine","arcLift"),body_size:v("bodySize"),body_offset:v("bodyOffset"),datum:moved(datum),table_min:moved(table[0]),table_max:moved(table[1]),clamp_min:moved(clamp[0]),clamp_max:moved(clamp[1]),contact_confirmed:true,clean_surface_confirmed:true,clamp_confirmed:true};
  let mut scene=ProcessWorkingScene{stock,steps:vec![]};let(measure,_)=stud_welder_placement_at(&scene,0,"steel",measure,moved(datum)).expect("certified placement");let step=ProcessStep{id:"stud".into(),label:"Stud".into(),input:"steel".into(),enabled:true,origin:Some(StepOrigin{machine_id:"studWelder".into(),capability_id:"stud".into()}),measure};scene.steps.push(step);
  let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();assert_eq!(tree.leaves().count(),2);assert_eq!(tree.stud_joints.len(),1);assert!(tree.stud_joints[0].verified);
  let stud=tree.leaves().find(|p|p.id==piece_id("stud",1)).unwrap();assert_eq!(stud.declared_material(),Some(StockMaterial::MildSteel));assert!((stud.volume-std::f64::consts::PI*n("stud","radius").powi(2)*n("stud","length")).abs()<1e-12);replay.kernel().validate_gate_sync(&stud.handle).unwrap();
  let prior=replay_tree(&mut replay,&scene,Some(0)).unwrap();prior.require_no_failure().unwrap();assert_eq!(prior.leaves().count(),1);assert!(prior.stud_joints.is_empty());
  let ProcessMeasure::StudWelderAxial{contact_confirmed,..}=&mut scene.steps[0].measure else{unreachable!()};*contact_confirmed=false;
  let refused=replay_tree(&mut replay,&scene,None).unwrap();assert!(refused.require_no_failure().is_err());assert_eq!(refused.leaves().count(),1);assert!(refused.stud_joints.is_empty());
  scene.steps[0].enabled=false;let disabled=replay_tree(&mut replay,&scene,None).unwrap();disabled.require_no_failure().unwrap();assert_eq!(disabled.leaves().count(),1);assert!(disabled.stud_joints.is_empty());
 }
}
`;
