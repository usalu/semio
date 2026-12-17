/// 🔩️ Resolves the selected live through-pilot and fixture at the insertion cursor.
pub fn selected_pillar_counterbore(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],mut measure:ProcessMeasure,position:[f64;3],fixture:&[[[f64;3];2];2])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::pillar_counterbore::Plan)> {
 if selected.len()!=1{return None;}
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 let ProcessMeasure::PillarCounterbore{table_min,table_max,clamp_min,clamp_max,..}=&mut measure else{return None};*table_min=fixture[0][0];*table_max=fixture[0][1];*clamp_min=fixture[1][0];*clamp_max=fixture[1][1];
 semio_s_artifact_process_process3d_inferences::pillar_counterbore_placement_at(&scene,cursor,&input,measure,position).ok()
}
/// 🛠️ Draws the exact cutter and pilot radii, plus the conservative spindle and fixture envelopes.
pub fn pillar_counterbore_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::pillar_counterbore::Plan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::PillarCounterbore{diameter,pilot_radius,pilot_length,station,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|r:f64,z:f64,a:f64|[station[0]+r*a.cos(),station[1]+r*a.sin(),z];
 for (role,r,levels) in [("cutter",*diameter*0.5,[station[2],plan.floor]),("pilot",*pilot_radius,[plan.floor,plan.floor-*pilot_length])] {for z in levels {for i in 0..32 {let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment(role,circle(r,z,a),circle(r,z,b));}}for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5]{segment(role,circle(r,levels[0],a),circle(r,levels[1],a));}}
 for (role,bounds) in [("spindle",plan.head),("table",[*table_min,*table_max]),("clamp",[*clamp_min,*clamp_max])] {for axis in 0..3 {for a in 0..2 {for b in 0..2 {let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
