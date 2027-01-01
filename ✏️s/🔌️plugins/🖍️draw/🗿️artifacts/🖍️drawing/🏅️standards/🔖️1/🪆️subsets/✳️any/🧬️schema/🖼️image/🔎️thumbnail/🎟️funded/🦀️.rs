//! 🖼️ Funded 48px thumbnail sampling and PNG data URI work.
use super::{thumbnail_size,THUMBNAIL_EDGE,THUMBNAIL_SAMPLES};
use semio_framework_pixels::{retirement::PagedRasterLease,png_encoding::{PagedPngRasterSource,PagedPngDataUri,PagedRasterUriWork}};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retirement::RetireOwned,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};
const PIXELS:usize=48*48*4;
const PNG_LIMIT:usize=9342;
const URI_LIMIT:usize=12478;
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn continuing(poll:OriginalRetirementPoll)->OriginalRetirementPoll{match poll{RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work}),pending=>pending}}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
/// 🖼️ Inline bounded RGBA output consumed by the funded PNG encoder.
struct ThumbnailPixels{width:u32,height:u32,bytes:[u8;PIXELS]}
impl RetireOwned for ThumbnailPixels{
 type RetirementCursor=<() as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{().retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(0)}
 fn controlled_retirement_supported()->bool{true}
}
impl PagedPngRasterSource for ThumbnailPixels{
 fn width(&self)->u32{self.width}
 fn height(&self)->u32{self.height}
 fn byte_len(&self)->usize{self.width as usize*self.height as usize*4}
 fn byte_at(&self,index:usize)->Option<u8>{(index<self.byte_len()).then(||self.bytes[index])}
 fn byte_depth(&self,index:usize)->Result<usize,ValueError>{if index<self.byte_len(){Ok(1)}else{Err(fault("drawing.thumbnail.index"))}}
}
enum Phase{Sampling(ThumbnailPixels),Encoding(PagedRasterUriWork<ThumbnailPixels>),Empty}
/// 🎟️ One original raster lease, one inline thumbnail and one incremental URI encoder.
pub struct ThumbnailWork{
 source:ManuallyDrop<Option<PagedRasterLease>>,source_close:RetainedCloneClose,phase:Phase,width:u32,height:u32,out_width:u32,out_height:u32,pixel:usize,sample:u64,sample_stage:u8,sample_count:u64,sample_rgba:[u8;4],sums:[u64;3],alpha:u64,closing:bool,failed:bool,terminal:bool,
}
impl ThumbnailWork{
 /// 📏️ Full inline state and handoff copy required before admitting the lease.
 pub fn admission_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Self>(),depth:1,..Default::default()}}
 /// 🎟️ Keeps the original lease with the caller if admission is refused.
 pub fn admit(source:PagedRasterLease,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(ValueError,PagedRasterLease)>{Self::admit_edge(source,THUMBNAIL_EDGE,grant)}
 fn admit_edge(source:PagedRasterLease,edge:u32,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(ValueError,PagedRasterLease)>{
  let width=source.width;let height=source.height;let Some((out_width,out_height))=thumbnail_size(width,height,edge)else{return Err((fault("drawing.thumbnail.extent"),source))};
  if out_width>THUMBNAIL_EDGE||out_height>THUMBNAIL_EDGE||(width as u64)*(height as u64)!=source.samples.len() as u64{return Err((fault("drawing.thumbnail.source"),source))}
  let demand=Self::admission_demand();if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand){return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit,"drawing.thumbnail.admission"),source))}
  let pixels=ThumbnailPixels{width:out_width,height:out_height,bytes:[0;PIXELS]};
  Ok((Self{source:ManuallyDrop::new(Some(source)),source_close:Default::default(),phase:Phase::Sampling(pixels),width,height,out_width,out_height,pixel:0,sample:0,sample_stage:0,sample_count:0,sample_rgba:[0;4],sums:[0;3],alpha:0,closing:false,failed:false,terminal:false},progress(demand.copy_bytes)))
 }
 /// ✅️ All original samples have been accumulated.
 pub fn sampled(&self)->bool{self.pixel==self.out_width as usize*self.out_height as usize}
 fn coordinates(&self)->(usize,u64){
  let x=(self.pixel%self.out_width as usize) as u64;let y=(self.pixel/self.out_width as usize) as u64;
  let span=|at:u64,length:u32,parts:u32|{let start=at*u64::from(length)/u64::from(parts);let size=(at+1)*u64::from(length)/u64::from(parts)-start;(start,size,size.min(THUMBNAIL_SAMPLES))};
  let(sx,dx,nx)=span(x,self.width,self.out_width);let(sy,dy,ny)=span(y,self.height,self.out_height);
  let px=sx+(2*(self.sample%nx)+1)*dx/(2*nx);let py=sy+(2*(self.sample/nx)+1)*dy/(2*ny);((py*u64::from(self.width)+px)as usize,nx*ny)
 }
 fn sample_one(&mut self)->Result<(),ValueError>{
  match self.sample_stage{
   0=>{let(index,count)=self.coordinates();self.sample_rgba=*self.source.as_ref().and_then(|s|s.samples.get(index)).ok_or_else(||fault("drawing.thumbnail.source-stale"))?;self.sample_count=count;self.sample_stage=1;}
   1..=3=>{let channel=(self.sample_stage-1)as usize;self.sums[channel]+=u64::from(self.sample_rgba[channel])*u64::from(self.sample_rgba[3]);self.sample_stage+=1;}
   4=>{self.alpha+=u64::from(self.sample_rgba[3]);self.sample+=1;self.sample_stage=if self.sample==self.sample_count{5}else{0};}
   5..=7=>{let channel=(self.sample_stage-5)as usize;let Phase::Sampling(pixels)=&mut self.phase else{return Err(fault("drawing.thumbnail.output"))};pixels.bytes[self.pixel*4+channel]=(self.sums[channel]+self.alpha/2).checked_div(self.alpha).unwrap_or(0) as u8;self.sample_stage+=1;}
   8=>{let Phase::Sampling(pixels)=&mut self.phase else{return Err(fault("drawing.thumbnail.output"))};pixels.bytes[self.pixel*4+3]=((self.alpha+self.sample_count/2)/self.sample_count) as u8;self.pixel+=1;self.sample=0;self.sample_stage=0;self.sample_count=0;self.sums=[0;3];self.alpha=0;}
   _=>return Err(fault("drawing.thumbnail.stage")),
  }Ok(())
 }
 /// 📏️ Quotes the next bounded sample, encoder handoff or encoder turn.
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.closing||self.failed||self.terminal{return Err(fault("drawing.thumbnail.inactive"))}
  if let Phase::Encoding(encoder)=&self.phase{return encoder.demands(body)}
  if self.sampled(){return Ok(RetirementDemand{copy_bytes:2*size_of::<ThumbnailPixels>()+size_of::<PagedRasterUriWork<ThumbnailPixels>>(),depth:1,..Default::default()})}
  let depth=if self.sample_stage==0{let(index,_)=self.coordinates();self.source.as_ref().ok_or_else(||fault("drawing.thumbnail.source"))?.samples.next_get_depth_demand(index).map_err(ValueError::from)?}else{1};Ok(RetirementDemand{copy_bytes:128,depth,..Default::default()})
 }
 /// 🪙️ Advances bounded sample stages or one funded encoder action.
 pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.closing{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if let Phase::Encoding(encoder)=&mut self.phase{return encoder.advance(body,effect)}
  let issued=effect.grant();let mut total=RetainedCloneProgress::default();
  for _ in 0..body.min(64){
   let d=self.demands(body).map_err(|error|error.with_retained_progress(total))?;
   let remaining=RetainedCloneGrant{maximum_items:issued.maximum_items.saturating_sub(total.copied_items),maximum_copy_bytes:issued.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:issued.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:issued.maximum_release_bytes.saturating_sub(total.released_bytes),maximum_depth:issued.maximum_depth};
   if remaining.maximum_items==0||!retained_clone_grant_admits(remaining,d){break}
   let work=if self.sampled()||self.sample_stage!=0{1}else{u64::try_from(d.depth).unwrap_or(u64::MAX).saturating_add(1)};if effect.remaining_work_units().map_err(|error|error.with_retained_progress(total))?<work||!effect.performed(work).map_err(|error|error.with_retained_progress(total))?{break}
   if self.sampled(){
    let Phase::Sampling(pixels)=std::mem::replace(&mut self.phase,Phase::Empty)else{return Err(fault("drawing.thumbnail.output").with_retained_progress(total))};
    match PagedRasterUriWork::new(pixels,PNG_LIMIT,URI_LIMIT){Ok(encoder)=>self.phase=Phase::Encoding(encoder),Err((error,pixels))=>{self.phase=Phase::Sampling(pixels);self.failed=true;return Err(error.with_retained_progress(total.saturating_add(progress(d.copy_bytes))))}}
    total=total.saturating_add(progress(d.copy_bytes));break
   }
   self.sample_one().map_err(|error|error.with_retained_progress(total.saturating_add(progress(d.copy_bytes))))?;total=total.saturating_add(progress(d.copy_bytes));
  }
  Ok(RetainedCloneStep::Progress(total))
 }
 /// ✅️ The thumbnail URI can be taken once.
 pub fn output_ready(&self)->bool{!self.closing&&matches!(&self.phase,Phase::Encoding(encoder) if encoder.output_ready())}
 /// 📤️ Transfers the original encoded URI under the supplied grant.
 pub fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(PagedPngDataUri,RetainedCloneProgress)>>{match &mut self.phase{Phase::Encoding(encoder)=>encoder.take_output(grant),_=>RetainedWorkOutcome{result:Err(fault("drawing.thumbnail.output-not-ready")),work:0}}}
 /// 🛑️ Stops further samples and closes all retained owners in bounded turns.
 pub fn cancel(&mut self){self.closing=true;if let Phase::Encoding(encoder)=&mut self.phase{encoder.cancel()}}
 /// 📏️ Quotes the next close action.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.terminal{return Ok(Default::default())}if let Phase::Encoding(encoder)=&self.phase{if !encoder.terminal_is_empty(){return encoder.close_demands(body)}}if !self.source_close.is_empty()||self.source.is_some(){return self.source_close.next_owner_demands::<PagedRasterLease>(self.source.is_some(),&None,body)}Ok(RetirementDemand{copy_bytes:2*size_of::<Phase>(),depth:1,..Default::default()})}
 /// ♻️ Returns the encoder and original source through their controlled retirement cursors.
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("drawing.thumbnail.close-intent").into()),work:0})}
  if self.terminal{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})}
  if let Phase::Encoding(encoder)=&mut self.phase{if !encoder.terminal_is_empty(){return continuing(encoder.close_step(body,effect))}}
  if !self.source_close.is_empty(){return continuing(self.source_close.step_granted(body,effect))}
  if self.source.is_some(){let turn=self.source_close.begin_granted(&mut self.source,effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|s|s.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})}
  let d=match self.close_demands(body){Ok(d)=>d,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
  if effect.grant().maximum_items==0||!retained_clone_grant_admits(effect.grant(),d){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
  match effect.performed(1){Ok(true)=>{self.phase=Phase::Empty;self.terminal=true;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(progress(d.copy_bytes))),work:1})},Ok(false)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
 }
 /// ✅️ Every owned lease and encoder is closed.
 pub fn terminal_is_empty(&self)->bool{self.terminal&&self.source.is_none()&&self.source_close.is_empty()&&matches!(&self.phase,Phase::Empty)}

}
impl Drop for ThumbnailWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"thumbnail work requires funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.source)}}}}
#[cfg(test)]#[path="🧪️.rs"]mod tests;
