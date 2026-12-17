//! 🪨️ Shows a flat chisel, its witnessed fixture and controlled strikes.
use semio_framework::DslValue;use semio_s_artifact_process_process3d_inferences::rotary_chisel::Plan;use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
type Point=[f64;3];type Segment=(&'static str,Point,Point);
fn bounds(out:&mut Vec<Segment>,role:&'static str,[lo,hi]:[Point;2]){let p=|i:usize|std::array::from_fn(|j|if i&(1<<j)==0{lo[j]}else{hi[j]});for(a,b)in[(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)]{out.push((role,p(a),p(b)))}}
/// 🪨️ Shows retained end walls and vertical air-to-contact strikes.
pub fn rotary_chisel_ghost_json(plan:&Plan,measure:&ProcessMeasure,state:&str)->Option<String>{
 let ProcessMeasure::RotaryHammerChiselChannel{slot_width,blade_thickness,wedge_height,platform_min,platform_max,..}=measure else{return None};if state=="blocked"{return None}
 let mut segments:Vec<Segment>=Vec::new();bounds(&mut segments,"chiselStock",plan.stock);bounds(&mut segments,"chiselSupport",[*platform_min,*platform_max]);bounds(&mut segments,"chiselBladeSweep",plan.blade);bounds(&mut segments,"chiselShank",plan.shank);bounds(&mut segments,"chiselGuard",plan.guard);bounds(&mut segments,"chiselBody",plan.body);
 let y=plan.start[1];let lo=y-slot_width/2.;let hi=y+slot_width/2.;let x0=plan.start[0];let x1=plan.end[0];let top=plan.start[2];let floor=plan.floor;bounds(&mut segments,"chiselChannel",[[x0,lo,floor],[x1,hi,top]]);
 for x in [x0,x1-blade_thickness]{let tri=|side:f64|[[x,side,floor+*wedge_height],[x+blade_thickness,side,floor+*wedge_height],[x+blade_thickness/2.,side,floor]];let a=tri(lo);let b=tri(hi);for i in 0..3{segments.push(("chiselWedge",a[i],a[(i+1)%3]));segments.push(("chiselWedge",b[i],b[(i+1)%3]));segments.push(("chiselWedge",a[i],b[i]));}}
 segments.extend(plan.strokes.iter().map(|[a,b]|("chiselStrike",*a,*b)));let point=|p:Point|DslValue::Array(p.into_iter().map(DslValue::float).collect());let objects=segments.into_iter().map(|(role,a,b)|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(a)),("to".into(),point(b))])).collect();Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}
