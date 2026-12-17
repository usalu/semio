//! 🧱 Plans an idealized percussion-bit blind hole in certified concrete.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)] pub struct Cut {pub radius:f64,pub depth:f64,pub tip_length:f64}
#[derive(Clone,Copy,Debug)] pub struct Tool {pub max_drill_depth:f64,pub usable_bit_length:f64,pub stop_depth:f64,pub approach:f64,pub minimum_web:f64,pub minimum_edge:f64,pub collar_radius:f64,pub collar_height:f64,pub guard_radius:f64,pub guard_height:f64,pub body_size:[f64;3],pub body_offset:[f64;3]}
#[derive(Clone,Copy,Debug)] pub struct Hold {pub table:Bounds,pub clamp:Bounds,pub dust_extraction_confirmed:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Refusal{Invalid,Material,Datum,Cut,Stroke,Web,Edge,Extraction,Support,Tool,Obstruction}
#[derive(Clone,Copy,Debug)] pub struct Plan {pub stock:Bounds,pub edge_clearance:f64,pub tip:f64,pub removed_volume:f64,pub envelopes:[Bounds;4]}
fn valid([a,b]:Bounds)->bool {a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&y>x)}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
fn component(p:[f64;3],o:[f64;3],s:[f64;3],extra:f64)->Bounds {let mut a=[0.0;3];let mut b=[0.0;3];for i in 0..3{a[i]=p[i]+o[i]-s[i]/2.0;b[i]=p[i]+o[i]+s[i]/2.0;}b[2]+=extra;[a,b]}
/// 🛠️ Plans an ideal blind bore and conservative tool sweep with explicit support witnesses.
pub fn plan(stock:Bounds,concrete:bool,p:[f64;3],cut:Cut,m:Tool,h:Hold,occupied:&[Bounds])->Result<Plan,Refusal>{
 if !concrete{return Err(Refusal::Material)}
 if !valid(stock)||!valid(h.table)||!valid(h.clamp)||occupied.iter().any(|b|!valid(*b))||!p.into_iter().chain(m.body_offset).all(f64::is_finite)||![cut.radius,cut.depth,cut.tip_length,m.max_drill_depth,m.usable_bit_length,m.stop_depth,m.approach,m.minimum_web,m.minimum_edge,m.collar_radius,m.collar_height,m.guard_radius,m.guard_height].into_iter().chain(m.body_size).all(|v|v.is_finite()&&v>0.0){return Err(Refusal::Invalid)}
 let [a,z]=stock;let near=|x:f64,y:f64|(x-y).abs()<1e-8;if !near(p[2],z[2]){return Err(Refusal::Datum)}
 if cut.tip_length>=cut.depth{return Err(Refusal::Cut)}
 if cut.depth>m.max_drill_depth||cut.depth>m.usable_bit_length||!near(cut.depth,m.stop_depth)||m.approach<cut.depth{return Err(Refusal::Stroke)}
 if p[2]-cut.depth-a[2]<m.minimum_web{return Err(Refusal::Web)}
 let edge_clearance=(p[0]-a[0]).min(z[0]-p[0]).min(p[1]-a[1]).min(z[1]-p[1]);
 if edge_clearance<m.minimum_edge{return Err(Refusal::Edge)}
 if !h.dust_extraction_confirmed{return Err(Refusal::Extraction)}
 let [tl,th]=h.table;let [cl,ch]=h.clamp;if !near(th[2],a[2])||tl[0]>a[0]||th[0]<z[0]||tl[1]>a[1]||th[1]<z[1]||!near(cl[2],z[2])||ch[0]<=a[0]||cl[0]>=z[0]||ch[1]<=a[1]||cl[1]>=z[1]{return Err(Refusal::Support)}
 let around=|r:f64,h:f64|[[p[0]-r,p[1]-r,p[2]],[p[0]+r,p[1]+r,p[2]+h]];let bit=around(cut.radius,m.approach-cut.depth+m.usable_bit_length);let collar=around(m.collar_radius,m.collar_height+m.approach);let guard=around(m.guard_radius,m.guard_height+m.approach);let body=component(p,m.body_offset,m.body_size,m.approach);
 if m.collar_radius<=cut.radius||m.guard_radius<m.collar_radius||m.guard_height<m.collar_height||body[0][2]<=p[2]||!hits(around(m.guard_radius,m.guard_height),component(p,m.body_offset,m.body_size,0.0)){return Err(Refusal::Tool)}
 let envelopes=[bit,collar,guard,body];if envelopes.into_iter().any(|v|hits(v,h.clamp))||occupied.iter().any(|o|hits(*o,stock)||envelopes.into_iter().any(|v|hits(*o,v))){return Err(Refusal::Obstruction)}
 let removed_volume=std::f64::consts::PI*cut.radius*cut.radius*(cut.depth-cut.tip_length+cut.tip_length/3.0);if !removed_volume.is_finite()||removed_volume<=0.0{return Err(Refusal::Invalid)} Ok(Plan{stock,edge_clearance,tip:p[2]-cut.depth,removed_volume,envelopes})
}
