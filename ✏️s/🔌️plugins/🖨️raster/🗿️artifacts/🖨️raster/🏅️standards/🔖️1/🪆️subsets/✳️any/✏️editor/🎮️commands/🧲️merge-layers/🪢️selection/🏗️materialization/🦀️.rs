use semio_framework_value::{work::RetainedWorkLedger,RetirementDemand};
use semio_s_artifact_raster_raster_model::{layer_node_id,RasterLayerNode};
use super::{layer_at,output::{OutputStep,SelectionOutput},placement::Placement,MergeSet};
use std::mem::size_of;

/// 🏗️ Builds an owned merge plan while retaining unfinished buffers and the source index.
/// The enclosing owner must settle ledger receipts and allocator effects, bind immutable source identities, meter steps and retire this owner on cancellation or failure.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionMaterialization {stream:SelectionOutput,parent:Option<usize>,insert:usize,removed:Vec<Vec<usize>>,skipped:Vec<String>,parent_path:Vec<usize>,parent_id:Option<String>,path: [usize;33],path_len:usize,path_written:usize,path_copy:usize,target:Option<usize>,kind:u8,scratch:Vec<usize>,text:String,result:Option<MergeSet>,phase:u8}

impl SelectionMaterialization {
 /// 🏁️ Takes the completed placement and its output stream; input identities must remain immutable.
 pub fn new(stream:SelectionOutput,placement:Placement)->Self {Self{stream,parent:placement.parent,insert:placement.insert,removed:Vec::new(),skipped:Vec::new(),parent_path:Vec::new(),parent_id:None,path:[0;33],path_len:0,path_written:0,path_copy:0,target:None,kind:0,scratch:Vec::new(),text:String::new(),result:None,phase:0}}
 /// 📦️ Transfers the completed plan while retaining the source index for later funded retirement.
 pub fn take_output(&mut self,work:&mut RetainedWorkLedger)->Option<MergeSet> {if self.phase!=12 || !work.copy_bytes(0) {return None;}self.phase=13;self.result.take()}
 fn start_path(&mut self,ordinal:usize,kind:u8)->Result<(),&'static str> {
  let row=self.stream.rows().get(ordinal).ok_or("raster.merge-materialization-index")?;
  self.path_len=usize::from(row.depth)+1;if self.path_len>33{return Err("raster.merge-depth-budget");}
  self.path_written=0;self.path_copy=0;self.target=Some(ordinal);self.kind=kind;self.phase=4;Ok(())
 }
 /// ⏭️ Advances one paid output, path, allocation or UTF-8 copy transition. A body smaller than the next UTF-8 scalar is refused without advancing that copy.
 pub fn step(&mut self,layers:&[RasterLayerNode],body:usize,cancelled:bool,work:&mut RetainedWorkLedger,actual:&mut Option<usize>)->Result<bool,&'static str> {
  if cancelled {return Err("raster.merge-materialization-cancelled");}
  if !(1..=32768).contains(&body) {return Err("raster.merge-materialization-body");}
  if self.phase>=12 {return Ok(self.phase==12);}
  if !work.copy_bytes(0) {return Ok(false);}
  match self.phase {
   0=>{if self.stream.counts().is_some() {self.phase=1;}else if self.stream.step(false,work)?!=OutputStep::Pending {return Err("raster.merge-materialization-scan");}},
   1=>{let (count,_)=self.stream.counts().ok_or("raster.merge-materialization-count")?;if work.contiguous(&mut self.removed,count,actual)? {self.phase=2;}},
   2=>{let (_,count)=self.stream.counts().ok_or("raster.merge-materialization-count")?;if work.contiguous(&mut self.skipped,count,actual)? {self.phase=3;}},
   3=>{if let Some(parent)=self.parent {self.start_path(parent,1)?;}else{self.phase=8;}},
   4=>{
    let index=self.target.ok_or("raster.merge-materialization-path")?;let row=*self.stream.rows().get(index).ok_or("raster.merge-materialization-index")?;
    if usize::from(row.depth)>=self.path_len || self.path_written>=self.path_len || row.parent.is_some_and(|parent|parent>=index) {return Err("raster.merge-materialization-path");}
    if !work.copy_bytes(size_of::<usize>()) {return Ok(false);}
    self.path[usize::from(row.depth)]=row.child;self.path_written+=1;self.target=row.parent;
    if self.target.is_none() {if self.path_written!=self.path_len{return Err("raster.merge-materialization-path");}self.phase=if self.kind==3 {7}else{5};}
   },
   5=>{let vector=if self.kind==1 {&mut self.parent_path}else{&mut self.scratch};if work.contiguous(vector,self.path_len,actual)? {self.phase=6;}},
   6=>{
    if self.path_copy==self.path_len {self.phase=if self.kind==1 {7}else{9};return Ok(false);}
    let vector=if self.kind==1 {&mut self.parent_path}else{&mut self.scratch};if !work.vec_slot(vector)? {return Ok(false);}
    if work.vec_push(vector,self.path[self.path_copy]).is_err(){return Err("raster.merge-materialization-path-slot");}self.path_copy+=1;
   },
   7=>{
    let source=layer_node_id(layer_at(layers,&self.path[..self.path_len]).ok_or("raster.merge-source-path-changed")?);
    if self.text.len()>source.len() || !source.is_char_boundary(self.text.len()) {return Err("raster.merge-source-path-changed");}
    if !work.reserve_string(&mut self.text,source.len(),actual)? {return Ok(false);}
    let start=self.text.len();
    if start==source.len() {if self.kind==1 {self.parent_id=Some(std::mem::take(&mut self.text));self.phase=8;}else{self.phase=10;}return Ok(false);}
    let available=body.min(work.remaining().maximum_copy_bytes);let mut end=start.saturating_add(available).min(source.len());
    while end>start&&!source.is_char_boundary(end) {end-=1;}
    if end==start {let need=source[start..].chars().next().ok_or("raster.merge-source-path-changed")?.len_utf8();if body<need{return Err("raster.merge-materialization-body-too-small");}work.require_absolute(RetirementDemand{copy_bytes:need,depth:1,..Default::default()});return Ok(false);}
    if !work.string_push(&mut self.text,&source[start..end])? {return Ok(false);}
   },
   8=>match self.stream.step(false,work)? {OutputStep::Pending=>{},OutputStep::Removed(index)=>self.start_path(index,2)?,OutputStep::Skipped(index)=>self.start_path(index,3)?,OutputStep::Done=>self.phase=11},
   9=>{
    if !work.vec_slot(&mut self.removed)? {return Ok(false);}
    let value=std::mem::take(&mut self.scratch);if let Err((error,value))=work.vec_push(&mut self.removed,value) {self.scratch=value;return Err(error);}
    if !self.stream.acknowledge(){return Err("raster.merge-materialization-acknowledgement");}self.phase=8;
   },
   10=>{
    if !work.vec_slot(&mut self.skipped)? {return Ok(false);}
    let value=std::mem::take(&mut self.text);if let Err((error,value))=work.vec_push(&mut self.skipped,value) {self.text=value;return Err(error);}
    if !self.stream.acknowledge(){return Err("raster.merge-materialization-acknowledgement");}self.phase=8;
   },
   11=>{
    let (removed,skipped)=self.stream.counts().ok_or("raster.merge-materialization-count")?;
    if self.removed.len()!=removed||self.skipped.len()!=skipped {return Err("raster.merge-materialization-count");}
    let notes=self.stream.notes().ok_or("raster.merge-materialization-notes")?;let blend=self.stream.blend().ok_or("raster.merge-materialization-blend")?;
    if !work.copy_bytes(size_of::<MergeSet>()) {return Ok(false);}
    self.result=Some(MergeSet{parent_path:std::mem::take(&mut self.parent_path),parent_id:self.parent_id.take(),removed:std::mem::take(&mut self.removed),skipped:std::mem::take(&mut self.skipped),insert:self.insert,blend,notes});self.phase=12;
   },
   _=>return Err("raster.merge-materialization-phase"),
  }
  Ok(self.phase==12)
 }
}
