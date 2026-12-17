//! ⛓️ Bounded straight crosscut with a material-specific chain bar.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainFamily { Timber, Diamond }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainStock { Timber, Concrete }
#[derive(Clone, Copy, Debug)]
pub struct ChainTool {
    pub family: ChainFamily,
    pub kerf: f64,
    pub bar_length: f64,
    pub max_cut_depth: f64,
    pub bar_width: f64,
    pub nose_radius: f64,
    pub upper_clearance: f64,
    pub lower_clearance: f64,
    pub housing: [f64; 3],
    pub handle: [f64; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct ChainPlan {
    pub pieces: [[[f64; 3]; 2]; 2],
    pub loop_envelope: [[f64; 3]; 2],
    pub nose_envelope: [[f64; 3]; 2],
    pub housing_envelope: [[f64; 3]; 2],
    pub handle_envelope: [[f64; 3]; 2],
    pub removed_volume: f64,
}

/// 🪚️ Fits one full X feed on a certified aligned box and rejects occupied swept envelopes.
pub fn plan_chain_crosscut(
    stock: [[f64; 3]; 2], material: ChainStock, certified_box: bool, tool: ChainTool,
    station: f64, feed: [f64; 2], occupied: &[[[f64; 3]; 2]], tolerance: f64,
) -> Option<ChainPlan> {
    let [min,max]=stock;
    if !certified_box || !matches!((tool.family,material),(ChainFamily::Timber,ChainStock::Timber)|(ChainFamily::Diamond,ChainStock::Concrete))
        || !tolerance.is_finite() || tolerance<=0.0 || !station.is_finite()
        || !min.into_iter().chain(max).chain(feed).all(f64::is_finite)
        || (0..3).any(|i| max[i]<=min[i] || !(max[i]-min[i]).is_finite())
        || ![tool.kerf,tool.bar_length,tool.max_cut_depth,tool.bar_width,tool.nose_radius,tool.upper_clearance,tool.lower_clearance]
            .into_iter().chain(tool.housing).chain(tool.handle).all(|x|x.is_finite()&&x>tolerance)
        || (tool.nose_radius*2.0-tool.bar_width).abs()>tolerance
        || max[2]-min[2]>tool.max_cut_depth
        || max[2]-min[2]+tool.upper_clearance+tool.lower_clearance+2.0*tool.nose_radius>tool.bar_length
        || feed[0]>min[0]-tool.bar_width/2.0+tolerance || feed[1]<max[0]+tool.bar_width/2.0-tolerance
        || feed[0]<min[0]-tool.bar_width-tolerance || feed[1]>max[0]+tool.bar_width+tolerance || feed[1]<=feed[0]
    { return None; }
    let low=station-tool.kerf/2.0; let high=station+tool.kerf/2.0;
    if !low.is_finite() || !high.is_finite() || low<=min[1]+tolerance || high>=max[1]-tolerance || high<=low {return None;}
    let half=tool.bar_width/2.0; let top=max[2]+tool.upper_clearance; let bottom=top-tool.bar_length;
    let nose_z=bottom+tool.nose_radius;
    let loop_envelope=[[feed[0]-half,low,bottom],[feed[1]+half,high,top]];
    let nose_envelope=[[feed[0]-tool.nose_radius,low,nose_z-tool.nose_radius],[feed[1]+tool.nose_radius,high,nose_z+tool.nose_radius]];
    let housing_envelope=[[feed[0]-tool.housing[0]/2.0,station-tool.housing[1]/2.0,top],[feed[1]+tool.housing[0]/2.0,station+tool.housing[1]/2.0,top+tool.housing[2]]];
    let handle_envelope=[[feed[0]-tool.handle[0]/2.0,station+tool.housing[1]/2.0,top],[feed[1]+tool.handle[0]/2.0,station+tool.housing[1]/2.0+tool.handle[1],top+tool.handle[2]]];
    let valid=|[lo,hi]:[[f64;3];2]| lo.into_iter().chain(hi).all(f64::is_finite) && (0..3).all(|i|lo[i]<hi[i]);
    let intersects=|[a,b]:[[f64;3];2],[c,d]:[[f64;3];2]| (0..3).all(|i| a[i]<=d[i]+tolerance && b[i]>=c[i]-tolerance);
    let envelopes=[loop_envelope,nose_envelope,housing_envelope,handle_envelope];
    if envelopes.iter().any(|e|!valid(*e)) || intersects(housing_envelope,stock) || intersects(handle_envelope,stock)
        || occupied.iter().any(|o|!valid(*o) || envelopes.iter().any(|e|intersects(*e,*o))) {return None;}
    let removed_volume=(max[0]-min[0])*tool.kerf*(max[2]-min[2]);
    if !removed_volume.is_finite()||removed_volume<=0.0{return None;}
    Some(ChainPlan {pieces:[[min,[max[0],low,max[2]]],[[min[0],high,min[2]],max]],loop_envelope,nose_envelope,housing_envelope,handle_envelope,removed_volume})
}
