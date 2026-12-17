//! 🪚️ Fitted blind plunge with one circular blade over a finite top-entry feed.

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
