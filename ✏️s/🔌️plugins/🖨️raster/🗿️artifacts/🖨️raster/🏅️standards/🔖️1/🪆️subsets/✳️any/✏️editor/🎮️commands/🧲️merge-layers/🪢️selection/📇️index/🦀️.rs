use semio_s_artifact_raster_raster_model::{layer_node_id,RasterLayerNode};
use super::{layer_at,walk::{MergeWalk,WalkStep}};

/// 📇️ One indexed preorder node, held until acknowledged by its owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum IndexStep { Pending, Node { ordinal:usize, root:bool }, Done }

/// 🌳️ Streams selected roots and preorder positions; inputs must stay identical and immutable.
/// A consumer closes prior nodes at the next node whose path is not a descendant, using the new ordinal as the exclusive end; remaining ranges end at the final node count.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionIndex { walk:MergeWalk, roots:[bool;33], ordinal:usize, id:usize, offset:usize, candidate:bool, held:bool, held_root:bool, done:bool }

impl Default for SelectionIndex {
 fn default()->Self {Self{walk:MergeWalk::default(),roots:[false;33],ordinal:0,id:0,offset:0,candidate:false,held:false,held_root:false,done:false}}
}

impl SelectionIndex {
 /// 📍️ The held node's path, valid until acknowledgement and the next step.
 pub fn path(&self)->&[usize] {self.walk.path()}
 /// ✅️ Releases a held node after its owner has accepted it.
 pub fn acknowledge(&mut self)->bool {let held=self.held;self.held=false;held}
 /// 🎟️ Reports the minimum byte grant required for the next transition.
 pub fn minimum_copy_bytes(&self,layers:&[RasterLayerNode],ids:&[String])->Result<usize,&'static str> {
  if !self.candidate || self.held {return Ok(0);}
  let Some(target)=ids.get(self.id) else{return Ok(0)};
  let current=layer_node_id(layer_at(layers,self.walk.path()).ok_or("raster.merge-source-path-changed")?);
  if current.len()!=target.len() || self.offset==target.len() {return Ok(0);}
  if self.offset>target.len() {return Err("raster.merge-source-path-changed");}
  Ok(2)
 }
 fn emit(&mut self,root:bool)->Result<IndexStep,&'static str> {
  let depth=self.walk.path().len()-1;self.roots[depth]=root;
  let step=IndexStep::Node{ordinal:self.ordinal,root};
  self.ordinal=self.ordinal.checked_add(1).ok_or("raster.merge-index-overflow")?;
  self.candidate=false;self.held=true;self.held_root=root;Ok(step)
 }
 /// ⏭️ Performs one navigation or bounded identity comparison and reports charged bytes.
 pub fn step(&mut self,layers:&[RasterLayerNode],ids:&[String],copy_budget:usize)->Result<(IndexStep,usize),&'static str> {
  if self.held {return Ok((IndexStep::Node{ordinal:self.ordinal-1,root:self.held_root},0));}
  if self.done {return Ok((IndexStep::Done,0));}
  if self.candidate {
   let Some(target)=ids.get(self.id) else{return Ok((self.emit(false)?,0))};
   let node=layer_at(layers,self.walk.path()).ok_or("raster.merge-source-path-changed")?;
   let current=layer_node_id(node).as_bytes();let wanted=target.as_bytes();
   if current.len()!=wanted.len() {self.id+=1;self.offset=0;return Ok((IndexStep::Pending,0));}
   if self.offset>wanted.len() {return Err("raster.merge-source-path-changed");}
   let count=(wanted.len()-self.offset).min(256).min(copy_budget/2);
   if count==0 && self.offset<wanted.len() {return Ok((IndexStep::Pending,0));}
   let end=self.offset+count;
   if current[self.offset..end]!=wanted[self.offset..end] {self.id+=1;self.offset=0;return Ok((IndexStep::Pending,count*2));}
   self.offset=end;
   if end==wanted.len() {return Ok((self.emit(true)?,count*2));}
   return Ok((IndexStep::Pending,count*2));
  }
  match self.walk.step(layers)? {
   WalkStep::Continue=>Ok((IndexStep::Pending,0)),
   WalkStep::Done=>{self.done=true;Ok((IndexStep::Done,0))},
   WalkStep::Node=>{
    let depth=self.walk.path().len()-1;self.roots[depth..].fill(false);self.id=0;self.offset=0;
    if self.roots[..depth].iter().any(|root|*root) {Ok((self.emit(false)?,0))}
    else {self.candidate=true;Ok((IndexStep::Pending,0))}
   },
  }
 }
}
