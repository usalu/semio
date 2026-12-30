use semio_s_artifact_raster_raster_model::{layer_node_id,RasterLayerNode};
use super::{layer_at,walk::{MergeWalk,WalkStep}};

/// 🎯️ The result of one bounded selection-validation step.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ValidationStep { Pending, Complete, Missing }

/// 🧮️ Validates identities without retaining references; callers must preserve the same immutable inputs until completion.
#[derive(Default)]
pub struct SelectionValidation { walk:MergeWalk, id:usize, offset:usize, comparing:bool, terminal:Option<ValidationStep> }

impl SelectionValidation {
 /// 🎟️ Reports the minimum byte grant needed for the next transition.
 pub fn minimum_copy_bytes(&self,layers:&[RasterLayerNode],ids:&[String])->Result<usize,&'static str> {
  if !self.comparing || self.terminal.is_some() {return Ok(0);}
  let target=ids.get(self.id).ok_or("raster.merge-source-path-changed")?;
  let current=layer_node_id(layer_at(layers,self.walk.path()).ok_or("raster.merge-source-path-changed")?);
  if current.len()!=target.len() || self.offset==target.len() {return Ok(0);}
  if self.offset>target.len() {return Err("raster.merge-source-path-changed");}
  Ok(2)
 }
 /// ⏭️ Performs one tree transition or compares at most 256 identity bytes.
 pub fn step(&mut self,layers:&[RasterLayerNode],ids:&[String],copy_budget:usize)->Result<(ValidationStep,usize),&'static str> {
  if let Some(done)=self.terminal {return Ok((done,0));}
  let Some(target)=ids.get(self.id) else {self.terminal=Some(ValidationStep::Complete);return Ok((ValidationStep::Complete,0))};
  if self.comparing {
   let node=layer_at(layers,self.walk.path()).ok_or("raster.merge-source-path-changed")?;
   let current=layer_node_id(node).as_bytes();let wanted=target.as_bytes();
   if current.len()!=wanted.len() {self.comparing=false;self.offset=0;return Ok((ValidationStep::Pending,0));}
   if self.offset>wanted.len() {return Err("raster.merge-source-path-changed");}
   let count=(wanted.len()-self.offset).min(256).min(copy_budget/2);
   if count==0 && self.offset<wanted.len() {return Ok((ValidationStep::Pending,0));}
   let end=self.offset+count;
   if current[self.offset..end]!=wanted[self.offset..end] {self.comparing=false;self.offset=0;return Ok((ValidationStep::Pending,count*2));}
   self.offset=end;
   if end==wanted.len() {self.id+=1;self.walk=MergeWalk::default();self.comparing=false;self.offset=0;}
   return Ok((ValidationStep::Pending,count*2));
  }
  match self.walk.step(layers)? {
   WalkStep::Node=>self.comparing=true,
   WalkStep::Continue=>{},
   WalkStep::Done=>{self.terminal=Some(ValidationStep::Missing);return Ok((ValidationStep::Missing,0))},
  }
  Ok((ValidationStep::Pending,0))
 }
}
