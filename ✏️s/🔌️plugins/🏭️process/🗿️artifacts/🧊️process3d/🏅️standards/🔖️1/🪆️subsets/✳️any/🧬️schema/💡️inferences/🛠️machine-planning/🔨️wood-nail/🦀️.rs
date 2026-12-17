//! 🪵 Plans an idealized contact nail placement for certified aligned timber.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)] pub struct Nail {pub radius:f64,pub length:f64,pub tip_length:f64,pub head_radius:f64,pub head_height:f64}
#[derive(Clone,Copy,Debug)] pub struct Tool {pub nose_radius:f64,pub nose_opening_radius:f64,pub nose_height:f64,pub contact_travel:f64,pub approach:f64,pub minimum_edge:f64,pub minimum_bottom_web:f64,pub body_size:[f64;3],pub body_offset:[f64;3],pub handle_size:[f64;3],pub handle_offset:[f64;3],pub magazine_size:[f64;3],pub magazine_offset:[f64;3]}
#[derive(Clone,Copy,Debug)] pub struct Hold {pub table:Bounds,pub clamp:Bounds,pub contact_depressed:bool,pub trigger_intent:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Refusal{Invalid,Material,Members,Contact,Trigger,Penetration,Tool,Edge,Support,Obstruction}
#[derive(Clone,Copy,Debug)] pub struct Plan {pub tip:f64,pub board_cavity:f64,pub backing_cavity:f64,pub nail_volume:f64,pub envelopes:[Bounds;4]}
fn valid([a,b]:Bounds)->bool {a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&y>x)}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
fn component(p:[f64;3],o:[f64;3],s:[f64;3],extra:f64)->Bounds {let mut a=[0.0;3];let mut b=[0.0;3];for i in 0..3{a[i]=p[i]+o[i]-s[i]/2.0;b[i]=p[i]+o[i]+s[i]/2.0;}b[2]+=extra;[a,b]}
/// 📏️ Resolves the rounding of independently derived coordinates on the same timber contact plane.
pub fn same_contact_plane(a: f64, b: f64) -> bool {
    let slop = (a.abs().max(b.abs()).max(1.0) * (8.0 * f64::EPSILON)).min(1e-10);
    a.is_finite() && b.is_finite() && (a-b).abs() <= slop
}

/// 🛠️ Plans an idealized nail and bounded tool envelopes using explicit witnesses.
pub fn plan(board:Bounds,back:Bounds,timber:bool,distinct:bool,p:[f64;3],n:Nail,m:Tool,h:Hold,occupied:&[Bounds])->Result<Plan,Refusal>{
 if !timber{return Err(Refusal::Material)} if !distinct{return Err(Refusal::Members)}
 let positive=[n.radius,n.length,n.tip_length,n.head_radius,n.head_height,m.nose_radius,m.nose_opening_radius,m.nose_height,m.contact_travel,m.approach,m.minimum_edge,m.minimum_bottom_web];
 if !valid(board)||!valid(back)||!valid(h.table)||!valid(h.clamp)||occupied.iter().any(|b|!valid(*b))||!p.into_iter().chain(m.body_offset).chain(m.handle_offset).chain(m.magazine_offset).all(f64::is_finite)||!positive.into_iter().chain(m.body_size).chain(m.handle_size).chain(m.magazine_size).all(|v|v.is_finite()&&v>0.0){return Err(Refusal::Invalid)}
 let [a,z]=board;let [b,y]=back;let near=|x:f64,y:f64|(x-y).abs()<1e-8;
 if !same_contact_plane(a[2],y[2])||!same_contact_plane(p[2],z[2])||b[0]>a[0]||y[0]<z[0]||b[1]>a[1]||y[1]<z[1]{return Err(Refusal::Contact)}
 if !h.contact_depressed||!h.trigger_intent{return Err(Refusal::Trigger)}
 let p=[p[0],p[1],z[2]];
 let tip=p[2]-n.length;let shaft_tip=tip+n.tip_length;let upper=z[2]-a[2];if n.length<=upper||n.tip_length>=n.length||shaft_tip>=a[2]||tip-b[2]<m.minimum_bottom_web{return Err(Refusal::Penetration)}
 if n.head_radius<=n.radius||m.nose_opening_radius<=n.head_radius||m.nose_radius<=m.nose_opening_radius||m.nose_height<=m.contact_travel||m.contact_travel>m.approach{return Err(Refusal::Tool)}
 for [lo,hi] in [board,back]{if p[0]-lo[0]<m.minimum_edge||hi[0]-p[0]<m.minimum_edge||p[1]-lo[1]<m.minimum_edge||hi[1]-p[1]<m.minimum_edge{return Err(Refusal::Edge)}}
 let [tl,th]=h.table;let [cl,ch]=h.clamp;if !near(th[2],b[2])||tl[0]>b[0]||th[0]<y[0]||tl[1]>b[1]||th[1]<y[1]||!near(cl[2],z[2])||ch[0]<=a[0]||cl[0]>=z[0]||ch[1]<=a[1]||cl[1]>=z[1]{return Err(Refusal::Support)}
 let nose=[[p[0]-m.nose_radius,p[1]-m.nose_radius,p[2]],[p[0]+m.nose_radius,p[1]+m.nose_radius,p[2]+m.nose_height+m.approach]];let mut nose_contact=nose;nose_contact[1][2]=p[2]+m.nose_height;let body=component(p,m.body_offset,m.body_size,m.approach);let handle=component(p,m.handle_offset,m.handle_size,m.approach);let magazine=component(p,m.magazine_offset,m.magazine_size,m.approach);let body_contact=component(p,m.body_offset,m.body_size,0.0);let handle_contact=component(p,m.handle_offset,m.handle_size,0.0);let magazine_contact=component(p,m.magazine_offset,m.magazine_size,0.0);
 if body[0][2]<=p[2]||handle[0][2]<=p[2]||magazine[0][2]<=p[2]||!hits(nose_contact,body_contact)||!hits(body_contact,handle_contact)||!hits(body_contact,magazine_contact){return Err(Refusal::Tool)}
 let envelopes=[nose,body,handle,magazine];if envelopes.into_iter().any(|v|hits(v,h.clamp))||occupied.iter().any(|o|hits(*o,board)||hits(*o,back)||envelopes.into_iter().any(|v|hits(*o,v))){return Err(Refusal::Obstruction)}
 let area=std::f64::consts::PI*n.radius*n.radius;let board_cavity=area*upper;let backing_cavity=area*(y[2]-shaft_tip+n.tip_length/3.0);let nail_volume=area*(n.length-n.tip_length+n.tip_length/3.0)+std::f64::consts::PI*n.head_radius*n.head_radius*n.head_height;if !nail_volume.is_finite()||!backing_cavity.is_finite(){return Err(Refusal::Invalid)}
 Ok(Plan{tip,board_cavity,backing_cavity,nail_volume,envelopes})
}
