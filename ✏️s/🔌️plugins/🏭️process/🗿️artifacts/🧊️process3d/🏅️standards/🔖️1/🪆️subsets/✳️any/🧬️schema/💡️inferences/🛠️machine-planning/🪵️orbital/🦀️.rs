//! 🪵️ Finite portable random-orbit sander raster on certified aligned timber.

type Bounds = [[f64; 3]; 2];

/// ⚙️ Installed pad, eccentric orbit, setting and conservative head envelope.
#[derive(Clone, Copy, Debug)]
pub struct SanderTool {
    pub pad_radius: f64, pub orbit_radius: f64, pub abrasion_depth: f64, pub min_remaining: f64,
    pub row_pitch: f64, pub head_radius: f64, pub head_height: f64, pub grit: f64, pub grain_angle: f64,
    pub orbit_hz: f64, pub feed_speed: f64,
}

/// 📐️ A bounded raster and conservative displaced pad and head envelopes.
#[derive(Clone, Debug)]
pub struct SanderPlan {
    pub passes: Vec<[[f64; 3]; 2]>, pub pad_sweep: Bounds, pub head_sweep: Bounds,
    pub remaining: f64, pub maximum_removal: f64, pub guaranteed_coverage_radius: f64,
}

fn valid_bounds([min,max]: Bounds, tolerance: f64)->bool {
    (0..3).all(|i|min[i].is_finite()&&max[i].is_finite()&&max[i]-min[i]>tolerance)
}
fn intersects([a,b]: Bounds,[c,d]: Bounds,tolerance:f64)->bool {
    (0..3).all(|i|a[i]<=d[i]+tolerance&&b[i]>=c[i]-tolerance)
}

/// 🚧️ Admits a raster that covers the top face, retains web and clears neighboring solids.
pub fn plan_sander(stock:Bounds, certified_timber:bool, tool:SanderTool, occupied:&[Bounds], tolerance:f64)->Option<SanderPlan> {
    let [min,max]=stock;
    let SanderTool{pad_radius,orbit_radius,abrasion_depth,min_remaining,row_pitch,head_radius,head_height,grit,grain_angle,orbit_hz,feed_speed}=tool;
    if !certified_timber || !tolerance.is_finite() || tolerance<=0.0 || !valid_bounds(stock,tolerance)
        || ![pad_radius,orbit_radius,abrasion_depth,min_remaining,row_pitch,head_radius,head_height,grit,orbit_hz,feed_speed].into_iter().all(|v|v.is_finite()&&v>tolerance)
        || !grain_angle.is_finite() || !(0.0..=std::f64::consts::FRAC_PI_2).contains(&grain_angle)
        || orbit_radius>=pad_radius || head_radius<pad_radius || max[2]-min[2]-abrasion_depth < min_remaining {return None;}
    let inner=pad_radius-orbit_radius;
    if row_pitch>2.0*inner-tolerance {return None;}
    let intervals=((max[1]-min[1])/row_pitch).ceil();
    if !intervals.is_finite()||intervals<1.0||intervals>511.0{return None;}
    let intervals=intervals as usize;
    let passes=(0..=intervals).map(|i| {let y=min[1]+(max[1]-min[1])*i as f64/intervals as f64;let a=[min[0],y,max[2]];let b=[max[0],y,max[2]];if i%2==0 {[a,b]}else{[b,a]}}).collect();
    let envelope=|radius:f64,low:f64,high:f64| [[min[0]-radius,min[1]-radius,low],[max[0]+radius,max[1]+radius,high]];
    let pad_sweep=envelope(pad_radius+orbit_radius,max[2]-abrasion_depth,max[2]);
    let head_sweep=envelope(head_radius+orbit_radius,max[2],max[2]+head_height);
    if occupied.iter().any(|b|!valid_bounds(*b,tolerance)||intersects(pad_sweep,*b,tolerance)||intersects(head_sweep,*b,tolerance)){return None;}
    let maximum_removal=(max[0]-min[0])*(max[1]-min[1])*abrasion_depth;
    if !maximum_removal.is_finite()||maximum_removal<=0.0{return None;}
    Some(SanderPlan{passes,pad_sweep,head_sweep,remaining:max[2]-min[2]-abrasion_depth,maximum_removal,guaranteed_coverage_radius:inner})
}

#[path = "✨️finish/🦀️.rs"]
pub mod finish;
