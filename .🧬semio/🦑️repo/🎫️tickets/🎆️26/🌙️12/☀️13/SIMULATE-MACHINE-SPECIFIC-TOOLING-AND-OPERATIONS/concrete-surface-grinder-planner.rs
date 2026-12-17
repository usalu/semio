//! 🪨️ Plans a calibrated, level circular-pad pass on certified cured concrete.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)]pub struct Tool{pub pad_diameter:f64,pub grind_depth:f64,pub max_pass_depth:f64,pub feed_travel:f64,pub minimum_web:f64,pub shroud_radius:f64,pub shroud_bottom_offset:f64,pub shroud_height:f64,pub body_size:[f64;3],pub body_offset:[f64;3],pub approach:f64,pub pad_height:f64}
#[derive(Clone,Copy,Debug)]pub struct Support{pub platform:Bounds,pub supported:bool,pub extraction_confirmed:bool}
#[derive(Clone,Debug)]pub struct Plan{pub stock:Bounds,pub start:[f64;3],pub end:[f64;3],pub pass_depths:Vec<f64>,pub pad:Bounds,pub shroud:Bounds,pub body:Bounds,pub area:f64,pub removed:f64,pub remaining:f64}
fn valid([lo,hi]:Bounds)->bool{(0..3).all(|i|lo[i].is_finite()&&hi[i].is_finite()&&hi[i]>lo[i])}
fn hit(a:Bounds,b:Bounds)->bool{(0..3).all(|i|a[0][i]<=b[1][i]&&b[0][i]<=a[1][i])}
/// 🛞️ Admits repeated calibrated horizontal-pad passes and an intact supported slab.
pub fn plan(stock:Bounds,cured:bool,start:[f64;3],end:[f64;3],axis:[f64;3],tool:Tool,support:Support,occupied:&[Bounds])->Result<Plan,&'static str>{
 const EPS:f64=1e-9;const EDGE:f64=1e-6;
 if !valid(stock)||occupied.iter().any(|b|!valid(*b))||!start.into_iter().chain(end).chain(axis).all(f64::is_finite)||!tool.grind_depth.is_finite()||tool.grind_depth<=0.0{return Err("Invalid")}
 if !cured{return Err("Material")}
 if axis[0].abs()>1e-12||axis[1].abs()>1e-12||(axis[2]+1.0).abs()>1e-12{return Err("Axis")}
 let top=stock[1][2];if (start[2]-top).abs()>EPS||(end[2]-top).abs()>EPS{return Err("Datum")}
 let travel=end[0]-start[0];if !travel.is_finite()||travel<=EPS||(end[1]-start[1]).abs()>EPS||!tool.feed_travel.is_finite()||travel>tool.feed_travel+EPS{return Err("Feed")}
 let Tool{pad_diameter,grind_depth,max_pass_depth,minimum_web,shroud_radius,shroud_bottom_offset,shroud_height,body_size,body_offset,approach,pad_height,..}=tool;
 if ![pad_diameter,grind_depth,max_pass_depth,minimum_web,shroud_radius,shroud_bottom_offset,shroud_height,approach,pad_height].into_iter().chain(body_size).chain(body_offset).all(f64::is_finite)||!(0.1..=0.5).contains(&pad_diameter)||!(0.001..=0.02).contains(&grind_depth)||max_pass_depth<=0.0||max_pass_depth>0.001||minimum_web<=0.0||shroud_radius<pad_diameter*0.5||shroud_bottom_offset<=grind_depth||shroud_height<=0.0||approach<=0.0||pad_height<=0.0||body_size.into_iter().any(|v|v<=0.0){return Err("Tool")}
 if top-grind_depth-stock[0][2]<minimum_web{return Err("Web")}
 let y=start[1];if start[0]-shroud_radius-stock[0][0]<EDGE||stock[1][0]-end[0]-shroud_radius<EDGE||y-shroud_radius-stock[0][1]<EDGE||stock[1][1]-y-shroud_radius<EDGE{return Err("Footprint")}
 if !support.supported||!support.extraction_confirmed||!valid(support.platform)||(support.platform[1][2]-stock[0][2]).abs()>EPS||(0..2).any(|i|support.platform[0][i]>stock[0][i]||support.platform[1][i]<stock[1][i]){return Err("Support")}
 let low=top-grind_depth;let high=top+approach;let pad=[[start[0]-pad_diameter*0.5,y-pad_diameter*0.5,low],[end[0]+pad_diameter*0.5,y+pad_diameter*0.5,high+pad_height]];let shroud=[[start[0]-shroud_radius,y-shroud_radius,low+shroud_bottom_offset],[end[0]+shroud_radius,y+shroud_radius,high+shroud_bottom_offset+shroud_height]];let body=[[start[0]+body_offset[0]-body_size[0]*0.5,y+body_offset[1]-body_size[1]*0.5,low+body_offset[2]-body_size[2]*0.5],[end[0]+body_offset[0]+body_size[0]*0.5,y+body_offset[1]+body_size[1]*0.5,high+body_offset[2]+body_size[2]*0.5]];
 let shroud_low=[shroud[0],[shroud[1][0],shroud[1][1],low+shroud_bottom_offset+shroud_height]];let body_low=[body[0],[body[1][0],body[1][1],low+body_offset[2]+body_size[2]*0.5]];if body[0][2]<=top||!hit(shroud_low,body_low){return Err("Tool")}
 if occupied.iter().any(|o|[stock,pad,shroud,body].into_iter().any(|b|hit(b,*o))){return Err("Obstruction")}
 let count=(grind_depth/max_pass_depth).ceil();if !count.is_finite()||count<1.0||count>20.0{return Err("Tool")}let pass_depths=(1..=count as usize).map(|i|(i as f64*max_pass_depth).min(grind_depth)).collect();let area=pad_diameter*travel+std::f64::consts::PI*(pad_diameter*0.5).powi(2);let removed=area*grind_depth;let remaining=(0..3).map(|i|stock[1][i]-stock[0][i]).product::<f64>()-removed;if !remaining.is_finite()||remaining<=0.0{return Err("Invalid")}Ok(Plan{stock,start,end,pass_depths,pad,shroud,body,area,removed,remaining})
}
