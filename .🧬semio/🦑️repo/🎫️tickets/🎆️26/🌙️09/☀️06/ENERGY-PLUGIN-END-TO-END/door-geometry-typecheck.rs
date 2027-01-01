#![allow(dead_code)]
#[derive(Default)]
pub struct ContainmentCheck;
impl ContainmentCheck { pub fn step(&mut self, _: &[[f64;3]], _: &[[f64;3]], _: usize) -> Option<bool> { Some(true) } }
fn triangle_area_vector(origin:[f64;3],a:[f64;3],b:[f64;3])->[f64;3] {
 let [ax,ay,az]=std::array::from_fn(|i|a[i]-origin[i]);let [bx,by,bz]=std::array::from_fn(|i|b[i]-origin[i]);
 [ay*bz-az*by,az*bx-ax*bz,ax*by-ay*bx]
}
fn triangle_area_m2(o:[f64;3],a:[f64;3],b:[f64;3])->f64 {let c=triangle_area_vector(o,a,b);c[0].hypot(c[1]).hypot(c[2])*0.5}
fn normalize_polygon_normal(n:[f64;3])->[f64;3] {let l=n[0].hypot(n[1]).hypot(n[2]);if l==0.0 {[0.0;3]} else {n.map(|v|v/l)}}
fn polygon_normal(r:&[[f64;3]])->[f64;3] {let mut n=[0.0;3];for i in 1..r.len()-1 {for (v,c) in n.iter_mut().zip(triangle_area_vector(r[0],r[i],r[i+1])){*v+=c}}normalize_polygon_normal(n)}
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🚪️door-check/🦀️.rs"] mod actual;
fn main() {
 let host=[[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,0.0,4.0],[0.0,0.0,4.0]];
 let mut frame=actual::ApertureBayFrame::new(host[0],polygon_normal(&host));for v in host {frame.include(v)}
 assert_eq!(frame.rectangle(2,1,1.0,2.0,0.0),[[2.75,0.0,0.0],[3.25,0.0,0.0],[3.25,0.0,2.0],[2.75,0.0,2.0]]);
 let a=[[1.0,0.0,0.0],[2.0,0.0,0.0],[2.0,0.0,0.8],[1.0,0.0,0.8]];
 let b=[[1.5,0.0,0.2],[2.2,0.0,0.2],[2.2,0.0,0.7],[1.5,0.0,0.7]];
 let c=[[2.4,0.0,0.2],[3.0,0.0,0.2],[3.0,0.0,0.7],[2.4,0.0,0.7]];
 assert!(actual::authored_openings_may_overlap(&host,&a,&b));
 assert!(!actual::authored_openings_may_overlap(&host,&a,&c));
 let bow=[[0.5,0.0,0.0],[1.0,0.0,0.4],[0.5,0.0,0.4],[0.9,0.0,0.0]];
 assert!(!actual::door_polygon_fits(&host,&bow,1e-3));
 println!("Shared geometry compiled; bay, overlap and simplicity checks passed with a stub host-containment boundary.");
}
