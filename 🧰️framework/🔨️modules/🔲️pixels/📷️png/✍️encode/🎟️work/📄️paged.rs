//! 📄️ Funded page-backed PNG encoding with retained raster custody.
use semio_framework_value::{paged::PagedBytes,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

/// 🖼️ Paged RGBA custody and the depth of each indexed byte lookup.
pub trait PagedPngRasterSource: semio_framework_value::retirement::RetireOwned {
 fn width(&self)->u32;
 fn height(&self)->u32;
 fn byte_len(&self)->usize;
 fn byte_at(&self,index:usize)->Option<u8>;
 fn byte_depth(&self,index:usize)->Result<usize,ValueError>;
}
type Bytes=PagedBytes<{usize::MAX}>;
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Data<S:PagedPngRasterSource>{source:S,output:Bytes}
/// 🎟️ One original-source transition per admitted output byte or backing page.
pub struct PagedPngEncodeWork<S:PagedPngRasterSource>{data:ManuallyDrop<Option<Data<S>>>,close:RetainedCloneClose,width:u32,height:u32,total:usize,encoded:usize,zlib:usize,cursor:usize,phase:u8,at:usize,block_at:usize,block_length:usize,block_final:bool,header_crc:u32,crc:u32,adler_a:u32,adler_b:u32,closing:bool,failed:bool,taken:bool}
impl<S:PagedPngRasterSource> PagedPngEncodeWork<S>{
 pub fn new(source:S,maximum:usize)->Result<Self,(ValueError,S)>{
  let width=source.width();let height=source.height();
  if crate::validate_extent(width,height).is_err(){return Err((fault("png.paged-image-invalid"),source))}
  let Some(pixels)=(width as usize).checked_mul(height as usize).and_then(|n|n.checked_mul(4)) else{return Err((fault("png.paged-extent-overflow"),source))};
  if source.byte_len()!=pixels{return Err((fault("png.paged-image-invalid"),source))}
  let Some(total)=pixels.checked_add(height as usize) else{return Err((fault("png.paged-extent-overflow"),source))};
  let Some(zlib)=total.div_ceil(4096).checked_mul(5).and_then(|n|n.checked_add(6)).and_then(|n|n.checked_add(total)) else{return Err((fault("png.paged-extent-overflow"),source))};
  let Some(encoded)=zlib.checked_add(57) else{return Err((fault("png.paged-extent-overflow"),source))};
  if !(8..=67_108_864).contains(&maximum)||encoded>maximum||zlib>u32::MAX as usize{return Err((fault("png.paged-output-limit"),source))}
  Ok(Self{data:ManuallyDrop::new(Some(Data{source,output:Bytes::default()})),close:Default::default(),width,height,total,encoded,zlib,cursor:0,phase:0,at:0,block_at:0,block_length:0,block_final:false,header_crc:0xffffffff,crc:0xffffffff,adler_a:1,adler_b:0,closing:false,failed:false,taken:false})
 }
 pub fn source_owner(&self)->&S{&self.data.as_ref().expect("paged PNG source remains owned").source}
 pub fn output_ready(&self)->bool{self.phase==4&&!self.closing&&!self.failed&&!self.taken}
 fn input_index(&self)->Option<usize>{if self.phase==2{super::original_work::filtered_index(self.width,self.cursor)}else{None}}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !(1..=32768).contains(&body)||self.closing||self.failed||self.taken||self.phase>=4{return Err(fault("png.paged-inactive"))}
  let data=self.data.as_ref().ok_or_else(||fault("png.paged-owner-missing"))?;let list=data.output.retained_bytes();
  if !list.has_reserved_slot(){return data.output.byte_backing_demand()}
  let mut d=list.push_reserved_source_demand().map_err(ValueError::from)?;
  if let Some(i)=self.input_index(){d.depth=d.depth.max(data.source.byte_depth(i)?);d.copy_bytes=d.copy_bytes.checked_add(1).ok_or_else(||fault("png.paged-extent-overflow"))?;}
  Ok(d)
 }
 fn next_byte(&self)->Result<u8,ValueError>{
  Ok(match self.phase{
   0=>{const SIG:[u8;8]=[137,80,78,71,13,10,26,10];match self.at{0..=7=>SIG[self.at],8..=11=>13u32.to_be_bytes()[self.at-8],12..=15=>b"IHDR"[self.at-12],16..=19=>self.width.to_be_bytes()[self.at-16],20..=23=>self.height.to_be_bytes()[self.at-20],24=>8,25=>6,26..=28=>0,29..=32=>(self.header_crc^0xffffffff).to_be_bytes()[self.at-29],33..=36=>(self.zlib as u32).to_be_bytes()[self.at-33],37..=40=>b"IDAT"[self.at-37],41=>0x78,42=>0x01,_=>return Err(fault("png.paged-header"))}},
   1=>{let len=(self.total-self.cursor).min(4096) as u16;let final_block=self.cursor+usize::from(len)==self.total;[u8::from(final_block),len as u8,(len>>8)as u8,(!len)as u8,((!len)>>8)as u8][self.at]},
   2=>match self.input_index(){Some(i)=>self.source_owner().byte_at(i).ok_or_else(||fault("png.paged-source-changed"))?,None=>0},
   3=>{let adler=(self.adler_b<<16)|self.adler_a;match self.at{0..=3=>adler.to_be_bytes()[self.at],4..=7=>(self.crc^0xffffffff).to_be_bytes()[self.at-4],8..=19=>[0,0,0,0,b'I',b'E',b'N',b'D',0xae,0x42,0x60,0x82][self.at-8],_=>return Err(fault("png.paged-footer"))}},
   _=>return Err(fault("png.paged-phase"))
  })
 }
 pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let result=self.advance_batch(body,effect);if result.is_err(){self.failed=true}result}
 fn advance_batch(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  self.demands(body)?;
  let issued=effect.grant();let mut total=RetainedCloneProgress::default();
  for _ in 0..body.min(256){
   if self.output_ready(){break}
   let demand=self.demands(body).map_err(|error|{let progress=total.saturating_add(error.retained_progress());error.with_retained_progress(progress)})?;
   if total!=RetainedCloneProgress::default()&&(demand.capacity_bytes!=0||demand.release_bytes!=0){break}
   let remaining=RetainedCloneGrant{maximum_items:issued.maximum_items.saturating_sub(total.copied_items),maximum_copy_bytes:issued.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:issued.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:issued.maximum_release_bytes.saturating_sub(total.released_bytes),maximum_depth:issued.maximum_depth};
   let units=effect.remaining_work_units().map_err(|error|error.with_retained_progress(total))?;
   let step={let mut child=effect.reborrow(remaining,units).map_err(|error|error.with_retained_progress(total))?;self.advance_inner(body,&mut child)};
   let step=match step{Ok(step)=>step,Err(error)=>{let progress=total.saturating_add(error.retained_progress());return Err(error.with_retained_progress(progress))}};
   let progress=step.progress();total=total.checked_add(progress).map_err(|error|error.with_retained_progress(total.saturating_add(progress)))?;
   if progress==RetainedCloneProgress::default()||progress.retained_capacity_bytes!=0||progress.released_bytes!=0||matches!(step,RetainedCloneStep::Complete(_)){break}
  }
  Ok(if self.output_ready(){RetainedCloneStep::Complete(total)}else{RetainedCloneStep::Progress(total)})
 }
 fn advance_inner(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let demand=self.demands(body)?;if !retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
  if !self.data.as_ref().unwrap().output.retained_bytes().has_reserved_slot(){let turn=self.data.as_mut().unwrap().output.retained_bytes_mut().reserve_one_funded(effect);return turn.result.map(|o|match o{semio_framework_value_persistent::list::PagedListReservationOutcome::Denied=>RetainedCloneStep::Progress(Default::default()),semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(p)=>RetainedCloneStep::Progress(p)}).map_err(|failure|match failure{semio_framework_value_persistent::list::PagedListReservationFailure::Work(error)=>error,semio_framework_value_persistent::list::PagedListReservationFailure::Allocation{error,copied_bytes}=>ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0||copied_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()})})}
  let input=self.input_index();let lookup=match input{Some(i)=>u64::try_from(self.source_owner().byte_depth(i)?).map_err(|_|fault("png.paged-work-overflow"))?,None=>0};
  let append=self.data.as_ref().unwrap().output.retained_bytes().push_reserved_source_work_demand().map_err(ValueError::from)?;
  let work=lookup.checked_add(append).and_then(|n|n.checked_add(1)).ok_or_else(||fault("png.paged-work-overflow"))?;
  if effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if !effect.performed(lookup+1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let byte=self.next_byte()?;let mut donor=Some(byte);let step=self.data.as_mut().unwrap().output.retained_bytes_mut().push_reserved_effect(&mut donor,effect).result?;
  if donor.is_some(){return Ok(RetainedCloneStep::Progress(step.progress()))}
  let mut progress=step.progress();if input.is_some(){progress.copied_bytes+=1}
  match self.phase{
   0=>{if (12..29).contains(&self.at){self.header_crc=super::original_work::crc(self.header_crc,byte)}if self.at>=37{self.crc=super::original_work::crc(self.crc,byte)}self.at+=1;if self.at==43{self.at=0;self.phase=1}},
   1=>{self.crc=super::original_work::crc(self.crc,byte);self.at+=1;if self.at==5{self.block_length=(self.total-self.cursor).min(4096);self.block_final=self.cursor+self.block_length==self.total;self.block_at=0;self.at=0;self.phase=2}},
   2=>{self.crc=super::original_work::crc(self.crc,byte);self.adler_a=(self.adler_a+u32::from(byte))%65521;self.adler_b=(self.adler_b+self.adler_a)%65521;self.cursor+=1;self.block_at+=1;if self.block_at==self.block_length{self.phase=if self.block_final{3}else{1};self.at=0}},
   3=>{if self.at<4{self.crc=super::original_work::crc(self.crc,byte)}self.at+=1;if self.at==20{if self.data.as_ref().unwrap().output.len()!=self.encoded{return Err(fault("png.paged-output-extent").with_retained_progress(progress))}self.phase=4}},
   _=>return Err(fault("png.paged-phase"))
  }
  Ok(if self.output_ready(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
 }
 pub fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Bytes,RetainedCloneProgress)>>{if !self.output_ready(){return RetainedWorkOutcome{result:Err(fault("png.paged-output-unavailable")),work:0}}let n=size_of::<Bytes>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<n{return RetainedWorkOutcome{result:Ok(None),work:0}}let output=std::mem::take(&mut self.data.as_mut().unwrap().output);self.taken=true;RetainedWorkOutcome{result:Ok(Some((output,RetainedCloneProgress{copied_items:1,copied_bytes:n,..Default::default()}))),work:1}}
 pub fn cancel(&mut self){self.closing=true}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close.next_owner_demands::<Data<S>>(self.data.is_some(),&None,body)}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("png.paged-close-intent-required").into()),work:0})}if !self.close.is_empty(){return self.close.step_granted(body,effect)}let turn=self.close.begin_granted(&mut self.data,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|s|s.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})}
 pub fn terminal_is_empty(&self)->bool{self.data.is_none()&&self.close.is_empty()}
}
impl<S:PagedPngRasterSource> Drop for PagedPngEncodeWork<S>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged PNG original roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.data)}}}}
