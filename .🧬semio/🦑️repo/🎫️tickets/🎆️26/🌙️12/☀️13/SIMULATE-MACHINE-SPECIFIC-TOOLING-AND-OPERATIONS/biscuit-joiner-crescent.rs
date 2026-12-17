//! 🌙️ Calibrated near-edge crescent from a horizontal biscuit-joiner blade.
pub type Bounds = [[f64;3];2];
#[derive(Clone, Copy, Debug)]
pub struct Tool {
    pub radius:f64, pub thickness:f64, pub depth:f64, pub travel:f64, pub approach:f64,
    pub edge_web:f64, pub bottom_web:f64, pub guard_width:f64, pub guard_depth:f64,
    pub guard_height:f64, pub fence_width:f64, pub fence_depth:f64,pub fence_height:f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub stock:Bounds,pub datum:[f64;3],
    pub axis:[f64;3],pub retract:[f64;3],pub cut:[f64;3],
    pub wheel:Bounds,pub guard:Bounds,pub fence:Bounds,pub chord:[f64;2],pub volume:f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {Invalid, TimberRequired, Datum, EdgeWeb, BodyWeb, Travel, Obstruction}
fn valid([lo,hi]:Bounds)->bool { (0..3).all(|i|lo[i].is_finite()&&hi[i].is_finite()&&lo[i]<hi[i]&&(hi[i]-lo[i]).is_finite()) }
fn closed_contact([lo,hi]:Bounds,[a,b]:Bounds)->bool { (0..3).all(|i|lo[i]<=b[i]&&hi[i]>=a[i]) }
/// 🪚️ Plans the complete plunge and certifies the retained web at the final crescent.
pub fn plan(stock:Bounds,entry:[f64;3],timber:bool,t:Tool,fixtures:&[Bounds])->Result<Plan,Refusal> {
    let [lo,hi]=stock;
    let [x,y,z]=entry;
    let positive=[t.radius,t.thickness,t.depth,t.travel,t.approach,t.edge_web,t.bottom_web,t.guard_width,t.guard_depth,t.guard_height,t.fence_width,t.fence_depth,t.fence_height];
    if !valid(stock)||fixtures.iter().any(|fixture|!valid(*fixture))||!entry.into_iter().all(f64::is_finite)
        ||!positive.into_iter().all(|n|n.is_finite()&&n>0.0)||t.depth>=t.radius {
        return Err(Refusal::Invalid);
    }
    if !timber {return Err(Refusal::TimberRequired);}
    if (y-lo[1]).abs()>(hi[1]-lo[1])*1e-8 {return Err(Refusal::Datum);}
    let h=t.thickness*0.5;
    let half=(t.depth*(2.0*t.radius-t.depth)).sqrt();
    let x_edge=(half+t.edge_web).max(t.fence_width*0.5);
    if x-lo[0]<x_edge||hi[0]-x<x_edge {return Err(Refusal::EdgeWeb);}
    if z-h-lo[2]<t.bottom_web||hi[2]-z-h<t.bottom_web||hi[1]-lo[1]-t.depth<t.bottom_web {
        return Err(Refusal::BodyWeb);
    }
    if t.depth+t.approach>t.travel||t.fence_depth>hi[1]-lo[1]||t.guard_width<2.0*t.radius {
        return Err(Refusal::Travel);
    }
    let cut=[x,lo[1]+t.depth-t.radius,z];
    let retract=[x,lo[1]-t.approach-t.radius,z];
    let wheel=[[x-t.radius,retract[1]-t.radius,z-h],[x+t.radius,cut[1]+t.radius,z+h]];
    let guard=[[x-t.guard_width*0.5,lo[1]-t.guard_depth,z-t.guard_height*0.5],[x+t.guard_width*0.5,lo[1],z+t.guard_height*0.5]];
    let fence=[[x-t.fence_width*0.5,lo[1],hi[2]],[x+t.fence_width*0.5,lo[1]+t.fence_depth,hi[2]+t.fence_height]];
    let radius=t.radius;
    let remaining=radius-t.depth;
    let volume=(radius*radius*(remaining/radius).acos()-remaining*half)*t.thickness;
    if !volume.is_finite()||volume<=0.0||![wheel,guard,fence].into_iter().all(valid) {return Err(Refusal::Invalid);}
    if fixtures.iter().any(|f|[wheel,guard,fence].into_iter().any(|sweep|closed_contact(sweep,*f))) {
        return Err(Refusal::Obstruction);
    }
    Ok(Plan{stock,datum:[x,lo[1],z],axis:[0.0,0.0,1.0],retract,cut,wheel,guard,fence,chord:[x-half,x+half],volume})
}
