//! 💧️ Displays the certified stationary jet, taper and authored catch setup.
use semio_framework_value::DslValue;
use semio_s_artifact_process_process3d_inferences::waterjet_pierce::Plan;
use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
type Point=[f64;3];type Segment=(&'static str,Point,Point);
fn bounds(out:&mut Vec<Segment>,role:&'static str,[lo,hi]:[Point;2]){let p=|i:usize|std::array::from_fn(|j|if i&(1<<j)==0{lo[j]}else{hi[j]});for(a,b)in[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)]{out.push((role,p(a),p(b)))}}
/// 💦️ Draws the exact admitted entry and exit, head travel and submerged discharge.
pub fn waterjet_pierce_ghost_json(plan:&Plan,measure:&ProcessMeasure,state:&str)->Option<String>{
 let ProcessMeasure::RoboticWaterjetPierce{bed_min,bed_max,catcher_min,catcher_max,left_support_min,left_support_max,right_support_min,right_support_max,body_radius,body_height,nozzle_diameter,..}=measure else{return None};if state=="blocked"{return None}
 let mut segments:Vec<Segment>=Vec::new();for(role,b)in[("waterjet-bed",[*bed_min,*bed_max]),("waterjet-catcher",[*catcher_min,*catcher_max]),("waterjet-left-support",[*left_support_min,*left_support_max]),("waterjet-right-support",[*right_support_min,*right_support_max]),("waterjet-head-sweep",plan.swept_head),("waterjet-discharge",plan.discharge)]{bounds(&mut segments,role,b)}
 for pair in plan.nozzle_path.windows(2){segments.push(("waterjet-approach",pair[0],pair[1]))}
 let ring=|center:Point,r:f64,a:f64|[center[0]+r*a.cos(),center[1]+r*a.sin(),center[2]];
 for i in 0..32{let a=std::f64::consts::TAU*i as f64/32.;let b=std::f64::consts::TAU*(i+1)as f64/32.;for j in 0..2{segments.push(("waterjet-bore",ring(plan.centers[j],plan.radii[j],a),ring(plan.centers[j],plan.radii[j],b)));}if i%4==0{segments.push(("waterjet-taper",ring(plan.centers[0],plan.radii[0],a),ring(plan.centers[1],plan.radii[1],a)));}let p=plan.nozzle_path[1];for(role,r,z)in[("waterjet-nozzle",*nozzle_diameter/2.,p[2]),("waterjet-body",*body_radius,p[2]),("waterjet-body",*body_radius,p[2]+body_height)]{let c=[p[0],p[1],z];segments.push((role,ring(c,r,a),ring(c,r,b)));}}
 let point=|p:Point|DslValue::Array(p.into_iter().map(DslValue::float).collect());Some(semio_framework_pack_json::to_json_string(&DslValue::Array(segments.into_iter().map(|(role,a,b)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))])).collect())))
}
