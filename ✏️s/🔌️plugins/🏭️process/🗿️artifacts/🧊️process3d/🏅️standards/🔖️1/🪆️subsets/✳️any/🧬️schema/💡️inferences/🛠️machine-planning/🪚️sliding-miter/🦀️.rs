//! 🪚️ Sliding pivot miter saw on certified aligned timber.
type Bounds=[[f64;3];2];
/// ⚙️ Installed blade, head, slide, clamp, fence and centered table calibration.
#[derive(Clone,Copy,Debug)]
pub struct MiterTool {
 pub radius:f64,pub kerf:f64,pub max_cut_depth:f64,pub max_cut_width:f64,pub max_miter_angle:f64,
 pub slide_travel:f64,pub arm_length:f64,pub pivot_height:f64,pub lower_angle:f64,pub raise_angle:f64,
 pub feed_start:f64,pub feed_end:f64,pub min_clamp:f64,pub min_offcut:f64,pub blade_clearance:f64,
 pub guard_thickness:f64,pub guard_clearance:f64,pub fence_thickness:f64,pub fence_height:f64,
 pub clamp_size:[f64;3],pub arm_width:f64,pub bed_length:f64,pub bed_width:f64,
 pub slot_length:f64,pub slot_width:f64,pub slot_clearance:f64,pub fence_opening:f64,
}
/// 🧭️ Cut station is the plane intersection at stock mid-Y.
#[derive(Clone,Copy,Debug)]
pub struct MiterCut {pub station:f64,pub fence:f64,pub angle:f64}
/// 📐️ Two counterclockwise exact XY sections, extruded from stock bottom to top.
#[derive(Clone,Copy,Debug)]
pub struct MiterPlan {
 pub sections:[[[f64;2];4];2],pub z:[f64;2],pub volumes:[f64;2],pub removed_volume:f64,
 pub blade_sweep:Bounds,pub guard_sweep:Bounds,pub arm_sweep:Bounds,pub clamp:Bounds,pub fence:Bounds,
}
fn valid([a,b]:Bounds)->bool {a.into_iter().chain(b).all(f64::is_finite)&&(0..3).all(|i|a[i]<b[i]&&(b[i]-a[i]).is_finite())}
fn hits([a,b]:Bounds,[c,d]:Bounds,t:f64)->bool {(0..3).all(|i|a[i]<=d[i]+t&&b[i]>=c[i]-t)}
/// 🪚️ Proves full kerf travel, bounded fixture clearance and both exact sloped sections.
pub fn plan_miter(stock:Bounds,certified_timber:bool,t:MiterTool,c:MiterCut,occupied:&[Bounds],tol:f64)->Option<MiterPlan>{
 let [lo,hi]=stock;
 if !certified_timber||!valid(stock)||!tol.is_finite()||tol<=0.0||![c.station,c.fence,c.angle,t.lower_angle,t.raise_angle,t.feed_start,t.feed_end].into_iter().all(f64::is_finite)
  ||![t.radius,t.kerf,t.max_cut_depth,t.max_cut_width,t.max_miter_angle,t.slide_travel,t.arm_length,t.pivot_height,t.min_clamp,t.min_offcut,t.blade_clearance,t.guard_thickness,t.guard_clearance,t.fence_thickness,t.fence_height,t.arm_width,t.bed_length,t.bed_width,t.slot_length,t.slot_width,t.slot_clearance,t.fence_opening].into_iter().chain(t.clamp_size).all(|v|v.is_finite()&&v>tol){return None}
 let [length,width,height]=std::array::from_fn::<_,3,_>(|i|hi[i]-lo[i]);
 if (c.fence-hi[1]).abs()>tol||height>t.max_cut_depth||width>t.max_cut_width||c.angle<0.0||c.angle>t.max_miter_angle||c.angle>=std::f64::consts::FRAC_PI_2
  ||t.feed_end<=t.feed_start||t.feed_end-t.feed_start>t.slide_travel||t.lower_angle>=t.raise_angle||t.raise_angle>0.0||t.lower_angle< -std::f64::consts::FRAC_PI_2{return None}
 let (sn,cs)=c.angle.sin_cos();let ymid=(lo[1]+hi[1])*0.5;let plane=cs*c.station-sn*ymid;let half=t.kerf*0.5;
 let x_at=|y:f64,offset:f64|(plane+offset+sn*y)/cs;
 let l0=x_at(lo[1],-half);let l1=x_at(hi[1],-half);let r0=x_at(lo[1],half);let r1=x_at(hi[1],half);
 if ![l0,l1,r0,r1].into_iter().all(f64::is_finite)||l0.min(l1)-lo[0]<t.min_clamp||hi[0]-r0.max(r1)<t.min_offcut{return None}
 let along=|x:f64,y:f64|(x-c.station)*sn+(y-ymid)*cs;
 let q=[along(l0,lo[1]),along(r0,lo[1]),along(l1,hi[1]),along(r1,hi[1])];
 let qmin=q.into_iter().fold(f64::INFINITY,f64::min);let qmax=q.into_iter().fold(f64::NEG_INFINITY,f64::max);
 if t.feed_start>qmin-t.blade_clearance||t.feed_end<qmax+t.blade_clearance{return None}
 let low=lo[2]+t.pivot_height+t.arm_length*t.lower_angle.sin();let high=lo[2]+t.pivot_height+t.arm_length*t.raise_angle.sin();
 if low-t.radius>=lo[2]-t.blade_clearance||high-t.radius<=hi[2]+t.blade_clearance||low+t.radius<=hi[2]+t.blade_clearance{return None}
 let shift=t.arm_length*(t.raise_angle.cos()-t.lower_angle.cos());let tlo=t.feed_start-t.radius;let thi=t.feed_end+shift+t.radius;
 let guard=[[-half-t.guard_clearance-t.guard_thickness,tlo,hi[2]+t.guard_clearance],[half+t.guard_clearance+t.guard_thickness,thi,high+t.radius+t.guard_thickness]];
 let arm=[[-t.arm_width*0.5,t.feed_start-t.arm_length*t.lower_angle.cos(),low],[t.arm_width*0.5,t.feed_end+shift.max(0.0),lo[2]+t.pivot_height]];
 let blade=[[-half,tlo,low-t.radius],[half,thi,high+t.radius]];
 if t.bed_length<length||t.bed_width<width+t.fence_thickness||t.slot_length<thi-tlo+2.0*t.slot_clearance||t.slot_width<t.kerf+2.0*t.slot_clearance||t.fence_opening<t.kerf+2.0*t.slot_clearance{return None}
 for y in [lo[1],hi[1]] {if x_at(y,-t.slot_width*0.5)<=lo[0]+tol||x_at(y,t.slot_width*0.5)>=hi[0]-tol{return None}}
 for y in [hi[1],hi[1]+t.fence_thickness] {if x_at(y,-t.fence_opening*0.5)<=lo[0]+t.clamp_size[0]+tol||x_at(y,t.fence_opening*0.5)>=hi[0]-tol{return None}}
 let bx=[(lo[0]+hi[0]-t.bed_length)*0.5,(lo[0]+hi[0]+t.bed_length)*0.5];let by=[(lo[1]+hi[1]-t.bed_width)*0.5,(lo[1]+hi[1]+t.bed_width)*0.5];
 let middle=(tlo+thi)*0.5;for n in [-t.slot_width*0.5,t.slot_width*0.5] {for q in [middle-t.slot_length*0.5,middle+t.slot_length*0.5] {let x=c.station+cs*n+sn*q;let y=ymid-sn*n+cs*q;if x<bx[0]||x>bx[1]||y<by[0]||y>by[1]{return None}}}
 let clamp=[[lo[0],hi[1],lo[2]],[lo[0]+t.clamp_size[0],hi[1]+t.clamp_size[1],lo[2]+t.clamp_size[2]]];
 let fence=[[lo[0],c.fence,lo[2]],[hi[0],c.fence+t.fence_thickness,lo[2]+t.fence_height]];
 let local=|[a,b]:Bounds|{let mut out=[[f64::INFINITY;3],[f64::NEG_INFINITY;3]];for x in [a[0],b[0]]{for y in [a[1],b[1]]{for z in [a[2],b[2]]{let v=[(x-c.station)*cs-(y-ymid)*sn,(x-c.station)*sn+(y-ymid)*cs,z];for i in 0..3{out[0][i]=out[0][i].min(v[i]);out[1][i]=out[1][i].max(v[i]);}}}}out};
 if ![guard,arm,blade,clamp,fence].into_iter().all(valid)||[clamp,fence].into_iter().any(|b|hits(local(b),guard,tol)||hits(local(b),arm,tol))||hits(local(clamp),blade,tol){return None}
 for &o in occupied {if !valid(o)||hits(o,stock,tol)||hits(o,clamp,tol)||hits(o,fence,tol)||[guard,arm,blade].into_iter().any(|part|hits(local(o),part,tol)){return None}}
 let sections=[[[lo[0],lo[1]],[l0,lo[1]],[l1,hi[1]],[lo[0],hi[1]]],[[r0,lo[1]],[hi[0],lo[1]],[hi[0],hi[1]],[r1,hi[1]]]];
 let volumes=[((l0-lo[0])+(l1-lo[0]))*0.5*width*height,((hi[0]-r0)+(hi[0]-r1))*0.5*width*height];
 let removed=length*width*height-volumes[0]-volumes[1];if !removed.is_finite()||removed<=0.0{return None}
 Some(MiterPlan {sections,z:[lo[2],hi[2]],volumes,removed_volume:removed,blade_sweep:blade,guard_sweep:guard,arm_sweep:arm,clamp,fence})
}

#[path = "🧱️boundary/🦀️.rs"]
mod boundary;
pub use boundary::sliding_miter_remainders;
