//! 🛠️ Plans an insert face mill above a supported and clamped metal rectangle.

pub type Point = [f64; 3];
pub type Bounds = [Point; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    MildSteel,
    Aluminum,
    Unsupported,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub cutter_diameter: f64,
    pub cut_depth: f64,
    pub table_width: f64,
    pub table_depth: f64,
    pub maximum_pass_depth: f64,
    pub minimum_overlap: f64,
    pub cutter_height: f64,
    pub arbor_radius: f64,
    pub arbor_height: f64,
    pub entry_clearance: f64,
    pub retract_height: f64,
    pub feed_speed: f64,
    pub retract_speed: f64,
    pub spindle_hz: f64,
    pub inserts: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub table: Bounds,
    pub support: Bounds,
    pub jaws: [Bounds; 2],
    pub spindle_travel: Bounds,
    pub jaws_locked: bool,
    pub coolant_flow: bool,
    pub chip_guard: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Engage,
    Retract,
    FacePass,
    StepAcross,
    ReturnAboveStock,
}

#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub movement: Movement,
    pub from: Point,
    pub to: Point,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub retained: Bounds,
    pub removed: Bounds,
    pub motions: Vec<Motion>,
    pub pass_depths: Vec<f64>,
    pub lanes: usize,
    pub volume_removed: f64,
    pub volume_retained: f64,
    pub seconds: f64,
}

fn positive(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

fn valid_bounds([lo,hi]: Bounds) -> bool {
    lo.into_iter().zip(hi).all(|(a,b)|a.is_finite()&&b.is_finite()&&a<b)
}

fn contains([lo,hi]: Bounds, [a,b]: Bounds) -> bool {
    (0..3).all(|i|lo[i]<=a[i]+1e-10&&hi[i]+1e-10>=b[i])
}

fn contact(a:f64,b:f64)->bool {
    (a-b).abs()<=1e-10
}

fn segment_bounds([x,y,z]:Point,[a,b,c]:Point)->Bounds {
    [[x.min(a),y.min(b),z.min(c)],[x.max(a),y.max(b),z.max(c)]]
}

fn envelope(motion:Motion,radius:f64,z_offset:f64,height:f64)->Bounds {
    let [a,b]=segment_bounds(motion.from,motion.to);
    [[a[0]-radius,a[1]-radius,a[2]+z_offset],[b[0]+radius,b[1]+radius,b[2]+z_offset+height]]
}

fn hits(motion:Motion,obstacle:Bounds,radius:f64,z_offset:f64,height:f64)->bool {
    let [a,b]=segment_bounds(motion.from,motion.to);
    let [lo,hi]=obstacle;
    if hi[2]<a[2]+z_offset||lo[2]>b[2]+z_offset+height{return false}
    let dx=(lo[0]-b[0]).max(a[0]-hi[0]).max(0.0);
    let dy=(lo[1]-b[1]).max(a[1]-hi[1]).max(0.0);
    dx.hypot(dy)<=radius
}

fn append(motions:&mut Vec<Motion>,movement:Movement,from:Point,to:Point) {
    if from!=to{motions.push(Motion{movement,from,to});}
}

/// 🧰️ Checks the cutter, stepped motion, clamped jaws, table, retained web and collision envelopes.
pub fn plan(stock:Bounds,material:Material,datum:Point,m:Settings,w:Witness,occupied:&[Bounds])->Result<Plan,&'static str>{
    if material==Material::Unsupported{return Err("Material")}
    if !valid_bounds(stock)||![w.table,w.support,w.spindle_travel,w.jaws[0],w.jaws[1]].into_iter().all(valid_bounds)
        ||!occupied.iter().copied().all(valid_bounds)||!datum.into_iter().all(f64::is_finite){
        return Err("Invalid");
    }
    if !w.jaws_locked||!w.coolant_flow||!w.chip_guard{return Err("Setup")}
    let [lo,hi]=stock;
    let [width,depth,thickness]=std::array::from_fn(|i|hi[i]-lo[i]);
    if !contact(datum[2],hi[2])||(0..2).any(|axis|datum[axis]<lo[axis]||datum[axis]>hi[axis]){
        return Err("Datum");
    }
    if !(0.0005..=0.010).contains(&m.cut_depth)||width<0.0199999999||depth<0.0199999999||thickness-m.cut_depth<0.0199999999{
        return Err("Cut");
    }
    if !(0.02..=0.2).contains(&m.cutter_diameter)||!(0.0005..=0.003).contains(&m.maximum_pass_depth)
        || !(5.0..=120.0).contains(&m.spindle_hz)||!(2.0..=16.0).contains(&m.inserts)||m.inserts.fract()!=0.0
        || ![m.minimum_overlap,m.cutter_height,m.arbor_radius,m.arbor_height,m.entry_clearance,m.retract_height,m.feed_speed,m.retract_speed].into_iter().all(positive)
        || m.arbor_radius>m.cutter_diameter/2.0||m.minimum_overlap>=m.cutter_diameter{
        return Err("Tool");
    }
    let surface_speed=std::f64::consts::PI*m.cutter_diameter*m.spindle_hz;
    let chip_load=m.feed_speed/(m.spindle_hz*m.inserts);
    if !(0.3..=8.0).contains(&surface_speed)||!(0.000025..=0.00025).contains(&chip_load){
        return Err("Tool");
    }
    if !contact(w.support[0][2],w.table[1][2])||!contact(w.support[1][2],lo[2])
        ||(0..2).any(|i|w.support[0][i]>lo[i]+1e-10||w.support[1][i]<hi[i]-1e-10){
        return Err("Support");
    }
    if !positive(m.table_width)||!positive(m.table_depth)||w.table[1][0]-w.table[0][0]>m.table_width+1e-10
        ||w.table[1][1]-w.table[0][1]>m.table_depth+1e-10
        ||[w.support,w.jaws[0],w.jaws[1]].iter().any(|b|!contains(w.table,[[b[0][0],b[0][1],w.table[0][2]],[b[1][0],b[1][1],w.table[1][2]]]))
        { return Err("Table"); }
    let final_z=hi[2]-m.cut_depth;
    let [low_jaw,high_jaw]=w.jaws;
    if !contact(low_jaw[1][1],lo[1])||!contact(high_jaw[0][1],hi[1])||w.jaws.into_iter().any(|[a,b]|{
        !contact(a[2],w.table[1][2])||b[2]>final_z-0.001||b[2]-lo[2]<0.004
            ||hi[0].min(b[0])-lo[0].max(a[0])<width/2.0
    }){
        return Err("Jaw");
    }
    let level_count=(m.cut_depth/m.maximum_pass_depth).ceil() as usize;
    let lane_pitch=m.cutter_diameter-m.minimum_overlap;
    let across=(depth/lane_pitch).ceil();
    if across>128.0{return Err("Tool")}
    let lanes=across as usize+1;
    let pass_depths=(1..=level_count).map(|i|(i as f64*m.maximum_pass_depth).min(m.cut_depth)).collect::<Vec<_>>();
    let radius=m.cutter_diameter/2.0;
    let left=lo[0]-radius-m.entry_clearance;
    let right=hi[0]+radius+m.entry_clearance;
    let raised=hi[2]+m.retract_height;
    let entry=[left,lo[1],raised];
    let mut previous=entry;
    let mut motions=Vec::new();
    for &pass in &pass_depths {
        let face=hi[2]-pass;
        append(&mut motions,Movement::ReturnAboveStock,previous,[left,previous[1],raised]);
        append(&mut motions,Movement::ReturnAboveStock,[left,previous[1],raised],entry);
        let mut start=[left,lo[1],face];
        append(&mut motions,Movement::Engage,entry,start);
        for lane in 0..lanes {
            let at=[start[0],lo[1]+depth*lane as f64/(lanes-1) as f64,face];
            append(&mut motions,Movement::StepAcross,start,at);
            start=[if lane%2==0{right}else{left},at[1],face];
            append(&mut motions,Movement::FacePass,at,start);
        }
        previous=[start[0],start[1],raised];
        append(&mut motions,Movement::Retract,start,previous);
    }
    let heads=[(radius,0.0,m.cutter_height),(m.arbor_radius,m.cutter_height,m.arbor_height)];
    let obstacles=occupied.iter().chain(w.jaws.iter()).chain([&w.support,&w.table]);
    let obstacles=obstacles.collect::<Vec<_>>();
    let mut seconds=0.0;
    for motion in &motions {
        for (radius,offset,height) in heads {
            if !contains(w.spindle_travel,envelope(*motion,radius,offset,height)){return Err("Travel")}
            if obstacles.iter().any(|&&b|hits(*motion,b,radius,offset,height)){return Err("Obstruction")}
        }
        let length=(0..3).map(|i|(motion.from[i]-motion.to[i]).abs()).sum::<f64>();
        let speed=if motion.movement==Movement::FacePass{m.feed_speed}else{m.retract_speed};
        seconds+=length/speed;
    }
    let removed=[[lo[0],lo[1],final_z],hi];
    let retained=[lo,[hi[0],hi[1],final_z]];
    Ok(Plan{retained,removed,motions,pass_depths,lanes,volume_removed:width*depth*m.cut_depth,
        volume_retained:width*depth*(thickness-m.cut_depth),seconds})
}
