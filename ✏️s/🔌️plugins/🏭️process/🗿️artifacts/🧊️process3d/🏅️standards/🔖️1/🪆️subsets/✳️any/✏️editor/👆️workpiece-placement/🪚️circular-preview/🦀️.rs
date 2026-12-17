//! 🪚️ Physical portable circular saw at the two certified feed endpoints.

use semio_s_artifact_process_process3d_inferences::circular::{CircularPlan, CircularTool};

/// 🖼️ One visible line segment with its physical component role.
#[derive(Clone, Debug)]
pub struct Segment { pub role: &'static str, pub from: [f64; 3], pub to: [f64; 3] }

/// 📐️ Outlines the tilted wheel, shoe, upper cover, motor and their feed.
pub fn circular_preview_segments(plan: &CircularPlan, tool: CircularTool, feed: [f64; 2]) -> Option<Vec<Segment>> {
    if !feed.into_iter().all(f64::is_finite) || feed[1] <= feed[0] || !tool.radius.is_finite() || tool.radius <= 0.0 { return None; }
    let mut result = Vec::new();
    let mut line = |role, from, to| result.push(Segment { role, from, to });
    let axis = plan.blade_axis;
    if !axis.into_iter().all(f64::is_finite) || (axis[0]*axis[0]+axis[2]*axis[2]-1.0).abs()>1e-8 || axis[1].abs()>1e-8 { return None; }
    let radial = [-axis[2], 0.0, axis[0]];
    for (index, center) in plan.blade_centers.into_iter().enumerate() {
        let point = |angle:f64| { let (s,c)=angle.sin_cos(); [center[0]+tool.radius*c*radial[0],center[1]+tool.radius*s,center[2]+tool.radius*c*radial[2]] };
        for i in 0..48 { line("blade",point(i as f64*std::f64::consts::TAU/48.0),point((i+1) as f64*std::f64::consts::TAU/48.0)); }
        for (role, bounds) in plan.shoe.into_iter().map(|b| ("shoe",b)).chain([("upper-cover",plan.guard),("motor",plan.motor)]) {
            let [mut min,mut max]=bounds;
            if index == 0 {max[1]-=feed[1]-feed[0];} else {min[1]+=feed[1]-feed[0];}
            if !(0..3).all(|i|min[i].is_finite()&&max[i].is_finite()&&min[i]<max[i]) {return None;}
            for i in 0..8 { for bit in [1usize,2,4] { if i&bit==0 { let vertex=|j:usize| [if j&1==0 {min[0]}else{max[0]},if j&2==0 {min[1]}else{max[1]},if j&4==0 {min[2]}else{max[2]}]; line(role,vertex(i),vertex(i|bit)); } } }
        }
    }
    line("feed",plan.blade_centers[0],plan.blade_centers[1]);
    Some(result)
}
