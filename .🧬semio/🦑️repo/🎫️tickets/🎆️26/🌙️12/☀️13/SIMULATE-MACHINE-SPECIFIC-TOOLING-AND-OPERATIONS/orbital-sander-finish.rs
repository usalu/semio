//! 🪵️ Non-volumetric calibrated orbital-sanding preparation and vacuum holding.

use super::{plan_sander, SanderPlan, SanderTool};
type Bounds = [[f64; 3]; 2];

/// 🧲️ Two underside cups and conservative bounded operator loads.
#[derive(Clone, Copy, Debug)]
pub struct VacuumHold {
    pub centers: [[f64; 2]; 2], pub cup_radius: f64, pub pressure_delta: f64, pub friction: f64,
    pub lateral_load: f64, pub upward_load: f64, pub safety_factor: f64,
}

/// ✨️ Certified path coverage only; no solid or volume change is implied.
#[derive(Clone, Debug)]
pub struct PreparedSurface {
    pub hold: VacuumHold, pub stock_bounds: [[f64;3];2], pub covered_xy: [[f64; 2]; 2], pub top_z: f64, pub maximum_depth_allowance: f64,
    pub grit: f64, pub orbit_radius: f64, pub orbit_hz: f64, pub raster: SanderPlan,
}

/// 🧭️ Proves supported pad contact, hold-down capacity, bounded allowance and a clear raster.
pub fn plan_supported_finish(stock:Bounds,certified_timber:bool,tool:SanderTool,hold:VacuumHold,occupied:&[Bounds],tolerance:f64)->Option<PreparedSurface> {
    let [min,max]=stock;
    let VacuumHold{centers,cup_radius,pressure_delta,friction,lateral_load,upward_load,safety_factor}=hold;
    if !tolerance.is_finite()||tolerance<=0.0 || ![cup_radius,pressure_delta,friction,lateral_load,upward_load,safety_factor].into_iter().all(|x|x.is_finite()&&x>0.0)
        || safety_factor<1.0||friction>1.0|| !centers.into_iter().flatten().all(f64::is_finite)
        || centers.iter().any(|c|(0..2).any(|i|c[i]-cup_radius<min[i]+tolerance||c[i]+cup_radius>max[i]-tolerance)) {return None;}
    let dx=centers[0][0]-centers[1][0];let dy=centers[0][1]-centers[1][1];
    if dx.hypot(dy)<2.0*cup_radius+tolerance{return None;}
    let normal=2.0*std::f64::consts::PI*cup_radius*cup_radius*pressure_delta;
    if !normal.is_finite()||normal<upward_load*safety_factor||(normal-upward_load*safety_factor)*friction<lateral_load*safety_factor {return None;}
    let inset=tool.pad_radius+tool.orbit_radius+tolerance;
    let target=[[min[0]+inset,min[1]+inset,min[2]],[max[0]-inset,max[1]-inset,max[2]]];
    let raster=plan_sander(target,certified_timber,tool,occupied,tolerance)?;
    Some(PreparedSurface{hold,stock_bounds:stock,covered_xy:[[target[0][0],target[0][1]],[target[1][0],target[1][1]]],top_z:max[2],
        maximum_depth_allowance:tool.abrasion_depth,grit:tool.grit,orbit_radius:tool.orbit_radius,orbit_hz:tool.orbit_hz,raster})
}
