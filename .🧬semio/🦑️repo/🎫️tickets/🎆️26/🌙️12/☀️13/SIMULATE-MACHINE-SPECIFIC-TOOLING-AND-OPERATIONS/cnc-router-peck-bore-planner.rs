//! 🛠️ Plans an ideal pointed CNC peck bore over three witnessed vacuum cups.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)]pub struct Drill{pub radius:f64,pub depth:f64,pub point_angle:f64,pub flute_length:f64,pub peck_depth:f64,pub chip_clearance:f64}
#[derive(Clone,Copy,Debug)]pub struct Machine{pub bed_width:f64,pub bed_depth:f64,pub stroke:f64,pub approach:f64,pub minimum_web:f64,pub minimum_edge:f64,pub cup_radius:f64,pub collet_radius:f64,pub collet_height:f64,pub collet_bottom_offset:f64,pub spindle_radius:f64,pub spindle_height:f64,pub spindle_bottom_offset:f64,pub hood_size:[f64;3],pub hood_offset:[f64;3]}
#[derive(Clone,Copy,Debug)]pub struct Hold{pub bed:Bounds,pub cups:[[f64;2];3],pub vacuum:bool,pub extraction:bool}
#[derive(Debug)]pub struct Plan{pub stock:Bounds,pub edge_clearance:f64,pub tip_height:f64,pub shoulder_z:f64,pub tip_z:f64,pub volume:f64,pub route:Vec<f64>,pub cutter:Bounds,pub collet:Bounds,pub spindle:Bounds,pub hood:Bounds}
fn valid([lo,hi]:Bounds)->bool{(0..3).all(|i|lo[i].is_finite()&&hi[i].is_finite()&&hi[i]>lo[i])}
fn hit(a:Bounds,b:Bounds)->bool{(0..3).all(|i|a[0][i]<=b[1][i]&&b[0][i]<=a[1][i])}
fn area(a:[f64;2],b:[f64;2],c:[f64;2])->f64{(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])}
/// 🔎️ Requires finite stock, a fully supported target, extraction and a bounded peck route.
pub fn plan(stock:Bounds,timber:bool,datum:[f64;3],d:Drill,m:Machine,h:Hold,occupied:&[Bounds])->Result<Plan,&'static str>{
 let eps=1e-9;if !valid(stock)||occupied.iter().any(|b|!valid(*b))||!datum.into_iter().all(f64::is_finite){return Err("Invalid")}if !timber{return Err("Material")}
 let top=stock[1][2];if (datum[2]-top).abs()>eps{return Err("Datum")}
 if ![d.radius,d.depth,d.point_angle,d.flute_length,d.peck_depth,d.chip_clearance].into_iter().all(|v|v.is_finite()&&v>0.0)||d.point_angle>=std::f64::consts::PI||d.chip_clearance>=m.approach{return Err("Cut")}
 let tip=d.radius/(d.point_angle/2.0).tan();let pecks=(d.depth/d.peck_depth).ceil();if !tip.is_finite()||tip>=d.depth||!pecks.is_finite()||pecks<1.0||pecks>64.0{return Err("Cut")}
 if ![m.minimum_web,m.minimum_edge].into_iter().all(|v|v.is_finite()&&v>0.0)||top-d.depth-stock[0][2]<m.minimum_web||(0..2).any(|i|datum[i]-d.radius-stock[0][i]<m.minimum_edge||stock[1][i]-datum[i]-d.radius<m.minimum_edge){return Err("Web")}
 if !h.vacuum||!h.extraction||!valid(h.bed)||!m.cup_radius.is_finite()||m.cup_radius<=0.0||!m.bed_width.is_finite()||!m.bed_depth.is_finite()||m.bed_width<=0.0||m.bed_depth<=0.0||(h.bed[1][2]-stock[0][2]).abs()>eps||(0..2).any(|i|h.bed[0][i]>stock[0][i]||h.bed[1][i]<stock[1][i])||h.bed[1][0]-h.bed[0][0]>m.bed_width+eps||h.bed[1][1]-h.bed[0][1]>m.bed_depth+eps{return Err("Support")}
 for i in 0..3{let p=h.cups[i];if !p.into_iter().all(f64::is_finite)||(0..2).any(|j|p[j]-m.cup_radius<stock[0][j]||p[j]+m.cup_radius>stock[1][j])||(0..i).any(|j|(p[0]-h.cups[j][0]).hypot(p[1]-h.cups[j][1])<=2.0*m.cup_radius){return Err("Support")}}
 let triangle=area(h.cups[0],h.cups[1],h.cups[2]);if triangle.abs()<=eps{return Err("Support")}let p=[datum[0],datum[1]];if (0..3).any(|i|area(h.cups[i],h.cups[(i+1)%3],p)*triangle<=eps*triangle.abs()){return Err("Support")}
 if !m.stroke.is_finite()||!m.approach.is_finite()||m.approach<=0.0||m.stroke<d.depth+m.approach||d.flute_length<d.depth{return Err("Stroke")}
 if ![m.collet_radius,m.collet_height,m.collet_bottom_offset,m.spindle_radius,m.spindle_height,m.spindle_bottom_offset].into_iter().chain(m.hood_size).chain(m.hood_offset).all(f64::is_finite)||m.hood_size.into_iter().any(|v|v<=0.0)||m.collet_radius<d.radius||m.spindle_radius<m.collet_radius||m.collet_height<=0.0||m.spindle_height<=0.0{return Err("Rig")}
 let low=top-d.depth;let high=top+m.approach;let box_at=|r:f64,bottom:f64,height:f64|[[datum[0]-r,datum[1]-r,low+bottom],[datum[0]+r,datum[1]+r,high+bottom+height]];
 let cutter=box_at(d.radius,0.0,d.flute_length);let collet=box_at(m.collet_radius,m.collet_bottom_offset,m.collet_height);let spindle=box_at(m.spindle_radius,m.spindle_bottom_offset,m.spindle_height);
 let hood=[std::array::from_fn(|i|if i==2{low+m.hood_offset[i]-m.hood_size[i]/2.0}else{datum[i]+m.hood_offset[i]-m.hood_size[i]/2.0}),std::array::from_fn(|i|if i==2{high+m.hood_offset[i]+m.hood_size[i]/2.0}else{datum[i]+m.hood_offset[i]+m.hood_size[i]/2.0})];
 let collet_at=[[collet[0][0],collet[0][1],collet[0][2]],[collet[1][0],collet[1][1],low+m.collet_bottom_offset+m.collet_height]];let spindle_at=[[spindle[0][0],spindle[0][1],spindle[0][2]],[spindle[1][0],spindle[1][1],low+m.spindle_bottom_offset+m.spindle_height]];let hood_at=[hood[0],[hood[1][0],hood[1][1],low+m.hood_offset[2]+m.hood_size[2]/2.0]];
 if collet[0][2]<=top||spindle[0][2]<=top||hood[0][2]<=top||!hit(collet_at,spindle_at)||!hit(spindle_at,hood_at){return Err("Rig")}
 if occupied.iter().any(|o|[stock,cutter,collet,spindle,hood].into_iter().any(|part|hit(part,*o))){return Err("Obstruction")}
 let mut route=vec![high];for i in 1..=pecks as usize{route.push(top-(i as f64*d.peck_depth).min(d.depth));route.push(if i==pecks as usize{high}else{top+d.chip_clearance});}
 let volume=std::f64::consts::PI*d.radius*d.radius*(d.depth-2.0*tip/3.0);
 Ok(Plan{stock,edge_clearance:(0..2).map(|i|(datum[i]-stock[0][i]-d.radius).min(stock[1][i]-datum[i]-d.radius)).fold(f64::INFINITY,f64::min),tip_height:tip,shoulder_z:top-d.depth+tip,tip_z:top-d.depth,volume,route,cutter,collet,spindle,hood})
}
