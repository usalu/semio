//! 🖼️ Sliding miter blade and conservative machine fixture preview.
use semio_s_artifact_process_process3d_inferences::sliding_miter::{MiterCut,MiterPlan,MiterTool};
/// 📏️ One world-space preview edge.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MiterSegment{pub from:[f64;3],pub to:[f64;3],pub role:&'static str}
fn edges(bounds:[[f64;3];2],role:&'static str,mut world:impl FnMut([f64;3])->[f64;3],out:&mut Vec<MiterSegment>){
 let [lo,hi]=bounds;let p:[[f64;3];8]=std::array::from_fn(|i|world([if i&1==0{lo[0]}else{hi[0]},if i&2==0{lo[1]}else{hi[1]},if i&4==0{lo[2]}else{hi[2]}]));
 for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)]{out.push(MiterSegment{from:p[a],to:p[b],role});}
}
/// 🪚️ Shows four physical wheel stations and full conservative motion envelopes.
pub fn miter_preview(plan:&MiterPlan,tool:MiterTool,cut:MiterCut)->Option<Vec<MiterSegment>>{
 if ![cut.station,cut.angle,tool.radius,tool.kerf].into_iter().all(f64::is_finite)||tool.radius<=0.0||tool.kerf<=0.0{return None}
 let (sn,cs)=cut.angle.sin_cos();let ymid=(plan.sections[0][0][1]+plan.sections[0][3][1])*0.5;
 let world=|[n,q,z]:[f64;3]|[cut.station+cs*n+sn*q,ymid-sn*n+cs*q,z];
 let low=plan.z[0]+tool.pivot_height+tool.arm_length*tool.lower_angle.sin();let high=plan.z[0]+tool.pivot_height+tool.arm_length*tool.raise_angle.sin();let shift=tool.arm_length*(tool.raise_angle.cos()-tool.lower_angle.cos());
 let mut out=Vec::new();
 for (q,z) in [(tool.feed_start,low),(tool.feed_end,low),(tool.feed_start+shift,high),(tool.feed_end+shift,high)]{for n in [-tool.kerf*0.5,tool.kerf*0.5]{for i in 0..48{let a=std::f64::consts::TAU*(i as f64)/48.0;let b=std::f64::consts::TAU*((i+1) as f64)/48.0;out.push(MiterSegment{from:world([n,q+tool.radius*a.cos(),z+tool.radius*a.sin()]),to:world([n,q+tool.radius*b.cos(),z+tool.radius*b.sin()]),role:"slidingMiterBlade"});}}}
 edges(plan.blade_sweep,"slidingMiterBladeSweep",world,&mut out);edges(plan.guard_sweep,"slidingMiterGuard",world,&mut out);edges(plan.arm_sweep,"slidingMiterArm",world,&mut out);
 edges(plan.clamp,"slidingMiterClamp",|p|p,&mut out);
 let [f0,f1]=plan.fence;let x_at=|y:f64,offset:f64|cut.station+(offset+sn*(y-ymid))/cs;
 for side in [false,true] {let (a,b)=(x_at(f0[1],if side{tool.fence_opening*0.5}else{-tool.fence_opening*0.5}),x_at(f1[1],if side{tool.fence_opening*0.5}else{-tool.fence_opening*0.5}));let p=if side {[[a,f0[1]],[f1[0],f0[1]],[f1[0],f1[1]],[b,f1[1]]]}else{[[f0[0],f0[1]],[a,f0[1]],[b,f1[1]],[f0[0],f1[1]]]};for i in 0..4{let j=(i+1)%4;for z in [f0[2],f1[2]]{out.push(MiterSegment{from:[p[i][0],p[i][1],z],to:[p[j][0],p[j][1],z],role:"slidingMiterFence"});}out.push(MiterSegment{from:[p[i][0],p[i][1],f0[2]],to:[p[i][0],p[i][1],f1[2]],role:"slidingMiterFence"});}}
 Some(out)
}
