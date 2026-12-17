export const ghost = `
/// 🌀️ Shows the authored rotating blades, circular swath and conservative hardware sweep.
pub fn power_trowel_float_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::power_trowel_float::Plan,measure:&ProcessMeasure,state:&str)->String {
 let ProcessMeasure::PowerTrowelFloat{datum,end,blade_count,hub_radius,blade_outer,blade_width,substrate_min,substrate_max,..}=measure else{return "[]".into()};
 if !blade_count.is_finite() || blade_count.fract()!=0.0 || !(2.0..=8.0).contains(blade_count) {return "[]".into()}
 let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let z=datum[2];
 for x in [datum[0],*end] {
  for i in 0..(*blade_count as usize) {
   let angle=std::f64::consts::TAU*i as f64/ *blade_count;let (sn,cs)=angle.sin_cos();
   let corner=|r:f64,w:f64|[x+r*cs-w*sn,datum[1]+r*sn+w*cs,z];
   let p=[corner(*hub_radius,-blade_width/2.0),corner(*blade_outer,-blade_width/2.0),corner(*blade_outer,blade_width/2.0),corner(*hub_radius,blade_width/2.0)];
   for j in 0..4{segment("float-blade",p[j],p[(j+1)%4]);}
  }
  for i in 0..32 {let a=std::f64::consts::TAU*i as f64/32.0;let b=std::f64::consts::TAU*(i+1) as f64/32.0;segment("float-swath",[x+plan.outer*a.cos(),datum[1]+plan.outer*a.sin(),z],[x+plan.outer*b.cos(),datum[1]+plan.outer*b.sin(),z]);}
 }
 for sign in [-1.0,1.0]{segment("float-swath",[datum[0],datum[1]+sign*plan.outer,z],[*end,datum[1]+sign*plan.outer,z]);}
 for(role,bounds) in [("guard-sweep",plan.guard),("motor-sweep",plan.motor),("handle-sweep",plan.handle),("substrate",[*substrate_min,*substrate_max])]{for axis in 0..3{for a in 0..2{for b in 0..2{let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`;
