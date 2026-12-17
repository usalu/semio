//! 🪚️ Two stopped diamond-disc kerfs in a certified concrete panel.
pub type Bounds = [[f64;3];2];
#[derive(Clone,Copy,Debug)]
pub struct ChaserCut {pub width:f64,pub length:f64,pub depth:f64}
#[derive(Clone,Copy,Debug)]
pub struct ChaserTool {
 pub radius:f64,pub kerf:f64,pub max_depth:f64,pub feed_travel:f64,pub edge_web:f64,pub bottom_web:f64,
 pub shoe_length:f64,pub shoe_width:f64,pub shoe_offset:f64,pub guard_width:f64,pub guard_height:f64,
 pub motor_size:[f64;3],pub motor_offset:[f64;3],pub dust_size:[f64;3],pub dust_offset:[f64;3],
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Refusal {Material,Invalid,Face,Depth,Discs,Travel,Edge,Support,Guard,Obstruction}
#[derive(Clone,Copy,Debug)]
pub struct ChaserPlan {pub stock:Bounds,pub wheels:[Bounds;2],pub shoes:[Bounds;2],pub guard:Bounds,pub motor:Bounds,pub dust:Bounds,pub wheel_centers:[[f64;3];2],pub chord:f64,pub removed_volume:f64,pub retained_rib_width:f64}
fn valid([lo,hi]:Bounds)->bool {lo.into_iter().zip(hi).all(|(a,b)|a.is_finite()&&b.is_finite()&&b>a)}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
/// 🛠️ Plans an aligned positive-X pass; occupied bounds are conservative closed envelopes.
pub fn plan_wall_chaser(stock:Bounds,concrete:bool,station:[f64;3],cut:ChaserCut,t:ChaserTool,occupied:&[Bounds])->Result<ChaserPlan,Refusal>{
 if !concrete{return Err(Refusal::Material)}
 let dims=[cut.width,cut.length,cut.depth,t.radius,t.kerf,t.max_depth,t.feed_travel,t.edge_web,t.bottom_web,t.shoe_length,t.shoe_width,t.shoe_offset,t.guard_width,t.guard_height];
 if !valid(stock)||!station.into_iter().chain(t.motor_offset).chain(t.dust_offset).all(f64::is_finite)||!dims.into_iter().chain(t.motor_size).chain(t.dust_size).all(|v|v.is_finite()&&v>0.0)||occupied.iter().any(|b|!valid(*b)){return Err(Refusal::Invalid)}
 let [lo,hi]=stock;let [x,y,z]=station;
 if (z-hi[2]).abs()>1e-8{return Err(Refusal::Face)}
 if cut.depth>t.max_depth||cut.depth>=t.radius||hi[2]-lo[2]-cut.depth<t.bottom_web{return Err(Refusal::Depth)}
 if cut.width<=2.0*t.kerf{return Err(Refusal::Discs)}
 if cut.length>t.feed_travel{return Err(Refusal::Travel)}
 let chord=(2.0*t.radius*cut.depth-cut.depth*cut.depth).sqrt();let end=x+cut.length;
 if x-chord-lo[0]<t.edge_web||hi[0]-end-chord<t.edge_web||y-cut.width/2.0-lo[1]<t.edge_web||hi[1]-y-cut.width/2.0<t.edge_web{return Err(Refusal::Edge)}
 let shoes=[-1.0,1.0].map(|side|[[x-t.shoe_length/2.0,y+side*t.shoe_offset-t.shoe_width/2.0,z],[end+t.shoe_length/2.0,y+side*t.shoe_offset+t.shoe_width/2.0,z]]);
 if shoes.iter().any(|b|b[0][0]<lo[0]||b[1][0]>hi[0]||b[0][1]<lo[1]||b[1][1]>hi[1])||t.shoe_offset-t.shoe_width/2.0<cut.width/2.0{return Err(Refusal::Support)}
 if t.guard_width<cut.width||t.guard_height<2.0*t.radius-cut.depth{return Err(Refusal::Guard)}
 let centers=[-1.0,1.0].map(|sign|[x,y+sign*(cut.width-t.kerf)/2.0,z+t.radius-cut.depth]);
 let wheels=centers.map(|[x,y,z]|[[x-t.radius,y-t.kerf/2.0,z-t.radius],[end+t.radius,y+t.kerf/2.0,z+t.radius]]);
 let guard=[[x-t.radius,y-t.guard_width/2.0,z],[end+t.radius,y+t.guard_width/2.0,z+t.guard_height]];
 let component=|offset:[f64;3],size:[f64;3]|[[x+offset[0]-size[0]/2.0,y+offset[1]-size[1]/2.0,z+offset[2]-size[2]/2.0],[end+offset[0]+size[0]/2.0,y+offset[1]+size[1]/2.0,z+offset[2]+size[2]/2.0]];
 let motor=component(t.motor_offset,t.motor_size);let dust=component(t.dust_offset,t.dust_size);
 if motor[0][2]<z||dust[0][2]<z||hits(motor,guard)||hits(dust,guard)||hits(motor,dust)||wheels.iter().any(|w|hits(*w,motor)||hits(*w,dust)||shoes.iter().any(|s|hits(*w,*s))){return Err(Refusal::Guard)}
 for &o in occupied {if hits(o,stock)||wheels.into_iter().chain(shoes).chain([guard,motor,dust]).any(|part|hits(o,part)){return Err(Refusal::Obstruction)}}
 let a=t.radius-cut.depth;let segment=t.radius*t.radius*(a/t.radius).acos()-a*chord;let removed=2.0*t.kerf*(cut.depth*cut.length+segment);
 if !removed.is_finite()||removed<=0.0{return Err(Refusal::Invalid)}
 Ok(ChaserPlan {stock,wheels,shoes,guard,motor,dust,wheel_centers:centers,chord,removed_volume:removed,retained_rib_width:cut.width-2.0*t.kerf})
}

#[path = "🧱️brep/🦀️.rs"]
pub mod brep;
