//! 🪚️ Zero-miter pivoting cold saw on a certified aligned steel bar.
#[derive(Clone, Copy, Debug)]
pub struct ColdSawSettings {
 pub blade_radius:f64,pub kerf:f64,pub pivot:[f64;2],pub arm_length:f64,
 pub spindle_radius:f64,pub spindle_width:f64,pub guard_width:f64,pub guard_height:f64,
 pub arm_width:f64,pub pivot_size:[f64;3],pub max_width:f64,pub max_height:f64,
 pub min_clamp_length:f64,pub min_offcut_length:f64,pub vise_clearance:f64,pub jaw_thickness:f64,
 pub slot_y:f64,pub slot_width:f64,pub slot_x:[f64;2],pub slot_clearance:f64,
}
#[derive(Clone, Copy, Debug)]
pub struct ColdSawCut {pub station:f64,pub clamp_to:f64,pub start_angle:f64,pub end_angle:f64,pub miter_angle:f64}
#[derive(Clone, Copy, Debug)]
pub struct ColdSawPlan {
 pub pieces:[[[f64;3];2];2],pub blade_centers:[[f64;3];2],pub wheel:[[f64;3];2],
 pub spindle:[[f64;3];2],pub guard:[[f64;3];2],pub arm:[[f64;3];2],pub pivot:[[f64;3];2],
 pub jaws:[[[f64;3];2];2],pub removed_volume:f64,
}
/// 🪚️ Proves an entire rectangular section lies inside the final blade disk, and clears all machine envelopes.
pub fn plan_cold_saw(stock:[[f64;3];2],certified_mild_steel_box:bool,m:ColdSawSettings,c:ColdSawCut,occupied:&[[[f64;3];2]],tolerance:f64)->Option<ColdSawPlan> {
 let [lo,hi]=stock;
 if !certified_mild_steel_box||!tolerance.is_finite()||tolerance<=0.0
  || !lo.into_iter().chain(hi).chain(m.pivot).chain(m.pivot_size).chain(m.slot_x).chain([m.slot_y,c.station,c.clamp_to,c.start_angle,c.end_angle,c.miter_angle]).all(f64::is_finite)
  || (0..3).any(|i|hi[i]<=lo[i]||!(hi[i]-lo[i]).is_finite())
  || ![m.blade_radius,m.kerf,m.arm_length,m.spindle_radius,m.spindle_width,m.guard_width,m.guard_height,m.arm_width,m.max_width,m.max_height,m.min_clamp_length,m.min_offcut_length,m.vise_clearance,m.jaw_thickness,m.slot_width,m.slot_clearance].into_iter().chain(m.pivot_size).all(|v|v.is_finite()&&v>tolerance)
  || m.spindle_radius>=m.blade_radius||hi[0]-lo[0]>m.max_width||hi[2]-lo[2]>m.max_height
  || c.miter_angle!=0.0||c.start_angle< -std::f64::consts::FRAC_PI_2||c.end_angle>0.0||c.start_angle>=c.end_angle {return None;}
 let left=c.station-m.kerf/2.0;let right=c.station+m.kerf/2.0;
 if left<=lo[1]+tolerance||right>=hi[1]-tolerance||right<=left||c.clamp_to-lo[1]<m.min_clamp_length||c.clamp_to>left-m.vise_clearance||hi[1]-right<m.min_offcut_length {return None;}
 let center=|a:f64|[m.pivot[0]+m.arm_length*a.sin(),m.pivot[1]-m.arm_length*a.cos()];let start=center(c.start_angle);let end=center(c.end_angle);
 if !start.into_iter().chain(end).all(f64::is_finite){return None;}
 let dx=start[0]-start[0].clamp(lo[0],hi[0]);let dz=start[1]-start[1].clamp(lo[2],hi[2]);
 if dx.hypot(dz)<=m.blade_radius+tolerance||[[lo[0],lo[2]],[lo[0],hi[2]],[hi[0],lo[2]],[hi[0],hi[2]]].into_iter().any(|q|(q[0]-end[0]).hypot(q[1]-end[1])>=m.blade_radius-tolerance){return None;}
 let [x0,z1]=start;let [x1,z0]=end;let r=m.blade_radius;let y=c.station;
 let wheel=[[x0-r,left,z0-r],[x1+r,right,z1+r]];
 if m.slot_x[0]>x0-r||m.slot_x[1]<x1+r||m.slot_y-m.slot_width/2.0>left-m.slot_clearance||m.slot_y+m.slot_width/2.0<right+m.slot_clearance{return None;}
 let spindle=[[x0-m.spindle_radius,y-m.spindle_width/2.0,z0-m.spindle_radius],[x1+m.spindle_radius,y+m.spindle_width/2.0,z1+m.spindle_radius]];
 let guard=[[x0-r,y-m.guard_width/2.0,z0],[x1+r,y+m.guard_width/2.0,z1+r+m.guard_height]];
 let arm=[[x0-m.arm_width/2.0,y-m.arm_width/2.0,z0-m.arm_width/2.0],[m.pivot[0]+m.arm_width/2.0,y+m.arm_width/2.0,m.pivot[1]]];
 let pivot=[[m.pivot[0]-m.pivot_size[0]/2.0,y-m.pivot_size[1]/2.0,m.pivot[1]-m.pivot_size[2]/2.0],[m.pivot[0]+m.pivot_size[0]/2.0,y+m.pivot_size[1]/2.0,m.pivot[1]+m.pivot_size[2]/2.0]];
 let jaws=[[[lo[0]-m.jaw_thickness,lo[1],lo[2]],[lo[0],c.clamp_to,hi[2]]],[[hi[0],lo[1],lo[2]],[hi[0]+m.jaw_thickness,c.clamp_to,hi[2]]]];
 let valid=|[a,b]:[[f64;3];2]|a.into_iter().chain(b).all(f64::is_finite)&&(0..3).all(|i|a[i]<b[i]);
 let hits=|[a,b]:[[f64;3];2],[c,d]:[[f64;3];2]|(0..3).all(|i|a[i]<=d[i]+tolerance&&b[i]>=c[i]-tolerance);
 let parts=[wheel,spindle,guard,arm,pivot,jaws[0],jaws[1]];
 if parts.iter().any(|v|!valid(*v))||[spindle,guard,arm,pivot].iter().any(|v|hits(*v,stock))||jaws.iter().any(|j|hits(wheel,*j))||occupied.iter().any(|v|!valid(*v)||parts.iter().any(|p|hits(*p,*v))){return None;}
 let removed_volume=(hi[0]-lo[0])*m.kerf*(hi[2]-lo[2]);if !removed_volume.is_finite()||removed_volume<=0.0{return None;}
 Some(ColdSawPlan {pieces:[[lo,[hi[0],left,hi[2]]],[[lo[0],right,lo[2]],hi]],blade_centers:[[start[0],y,start[1]],[end[0],y,end[1]]],wheel,spindle,guard,arm,pivot,jaws,removed_volume})
}
