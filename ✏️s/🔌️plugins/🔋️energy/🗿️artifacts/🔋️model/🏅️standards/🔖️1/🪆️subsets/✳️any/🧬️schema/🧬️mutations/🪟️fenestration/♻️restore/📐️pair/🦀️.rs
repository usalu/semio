//! 📐️ Incremental authored window and door pair proof for a stable host.
use semio_s_plugin_energy_engine_geometry::{AuthoredOpeningOverlap,DoorGeometryCheck};

/// 🔎️ Tests both original polygons against their host before comparing their edges.
#[derive(Default)]
pub struct AuthoredWindowDoorPair { window:DoorGeometryCheck, door:DoorGeometryCheck, overlap:AuthoredOpeningOverlap, phase:u8, result:Option<bool> }
impl AuthoredWindowDoorPair {
 /// ➡️ Advances one bounded geometry step over the same retained host and rings; false includes implicit or uncertain geometry.
 pub fn step(&mut self,host:&[[f64;3]],window:&[[f64;3]],door:&[[f64;3]],tolerance:f64)->Option<bool>{
  if let Some(result)=self.result{return Some(result)}
  if window.is_empty()||door.is_empty()||!tolerance.is_finite()||tolerance<0.0{self.result=Some(false);return self.result}
  match self.phase {
   0=>if let Some(valid)=self.window.step(host,window,tolerance){if valid{self.phase=1}else{self.result=Some(false)}},
   1=>if let Some(valid)=self.door.step(host,door,tolerance){if valid&&self.window.projection_axis()==self.door.projection_axis(){self.phase=2}else{self.result=Some(false)}},
   2=>if let Some(overlap)=self.overlap.step(window,door,self.window.projection_axis()){self.result=Some(!overlap)},
   _=>self.result=Some(false),
  }
  self.result
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn authored_pair_refuses_overlap_touching_and_implicit_rings(){
  let host=[[0.,0.,0.],[8.,0.,0.],[8.,0.,4.],[0.,0.,4.]];
  let window=[[1.,0.,1.],[2.,0.,1.],[2.,0.,2.],[1.,0.,2.]];
  let safe=[[4.,0.,1.],[5.,0.,1.],[5.,0.,2.],[4.,0.,2.]];
  let touch=[[2.,0.,1.],[3.,0.,1.],[3.,0.,2.],[2.,0.,2.]];
  let overlap=[[1.5,0.,1.],[2.5,0.,1.],[2.5,0.,2.],[1.5,0.,2.]];
  for (door,expected) in [(&safe[..],true),(&touch[..],false),(&overlap[..],false),(&[][..],false)] {
   let mut check=AuthoredWindowDoorPair::default();
   let result=(0..10000).find_map(|_|check.step(&host,&window,door,1e-3)).expect("bounded pair proof");
   assert_eq!(result,expected);
  }
 }
}
