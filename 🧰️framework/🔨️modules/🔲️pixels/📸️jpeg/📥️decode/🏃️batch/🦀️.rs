//! 🏃️ The hot actions of the JPEG decoder. One action is a run of at most [`RUN_WORK`] work units,
//! less when the turn's work runs short, so the actions a turn grants move whole images while the
//! time between two cancellation checks stays well under a millisecond. See [`super`].

use super::*;

/// 📏️ The most work units one action performs.
const RUN_WORK:u64=32_768;

/// 🎫️ What the turn may still spend.
#[derive(Clone,Copy)]
pub(super) struct Left{pub(super) items:usize,pub(super) copy_bytes:usize,pub(super) work:u64}

/// 🧾️ What one batch performed; `copy_bytes` and `work` are the sums over its actions.
#[derive(Default)]
pub(super) struct Batch{pub(super) items:usize,pub(super) copy_bytes:usize,pub(super) work:u64,pub(super) failure:Option<JpegDecodeError>}

impl Batch{
 /// 🎫️ How many more actions of one price the turn still affords, at most `limit`.
 fn affords(&self,left:Left,limit:usize,copy_bytes:usize,work:u64)->usize{limit.min(left.items-self.items).min((left.copy_bytes-self.copy_bytes)/copy_bytes).min(usize::try_from((left.work-self.work)/work).unwrap_or(usize::MAX))}
 fn add(&mut self,items:usize,copy_bytes:usize,work:u64){self.items+=items;self.copy_bytes+=items*copy_bytes;self.work+=items as u64*work;}
}

impl JpegDecodeJob{
 /// ⏩️ Runs the hot phase as far as the grant and `continue_work` allow; an empty batch leaves the next action to the single step.
 pub(super) fn batch(&mut self,left:Left,continue_work:&mut dyn FnMut()->bool)->Batch{
  let mut batch=Batch::default();
  match self.phase{
   "initialize"=>self.initialize_batch(left,&mut batch,continue_work),
   "entropy"=>self.entropy_batch(left,&mut batch,continue_work),
   "transform"=>self.transform_batch(left,&mut batch,continue_work),
   "pixels" if self.paged_output.is_none()=>self.pixel_batch(left,&mut batch,continue_work),
   _=>{}
  }
  batch
 }
 fn initialize_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  while self.phase=="initialize"&&batch.affords(left,1,256,256)==1&&continue_work(){
   let room=RUN_WORK.min(left.work-batch.work);let mut run=0;
   while self.phase=="initialize"&&run+256<=room{run+=self.initialize_step();}
   batch.add(1,256,run);
  }
 }
 fn entropy_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  while self.phase=="entropy"&&batch.affords(left,1,256,64)==1&&!self.pending_source_window()&&continue_work(){
   let room=RUN_WORK.min(left.work-batch.work);let mut run=0;
   while run+64<=room&&self.phase=="entropy"&&!self.pending_source_window(){
    self.entropy_turn_work=0;let result=self.entropy_cursor_step();let performed=self.entropy_turn_work.saturating_add(1);
    run+=performed;
    batch.failure=if performed>64{Some(invalid("JPEG action exceeded its original grant"))}else{result.err()};
    if batch.failure.is_some(){break}
   }
   batch.add(1,256,run);
   if batch.failure.is_some(){return}
  }
 }
 fn transform_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  while self.transform_ready()&&batch.affords(left,1,64,self.points as u64)==1&&continue_work(){
   let room=RUN_WORK.min(left.work-batch.work);let mut run=0;
   while self.transform_ready(){
    let cost=if self.transform_stage==0{1}else{self.points as u64};let count=(room-run)/cost;
    if count==0{break}
    run+=self.transform_span(usize::try_from(count).unwrap_or(usize::MAX))as u64*cost;
   }
   batch.add(1,64,run);
  }
 }
 /// 🧮️ Whether a block still waits for its inverse transform.
 fn transform_ready(&self)->bool{self.transform_component<self.component_count&&self.components[self.transform_component].bands[0]!=-1&&self.transform_stage<=2}
 fn pixel_batch(&mut self,left:Left,batch:&mut Batch,continue_work:&mut dyn FnMut()->bool){
  let(width,limit)=(self.output_width(),self.pixel_limit());
  while self.pixels<limit&&batch.affords(left,1,4,1)==1&&continue_work(){
   let room=usize::try_from(RUN_WORK.min(left.work-batch.work)).unwrap_or(usize::MAX);let from=self.pixels;
   let mut output=std::mem::take(&mut self.image.pixels);
   while self.pixels<limit&&self.pixels-from<room{
    let count=(width-self.pixels%width).min(room-(self.pixels-from)).min(limit-self.pixels);
    let at=(self.pixels-self.band_top()*width*usize::from(self.band_requested))*4;self.convert_span(self.pixels,&mut output[at..at+count*4]);self.pixels+=count;
   }
   self.image.pixels=output;batch.add(1,4,(self.pixels-from)as u64);
  }
 }
}
