//! ⚙️ Upright abrasive parting wheel with independently modeled guard and handheld rig.
type Bounds=[[f64;3];2];
/// 🪚️ Installed wheel, guard, spindle, body, handle and clamping calibration.
#[derive(Clone,Copy,Debug)]
pub struct GrinderTool{
 pub wheel_radius:f64,pub kerf:f64,pub max_cut_depth:f64,pub exposure:f64,pub max_travel:f64,
 pub min_clamp:f64,pub min_offcut:f64,pub approach_clearance:f64,pub guard_thickness:f64,pub guard_half_width:f64,
 pub spindle_radius:f64,pub spindle_reach:f64,pub body_size:[f64;3],pub body_offset:[f64;3],
 pub handle_size:[f64;3],pub handle_offset:[f64;3],pub clamp_length:f64,pub clamp_height:f64,pub clamp_overhang:f64,
}
/// 🧭️ Fixed +X wheel axle and positive Y traverse.
#[derive(Clone,Copy,Debug)]
pub struct GrinderPass{pub station:f64,pub feed:[f64;2]}
/// 📐️ Two exact retained boxes and distinct physical swept envelopes.
#[derive(Clone,Copy,Debug)]
pub struct GrinderPlan{
 pub pieces:[Bounds;2],pub wheel_axis:[f64;3],pub centers:[[f64;3];2],pub wheel:Bounds,pub guard:Bounds,
 pub spindle:Bounds,pub body:Bounds,pub handle:Bounds,pub clamp:Bounds,pub removed_volume:f64,
}
fn valid([a,b]:Bounds)->bool {a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&(y-x).is_finite()&&y>x)}
fn hits([a,b]:Bounds,[c,d]:Bounds,t:f64)->bool {(0..3).all(|i|a[i]<=d[i]+t&&b[i]>=c[i]-t)}
/// 🚧️ Certifies full parting of an aligned mild-steel box and conservative rig clearance.
pub fn plan_grinder_parting(stock:Bounds,certified_mild_steel:bool,t:GrinderTool,pass:GrinderPass,occupied:&[Bounds],tol:f64)->Option<GrinderPlan>{
 let [lo,hi]=stock;let [start,end]=pass.feed;
 let dims=[t.wheel_radius,t.kerf,t.max_cut_depth,t.exposure,t.max_travel,t.min_clamp,t.min_offcut,t.approach_clearance,t.guard_thickness,t.guard_half_width,t.spindle_radius,t.spindle_reach,t.clamp_length,t.clamp_height,t.clamp_overhang];
 if !certified_mild_steel||!valid(stock)||!tol.is_finite()||tol<=0.0||![pass.station,start,end].into_iter().chain(t.body_offset).chain(t.handle_offset).all(f64::is_finite)||!dims.into_iter().chain(t.body_size).chain(t.handle_size).all(|x|x.is_finite()&&x>tol){return None}
 let height=hi[2]-lo[2];
 if t.exposure>=t.wheel_radius||t.exposure<=height+tol||height>t.max_cut_depth||t.spindle_radius>=t.wheel_radius||t.spindle_reach<=t.kerf*0.5||end<=start||end-start>t.max_travel||t.guard_half_width<=t.kerf*0.5+tol{return None}
 let left=pass.station-t.kerf*0.5;let right=pass.station+t.kerf*0.5;let chord=(t.exposure*(2.0*t.wheel_radius-t.exposure)).sqrt();
 if left-lo[0]<t.min_clamp||hi[0]-right<t.min_offcut||lo[0]+t.clamp_length>=left-tol||start+chord+t.approach_clearance>lo[1]-tol||end-chord-t.approach_clearance<hi[1]+tol{return None}
 let z=hi[2]+t.wheel_radius-t.exposure;let gr=t.wheel_radius+t.guard_thickness;
 let sweep=|x:[f64;2],y:[f64;2],z:[f64;2]|[[x[0],start+y[0],z[0]],[x[1],end+y[1],z[1]]];
 let wheel=sweep([left,right],[-t.wheel_radius,t.wheel_radius],[z-t.wheel_radius,z+t.wheel_radius]);
 let guard=sweep([pass.station-t.guard_half_width,pass.station+t.guard_half_width],[-gr,gr],[z,z+gr]);
 let spindle=sweep([right,pass.station+t.spindle_reach],[-t.spindle_radius,t.spindle_radius],[z-t.spindle_radius,z+t.spindle_radius]);
 let mounted=|offset:[f64;3],size:[f64;3]|sweep([pass.station+offset[0]-size[0]*0.5,pass.station+offset[0]+size[0]*0.5],[offset[1]-size[1]*0.5,offset[1]+size[1]*0.5],[z+offset[2]-size[2]*0.5,z+offset[2]+size[2]*0.5]);
 let body=mounted(t.body_offset,t.body_size);let handle=mounted(t.handle_offset,t.handle_size);
 let local=|offset:[f64;3],size:[f64;3]|[std::array::from_fn(|i|offset[i]-size[i]*0.5),std::array::from_fn(|i|offset[i]+size[i]*0.5)];
 let spindle_local=[[t.kerf*0.5,-t.spindle_radius,-t.spindle_radius],[t.spindle_reach,t.spindle_radius,t.spindle_radius]];
 let clamp=[[lo[0]-t.clamp_overhang,lo[1],hi[2]],[lo[0]+t.clamp_length,hi[1],hi[2]+t.clamp_height]];
 let rig=[wheel,guard,spindle,body,handle];
 if guard[0][2]<=hi[2]+tol||rig.into_iter().any(|b|!valid(b))||hits(body,guard,tol)||hits(handle,guard,tol)||[spindle,body,handle].into_iter().any(|b|hits(b,stock,tol))||rig.into_iter().any(|b|hits(b,clamp,tol))||!hits(local(t.body_offset,t.body_size),local(t.handle_offset,t.handle_size),0.0)||!hits(spindle_local,local(t.body_offset,t.body_size),0.0){return None}
 for &o in occupied{if !valid(o)||hits(o,stock,tol)||hits(o,clamp,tol)||rig.into_iter().any(|b|hits(o,b,tol)){return None}}
 let removed=t.kerf*(hi[1]-lo[1])*height;if !removed.is_finite()||removed<=0.0{return None}
 Some(GrinderPlan{pieces:[[lo,[left,hi[1],hi[2]]],[[right,lo[1],lo[2]],hi]],wheel_axis:[1.0,0.0,0.0],centers:[[pass.station,start,z],[pass.station,end,z]],wheel,guard,spindle,body,handle,clamp,removed_volume:removed})
}
