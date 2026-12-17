//! 💎️ Square crosscut with a tangent continuous wire and four axle-Z sheaves.

/// 🪢️ Fixed rig dimensions and one resolved carriage station.
#[derive(Clone, Copy, Debug)]
pub struct DiamondWireRig {
    pub wire_diameter:f64,
    pub wire_span:f64,
    pub max_section:f64,
    pub station:f64,
    pub guide_y:[f64;2],
    pub return_x:f64,
    pub guide_pitch_radius:f64,
    pub drive_pitch_radius:f64,
    pub guide_width:f64,
    pub drive_width:f64,
    pub drive_housing:[f64;3],
    pub side_clearance:f64,
    pub approach_z:f64,
    pub finish_z:f64,
    pub rail_half_width:f64,
}

/// 🛞️ A fixed XY pitch circle whose axle is parallel to Z.
#[derive(Clone, Copy, Debug)]
pub struct WireSheave {
    pub center:[f64;2],
    pub pitch_radius:f64,
    pub width:f64,
    pub driven:bool,
}

/// 💎️ Exact output boxes and conservative, separately addressable physical sweeps.
#[derive(Clone, Copy, Debug)]
pub struct DiamondWirePlan {
    pub rig:DiamondWireRig,
    pub pieces:[[[f64;3];2];2],
    pub cut_wire:[[f64;3];2],
    pub return_wire:[[f64;3];2],
    pub connectors:[[[f64;3];2];2],
    pub sheaves:[WireSheave;4],
    pub sheave_sweeps:[[[f64;3];2];4],
    pub drive_housing_sweep:[[f64;3];2],
    pub rails:[[[f64;3];2];4],
    pub removed_volume:f64,
}

/// 💎️ Fits one descending, tangent, closed-loop cut on a certified aligned concrete box.
pub fn plan_diamond_wire(stock:[[f64;3];2],certified_concrete_box:bool,rig:DiamondWireRig,occupied:&[[[f64;3];2]],tolerance:f64) -> Option<DiamondWirePlan> {
    let [min,max]=stock;
    let DiamondWireRig {wire_diameter,wire_span,max_section,station,guide_y:[g0,g1],return_x,
        guide_pitch_radius:r,drive_pitch_radius:drive,guide_width,drive_width,drive_housing,side_clearance,
        approach_z,finish_z,rail_half_width:rail}=rig;
    if !certified_concrete_box || !tolerance.is_finite() || tolerance<=0.0
        || !min.into_iter().chain(max).chain([station,g0,g1,return_x,approach_z,finish_z]).all(f64::is_finite)
        || (0..3).any(|i|max[i]<=min[i]||!(max[i]-min[i]).is_finite())
        || ![wire_diameter,wire_span,max_section,r,drive,guide_width,drive_width,side_clearance,rail].into_iter().chain(drive_housing).all(|v|v.is_finite()&&v>tolerance) {return None;}
    let half=wire_diameter/2.0;
    let left=station-half;let right=station+half;
    let drive_y=g0-r+drive;
    let top_y=g1+r;let bottom_y=g0-r;
    if r-half<=tolerance || drive-half<=tolerance || guide_width<wire_diameter || drive_width<wire_diameter
        || g1<=g0 || g1-g0>wire_span || (0..3).any(|i|max[i]-min[i]>max_section)
        || g0+r+half>min[1]-side_clearance || g1-r-half<max[1]+side_clearance
        || return_x-station<=r+r.max(drive)+tolerance || g1-drive_y<=tolerance
        || approach_z<max[2]+half || finish_z>min[2]-half || approach_z<=finish_z
        || left<=min[0]+tolerance || right>=max[0]-tolerance || right<=left {return None;}
    let sheaves=[
        WireSheave {center:[station+r,g0],pitch_radius:r,width:guide_width,driven:false},
        WireSheave {center:[station+r,g1],pitch_radius:r,width:guide_width,driven:false},
        WireSheave {center:[return_x-r,g1],pitch_radius:r,width:guide_width,driven:false},
        WireSheave {center:[return_x-drive,drive_y],pitch_radius:drive,width:drive_width,driven:true},
    ];
    let cut_wire=[[left,g0-half,finish_z-half],[right,g1+half,approach_z+half]];
    let return_wire=[[return_x-half,drive_y-half,finish_z-half],[return_x+half,g1+half,approach_z+half]];
    let connectors=[
        [[station+r-half,bottom_y-half,finish_z-half],[return_x-drive+half,bottom_y+half,approach_z+half]],
        [[station+r-half,top_y-half,finish_z-half],[return_x-r+half,top_y+half,approach_z+half]],
    ];
    let sheave_sweeps=sheaves.map(|wheel|{
        let [x,y]=wheel.center;let extent=wheel.pitch_radius+half;
        [[x-extent,y-extent,finish_z-wheel.width/2.0],[x+extent,y+extent,approach_z+wheel.width/2.0]]
    });
    let rail_bounds=|y:f64|[[station+r-rail,y-rail,finish_z-guide_width/2.0],[station+r+rail,y+rail,approach_z+guide_width/2.0]];
    let return_rail=|y:f64,width:f64|[[return_x+half,y-rail,finish_z-width/2.0],[return_x+half+2.0*rail,y+rail,approach_z+width/2.0]];
    let rails=[rail_bounds(g0-r-rail),rail_bounds(g1+r+rail),return_rail(g1,guide_width),return_rail(drive_y,drive_width)];
    let [housing_x,housing_y,housing_z]=drive_housing;
    let drive_housing_sweep=[[return_x-drive-housing_x/2.0,drive_y-housing_y/2.0,finish_z+drive_width/2.0],
        [return_x-drive+housing_x/2.0,drive_y+housing_y/2.0,approach_z+drive_width/2.0+housing_z]];
    let valid=|[a,b]:[[f64;3];2]|a.into_iter().chain(b).all(f64::is_finite)&&(0..3).all(|i|a[i]<b[i]);
    let hits=|[a,b]:[[f64;3];2],[c,d]:[[f64;3];2]|(0..3).all(|i|a[i]<=d[i]+tolerance&&b[i]>=c[i]-tolerance);
    let parts=[cut_wire,return_wire,connectors[0],connectors[1],sheave_sweeps[0],sheave_sweeps[1],sheave_sweeps[2],sheave_sweeps[3],drive_housing_sweep,rails[0],rails[1],rails[2],rails[3]];
    if parts.iter().any(|e|!valid(*e)) || parts[1..].iter().any(|e|hits(*e,stock))
        || occupied.iter().any(|o|!valid(*o)||parts.iter().any(|e|hits(*e,*o))) {return None;}
    let removed_volume=wire_diameter*(max[1]-min[1])*(max[2]-min[2]);
    if !removed_volume.is_finite()||removed_volume<=0.0 {return None;}
    Some(DiamondWirePlan {rig,pieces:[[min,[left,max[1],max[2]]],[[right,min[1],min[2]],max]],
        cut_wire,return_wire,connectors,sheaves,sheave_sweeps,drive_housing_sweep,rails,removed_volume})
}
