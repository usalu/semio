//! 💎️ Handheld diamond power-cutter crosscut on supported certified concrete.

type Bounds=[[f64;3];2];
/// ⚙️ Installed diamond wheel, full-stroke rating, body, handle and guarding.
#[derive(Clone,Copy,Debug)]
pub struct DiamondPowerTool {
 pub radius:f64,pub kerf:f64,pub exposure:f64,pub max_depth:f64,pub max_travel:f64,pub min_side:f64,
 pub guard_half_width:f64,pub guard_thickness:f64,pub guard_start_z:f64,pub head_size:[f64;3],pub head_offset:[f64;3],
 pub handle_size:[f64;3],pub handle_offset:[f64;3],pub support_clearance:f64,pub min_support:f64,
}
/// 🪚️ Certified pieces and full tool sweeps in world-aligned coordinates.
#[derive(Clone,Debug)]
pub struct DiamondPowerPlan {pub stock_bounds:[[f64;3];2],pub pieces:[Bounds;2],pub blade_centers:[[f64;3];2],pub blade_sweep:Bounds,pub guard_sweep:Bounds,pub head_sweep:Bounds,pub handle_sweep:Bounds,pub removed:f64}
fn valid([a,b]:Bounds,t:f64)->bool{(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&b[i]-a[i]>t)}
fn hit([a,b]:Bounds,[c,d]:Bounds,t:f64)->bool{(0..3).all(|i|a[i]<=d[i]+t&&b[i]>=c[i]-t)}
/// 🚧️ Admits a straight complete positive-Y cut with independent support on both pieces.
pub fn plan_diamond_power(stock:Bounds,concrete:bool,tool:DiamondPowerTool,station:f64,feed:[f64;2],supports:[Bounds;2],occupied:&[Bounds],t:f64)->Option<DiamondPowerPlan>{
 let [min,max]=stock;let DiamondPowerTool{radius,kerf,exposure,max_depth,max_travel,min_side,guard_half_width,guard_thickness,guard_start_z,head_size,head_offset,handle_size,handle_offset,support_clearance,min_support}=tool;let [start,end]=feed;
 if !concrete||!t.is_finite()||t<=0.0||!valid(stock,t)||![station,start,end].into_iter().chain(head_offset).chain(handle_offset).all(f64::is_finite)||![radius,kerf,exposure,max_depth,max_travel,min_side,guard_half_width,guard_thickness,guard_start_z,support_clearance,min_support].into_iter().chain(head_size).chain(handle_size).all(|x|x.is_finite()&&x>t)||exposure>=radius||max_depth>exposure+t||max[2]-min[2]>max_depth+t||end<=start||end-start>max_travel||guard_half_width<=kerf/2.0{return None;}
 let half=kerf/2.0;let left=station-half;let right=station+half;if left-min[0]<min_side||max[0]-right<min_side{return None;}
 let spindle_z=max[2]+radius-exposure;let chord=(radius*radius-(radius-exposure).powi(2)).sqrt();if !chord.is_finite()||start+chord>min[1]-t||end-chord<max[1]+t{return None;}
 for (i,[a,b]) in supports.into_iter().enumerate(){if !valid([a,b],t)||(b[2]-min[2]).abs()>t||a[1]>min[1]+t||b[1]<max[1]-t||b[0]-a[0]<min_support||a[0]<min[0]-t||b[0]>max[0]+t||if i==0 {b[0]>left-support_clearance}else{a[0]<right+support_clearance}{return None;}}
 let swept=|x:[f64;2],y:[f64;2],z:[f64;2]|[[x[0],start+y[0],z[0]],[x[1],end+y[1],z[1]]];
 let blade_sweep=swept([station-half,station+half],[-radius,radius],[spindle_z-radius,spindle_z+radius]);let guard_sweep=swept([station-guard_half_width,station+guard_half_width],[-radius-guard_thickness,radius+guard_thickness],[max[2]+guard_start_z,spindle_z+radius+guard_thickness]);
 let component=|offset:[f64;3],size:[f64;3]|swept([station+offset[0]-size[0]/2.0,station+offset[0]+size[0]/2.0],[offset[1]-size[1]/2.0,offset[1]+size[1]/2.0],[spindle_z+offset[2]-size[2]/2.0,spindle_z+offset[2]+size[2]/2.0]);let head_sweep=component(head_offset,head_size);let handle_sweep=component(handle_offset,handle_size);
 if head_sweep[0][2]<max[2]+t||handle_sweep[0][2]<max[2]+t||hit(head_sweep,guard_sweep,t)||![blade_sweep,guard_sweep,head_sweep,handle_sweep].into_iter().all(|b|valid(b,t)){return None;}
 if supports.into_iter().chain(occupied.iter().copied()).any(|b|!valid(b,t)||[blade_sweep,guard_sweep,head_sweep,handle_sweep].into_iter().any(|a|hit(a,b,t))){return None;}
 let pieces=[[min,[left,max[1],max[2]]],[[right,min[1],min[2]],max]];let removed=kerf*(max[1]-min[1])*(max[2]-min[2]);if !removed.is_finite()||removed<=0.0{return None;}
 Some(DiamondPowerPlan{stock_bounds:stock,pieces,blade_centers:[[station,start,spindle_z],[station,end,spindle_z]],blade_sweep,guard_sweep,head_sweep,handle_sweep,removed})
}
