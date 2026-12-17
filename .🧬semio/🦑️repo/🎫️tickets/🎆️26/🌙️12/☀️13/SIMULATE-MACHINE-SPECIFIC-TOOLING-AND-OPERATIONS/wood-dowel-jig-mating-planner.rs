//! 🪵️ Plans paired aligned blind sockets and an idealized fitted dowel envelope.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy)]pub struct Dowel{pub radius:f64,pub length:f64,pub fluted:bool}
#[derive(Clone,Copy)]pub struct Jig{pub socket_radius:f64,pub socket_depth:f64,pub minimum_web:f64,pub minimum_edge:f64,pub bit_radius:f64,pub bit_usable:f64,pub stop_depth:f64,pub bushing_inner:f64,pub bushing_outer:f64,pub bushing_length:f64,pub max_bushing_clearance:f64,pub body_a:Bounds,pub body_b:Bounds,pub fence_a:Bounds,pub fence_b:Bounds}
#[derive(Debug)]pub struct Plan{pub socket_volume:f64,pub dowel_envelope_volume:f64,pub assembled_b:Bounds}
fn near(a:f64,b:f64)->bool{(a-b).abs()<1e-9}fn valid(b:Bounds)->bool{(0..3).all(|i|b[0][i].is_finite()&&b[1][i].is_finite()&&b[0][i]<b[1][i])}fn contains(a:Bounds,b:Bounds)->bool{(0..3).all(|i|a[0][i]<=b[0][i]+1e-9&&a[1][i]+1e-9>=b[1][i])}fn hit(a:Bounds,b:Bounds)->bool{(0..3).all(|i|a[0][i]<=b[1][i]&&a[1][i]>=b[0][i])}
/// 🪛️ Requires two distinct certified members, setup witnesses and coaxial blind sockets.
pub fn plan(a:Bounds,b:Bounds,id_a:&str,id_b:&str,timber:bool,witness:bool,offset:[f64;3],da:[f64;3],db:[f64;3],pin:Dowel,j:Jig,occupied:&[Bounds])->Result<Plan,&'static str>{
 if !timber||id_a.is_empty()||id_b.is_empty()||id_a==id_b{return Err("Member")}if !witness||!pin.fluted{return Err("Witness")}if ![a,b,j.body_a,j.body_b,j.fence_a,j.fence_b].into_iter().all(valid)||occupied.iter().any(|b|!valid(*b))||!offset.into_iter().chain(da).chain(db).all(f64::is_finite){return Err("Invalid")}
 let mut assembled=b;for axis in 0..3{assembled[0][axis]+=offset[axis];assembled[1][axis]+=offset[axis]};if !near(a[1][0],assembled[0][0])||!(1..3).all(|i|near(a[0][i],assembled[0][i])&&near(a[1][i],assembled[1][i])&&near(offset[i],0.0)){return Err("Mating")}
 if !near(da[0],a[1][0])||!near(db[0],b[0][0]){return Err("Face")}if !near(da[1],db[1]+offset[1])||!near(da[2],db[2]+offset[2]){return Err("Axis")}
 for (stock,p) in [(a,da),(b,db)]{if [p[1]-stock[0][1],stock[1][1]-p[1],p[2]-stock[0][2],stock[1][2]-p[2]].into_iter().any(|v|v<j.minimum_edge){return Err("Edge")}}
 if j.socket_depth+j.minimum_web>a[1][0]-a[0][0]||j.socket_depth+j.minimum_web>b[1][0]-b[0][0]{return Err("Web")}
 if ![j.socket_radius,j.socket_depth,j.minimum_web,j.minimum_edge,j.bit_radius,j.bit_usable,j.stop_depth,j.bushing_inner,j.bushing_outer,j.bushing_length,j.max_bushing_clearance].into_iter().all(|x|x.is_finite()&&x>0.0)||!near(j.bit_radius,j.socket_radius)||(j.bushing_inner<=j.bit_radius||j.bushing_inner-j.bit_radius>j.max_bushing_clearance)||j.bushing_outer<=j.bushing_inner||j.bit_usable<j.socket_depth||!near(j.stop_depth,j.socket_depth){return Err("Tool")}
 let bush=|p:[f64;3],x0:f64,x1:f64|[[x0,p[1]-j.bushing_outer,p[2]-j.bushing_outer],[x1,p[1]+j.bushing_outer,p[2]+j.bushing_outer]];
 if !contains(j.body_a,bush(da,da[0],da[0]+j.bushing_length))||!contains(j.body_b,bush(db,db[0]-j.bushing_length,db[0]))||!near(j.fence_a[1][1],a[0][1])||!near(j.fence_b[1][1],b[0][1])||j.fence_a[1][0]>a[1][0]||j.fence_b[0][0]<b[0][0]||j.fence_a[0][2]>a[0][2]||j.fence_a[1][2]<a[1][2]||j.fence_b[0][2]>b[0][2]||j.fence_b[1][2]<b[1][2]||hit(j.body_a,b)||hit(j.body_b,a){return Err("Fixture")}
 if !pin.radius.is_finite()||!pin.length.is_finite()||!near(pin.radius,j.socket_radius)||pin.length<=0.0||pin.length>=2.0*j.socket_depth{return Err("Fit")}
 if occupied.iter().any(|p|[a,b,assembled,j.body_a,j.body_b,j.fence_a,j.fence_b].into_iter().any(|part|hit(part,*p))){return Err("Obstruction")}
 Ok(Plan{socket_volume:std::f64::consts::PI*j.socket_radius.powi(2)*j.socket_depth,dowel_envelope_volume:std::f64::consts::PI*pin.radius.powi(2)*pin.length,assembled_b:assembled})
}
