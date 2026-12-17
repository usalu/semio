//! 🔷️ Plans an angled external edge pass with a guided flat-face abrasive wheel.
pub type Point=[f64;3];
pub type Bounds=[Point;2];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Side { MinX, MaxX, MinY, MaxY }

#[derive(Clone,Copy,Debug)]
pub struct Tool {
    pub chamfer_width:f64,
    pub chamfer_depth:f64,
    pub edge_length:f64,
    pub face_radius:f64,
    pub face_thickness:f64,
    pub guard_radius:f64,
    pub guard_setback:f64,
    pub guard_depth:f64,
    pub entry_clearance:f64,
    pub minimum_tilt:f64,
    pub maximum_tilt:f64,
    pub feed_speed:f64,
    pub spindle_hz:f64,
}

#[derive(Clone,Copy,Debug)]
pub struct Witness {
    pub support:Bounds,
    pub travel:Bounds,
    pub locked:bool,
    pub guarded:bool,
    pub extraction_confirmed:bool,
}

#[derive(Clone,Debug)]
pub struct Plan {
    pub side:Side,
    pub stock:Bounds,
    pub sections:[[Point;3];2],
    pub retained_section:[Point;5],
    pub extrusion_axis:Point,
    pub extrusion_length:f64,
    pub feed:Bounds,
    pub wheel:Bounds,
    pub guard:Bounds,
    pub wheel_axis:Point,
    pub tilt:f64,
    pub removed:f64,
    pub retained:f64,
    pub seconds:f64,
}

fn has_extent([lo,hi]:Bounds)->bool{
    lo.into_iter().zip(hi).all(|(a,b)|a.is_finite()&&b.is_finite()&&a<b)
}

fn contains([lo,hi]:Bounds,[a,b]:Bounds)->bool{
    (0..3).all(|i|lo[i]<=a[i]+1e-10&&hi[i]+1e-10>=b[i])
}

fn intersects([lo,hi]:Bounds,[a,b]:Bounds)->bool{
    (0..3).all(|i|hi[i]>=a[i]&&lo[i]<=b[i])
}

fn xys(side:Side)->(usize,usize,f64){
    match side { Side::MinX=>(1,0,1.0),Side::MaxX=>(1,0,-1.0),Side::MinY=>(0,1,1.0),Side::MaxY=>(0,1,-1.0) }
}

fn support_plane([lo,hi]:Bounds,point:Point,axis:Point)->f64{
    (0..3).map(|i|(if axis[i]<0.0{lo[i]}else{hi[i]}-point[i])*axis[i]).sum()
}

/// 🛞️ Checks the face-wheel tilt, full-edge approach, relieved bed and guarded travel.
pub fn plan(stock:Bounds,steel:bool,side:Side,datum:Point,tool:Tool,w:Witness,occupied:&[Bounds])->Result<Plan,&'static str>{
    if !steel{return Err("Material")}
    if ![stock,w.support,w.travel].into_iter().chain(occupied.iter().copied()).all(has_extent)||!datum.into_iter().all(f64::is_finite){
        return Err("Invalid");
    }
    let [lo,hi]=stock;
    let [width,depth,thickness]=std::array::from_fn(|i|hi[i]-lo[i]);
    let (feed,inward,sign)=xys(side);
    let edge=if sign>0.0{lo[inward]}else{hi[inward]};
    if (datum[inward]-edge).abs()>1e-10||(datum[2]-hi[2]).abs()>1e-10||datum[feed]<lo[feed]||datum[feed]>hi[feed]{
        return Err("Edge");
    }
    let length=hi[feed]-lo[feed];
    if !(0.02..=1.0).contains(&tool.edge_length)||(length-tool.edge_length).abs()>1e-10{return Err("Length")}
    if !(0.0005..=0.005).contains(&tool.chamfer_width)||!(0.0005..=0.005).contains(&tool.chamfer_depth)
        ||thickness+1e-10<4.0*tool.chamfer_depth||hi[inward]-lo[inward]<=tool.chamfer_width{
        return Err("Web");
    }
    let bevel=tool.chamfer_width.hypot(tool.chamfer_depth);
    let tilt=tool.chamfer_depth.atan2(tool.chamfer_width);
    if tool.chamfer_depth>tool.chamfer_width||!(tool.minimum_tilt..=tool.maximum_tilt).contains(&tilt){return Err("Tilt")}
    let speed=2.0*std::f64::consts::PI*tool.face_radius*tool.spindle_hz;
    let outer_lip=tool.chamfer_width*tool.chamfer_depth/bevel;
    if ![tool.face_radius,tool.face_thickness,tool.guard_radius,tool.guard_setback,tool.guard_depth,tool.entry_clearance,tool.spindle_hz,tool.feed_speed]
        .into_iter().all(|v|v.is_finite()&&v>0.0)||!(1.0..=20.0).contains(&speed)||!(0.001..=0.040).contains(&tool.feed_speed)
        ||tool.face_radius<bevel||tool.guard_radius<tool.face_radius||tool.guard_setback<tool.face_thickness||tool.guard_setback<=outer_lip{
        return Err("Tool");
    }
    if !w.locked||!w.guarded||!w.extraction_confirmed{return Err("Fixture")}
    if (w.support[1][2]-lo[2]).abs()>1e-10||(0..2).any(|axis|{
        let relief=(hi[axis]-lo[axis])*0.2;
        w.support[0][axis]>lo[axis]+relief||w.support[1][axis]<hi[axis]-relief
    }){return Err("Support")}
    let at=|s:f64,u:f64,z:f64|{
        let mut p=[0.0,0.0,z];
        p[feed]=lo[feed]+s;
        p[inward]=edge+sign*u;
        p
    };
    let section=|s|[at(s,0.0,hi[2]),at(s,tool.chamfer_width,hi[2]),at(s,0.0,hi[2]-tool.chamfer_depth)];
    let sections=[section(0.0),section(length)];
    let outside=hi[inward]-lo[inward];
    let mut retained_section=[at(0.0,0.0,lo[2]),at(0.0,outside,lo[2]),at(0.0,outside,hi[2]),
        at(0.0,tool.chamfer_width,hi[2]),at(0.0,0.0,hi[2]-tool.chamfer_depth)];
    if (feed==0)==(sign<0.0){retained_section.reverse();}
    let mut extrusion_axis=[0.0;3];
    extrusion_axis[feed]=1.0;
    let n=[-tool.chamfer_depth/bevel,tool.chamfer_width/bevel];
    let tangent=[n[1],-n[0]];
    let mut wheel_axis=[0.0,0.0,n[1]];
    wheel_axis[inward]=sign*n[0];
    let center_u=tool.chamfer_width/2.0;
    let center_z=hi[2]-tool.chamfer_depth/2.0;
    let center=at(0.0,center_u,center_z);
    if support_plane(w.support,center,wheel_axis)>=0.0{return Err("Support")}
    let overrun=tool.face_radius+tool.entry_clearance;
    let envelope=|radius:f64,offset:f64,depth:f64|{
        let mut a=[f64::INFINITY;3];let mut b=[f64::NEG_INFINITY;3];
        for s in [-overrun-radius,length+overrun+radius]{
            for tangent_distance in [-radius,radius]{
                for distance in [offset,offset+depth]{
                    let p=at(s,center_u+tangent[0]*tangent_distance+n[0]*distance,center_z+tangent[1]*tangent_distance+n[1]*distance);
                    for i in 0..3{a[i]=a[i].min(p[i]);b[i]=b[i].max(p[i]);}
                }
            }
        }
        [a,b]
    };
    let wheel=envelope(tool.face_radius,0.0,tool.face_thickness);
    let guard=envelope(tool.guard_radius,tool.guard_setback,tool.guard_depth);
    if !contains(w.travel,wheel)||!contains(w.travel,guard){return Err("Travel")}
    if occupied.iter().copied().any(|b|{
        let projected=support_plane(b,center,wheel_axis);
        (projected>=0.0&&intersects(b,wheel))||(projected>=tool.guard_setback&&intersects(b,guard))
    }){return Err("Obstruction")}
    let removed=tool.chamfer_width*tool.chamfer_depth*length/2.0;
    Ok(Plan{side,stock,sections,retained_section,extrusion_axis,extrusion_length:length,feed:[at(-overrun,center_u,center_z),at(length+overrun,center_u,center_z)],
        wheel,guard,wheel_axis,tilt,removed,retained:width*depth*thickness-removed,seconds:(length+2.0*overrun)/tool.feed_speed})
}
