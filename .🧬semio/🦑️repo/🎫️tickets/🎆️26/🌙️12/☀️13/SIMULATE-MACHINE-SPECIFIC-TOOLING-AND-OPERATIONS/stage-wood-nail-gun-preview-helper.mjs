export const preview = `
/// 🔨️ Shows the driven nail, tool swept bounds and declared virtual fixtures.
pub fn nail_gun_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::wood_nail_gun_contact::Plan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::NailGunContact {radius,length,tip_length,head_radius,head_height,datum,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let circle=|r:f64,z:f64,a:f64|[datum[0]+r*a.cos(),datum[1]+r*a.sin(),z];
 let shaft_bottom=datum[2]-length+tip_length;
 for (role,r,z) in [("nail-shaft",*radius,datum[2]),("nail-shaft",*radius,shaft_bottom),("nail-head",*head_radius,datum[2]),("nail-head",*head_radius,datum[2]+head_height)] {
  for i in 0..32 {let a=std::f64::consts::TAU*(i as f64)/32.0;let b=std::f64::consts::TAU*((i+1) as f64)/32.0;segment(role,circle(r,z,a),circle(r,z,b));}
 }
 for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5] {
  segment("nail-shaft",circle(*radius,datum[2],a),circle(*radius,shaft_bottom,a));
  segment("nail-tip",circle(*radius,shaft_bottom,a),[datum[0],datum[1],plan.tip]);
  segment("nail-head",circle(*head_radius,datum[2],a),circle(*head_radius,datum[2]+head_height,a));
 }
 for(role,bounds) in [("nose-sweep",plan.envelopes[0]),("body-sweep",plan.envelopes[1]),("handle-sweep",plan.envelopes[2]),("magazine-sweep",plan.envelopes[3]),("virtual-table",[*table_min,*table_max]),("virtual-clamp",[*clamp_min,*clamp_max])] {
  for axis in 0..3 {for a in 0..2 {for b in 0..2 {
   let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);
  }}}
 }
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`;
