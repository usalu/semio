use semio_framework_value::{work::RetainedWorkLedger,RetirementDemand};
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use super::{index::{IndexStep,SelectionIndex},walk::{MergeWalk,WalkStep}};
use std::mem::size_of;

/// 📄️ One compact preorder node and its exclusive subtree end.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct CollectedNode {pub parent:Option<usize>,pub child:usize,pub depth:u8,pub root:bool,pub end:usize,pub base:usize,pub group:bool,pub clipping:bool,pub adjustment:bool,pub neutral:bool,pub blend:u8,pub own_visible:bool,pub shown:bool,pub inside:bool,pub holds:bool,pub locked:bool,pub subtree_locked:bool}

/// 📚️ Builds a funded index while retaining all unfinished output for controlled retirement; inputs must remain identical and immutable.
/// The enclosing owner must settle ledger receipts and allocator effects, charge one work unit plus ledger work per step, and retire this owner on cancellation or failure.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionCollection { counter:MergeWalk,index:SelectionIndex,rows:Vec<CollectedNode>,stack:[usize;33],open:usize,count:usize,phase:u8 }

impl Default for SelectionCollection {
 fn default()->Self {Self{counter:MergeWalk::default(),index:SelectionIndex::default(),rows:Vec::new(),stack:[0;33],open:0,count:0,phase:0}}
}

impl SelectionCollection {
 /// 👁️ Borrows output only after every subtree end has been settled.
 pub fn rows(&self)->Option<&[CollectedNode]> {if self.phase==3 {Some(&self.rows)} else {None}}
 /// 📦️ Transfers completed output to another retained owner without copying it.
 pub fn take_rows(&mut self,work:&mut RetainedWorkLedger)->Option<Vec<CollectedNode>> {
  if self.phase!=3 || !work.copy_bytes(0) {return None;}
  self.phase=4;Some(std::mem::take(&mut self.rows))
 }
 /// ⏭️ Performs one paid count, allocation, comparison, append or subtree-close transition.
 pub fn step(&mut self,layers:&[RasterLayerNode],ids:&[String],cancelled:bool,work:&mut RetainedWorkLedger,actual:&mut Option<usize>)->Result<bool,&'static str> {
  if cancelled {return Err("raster.merge-collection-cancelled");}
  if self.phase>=3 {return Ok(self.phase==3);}
  if !work.copy_bytes(0) {return Ok(false);}
  match self.phase {
   0=>match self.counter.step(layers)? {
    WalkStep::Node=>{self.count=self.count.checked_add(1).ok_or("raster.merge-layer-budget")?;if self.count>4096{return Err("raster.merge-layer-budget");}},
    WalkStep::Continue=>{},WalkStep::Done=>self.phase=1,
   },
   1=>{if work.contiguous(&mut self.rows,self.count,actual)? {self.phase=2;}},
   2=>{
    let minimum=self.index.minimum_copy_bytes(layers,ids)?;
    if work.remaining().maximum_copy_bytes<minimum {work.require_absolute(RetirementDemand{copy_bytes:minimum,depth:1,..Default::default()});return Ok(false);}
    let (step,used)=self.index.step(layers,ids,work.remaining().maximum_copy_bytes)?;
    if !work.copy_bytes(used) {return Err("raster.merge-comparison-grant-changed");}
    match step {
     IndexStep::Pending=>{},
     IndexStep::Node{ordinal,root}=>{
      let path=self.index.path();let depth=path.len()-1;
      if self.open>depth {
       if !work.copy_bytes(size_of::<usize>()) {return Ok(false);}
       self.open-=1;self.rows[self.stack[self.open]].end=ordinal;
      } else {
       if self.open!=depth || ordinal!=self.rows.len() || ordinal>=self.count {return Err("raster.merge-index-changed");}
       if !work.vec_slot(&mut self.rows)? {return Ok(false);}
       let node=CollectedNode{parent:if depth==0{None}else{Some(self.stack[depth-1])},child:path[depth],depth:depth as u8,root,end:0,base:0,group:false,clipping:false,adjustment:false,neutral:false,blend:0,own_visible:false,shown:false,inside:false,holds:false,locked:false,subtree_locked:false};
       if work.vec_push(&mut self.rows,node).is_err(){return Err("raster.merge-index-slot");}
       self.stack[depth]=ordinal;self.open+=1;
       if !self.index.acknowledge(){return Err("raster.merge-index-acknowledgement");}
      }
     },
     IndexStep::Done=>{
      if self.open>0 {
       if !work.copy_bytes(size_of::<usize>()) {return Ok(false);}
       let end=self.rows.len();self.open-=1;self.rows[self.stack[self.open]].end=end;
      } else if self.rows.len()!=self.count {return Err("raster.merge-index-changed");}
      else {self.phase=3;}
     },
    }
   },
   _=>return Err("raster.merge-collection-phase"),
  }
  Ok(self.phase==3)
 }
}
