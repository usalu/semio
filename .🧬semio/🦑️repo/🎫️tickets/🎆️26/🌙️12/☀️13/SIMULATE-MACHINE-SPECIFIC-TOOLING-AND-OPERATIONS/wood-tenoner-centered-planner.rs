//! 🪵️ Plans an assumed carriage tenoner with four disjoint cheek sweeps.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)]pub struct Tenon{pub width:f64,pub length:f64,pub cheek_depth:f64,pub grain_angle:f64}
#[derive(Clone,Debug)]pub struct Machine{pub bed:Bounds,pub fence:Bounds,pub clamp:Bounds,pub feed:f64,pub feed_limit:f64,pub minimum_shoulder:f64,pub guard:Bounds,pub heads:Vec<Bounds>}
#[derive(Debug)]pub struct Plan{pub core:Bounds,pub shoulder:f64,pub removed:f64,pub remaining:f64}
fn near(a:f64,b:f64)->bool{(a-b).abs()<1e-9}fn valid(b:Bounds)->bool{(0..3).all(|i|b[0][i].is_finite()&&b[1][i].is_finite()&&b[0][i]<b[1][i])}fn contains(a:Bounds,b:Bounds)->bool{(0..3).all(|i|a[0][i]<=b[0][i]+1e-9&&a[1][i]+1e-9>=b[1][i])}fn hit(a:Bounds,b:Bounds)->bool{(0..3).all(|i|a[0][i]<=b[1][i]&&a[1][i]>=b[0][i])}fn volume(b:Bounds)->f64{(0..3).map(|i|b[1][i]-b[0][i]).product()}fn moved(mut b:Bounds,x:f64)->Bounds{b[0][0]+=x;b[1][0]+=x;b}
/// 🪚️ Validates the fitted end, carried support and four cutter sweeps.
pub fn plan(stock:Bounds,timber:bool,q:Tenon,m:&Machine,occupied:&[Bounds])->Result<Plan,&'static str>{
 if !timber{return Err("Material")}if !valid(stock)||![m.bed,m.fence,m.clamp,m.guard].into_iter().all(valid)||m.heads.iter().chain(occupied).any(|b|!valid(*b))||![q.width,q.length,q.cheek_depth,q.grain_angle,m.feed,m.feed_limit,m.minimum_shoulder].into_iter().all(f64::is_finite){return Err("Invalid")}
 let [lo,hi]=stock;let size=[hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]];if q.width<=0.0||q.width>=size[1]||q.cheek_depth<=0.0||2.0*q.cheek_depth>=size[2]{return Err("Core")}if q.length<=0.0||size[0]-q.length<m.minimum_shoulder||m.minimum_shoulder<=0.0{return Err("Shoulder")}if q.grain_angle.abs()>0.5236{return Err("Grain")}if m.feed<q.length||m.feed>m.feed_limit{return Err("Feed")}
 if !near(m.bed[1][2],lo[2])||m.bed[0][0]>lo[0]||m.bed[1][0]<hi[0]+m.feed||m.bed[0][1]>lo[1]||m.bed[1][1]<hi[1]{return Err("Bed")}
 if !near(m.fence[1][1],lo[1])||m.fence[0][0]>lo[0]||m.fence[1][0]<hi[0]-q.length||m.fence[0][2]>lo[2]||m.fence[1][2]<hi[2]{return Err("Fence")}
 if !near(m.clamp[0][2],hi[2])||m.clamp[0][0]<lo[0]||m.clamp[1][0]>hi[0]-q.length||m.clamp[0][1]<lo[1]||m.clamp[1][1]>hi[1]{return Err("Clamp")}
 let y=(size[1]-q.width)/2.0;let x=hi[0]-q.length;let core=[[x,lo[1]+y,lo[2]+q.cheek_depth],[hi[0],hi[1]-y,hi[2]-q.cheek_depth]];let c=core;
 let strips=[[[x,lo[1],lo[2]],[hi[0],c[0][1],hi[2]]],[[x,c[1][1],lo[2]],[hi[0],hi[1],hi[2]]],[[x,c[0][1],lo[2]],[hi[0],c[1][1],c[0][2]]],[[x,c[0][1],c[1][2]],[hi[0],c[1][1],hi[2]]]].map(|b|moved(b,m.feed));
 if m.heads.iter().any(|b|!contains(m.guard,*b)){return Err("Guard")}if m.heads.len()!=4||m.heads.iter().zip(strips).any(|(a,b)|(0..2).any(|i|(0..3).any(|j|!near(a[i][j],b[i][j])))){return Err("Heads")}
 let mut swept=stock;swept[1][0]+=m.feed;let mut clamp=m.clamp;clamp[1][0]+=m.feed;if occupied.iter().any(|b|hit(*b,m.guard)||hit(*b,swept)||hit(*b,clamp)){return Err("Collision")}
 let removed:f64=m.heads.iter().copied().map(volume).sum();Ok(Plan{core,shoulder:x,removed,remaining:volume(stock)-removed})
}
