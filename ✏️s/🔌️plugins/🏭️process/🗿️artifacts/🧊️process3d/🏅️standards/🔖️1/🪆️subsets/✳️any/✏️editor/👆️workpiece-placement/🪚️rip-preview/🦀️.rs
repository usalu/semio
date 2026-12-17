//! 🪚️ Physical blade, knife, guard and fence edges for table-rip preview.
use semio_s_artifact_process_process3d_inferences::table_rip::RipPlan;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RipSegment {pub from:[f64;3],pub to:[f64;3],pub role:&'static str}
fn edges([lo,hi]:[[f64;3];2],role:&'static str,out:&mut Vec<RipSegment>){
 let points:[[f64;3];8]=std::array::from_fn(|i|[if i&1==0{lo[0]}else{hi[0]},if i&2==0{lo[1]}else{hi[1]},if i&4==0{lo[2]}else{hi[2]}]);
 for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)] {out.push(RipSegment{from:points[a],to:points[b],role});}
}
/// 🖼️ Shows both blade stations and the full certified machine-component envelopes.
pub fn rip_preview(plan:&RipPlan,radius:f64,kerf:f64)->Option<Vec<RipSegment>>{
 if !radius.is_finite()||radius<=0.0||!kerf.is_finite()||kerf<=0.0{return None;}
 let mut out=Vec::new();
 for center in plan.blade_centers {for side in [-kerf*0.5,kerf*0.5] {for i in 0..48 {let a=std::f64::consts::TAU*(i as f64)/48.0;let b=std::f64::consts::TAU*((i+1) as f64)/48.0;out.push(RipSegment{from:[center[0]+radius*a.cos(),center[1]+side,center[2]+radius*a.sin()],to:[center[0]+radius*b.cos(),center[1]+side,center[2]+radius*b.sin()],role:"tableRipBlade"});}}}
 edges(plan.knife,"tableRipKnife",&mut out);for guard in plan.guard {edges(guard,"tableRipGuard",&mut out);}edges(plan.fence,"tableRipFence",&mut out);Some(out)
}
