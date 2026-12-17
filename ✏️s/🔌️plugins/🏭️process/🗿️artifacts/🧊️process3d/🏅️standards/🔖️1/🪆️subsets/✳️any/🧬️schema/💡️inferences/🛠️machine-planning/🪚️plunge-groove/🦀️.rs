//! 🪚️ Fitted blind plunge with one circular blade over a finite top-entry feed.

use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
#[derive(Clone, Copy, Debug)]
pub struct PlungeTool {
    pub radius: f64,
    pub kerf: f64,
    pub depth: f64,
    pub min_web: f64,
    pub travel: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PlungePlan {
    stock_bounds: [[f64;3];2],
    pub centers: [[f64;3];2],
    pub footprint: [[f64;2];4],
    pub chord: f64,
    pub removed_volume: f64,
}

impl PlungePlan {
    /// 📦️ Returns the bounds of the certified timber used to fit this cut.
    pub fn stock_bounds(&self) -> [[f64;3];2] { self.stock_bounds }
}

/// 📐️ Fits both circular ends and the retained web inside a certified rectangular timber blank.
pub fn plan_plunge_groove([min,max]:[[f64;3];2],timber:bool,tool:PlungeTool,picks:[[f64;3];2],tolerance:f64) -> Option<PlungePlan> {
    let PlungeTool {radius,kerf,depth,min_web,travel}=tool;
    if !timber || !tolerance.is_finite() || tolerance<=0.0
        || ![radius,kerf,depth,min_web,travel].into_iter().all(|length| length.is_finite()&&length>tolerance)
        || depth>=radius || !min.into_iter().chain(max).chain(picks.into_iter().flatten()).all(f64::is_finite)
        || (0..3).any(|axis| max[axis]-min[axis]<=tolerance)
        || picks.iter().any(|point| (point[2]-max[2]).abs()>tolerance)
        || depth+min_web>max[2]-min[2] {
        return None;
    }
    let [[x,y,_],[end_x,end_y,_]]=picks;
    let [dx,dy]=[end_x-x,end_y-y];
    let length=dx.hypot(dy);
    if !length.is_finite() || length<=tolerance || length>travel {return None;}
    let direction=[dx/length,dy/length];
    let normal=[-direction[1],direction[0]];
    let chord=(depth*(2.0*radius-depth)).sqrt();
    let footprint = [[x,y,-1.0,-1.0],[x,y,-1.0,1.0],[end_x,end_y,1.0,1.0],[end_x,end_y,1.0,-1.0]].map(|[origin_x,origin_y,entry,side]| {
        [origin_x+direction[0]*entry*chord+normal[0]*side*0.5*kerf,
         origin_y+direction[1]*entry*chord+normal[1]*side*0.5*kerf]
    });
    let edge_inside=footprint.iter().all(|point|(0..2).all(|axis| point[axis]>min[axis]+tolerance&&point[axis]<max[axis]-tolerance));
    let circle=radius*radius*((radius-depth)/radius).acos()-(radius-depth)*chord;
    let removed_volume=(length*depth+circle)*kerf;
    if !edge_inside || !removed_volume.is_finite() || removed_volume<=0.0 {return None;}
    let center_z=max[2]+radius-depth;
    Some(PlungePlan {stock_bounds:[min,max],centers:[[x,y,center_z],[end_x,end_y,center_z]],footprint,chord,removed_volume})
}


use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

/// 🧱️ Keeps the installed wheel clear during plunge, feed, and retraction.
pub fn plunge_travel_is_clear(
    plan: &PlungePlan, tool: PlungeTool, occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> bool {
    let [[x,y,z],[end_x,end_y,_]]=plan.centers;
    let [dx,dy]=[end_x-x,end_y-y];
    let length=dx.hypot(dy);
    let [u,v]=[dx/length,dy/length];
    let half=0.5*tool.kerf;
    occupied.into_iter().all(|[min,max]| {
        if !min.into_iter().chain(max).all(f64::is_finite)||(0..3).any(|axis|min[axis]>=max[axis]){return false;}
        let local=[[min[0],min[1]],[min[0],max[1]],[max[0],min[1]],[max[0],max[1]]]
            .map(|[a,b]| { let [a,b]=[a-x,b-y]; [a*u+b*v,-a*v+b*u] });
        let lo=|axis:usize|local.iter().map(|point|point[axis]).fold(f64::INFINITY,f64::min);
        let hi=|axis:usize|local.iter().map(|point|point[axis]).fold(f64::NEG_INFINITY,f64::max);
        if lo(1)>=half||hi(1)<=-half{return true;}
        let dz=z-z.clamp(min[2],max[2]);
        let dx=(-hi(0)).max(lo(0)-length).max(0.0);
        let approach_dz=(min[2]-z-tool.depth).max(z-max[2]).max(0.0);
        let approach_dx=(-hi(0)).max(lo(0)).max(0.0);
        let retract_dx=(length-hi(0)).max(lo(0)-length).max(0.0);
        dx.hypot(dz)>=tool.radius
            && approach_dx.hypot(approach_dz)>=tool.radius
            && retract_dx.hypot(approach_dz)>=tool.radius
    })
}

/// 🌀️ Applies the finite disk sweep and publishes its single closed remainder.
pub fn plunge_shape(kernel: &mut Brep, blank: &GeometryHandle, plan: &PlungePlan, tool: PlungeTool) -> Result<GeometryHandle,BrepError> {
    let [[x,y,z],[end_x,end_y,_]]=plan.centers;
    let [dx,dy]=[end_x-x,end_y-y];
    let length=dx.hypot(dy);
    let half_kerf=0.5*tool.kerf;
    let mut intermediate=vec![];
    let result=(|| {
        let axial=kernel.capsule_prism_sync(length,tool.radius,tool.kerf)?;
        intermediate.push(axial.clone());
        let vertical=kernel.rotate_sync(&axial,[1.0,0.0,0.0],std::f64::consts::FRAC_PI_2)?;
        intermediate.push(vertical.clone());
        let pointing=kernel.rotate_sync(&vertical,[0.0,0.0,1.0],dy.atan2(dx))?;
        intermediate.push(pointing.clone());
        let cutter=kernel.translate_sync(&pointing,[x-half_kerf*dy/length,y+half_kerf*dx/length,z])?;
        intermediate.push(cutter.clone());
        let cut=kernel.cut_sync(blank,&cutter)?;
        if let Err(issues)=kernel.validate_gate_sync(&cut) {
            kernel.dispose_sync(&cut);
            return Err(BrepError::Operation(format!("stopped groove boundary failed validation: {issues:?}")));
        }
        let mass_agrees=(|| {
            let removed=kernel.volume_sync(blank)?-kernel.volume_sync(&cut)?;
            Ok::<_,BrepError>((removed-plan.removed_volume).abs()<=plan.removed_volume*0.005)
        })();
        if !matches!(mass_agrees,Ok(true)) {
            kernel.dispose_sync(&cut);
            return Err(BrepError::Operation("stopped groove removal disagrees with the finite disk sweep".into()));
        }
        let count=kernel.lumps_sync(&cut).map(|lumps| {
            let count=lumps.len();
            for lump in lumps { if lump != cut { kernel.dispose_sync(&lump); } }
            count
        });
        if !matches!(count,Ok(1)) {
            kernel.dispose_sync(&cut);
            return Err(BrepError::Operation("stopped groove did not leave one connected timber member".into()));
        }
        Ok(cut)
    })();
    for handle in intermediate { kernel.dispose_sync(&handle); }
    result
}
