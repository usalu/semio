//! 🪛️ Piloted, flush timber screw driving with conservative driver and virtual-fixture envelopes.
//! The screw is an ideal smooth shaft, conical tip and countersunk head with a cylindrical socket; thread, wood fracture and holding strength are not modelled.
pub type Bounds=[[f64;3];2];
/// 🪪️ A caller-certified blind pilot in a selected timber member.
#[derive(Clone,Copy,Debug)]
pub struct Pilot {pub center:[f64;2],pub radius:f64,pub depth:f64,pub tip_depth:f64,pub certified:bool}
/// 🔩️ Idealized screw dimensions, with length measured from flush head top to tip.
#[derive(Clone,Copy,Debug)]
pub struct Screw {pub shaft_radius:f64,pub length:f64,pub tip_length:f64,pub head_radius:f64,pub head_depth:f64,pub socket_radius:f64,pub socket_depth:f64}
/// 🛠️ Installed bit and driver envelopes plus authored virtual timber supports.
#[derive(Clone,Copy,Debug)]
pub struct Driver {pub bit_radius:f64,pub bit_engagement:f64,pub bit_length:f64,pub nose_radius:f64,pub nose_length:f64,pub approach:f64,pub body_size:[f64;3],pub body_offset:[f64;3],pub handle_size:[f64;3],pub handle_offset:[f64;3],pub min_web:f64,pub min_edge:f64,pub table:Bounds,pub clamp:Bounds}
/// 📐️ Conservative full-motion envelopes and analytic screw material volume.
#[derive(Clone,Copy,Debug)]
pub struct Plan {pub stock:Bounds,pub datum:[f64;3],pub tip_z:f64,pub screw_sweep:Bounds,pub bit:Bounds,pub nose:Bounds,pub body:Bounds,pub handle:Bounds,pub screw_volume:f64,pub outer_volume:f64,pub pilot_overlap:f64,pub displaced_volume:f64}
/// 🚫️ Refusal distinguishes geometry, engagement and support failures.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Refusal{Timber,Pilot,Web,Engagement,Support,Obstruction}
fn valid([lo,hi]:Bounds)->bool {lo.into_iter().zip(hi).all(|(a,b)|a.is_finite()&&b.is_finite()&&b>a&&(b-a).is_finite())}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
fn radial_overlap(s:Screw,p:Pilot)->f64 {
 let screw=|z:f64|if z<=s.head_depth{s.head_radius+(s.shaft_radius-s.head_radius)*z/s.head_depth}else if z<=s.length-s.tip_length{s.shaft_radius}else{s.shaft_radius*((s.length-z)/s.tip_length).max(0.0)};
 let bore=|z:f64|if z<=p.depth{p.radius}else{p.radius*((p.tip_depth-z)/(p.tip_depth-p.depth)).max(0.0)};
 let mut cuts=[0.0,s.head_depth,s.length-s.tip_length,s.length,p.depth.min(s.length),p.tip_depth.min(s.length)];cuts.sort_by(f64::total_cmp);let mut sum=0.0;
 let integrate=|a:f64,b:f64,r0:f64,r1:f64|(b-a)*(r0*r0+r0*r1+r1*r1)/3.0;
 for pair in cuts.windows(2){let [a,b]=[pair[0],pair[1]];if b<=a{continue}let(sa,sb)=(screw(a),screw(b));let(pa,pb)=(bore(a),bore(b));let(da,db)=(sa-pa,sb-pb);
  if da*db<0.0{let t=da/(da-db);let m=a+(b-a)*t;let rm=sa+(sb-sa)*t;sum+=integrate(a,m,sa.min(pa),rm)+integrate(m,b,rm,sb.min(pb));}else{sum+=integrate(a,b,sa.min(pa),sb.min(pb));}}
 std::f64::consts::PI*sum
}
/// 🛂️ Checks a certified pilot, flush countersink and the complete driver approach sweep.
pub fn plan(stock:Bounds,timber:bool,support:bool,datum:[f64;3],pilot:Pilot,s:Screw,d:Driver,occupied:&[Bounds])->Result<Plan,Refusal>{
 use Refusal::*;if !timber||!valid(stock){return Err(Timber)}let [lo,hi]=stock;let near=|a:f64,b:f64|(a-b).abs()<1e-9;
 if !datum.into_iter().chain(pilot.center).all(f64::is_finite)||!pilot.certified||!near(datum[2],hi[2])||!near(datum[0],pilot.center[0])||!near(datum[1],pilot.center[1])||!pilot.radius.is_finite()||pilot.radius<=0.0||pilot.radius>=s.shaft_radius||!pilot.depth.is_finite()||pilot.depth<s.length-s.tip_length||!pilot.tip_depth.is_finite()||pilot.tip_depth<=pilot.depth||pilot.tip_depth<s.length||pilot.tip_depth>=hi[2]-lo[2]{return Err(Pilot)}
 if ![s.shaft_radius,s.length,s.tip_length,s.head_radius,s.head_depth,d.min_web,d.min_edge].into_iter().all(|v|v.is_finite()&&v>0.0)||s.head_radius<=s.shaft_radius||s.head_depth+s.tip_length>=s.length||datum[2]-s.length-lo[2]<d.min_web||datum[0]-s.head_radius-lo[0]<d.min_edge||hi[0]-datum[0]-s.head_radius<d.min_edge||datum[1]-s.head_radius-lo[1]<d.min_edge||hi[1]-datum[1]-s.head_radius<d.min_edge{return Err(Web)}
 if ![s.socket_radius,s.socket_depth,d.bit_radius,d.bit_engagement,d.bit_length,d.nose_radius,d.nose_length,d.approach].into_iter().chain(d.body_size).chain(d.handle_size).all(|v|v.is_finite()&&v>0.0)||!d.body_offset.into_iter().chain(d.handle_offset).all(f64::is_finite)||s.socket_radius>=s.shaft_radius||s.socket_depth>=s.head_depth||d.bit_radius>=s.socket_radius||d.bit_engagement>s.socket_depth||d.bit_length<=d.bit_engagement||d.nose_radius<=d.bit_radius{return Err(Engagement)}
 let [ta,tb]=d.table;let [ca,cb]=d.clamp;if !support||!valid(d.table)||!valid(d.clamp)||!near(tb[2],lo[2])||ta[0]>lo[0]||tb[0]<hi[0]||ta[1]>lo[1]||tb[1]<hi[1]||!near(ca[2],hi[2])||cb[0]<=lo[0]||ca[0]>=hi[0]||cb[1]<=lo[1]||ca[1]>=hi[1]{return Err(Support)}
 let [x,y,z]=datum;let screw_sweep=[[x-s.head_radius,y-s.head_radius,z-s.length],[x+s.head_radius,y+s.head_radius,z+d.approach]];let bit=[[x-d.bit_radius,y-d.bit_radius,z-d.bit_engagement],[x+d.bit_radius,y+d.bit_radius,z+d.bit_length+d.approach]];let base=z+d.bit_length-d.bit_engagement;let nose=[[x-d.nose_radius,y-d.nose_radius,base],[x+d.nose_radius,y+d.nose_radius,base+d.nose_length+d.approach]];let sweep=|size:[f64;3],offset:[f64;3]|{let lo=std::array::from_fn(|i|datum[i]+offset[i]-size[i]*0.5);let hi=std::array::from_fn(|i|datum[i]+offset[i]+size[i]*0.5+if i==2{d.approach}else{0.0});[lo,hi]};let body=sweep(d.body_size,d.body_offset);let handle=sweep(d.handle_size,d.handle_offset);
 if ![screw_sweep,bit,nose,body,handle].into_iter().all(valid)||occupied.iter().any(|b|!valid(*b)||hits(*b,stock)||hits(*b,bit)||hits(*b,screw_sweep))||hits(bit,d.clamp)||hits(screw_sweep,d.clamp)||[nose,body,handle].into_iter().any(|b|hits(b,stock)||hits(b,d.table)||hits(b,d.clamp)||occupied.iter().any(|o|hits(*o,b))){return Err(Obstruction)}
 let r=s.shaft_radius;let h=s.head_radius;let outer=std::f64::consts::PI*(s.head_depth*(h*h+h*r+r*r)/3.0+r*r*(s.length-s.head_depth-s.tip_length)+r*r*s.tip_length/3.0);let volume=outer-std::f64::consts::PI*s.socket_radius*s.socket_radius*s.socket_depth;let overlap=radial_overlap(s,pilot);let displaced=outer-overlap;if ![outer,volume,overlap,displaced].into_iter().all(|v|v.is_finite()&&v>0.0){return Err(Engagement)}
 Ok(Plan{stock,datum,tip_z:z-s.length,screw_sweep,bit,nose,body,handle,screw_volume:volume,outer_volume:outer,pilot_overlap:overlap,displaced_volume:displaced})
}
