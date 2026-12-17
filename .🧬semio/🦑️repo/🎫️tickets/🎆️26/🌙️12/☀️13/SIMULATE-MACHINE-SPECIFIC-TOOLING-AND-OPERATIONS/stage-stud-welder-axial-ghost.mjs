export const ghost = `
/// 🔩️ Shows contact, arc lift, reclamp and release without asserting a thermal result.
pub fn stud_welder_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::stud_welder_axial::Plan,measure:&ProcessMeasure,state:&str,phase:usize)->String{
 let ProcessMeasure::StudWelderAxial{radius,length,fusion_radius,base_penetration,stud_penetration,ferrule_inner,ferrule_outer,ferrule_height,approach,datum,table_min,table_max,clamp_min,clamp_max,..}=measure else{return "[]".into()};
 let phase=phase.min(4);let mut objects=Vec::new();let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let mut segment=|role:&str,a:[f64;3],b:[f64;3]|objects.push(DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))]));
 let rim=|r:f64,z:f64,a:f64|[datum[0]+r*a.cos(),datum[1]+r*a.sin(),z];
 for pair in plan.stud_tip_z.windows(2){segment("stud-cycle",[datum[0],datum[1],pair[0]],[datum[0],datum[1],pair[1]]);}
 let ferrule_z=if phase==0||phase==4{plan.tool_z[phase]}else{datum[2]};
 let mut rings=vec![("stud",*radius,plan.stud_tip_z[phase]),("stud",*radius,plan.stud_tip_z[phase]+length),("ferrule",*ferrule_inner,ferrule_z),("ferrule",*ferrule_outer,ferrule_z),("ferrule",*ferrule_inner,ferrule_z+ferrule_height),("ferrule",*ferrule_outer,ferrule_z+ferrule_height)];
 if phase>=3{rings.push(("fusion-witness",*fusion_radius,datum[2]-base_penetration));rings.push(("fusion-witness",*fusion_radius,datum[2]+stud_penetration));}
 for (role,r,z) in rings{for i in 0..32{let a=std::f64::consts::TAU*i as f64/32.0;let b=std::f64::consts::TAU*(i+1) as f64/32.0;segment(role,rim(r,z,a),rim(r,z,b));}}
 for a in [0.0,std::f64::consts::FRAC_PI_2,std::f64::consts::PI,std::f64::consts::PI*1.5]{segment("stud",rim(*radius,plan.stud_tip_z[phase],a),rim(*radius,plan.stud_tip_z[phase]+length,a));}
 let delta=plan.tool_z[phase]-datum[2];let mut body=plan.body_sweep;body[1][2]-=approach;body[0][2]+=delta;body[1][2]+=delta;
 for(role,bounds) in [("gun-body",body),("virtual-table",[*table_min,*table_max]),("virtual-clamp",[*clamp_min,*clamp_max])]{for axis in 0..3{for a in 0..2{for b in 0..2{let mut from=bounds[0];let mut to=bounds[0];from[(axis+1)%3]=bounds[a][(axis+1)%3];from[(axis+2)%3]=bounds[b][(axis+2)%3];to[(axis+1)%3]=from[(axis+1)%3];to[(axis+2)%3]=from[(axis+2)%3];to[axis]=bounds[1][axis];segment(role,from,to);}}}}
 semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}
`;
