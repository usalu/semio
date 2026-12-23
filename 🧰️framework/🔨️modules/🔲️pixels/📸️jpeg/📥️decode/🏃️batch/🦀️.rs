//! 🏃️ Batched hot actions of the JPEG decoder. A batch performs many actions of one kind in one
//! tight loop and charges exactly what the same actions cost one at a time. See [`super`].

use super::*;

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
 /// ⏩️ Runs the hot phase as far as the turn allows; an empty batch leaves the next action to the single step.
 pub(super) fn batch(&mut self,left:Left)->Batch{
  let mut batch=Batch::default();
  match self.phase{
   "entropy"=>self.entropy_batch(left,&mut batch),
   "transform"=>self.transform_batch(left,&mut batch),
   "pixels" if self.paged_output.is_none()=>self.pixel_batch(left,&mut batch),
   _=>{}
  }
  batch
 }
 fn entropy_batch(&mut self,left:Left,batch:&mut Batch){
  while self.phase=="entropy"&&batch.affords(left,1,256,64)==1&&!self.pending_source_window(){
   self.entropy_turn_work=0;let result=self.entropy_cursor_step();let performed=self.entropy_turn_work.saturating_add(1);
   batch.items+=1;batch.copy_bytes+=256;batch.work+=performed;
   batch.failure=if performed>64{Some(invalid("JPEG action exceeded its original grant"))}else{result.err()};
   if batch.failure.is_some(){return}
  }
 }
 fn transform_batch(&mut self,left:Left,batch:&mut Batch){
  while self.transform_component<self.component_count&&self.components[self.transform_component].bands[0]!=-1{
   let work=if self.transform_stage==0{1}else{self.points as u64};let count=batch.affords(left,usize::MAX,64,work);
   if count==0{return}
   let done=self.transform_span(count);batch.add(done,64,work);
  }
 }
 fn pixel_batch(&mut self,left:Left,batch:&mut Batch){
  let width=self.output_width();
  while self.pixels<self.output_pixels(){
   let count=batch.affords(left,width-self.pixels%width,4,1);
   if count==0{return}
   let mut output=std::mem::take(&mut self.image.pixels);self.convert_span(self.pixels,&mut output[self.pixels*4..(self.pixels+count)*4]);self.image.pixels=output;
   self.pixels+=count;batch.add(count,4,1);
  }
 }
}
