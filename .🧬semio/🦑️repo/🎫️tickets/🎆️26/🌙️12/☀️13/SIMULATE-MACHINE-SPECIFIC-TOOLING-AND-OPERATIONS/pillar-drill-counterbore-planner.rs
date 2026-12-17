//! 🕳️ Piloted flat counterbore in a certified aligned steel box.
pub type Bounds = [[f64; 3]; 2];
/// 🪪️ A caller-proved single open pilot; this record is not itself a B-Rep certificate.
#[derive(Clone, Copy, Debug)]
pub struct Pilot { pub center:[f64;2], pub radius:f64, pub through:bool }
/// 🛠️ Installed cutter, pilot, spindle, and explicitly authored table/clamp geometry.
#[derive(Clone, Copy, Debug)]
pub struct Tool { pub diameter:f64,pub depth:f64,pub pilot_radius:f64,pub pilot_length:f64,pub usable_flute:f64,pub stroke:f64,pub approach:f64,pub head_radius:f64,pub head_height:f64,pub head_bottom_offset:f64,pub min_web:f64,pub min_edge:f64,pub table:Bounds,pub clamp:Bounds }
/// 📐️ Conservative swept tool bounds and annular removed volume.
#[derive(Clone, Copy, Debug)]
pub struct Plan { pub stock:Bounds, pub cutter:Bounds,pub head:Bounds,pub removed:f64,pub remaining_pilot_radius:f64,pub floor:f64 }
/// 🚫️ Refusal category for an uncertifiable setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { Steel, Pilot, Web, Stroke, Support, Obstruction }
fn valid([lo,hi]:Bounds)->bool {lo.into_iter().zip(hi).all(|(a,b)|a.is_finite()&&b.is_finite()&&b>a&&(b-a).is_finite())}
fn overlaps([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
fn interiors_overlap([a,b]:Bounds,[c,d]:Bounds,tol:f64)->bool {(0..3).all(|i|a[i]<d[i]-tol&&b[i]>c[i]+tol)}
/// 🛂️ Checks a supplied pilot witness and all conservative tool/fixture envelopes.
pub fn plan(stock:Bounds,pilot:Pilot,station:[f64;3],tool:Tool,steel:bool,support:bool,occupied:&[Bounds],tol:f64)->Result<Plan,Refusal>{
 use Refusal::*;let [lo,hi]=stock;
 if !steel||!valid(stock)||!tol.is_finite()||tol<=0.0{return Err(Steel)}
 let r=tool.diameter*0.5;let h=hi[2]-lo[2];
 if !station.into_iter().chain(pilot.center).all(f64::is_finite)||!pilot.radius.is_finite()||!pilot.through||(station[2]-hi[2]).abs()>tol||(station[0]-pilot.center[0]).abs()>tol||(station[1]-pilot.center[1]).abs()>tol||!r.is_finite()||r<=pilot.radius||!tool.pilot_radius.is_finite()||tool.pilot_radius<=0.0||tool.pilot_radius>=pilot.radius||!tool.pilot_length.is_finite()||!tool.approach.is_finite()||tool.approach<=0.0||tool.pilot_length<=tool.approach||tool.pilot_length>h-tool.depth{return Err(Pilot)}
 if ![tool.depth,tool.min_web,tool.min_edge].into_iter().all(|v|v.is_finite()&&v>0.0)||h-tool.depth<tool.min_web||station[0]-r-lo[0]<tool.min_edge||hi[0]-station[0]-r<tool.min_edge||station[1]-r-lo[1]<tool.min_edge||hi[1]-station[1]-r<tool.min_edge{return Err(Web)}
 if ![tool.stroke,tool.usable_flute,tool.head_radius,tool.head_height,tool.head_bottom_offset].into_iter().all(|v|v.is_finite()&&v>0.0)||tool.stroke<tool.depth+tool.approach||tool.usable_flute<tool.depth||tool.head_bottom_offset<=tool.depth+tol{return Err(Stroke)}
 let [ta,tb]=tool.table;let [ca,cb]=tool.clamp;
 if !support||!valid(tool.table)||!valid(tool.clamp)||(tb[2]-lo[2]).abs()>tol||ta[0]>lo[0]||tb[0]<hi[0]||ta[1]>lo[1]||tb[1]<hi[1]||(ca[2]-hi[2]).abs()>tol||cb[0]<=lo[0]||ca[0]>=hi[0]||cb[1]<=lo[1]||ca[1]>=hi[1]{return Err(Support)}
 let [x,y,z]=station;let cutter=[[x-r,y-r,z-tool.depth-tool.pilot_length],[x+r,y+r,z+tool.approach+tool.usable_flute]];let head=[[x-tool.head_radius,y-tool.head_radius,z-tool.depth+tool.head_bottom_offset],[x+tool.head_radius,y+tool.head_radius,z-tool.depth+tool.head_bottom_offset+tool.head_height+tool.approach]];
 if !valid(cutter)||!valid(head)||[tool.table,tool.clamp].into_iter().chain(occupied.iter().copied()).any(|b|!valid(b)||overlaps(b,cutter)||overlaps(b,head))||occupied.iter().copied().any(|b|interiors_overlap(b,stock,tol)||interiors_overlap(b,tool.table,tol)||interiors_overlap(b,tool.clamp,tol)){return Err(Obstruction)}
 let removed=std::f64::consts::PI*(r*r-pilot.radius*pilot.radius)*tool.depth;if !removed.is_finite()||removed<=0.0{return Err(Pilot)}
 Ok(Plan{stock,cutter,head,removed,remaining_pilot_radius:pilot.radius,floor:z-tool.depth})
}
