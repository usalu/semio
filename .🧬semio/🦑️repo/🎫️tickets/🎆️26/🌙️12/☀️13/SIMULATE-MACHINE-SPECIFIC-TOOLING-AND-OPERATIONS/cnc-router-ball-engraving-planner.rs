//! 🌀️ Plans one vacuum-held vertical spherical-cap engraving.
pub type Bounds = [[f64;3];2];
#[derive(Clone,Copy,Debug)] pub struct Ball {pub radius:f64,pub depth:f64,pub flute_length:f64,pub shank_radius:f64}
#[derive(Clone,Copy,Debug)] pub struct Machine {pub bed_width:f64,pub bed_depth:f64,pub stroke:f64,pub approach:f64,pub minimum_web:f64,pub minimum_edge:f64,pub cup_radius:f64,pub collet_radius:f64,pub collet_height:f64,pub collet_bottom_offset:f64,pub spindle_radius:f64,pub spindle_height:f64,pub spindle_bottom_offset:f64,pub hood_size:[f64;3],pub hood_offset:[f64;3]}
#[derive(Clone,Copy,Debug)] pub struct Hold {pub bed:Bounds,pub cups:[[f64;2];3],pub vacuum:bool,pub extraction:bool}
#[derive(Clone,Debug)] pub struct Plan {pub stock:Bounds,pub datum:[f64;3],pub sphere_center:[f64;3],pub tip_z:f64,pub mouth_radius:f64,pub removed_volume:f64,pub edge_clearance:f64,pub path:[[f64;3];3],pub cutter:Bounds,pub collet:Bounds,pub spindle:Bounds,pub hood:Bounds}
fn valid([lo,hi]:Bounds)->bool {(0..3).all(|i|lo[i].is_finite()&&hi[i].is_finite()&&hi[i]>lo[i])}
fn hit(a:Bounds,b:Bounds)->bool {(0..3).all(|i|a[0][i]<=b[1][i]&&b[0][i]<=a[1][i])}
fn area(a:[f64;2],b:[f64;2],c:[f64;2])->f64 {(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])}
/// 🎯️ Requires the selected top face, vertical axis, three cups and a clear full tool sweep.
pub fn plan(stock:Bounds,timber:bool,datum:[f64;3],axis:[f64;3],ball:Ball,m:Machine,h:Hold,occupied:&[Bounds])->Result<Plan,&'static str>{
 const EPS:f64=1e-9;
 if !valid(stock)||occupied.iter().any(|b|!valid(*b))||!datum.into_iter().chain(axis).all(f64::is_finite){return Err("Invalid")}
 if !timber{return Err("Material")}
 if (axis[0].abs()>1e-12)||(axis[1].abs()>1e-12)||(axis[2]+1.0).abs()>1e-12{return Err("Axis")}
 let top=stock[1][2];if (datum[2]-top).abs()>EPS{return Err("Datum")}
 if ![ball.radius,ball.depth,ball.flute_length,ball.shank_radius].into_iter().all(|v|v.is_finite()&&v>0.0){return Err("Invalid")}
 if ![m.approach,m.stroke,m.minimum_web,m.minimum_edge,m.collet_radius,m.collet_height,m.spindle_radius,m.spindle_height].into_iter().all(|v|v.is_finite()&&v>0.0)||ball.depth>ball.radius||ball.flute_length<2.0*ball.radius||ball.shank_radius>ball.radius||m.collet_radius<ball.shank_radius||m.spindle_radius<m.collet_radius||m.stroke<ball.depth+m.approach{return Err("Tool")}
 if !m.collet_bottom_offset.is_finite()||!m.spindle_bottom_offset.is_finite()||!m.hood_size.into_iter().chain(m.hood_offset).all(f64::is_finite)||m.hood_size.into_iter().any(|v|v<=0.0){return Err("Tool")}
 if top-ball.depth-stock[0][2]<m.minimum_web||(0..2).any(|i|datum[i]-ball.radius-stock[0][i]<m.minimum_edge||stock[1][i]-datum[i]-ball.radius<m.minimum_edge){return Err("Footprint")}
 if !h.vacuum||!h.extraction||!valid(h.bed)||![m.cup_radius,m.bed_width,m.bed_depth].into_iter().all(|v|v.is_finite()&&v>0.0)||(h.bed[1][2]-stock[0][2]).abs()>EPS||(0..2).any(|i|h.bed[0][i]>stock[0][i]||h.bed[1][i]<stock[1][i])||h.bed[1][0]-h.bed[0][0]>m.bed_width+EPS||h.bed[1][1]-h.bed[0][1]>m.bed_depth+EPS{return Err("Support")}
 for i in 0..3{let p=h.cups[i];if !p.into_iter().all(f64::is_finite)||(0..2).any(|j|p[j]-m.cup_radius<stock[0][j]||p[j]+m.cup_radius>stock[1][j])||(0..i).any(|j|(p[0]-h.cups[j][0]).hypot(p[1]-h.cups[j][1])<=2.0*m.cup_radius){return Err("Support")}}
 let tri=area(h.cups[0],h.cups[1],h.cups[2]);if tri.abs()<=EPS{return Err("Support")}let point=[datum[0],datum[1]];if (0..3).any(|i|area(h.cups[i],h.cups[(i+1)%3],point)*tri<=EPS*tri.abs()){return Err("Support")}
 let low=top-ball.depth;let high=top+m.approach;let sweep=|r:f64,offset:f64,height:f64|[[datum[0]-r,datum[1]-r,low+offset],[datum[0]+r,datum[1]+r,high+offset+height]];
 let cutter=sweep(ball.radius,0.0,ball.flute_length);let collet=sweep(m.collet_radius,m.collet_bottom_offset,m.collet_height);let spindle=sweep(m.spindle_radius,m.spindle_bottom_offset,m.spindle_height);
 let hood=[std::array::from_fn(|i|if i==2{low+m.hood_offset[i]-m.hood_size[i]/2.0}else{datum[i]+m.hood_offset[i]-m.hood_size[i]/2.0}),std::array::from_fn(|i|if i==2{high+m.hood_offset[i]+m.hood_size[i]/2.0}else{datum[i]+m.hood_offset[i]+m.hood_size[i]/2.0})];
 let at_low=|b:Bounds|[b[0],[b[1][0],b[1][1],b[1][2]-(high-low)]];if collet[0][2]<=top||spindle[0][2]<=top||hood[0][2]<=top||!hit(at_low(collet),at_low(spindle))||!hit(at_low(spindle),at_low(hood)){return Err("Tool")}
 if occupied.iter().any(|o|[stock,cutter,collet,spindle,hood].into_iter().any(|b|hit(b,*o))){return Err("Obstruction")}
 let mouth_radius=(ball.depth*(2.0*ball.radius-ball.depth)).sqrt();let removed_volume=std::f64::consts::PI*ball.depth.powi(2)*(ball.radius-ball.depth/3.0);let tip_z=top-ball.depth;
 if !mouth_radius.is_finite()||!removed_volume.is_finite()||removed_volume<=0.0{return Err("Invalid")}
 Ok(Plan{stock,datum,sphere_center:[datum[0],datum[1],tip_z+ball.radius],tip_z,mouth_radius,removed_volume,edge_clearance:(0..2).map(|i|(datum[i]-stock[0][i]-ball.radius).min(stock[1][i]-datum[i]-ball.radius)).fold(f64::INFINITY,f64::min),path:[[datum[0],datum[1],high],[datum[0],datum[1],low],[datum[0],datum[1],high]],cutter,collet,spindle,hood})
}
