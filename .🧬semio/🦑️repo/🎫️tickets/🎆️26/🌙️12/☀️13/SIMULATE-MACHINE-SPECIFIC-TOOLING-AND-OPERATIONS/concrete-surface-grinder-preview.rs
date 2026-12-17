//! 🪨️ Shows calibrated abrasive passes and the witnessed grinding setup.
use semio_framework::DslValue;
use semio_s_artifact_process_process3d_inferences::concrete_surface_grinder::Plan;
use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
type Point=[f64;3];type Segment=(&'static str,Point,Point);
fn bounds(out:&mut Vec<Segment>,role:&'static str,[lo,hi]:[Point;2]){let p=|i:usize|std::array::from_fn(|j|if i&(1<<j)==0{lo[j]}else{hi[j]});for(a,b)in[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)]{out.push((role,p(a),p(b)))}}
/// 🪨️ Draws each calculated depth as a separate rounded pad footprint.
pub fn surface_grind_ghost_json(plan:&Plan,measure:&ProcessMeasure,state:&str)->Option<String>{
 let ProcessMeasure::ConcreteSurfaceGrind{pad_diameter,shroud_radius,platform_min,platform_max,..}=measure else{return None};if state=="blocked"{return None}
 let mut segments:Vec<Segment>=Vec::new();bounds(&mut segments,"grindStock",plan.stock);bounds(&mut segments,"grindSupport",[*platform_min,*platform_max]);bounds(&mut segments,"grindPadSweep",plan.pad);bounds(&mut segments,"grindShroud",plan.shroud);bounds(&mut segments,"grindBody",plan.body);
 let r=pad_diameter*0.5;let[x,y,top]=plan.start;let end=plan.end[0];for center in [plan.start,plan.end]{for(role,radius,z)in [("grindPad",*pad_diameter*0.5,center[2]),("grindShroudRim",*shroud_radius,plan.shroud[0][2])]{for i in 0..32{let a=2.0*std::f64::consts::PI*i as f64/32.0;let b=2.0*std::f64::consts::PI*(i+1) as f64/32.0;segments.push((role,[center[0]+radius*a.cos(),center[1]+radius*a.sin(),z],[center[0]+radius*b.cos(),center[1]+radius*b.sin(),z]));}}}for depth in &plan.pass_depths{let z=top-depth;let point=|cx:f64,angle:f64|[cx+r*angle.cos(),y+r*angle.sin(),z];let pi=std::f64::consts::PI;segments.push(("grindPass",[x,y-r,z],[end,y-r,z]));segments.push(("grindPass",[end,y+r,z],[x,y+r,z]));for i in 0..24{let a=-pi/2.0+pi*i as f64/24.0;let b=-pi/2.0+pi*(i+1) as f64/24.0;segments.push(("grindPass",point(end,a),point(end,b)));segments.push(("grindPass",point(x,a+pi),point(x,b+pi)));}}
 let point=|p:Point|DslValue::Array(p.into_iter().map(DslValue::float).collect());let objects=segments.into_iter().map(|(role,a,b)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))])).collect();Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}
