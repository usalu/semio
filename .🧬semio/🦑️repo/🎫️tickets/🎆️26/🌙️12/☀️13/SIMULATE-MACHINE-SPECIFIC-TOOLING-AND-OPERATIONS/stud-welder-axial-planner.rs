//! 🔩 Plans a witnessed idealized axial stud fusion on certified steel.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)] pub struct Stud{pub radius:f64,pub length:f64}
#[derive(Clone,Copy,Debug)] pub struct Fusion{pub radius:f64,pub base_penetration:f64,pub stud_penetration:f64,pub min_bottom_web:f64,pub current_amps:f64,pub duration_seconds:f64}
#[derive(Clone,Copy,Debug)] pub struct Tool{pub rated_current:[f64;2],pub rated_duration:[f64;2],pub minimum_edge:f64,pub ferrule_inner:f64,pub ferrule_outer:f64,pub ferrule_height:f64,pub approach:f64,pub settle:f64,pub arc_lift:f64,pub body_size:[f64;3],pub body_offset:[f64;3]}
#[derive(Clone,Copy,Debug)] pub struct Hold{pub table:Bounds,pub clamp:Bounds,pub contact_confirmed:bool,pub clean_surface_confirmed:bool,pub clamp_confirmed:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Refusal{Invalid,Material,Contact,Edge,Witness,Support,Fusion,Calibration,Tool,Obstruction}
#[derive(Clone,Copy,Debug)] pub struct Plan{pub stock:Bounds,pub edge_clearance:f64,pub datum:[f64;3],pub stud_bounds:Bounds,pub fusion_bounds:Bounds,pub fusion_volume:f64,pub stud_volume:f64,pub ferrule_sweep:Bounds,pub body_sweep:Bounds,pub stud_tip_z:[f64;5],pub tool_z:[f64;5]}
fn valid([a,b]:Bounds)->bool {a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&y>x)}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
fn box_at(p:[f64;3],o:[f64;3],s:[f64;3],travel:f64)->Bounds{let mut a=[0.0;3];let mut b=[0.0;3];for i in 0..3{a[i]=p[i]+o[i]-s[i]*0.5;b[i]=p[i]+o[i]+s[i]*0.5;}b[2]+=travel;[a,b]}
/// ⚡ Plans a flat end contact and bounded, explicitly witnessed fusion zone.
pub fn plan(base:Bounds,steel:bool,p:[f64;3],s:Stud,f:Fusion,m:Tool,h:Hold,occupied:&[Bounds])->Result<Plan,Refusal>{
 if !steel{return Err(Refusal::Material)}
 if !valid(base)||!valid(h.table)||!valid(h.clamp)||occupied.iter().any(|b|!valid(*b))||!p.into_iter().chain(m.body_offset).all(f64::is_finite)||![s.radius,s.length,f.radius,f.base_penetration,f.stud_penetration,f.min_bottom_web,f.current_amps,f.duration_seconds,m.minimum_edge,m.ferrule_inner,m.ferrule_outer,m.ferrule_height,m.approach,m.settle,m.arc_lift].into_iter().chain(m.body_size).all(|x|x.is_finite()&&x>0.0)||!m.rated_current.into_iter().chain(m.rated_duration).all(|x|x.is_finite()&&x>0.0)||m.rated_current[0]>=m.rated_current[1]||m.rated_duration[0]>=m.rated_duration[1]{return Err(Refusal::Invalid)}
 let [lo,hi]=base;
 if p[2]!=hi[2]{return Err(Refusal::Contact)}
 let edge=m.minimum_edge.max(s.radius).max(m.ferrule_outer);let edge_clearance=(p[0]-lo[0]).min(hi[0]-p[0]).min(p[1]-lo[1]).min(hi[1]-p[1]);if edge_clearance<edge{return Err(Refusal::Edge)}
 if !h.contact_confirmed||!h.clean_surface_confirmed||!h.clamp_confirmed{return Err(Refusal::Witness)}
 let [tl,th]=h.table;let [cl,ch]=h.clamp;let near=|a:f64,b:f64|(a-b).abs()<=1e-8;
 if !near(th[2],lo[2])||tl[0]>lo[0]||th[0]<hi[0]||tl[1]>lo[1]||th[1]<hi[1]||!near(cl[2],hi[2])||ch[0]<=lo[0]||cl[0]>=hi[0]||ch[1]<=lo[1]||cl[1]>=hi[1]{return Err(Refusal::Support)}
 if f.radius>s.radius||f.base_penetration+f.min_bottom_web>=hi[2]-lo[2]||f.stud_penetration>=s.length{return Err(Refusal::Fusion)}
 if f.current_amps<m.rated_current[0]||f.current_amps>m.rated_current[1]||f.duration_seconds<m.rated_duration[0]||f.duration_seconds>m.rated_duration[1]{return Err(Refusal::Calibration)}
 if m.ferrule_inner<=s.radius||m.ferrule_outer<=m.ferrule_inner||m.arc_lift>m.approach||m.settle!=m.arc_lift{return Err(Refusal::Tool)}
 let stud=[[p[0]-s.radius,p[1]-s.radius,p[2]],[p[0]+s.radius,p[1]+s.radius,p[2]+s.length]];
 let ferrule=[[p[0]-m.ferrule_outer,p[1]-m.ferrule_outer,p[2]],[p[0]+m.ferrule_outer,p[1]+m.ferrule_outer,p[2]+m.ferrule_height+m.approach]];
 let mut stud_sweep=stud;stud_sweep[1][2]+=m.approach;
 let body=box_at(p,m.body_offset,m.body_size,m.approach);let body_contact=box_at(p,m.body_offset,m.body_size,0.0);let ferrule_contact=[[ferrule[0][0],ferrule[0][1],p[2]],[ferrule[1][0],ferrule[1][1],p[2]+m.ferrule_height]];
 if !valid(stud_sweep)||!valid(ferrule)||!valid(body)||body_contact[0][2]<=p[2]||!hits(body_contact,ferrule_contact)||p[2]+s.length<body_contact[0][2]||p[2]+s.length>body_contact[1][2]||p[0]-s.radius<body_contact[0][0]||p[0]+s.radius>body_contact[1][0]||p[1]-s.radius<body_contact[0][1]||p[1]+s.radius>body_contact[1][1]{return Err(Refusal::Tool)}
 if hits(ferrule,h.clamp)||hits(body,h.clamp)||occupied.iter().any(|o|hits(*o,base)||hits(*o,stud_sweep)||hits(*o,ferrule)||hits(*o,body)){return Err(Refusal::Obstruction)}
 let volume=std::f64::consts::PI*f.radius*f.radius*(f.base_penetration+f.stud_penetration);let stud_volume=std::f64::consts::PI*s.radius*s.radius*s.length;
 if !volume.is_finite()||!stud_volume.is_finite(){return Err(Refusal::Invalid)}
 Ok(Plan{stock:base,edge_clearance,datum:p,stud_bounds:stud,fusion_bounds:[[p[0]-f.radius,p[1]-f.radius,p[2]-f.base_penetration],[p[0]+f.radius,p[1]+f.radius,p[2]+f.stud_penetration]],fusion_volume:volume,stud_volume,ferrule_sweep:ferrule,body_sweep:body,stud_tip_z:[p[2]+m.approach,p[2],p[2]+m.arc_lift,p[2],p[2]],tool_z:[p[2]+m.approach,p[2],p[2]+m.arc_lift,p[2],p[2]+m.approach]})
}
