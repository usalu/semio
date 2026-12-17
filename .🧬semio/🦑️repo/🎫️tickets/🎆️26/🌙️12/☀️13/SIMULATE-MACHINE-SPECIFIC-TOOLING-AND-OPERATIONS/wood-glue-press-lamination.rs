//! 🪵️ Plans an ideal adhesive lamination between two retained certified timber panels.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)] pub struct Panel<'a>{pub id:&'a str,pub bounds:Bounds,pub timber:bool,pub certified:bool,pub aligned:bool}
#[derive(Clone,Copy,Debug)] pub struct Adhesive{pub wood_glue:bool,pub spread_confirmed:bool}
#[derive(Clone,Copy,Debug)] pub struct Machine{pub glue_width:f64,pub glue_depth:f64,pub glue_line:f64,pub open_time:f64,pub clamp_time:f64,pub platen_width:f64,pub platen_depth:f64,pub daylight:f64,pub maximum_stroke:f64,pub platen_thickness:f64,pub rod_radius:f64,pub gland_inner_radius:f64,pub gland_outer_radius:f64,pub gland_base:f64,pub gland_height:f64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Refusal{Invalid,Identity,Material,Adhesive,Alignment,GlueLine,Platen,Stroke,Gland,Timing,Obstruction}
#[derive(Clone,Copy,Debug)] pub struct Plan{pub panels:[Bounds;2],pub glue:Bounds,pub platen_start:Bounds,pub platen_end:Bounds,pub rod_sweep:Bounds,pub gland:Bounds,pub area:f64,pub adhesive_volume:f64,pub stroke:f64,pub clamp_seconds:f64}
fn valid([a,b]:Bounds)->bool{a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&y>x)}
fn overlaps([a,b]:Bounds,[c,d]:Bounds)->bool{(0..3).all(|i|a[i]<=d[i]&&c[i]<=b[i])}
fn near(a:f64,b:f64)->bool{(a-b).abs()<=1e-9}
/// 🧷️ Retains both panels and a geometric joint envelope; it does not estimate bond strength.
pub fn plan(panels:[Panel<'_>;2],m:Machine,adhesive:Adhesive,lower:Bounds,occupied:&[Bounds])->Result<Plan,Refusal>{
 let values=[m.glue_width,m.glue_depth,m.glue_line,m.open_time,m.clamp_time,m.platen_width,m.platen_depth,m.daylight,m.maximum_stroke,m.platen_thickness,m.rod_radius,m.gland_inner_radius,m.gland_outer_radius,m.gland_base,m.gland_height];
 if !values.into_iter().all(|v|v.is_finite()&&v>0.0)||!valid(lower)||panels.iter().any(|p|!valid(p.bounds))||occupied.iter().any(|b|!valid(*b))||m.glue_line<0.00005||m.glue_line>0.0005{return Err(Refusal::Invalid)}
 if panels[0].id.is_empty()||panels[1].id.is_empty()||panels[0].id==panels[1].id{return Err(Refusal::Identity)}
 if panels.iter().any(|p|!p.timber||!p.certified){return Err(Refusal::Material)}
 if !adhesive.wood_glue||!adhesive.spread_confirmed{return Err(Refusal::Adhesive)}
 let [a,b]=panels.map(|p|p.bounds);if panels.iter().any(|p|!p.aligned)||(0..2).any(|i|!near(a[0][i],b[0][i])||!near(a[1][i],b[1][i])){return Err(Refusal::Alignment)}
 if !near(b[0][2]-a[1][2],m.glue_line){return Err(Refusal::GlueLine)}
 let width=a[1][0]-a[0][0];let depth=a[1][1]-a[0][1];if !near(width,m.glue_width)||!near(depth,m.glue_depth)||width>m.platen_width||depth>m.platen_depth||!near(lower[1][2],a[0][2])||!near(lower[1][2]-lower[0][2],m.platen_thickness)||!near(lower[1][0]-lower[0][0],m.platen_width)||!near(lower[1][1]-lower[0][1],m.platen_depth)||(0..2).any(|i|lower[0][i]>a[0][i]||lower[1][i]<a[1][i]){return Err(Refusal::Platen)}
 let floor=lower[1][2];let open=floor+m.daylight;let stroke=open-b[1][2];if !stroke.is_finite()||stroke<=0.0||stroke>m.maximum_stroke{return Err(Refusal::Stroke)}
 if !(m.rod_radius<m.gland_inner_radius&&m.gland_inner_radius<m.gland_outer_radius)||floor+m.gland_base<=open+m.platen_thickness{return Err(Refusal::Gland)}
 if m.open_time<60.0||m.open_time>900.0||m.clamp_time<900.0||m.clamp_time>86400.0{return Err(Refusal::Timing)}
 let center=[(lower[0][0]+lower[1][0])*0.5,(lower[0][1]+lower[1][1])*0.5];let platen_start=[[lower[0][0],lower[0][1],open],[lower[1][0],lower[1][1],open+m.platen_thickness]];let platen_end=[[lower[0][0],lower[0][1],b[1][2]],[lower[1][0],lower[1][1],b[1][2]+m.platen_thickness]];
 let rod_sweep=[[center[0]-m.rod_radius,center[1]-m.rod_radius,platen_end[1][2]],[center[0]+m.rod_radius,center[1]+m.rod_radius,floor+m.gland_base+m.gland_height]];let gland=[[center[0]-m.gland_outer_radius,center[1]-m.gland_outer_radius,floor+m.gland_base],[center[0]+m.gland_outer_radius,center[1]+m.gland_outer_radius,floor+m.gland_base+m.gland_height]];let platen_sweep=[platen_end[0],platen_start[1]];let glue=[[a[0][0],a[0][1],a[1][2]],[a[1][0],a[1][1],b[0][2]]];
 if [platen_start,platen_end,platen_sweep,rod_sweep,gland,glue].into_iter().any(|bounds|!valid(bounds)){return Err(Refusal::Invalid)}
 if occupied.iter().any(|o|[a,b,glue,lower,platen_sweep,rod_sweep,gland].into_iter().any(|v|overlaps(*o,v))){return Err(Refusal::Obstruction)}
 let area=width*depth;let adhesive_volume=area*(b[0][2]-a[1][2]);if !area.is_finite()||!adhesive_volume.is_finite()||adhesive_volume<=0.0{return Err(Refusal::Invalid)}Ok(Plan{panels:[a,b],glue,platen_start,platen_end,rod_sweep,gland,area,adhesive_volume,stroke,clamp_seconds:m.clamp_time})
}
