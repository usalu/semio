//! 🪚️ Physical pivoting blade stations and safeguarded cold-saw envelopes.

use semio_s_artifact_process_process3d_inferences::cold_saw::ColdSawPlan;

/// 🖼️ One visible machine or guarded travel segment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColdSawPreviewSegment {pub from:[f64;3],pub to:[f64;3],pub role:&'static str}

fn edge(from:[f64;3],to:[f64;3],role:&'static str,out:&mut Vec<ColdSawPreviewSegment>){out.push(ColdSawPreviewSegment {from,to,role});}
fn box_edges([lo,hi]:[[f64;3];2],role:&'static str,out:&mut Vec<ColdSawPreviewSegment>){
    let v:[[f64;3];8]=std::array::from_fn(|i|[if i&1==0 {lo[0]} else {hi[0]},if i&2==0 {lo[1]} else {hi[1]},if i&4==0 {lo[2]} else {hi[2]}]);
    for (a,b) in [(0,1),(0,2),(0,4),(1,3),(1,5),(2,3),(2,6),(3,7),(4,5),(4,6),(5,7),(6,7)] {edge(v[a],v[b],role,out);}
}

/// 🪚️ Shows the real circular blade at both pivot stations and distinct certified envelopes.
pub fn cold_saw_preview_segments(plan:&ColdSawPlan,radius:f64,kerf:f64)->Option<Vec<ColdSawPreviewSegment>> {
    if !radius.is_finite()||radius<=0.0||!kerf.is_finite()||kerf<=0.0{return None;}
    let pivot=std::array::from_fn(|i|plan.pivot[0][i]+(plan.pivot[1][i]-plan.pivot[0][i])*0.5);
    let mut out=Vec::new();
    for center in plan.blade_centers {
        if !center.into_iter().all(f64::is_finite){return None;}
        let point=|side:f64,i:u32|{let a=std::f64::consts::TAU*f64::from(i)/24.0;[center[0]+radius*a.cos(),center[1]+side,center[2]+radius*a.sin()]};
        for side in [-kerf/2.0,kerf/2.0] {for i in 0..24 {edge(point(side,i),point(side,i+1),"coldSawBlade",&mut out);}}
        for i in (0..24).step_by(6){edge(point(-kerf/2.0,i),point(kerf/2.0,i),"coldSawBlade",&mut out);}
        edge(center,pivot,"coldSawArm",&mut out);
    }
    for (bounds,role) in [(plan.wheel,"coldSawBladeSweep"),(plan.spindle,"coldSawSpindleSweep"),(plan.guard,"coldSawGuardSweep"),(plan.arm,"coldSawArmSweep"),(plan.pivot,"coldSawPivot"),(plan.jaws[0],"coldSawJaw"),(plan.jaws[1],"coldSawJaw")] {box_edges(bounds,role,&mut out);}
    Some(out)
}
