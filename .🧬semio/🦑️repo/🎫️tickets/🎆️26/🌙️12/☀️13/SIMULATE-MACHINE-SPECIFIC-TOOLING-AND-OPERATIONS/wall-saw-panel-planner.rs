//! 🧱️ Rail-guided vertical sizing of a separately supported concrete panel.
type Bounds=[[f64;3];2];
/// ⚙️ Installed blade ratings and virtual rail, carriage, guard and bracket calibration.
#[derive(Clone,Copy,Debug)]
pub struct WallSawTool{
 pub blade_radius:f64,pub kerf:f64,pub max_cut_depth:f64,pub exposure:f64,pub rail_length:f64,
 pub rail_offset:f64,pub rail_width:f64,pub rail_stand_off:f64,pub carriage_width:f64,pub carriage_depth:f64,
 pub carriage_height:f64,pub guard_width:f64,pub guard_clearance:f64,pub guard_thickness:f64,pub spindle_radius:f64,
 pub minimum_side:f64,pub bracket_offset:f64,pub bracket_width:f64,pub bracket_height:f64,
 pub minimum_support_width:f64,pub minimum_support_height:f64,
}
/// 🧭️ Selected panel front is minimum Y, station is X and feed/rail/anchors are world Z.
#[derive(Clone,Copy,Debug)]
pub struct WallSawPass{pub front:f64,pub station:f64,pub feed:[f64;2],pub rail:[f64;2]}
/// 📐️ Two exact retained boxes and their separately represented support and machine bounds.
#[derive(Clone,Copy,Debug)]
pub struct WallSawPlan{
 pub pieces:[Bounds;2],pub wheel_axis:[f64;3],pub centers:[[f64;3];2],
 pub wheel:Bounds,pub guard:Bounds,pub rail:Bounds,pub carriage:Bounds,pub spindle:Bounds,
 pub brackets:[Bounds;2],pub supports:[Bounds;2],pub removed_volume:f64,
}
fn valid([a,b]:Bounds)->bool {a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&(y-x).is_finite()&&y>x)}
fn hits([a,b]:Bounds,[c,d]:Bounds,t:f64)->bool {(0..3).all(|i|a[i]<=d[i]+t&&b[i]>=c[i]-t)}
/// 🪚️ Certifies cutter travel and pad contact for the supplied selected panel, not support strength.
pub fn plan_wall_saw_panel(stock:Bounds,certified_concrete:bool,t:WallSawTool,pass:WallSawPass,anchors:&[f64],supports:&[Bounds],occupied:&[Bounds],tol:f64)->Option<WallSawPlan>{
 let [lo,hi]=stock;let WallSawPass{front,station,feed:[start,end],rail:[rail_low,rail_high]}=pass;
 let values=[t.blade_radius,t.kerf,t.max_cut_depth,t.exposure,t.rail_length,t.rail_offset,t.rail_width,t.rail_stand_off,t.carriage_width,t.carriage_depth,t.carriage_height,t.guard_width,t.guard_clearance,t.guard_thickness,t.spindle_radius,t.minimum_side,t.bracket_offset,t.bracket_width,t.bracket_height,t.minimum_support_width,t.minimum_support_height];
 if !certified_concrete||!valid(stock)||!tol.is_finite()||tol<=0.0||![front,station,start,end,rail_low,rail_high].into_iter().chain(anchors.iter().copied()).all(f64::is_finite)||!values.into_iter().all(|v|v.is_finite()&&v>tol)||anchors.len()!=2||supports.len()!=2{return None}
 let depth=hi[1]-lo[1];let height=hi[2]-lo[2];
 if (front-lo[1]).abs()>tol||t.guard_width<=t.kerf+2.0*tol||t.exposure>=t.blade_radius||t.exposure<=depth+tol||depth>t.max_cut_depth||t.spindle_radius>=t.blade_radius||end<=start||rail_high<=rail_low||rail_high-rail_low>t.rail_length{return None}
 let left=station-t.kerf*0.5;let right=station+t.kerf*0.5;let chord=(t.exposure*(2.0*t.blade_radius-t.exposure)).sqrt();
 if left-lo[0]<t.minimum_side||hi[0]-right<t.minimum_side||start+chord+tol>lo[2]||end-chord-tol<hi[2]||start-t.carriage_height*0.5<rail_low+tol||end+t.carriage_height*0.5>rail_high-tol||(anchors[0]-anchors[1]).abs()<t.bracket_height+tol{return None}
 let rail_x=station-t.rail_offset;let rail_y=front-t.rail_stand_off;let center_y=front+t.exposure-t.blade_radius;
 if rail_x-t.rail_width*0.5<=lo[0]||rail_x+t.rail_width*0.5>=left||rail_y>=center_y||t.rail_offset<=t.guard_width*0.5+t.rail_width.max(t.carriage_width)*0.5+tol{return None}
 let wheel=[[left,center_y-t.blade_radius,start-t.blade_radius],[right,center_y+t.blade_radius,end+t.blade_radius]];
 let guard=[[station-t.guard_width*0.5,center_y-t.blade_radius-t.guard_thickness,start-t.blade_radius-t.guard_thickness],[station+t.guard_width*0.5,front-t.guard_clearance,end+t.blade_radius+t.guard_thickness]];
 let rail=[[rail_x-t.rail_width*0.5,rail_y-t.rail_width*0.5,rail_low],[rail_x+t.rail_width*0.5,rail_y+t.rail_width*0.5,rail_high]];
 let cy=(rail_y+center_y)*0.5;
 let carriage=[[rail_x-t.carriage_width*0.5,cy-t.carriage_depth*0.5,start-t.carriage_height*0.5],[rail_x+t.carriage_width*0.5,cy+t.carriage_depth*0.5,end+t.carriage_height*0.5]];
 let spindle=[[rail_x,center_y-t.spindle_radius,start-t.spindle_radius],[left,center_y+t.spindle_radius,end+t.spindle_radius]];
 if ![wheel,guard,rail,carriage,spindle].into_iter().all(valid)||guard[1][1]>=front-tol||carriage[1][1]>=front-tol||rail[1][1]>=front-tol||spindle[1][1]>=front-tol||!hits(carriage,rail,0.0)||!hits(carriage,spindle,0.0)||hits(carriage,guard,tol)||hits(rail,guard,tol){return None}
 let brackets=std::array::from_fn(|i|[[rail_x-t.bracket_offset,rail_y,anchors[i]-t.bracket_height*0.5],[rail_x-t.bracket_offset+t.bracket_width,front,anchors[i]+t.bracket_height*0.5]]);
 if brackets.into_iter().any(|b|!valid(b)||b[0][0]<=lo[0]||b[1][0]>=left||b[0][2]<=lo[2]||b[1][2]>=hi[2]||!hits(b,rail,tol)||hits(b,carriage,tol)||hits(b,wheel,tol)||hits(b,guard,tol)||hits(b,spindle,tol)){return None}
 let pads:[Bounds;2]=[supports[0],supports[1]];
 if pads.into_iter().any(|b|!valid(b)||(b[0][1]-hi[1]).abs()>tol||b[1][1]<=hi[1]+tol||b[0][0]<lo[0]||b[1][0]>hi[0]||b[0][2]<lo[2]||b[1][2]>hi[2]||b[1][0]-b[0][0]<t.minimum_support_width||b[1][2]-b[0][2]<t.minimum_support_height)||!pads.into_iter().any(|b|b[1][0]<left-tol)||!pads.into_iter().any(|b|b[0][0]>right+tol){return None}
 let rig=[wheel,guard,rail,carriage,spindle,brackets[0],brackets[1]];
 if pads.into_iter().any(|pad|rig.into_iter().any(|part|hits(pad,part,tol))){return None}
 for &o in occupied{if !valid(o)||hits(o,stock,tol)||pads.into_iter().any(|b|hits(o,b,tol))||rig.into_iter().any(|b|hits(o,b,tol)){return None}}
 let removed=t.kerf*depth*height;if !removed.is_finite()||removed<=0.0{return None}
 Some(WallSawPlan{pieces:[[lo,[left,hi[1],hi[2]]],[[right,lo[1],lo[2]],hi]],wheel_axis:[1.0,0.0,0.0],centers:[[station,center_y,start],[station,center_y,end]],wheel,guard,rail,carriage,spindle,brackets,supports:pads,removed_volume:removed})
}
