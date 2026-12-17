//! 📄️ Funded page-backed PNG encoding with retained raster custody.
use semio_framework_value::{paged::PagedBytes,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value_persistent::list::PagedByteOwnedAppend;

/// 🖼️ Paged RGBA custody and the depth of each indexed byte lookup.
pub trait PagedPngRasterSource: semio_framework_value::retirement::RetireOwned {
 fn width(&self)->u32;
 fn height(&self)->u32;
 fn byte_len(&self)->usize;
 type ByteRead:Default;
 fn byte_read_demand(&self,cursor:&Self::ByteRead,index:usize)->Result<RetirementDemand,ValueError>;
 fn byte_read_step(&self,cursor:&mut Self::ByteRead,index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,Option<u8>),ValueError>;
 fn byte_read_close_demand(&self,cursor:&Self::ByteRead)->Option<RetirementDemand>;
 fn byte_read_close(&self,cursor:&mut Self::ByteRead,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>;
}
type Bytes=PagedBytes<{usize::MAX}>;
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Data<S:PagedPngRasterSource>{source:S,output:Bytes}
/// 🎟️ One original-source transition per admitted output byte or backing page.
pub struct PagedPngEncodeWork<S:PagedPngRasterSource>{data:ManuallyDrop<Option<Data<S>>>,close:RetainedCloneClose,writer:Option<PagedByteOwnedAppend<{usize::MAX}>>,source_read:S::ByteRead,pending:Option<u8>,width:u32,height:u32,total:usize,encoded:usize,zlib:usize,cursor:usize,phase:u8,at:usize,block_at:usize,block_length:usize,block_final:bool,header_crc:u32,crc:u32,adler_a:u32,adler_b:u32,closing:bool,failed:bool,taken:bool}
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
  Ok(Self{data:ManuallyDrop::new(Some(Data{source,output:Bytes::default()})),close:Default::default(),writer:None,source_read:Default::default(),pending:None,width,height,total,encoded,zlib,cursor:0,phase:0,at:0,block_at:0,block_length:0,block_final:false,header_crc:0xffffffff,crc:0xffffffff,adler_a:1,adler_b:0,closing:false,failed:false,taken:false})
 }
 pub fn source_owner(&self)->&S{&self.data.as_ref().expect("paged PNG source remains owned").source}
 pub fn output_ready(&self)->bool{self.phase==4&&self.writer.is_none()&&self.data.as_ref().is_some_and(|d|d.source.byte_read_close_demand(&self.source_read).is_none())&&!self.closing&&!self.failed&&!self.taken}
 fn input_index(&self)->Option<usize>{if self.phase==2{super::original_work::filtered_index(self.width,self.cursor)}else{None}}
 fn writer_quote(&self)->Result<RetirementDemand,ValueError>{
  let writer=self.writer.as_ref().ok_or_else(||fault("png.paged-writer-missing"))?;
  let mut d=if writer.ready(){PagedByteOwnedAppend::<{usize::MAX}>::take_demand()}else{writer.demand()?};
  let extra=if writer.ready(){size_of::<Option<PagedByteOwnedAppend<{usize::MAX}>>>()}else if writer.writable()?!=0{3*size_of::<u32>()+3*size_of::<usize>()+size_of::<bool>()+size_of::<u8>()+if self.pending.is_some(){size_of::<Option<u8>>()}else{0}}else{0};
  d.copy_bytes=d.copy_bytes.checked_add(extra).ok_or_else(||fault("png.paged-extent-overflow"))?;
  Ok(d)
 }
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !(1..=32768).contains(&body)||self.closing||self.failed||self.taken||self.output_ready(){return Err(fault("png.paged-inactive"))}
  let data=self.data.as_ref().ok_or_else(||fault("png.paged-owner-missing"))?;
  if self.phase==4&&self.writer.is_none(){return data.source.byte_read_close_demand(&self.source_read).ok_or_else(||fault("png.paged-source-already-closed"))}
  if let Some(i)=self.input_index(){if self.pending.is_none(){let mut d=data.source.byte_read_demand(&self.source_read,i)?;d.copy_bytes=d.copy_bytes.checked_add(size_of::<Option<u8>>()).ok_or_else(||fault("png.paged-extent-overflow"))?;return Ok(d)}}
  if self.writer.is_some(){return self.writer_quote()}
  if !data.output.retained_bytes().has_reserved_slot(){return data.output.byte_backing_demand()}
  let mut d=PagedByteOwnedAppend::<{usize::MAX}>::birth_demand();d.copy_bytes=d.copy_bytes.checked_add(size_of::<Option<PagedByteOwnedAppend<{usize::MAX}>>>()).ok_or_else(||fault("png.paged-extent-overflow"))?;Ok(d)
 }
 fn next_byte(&self)->Result<u8,ValueError>{
  Ok(match self.phase{
   0=>{const SIG:[u8;8]=[137,80,78,71,13,10,26,10];match self.at{0..=7=>SIG[self.at],8..=11=>13u32.to_be_bytes()[self.at-8],12..=15=>b"IHDR"[self.at-12],16..=19=>self.width.to_be_bytes()[self.at-16],20..=23=>self.height.to_be_bytes()[self.at-20],24=>8,25=>6,26..=28=>0,29..=32=>(self.header_crc^0xffffffff).to_be_bytes()[self.at-29],33..=36=>(self.zlib as u32).to_be_bytes()[self.at-33],37..=40=>b"IDAT"[self.at-37],41=>0x78,42=>0x01,_=>return Err(fault("png.paged-header"))}},
   1=>{let len=(self.total-self.cursor).min(4096) as u16;let final_block=self.cursor+usize::from(len)==self.total;[u8::from(final_block),len as u8,(len>>8)as u8,(!len)as u8,((!len)>>8)as u8][self.at]},
   2=>match self.input_index(){Some(_)=>self.pending.ok_or_else(||fault("png.paged-source-byte-missing"))?,None=>0},
   3=>{let adler=(self.adler_b<<16)|self.adler_a;match self.at{0..=3=>adler.to_be_bytes()[self.at],4..=7=>(self.crc^0xffffffff).to_be_bytes()[self.at-4],8..=19=>[0,0,0,0,b'I',b'E',b'N',b'D',0xae,0x42,0x60,0x82][self.at-8],_=>return Err(fault("png.paged-footer"))}},
   _=>return Err(fault("png.paged-phase"))
  })
 }
 /// ▶️ Advances funded PNG octets until a caller currency or the page-sized turn is exhausted.
 pub fn advance(
     &mut self,
     body: usize,
     effect: &mut RetainedAllocationEffect<'_>,
 ) -> Result<RetainedCloneStep, ValueError> {
     let result = self.advance_batched(body, effect);
     if result.is_err() { self.failed = true; }
     result
 }

 fn advance_batched(
     &mut self,
     body: usize,
     effect: &mut RetainedAllocationEffect<'_>,
 ) -> Result<RetainedCloneStep, ValueError> {
     self.demands(body)?;
     let grant = effect.grant();
     let mut total = RetainedCloneProgress::default();
     for _ in 0..body.min(4096) {
         if self.output_ready() || effect.actual().is_some() || effect.remaining_work_units()? == 0 {
             break;
         }
         let remaining = RetainedCloneGrant {
             maximum_items: grant.maximum_items - total.copied_items,
             maximum_copy_bytes: grant.maximum_copy_bytes - total.copied_bytes,
             maximum_capacity_bytes: grant.maximum_capacity_bytes - total.retained_capacity_bytes,
             maximum_release_bytes: grant.maximum_release_bytes - total.released_bytes,
             maximum_depth: grant.maximum_depth,
         };
         if remaining.maximum_items == 0 { break; }
         let step = self.advance_inner(body, &mut effect.nested(remaining)).map_err(|error| {
             let progress = total.saturating_add(error.retained_progress());
             error.with_retained_progress(progress)
         })?;
         let progress = step.progress();
         if progress == RetainedCloneProgress::default() { break; }
         total = total.checked_add(progress)?;
     }
     Ok(if self.output_ready() {
         RetainedCloneStep::Complete(total)
     } else {
         RetainedCloneStep::Progress(total)
     })
 }

 fn advance_inner(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let demand=self.demands(body)?;let grant=effect.grant();if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if self.phase==4&&self.writer.is_none(){let data=self.data.as_ref().unwrap();let p=data.source.byte_read_close(&mut self.source_read,effect)?;return Ok(if self.output_ready(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})}
  if let Some(i)=self.input_index(){if self.pending.is_none(){let extra=size_of::<Option<u8>>();let mut child=effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant});let data=self.data.as_ref().unwrap();let(mut p,byte)=data.source.byte_read_step(&mut self.source_read,i,&mut child)?;if let Some(byte)=byte{p.copied_bytes=p.copied_bytes.checked_add(extra).ok_or_else(||fault("png.paged-extent-overflow"))?;self.pending=Some(byte)}return Ok(RetainedCloneStep::Progress(p))}}
  if self.writer.is_none(){
   let data=self.data.as_mut().unwrap();if !data.output.retained_bytes().has_reserved_slot(){let turn=data.output.retained_bytes_mut().reserve_one_funded(effect);return turn.result.map(|o|match o{semio_framework_value_persistent::list::PagedListReservationOutcome::Denied=>RetainedCloneStep::Progress(Default::default()),semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(p)=>RetainedCloneStep::Progress(p)}).map_err(super::original_work::reservation_failure)}
   let extra=size_of::<Option<PagedByteOwnedAppend<{usize::MAX}>>>();let mut child=effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant});let (writer,mut p)=PagedByteOwnedAppend::begin(data.output.retained_bytes_mut(),&mut child)?;if writer.is_some(){p.copied_bytes+=extra;self.writer=writer}return Ok(RetainedCloneStep::Progress(p))
  }
  if self.writer.as_ref().unwrap().ready(){let extra=size_of::<Option<PagedByteOwnedAppend<{usize::MAX}>>>();let mut child=effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant});let data=self.data.as_mut().unwrap();let (returned,mut p)=self.writer.as_mut().unwrap().return_into(data.output.retained_bytes_mut(),&mut child)?;if returned{p.copied_bytes+=extra;self.writer=None;if self.phase==4&&data.output.len()!=self.encoded{return Err(fault("png.paged-output-extent").with_retained_progress(p))}}return Ok(if self.output_ready(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})}
  if self.writer.as_ref().unwrap().writable()?==0{let(p,_)=self.writer.as_mut().unwrap().step(&[],effect)?;return Ok(RetainedCloneStep::Progress(p))}
  let input=self.input_index();let byte=self.next_byte()?;let extra=3*size_of::<u32>()+3*size_of::<usize>()+size_of::<bool>()+size_of::<u8>()+if self.pending.is_some(){size_of::<Option<u8>>()}else{0};let mut child=effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant});let(mut progress,count)=self.writer.as_mut().unwrap().step(&[byte],&mut child)?;if count==0{return Ok(RetainedCloneStep::Progress(progress))}if input.is_some(){self.pending=None}
  match self.phase{
   0=>{if (12..29).contains(&self.at){self.header_crc=super::original_work::crc(self.header_crc,byte)}if self.at>=37{self.crc=super::original_work::crc(self.crc,byte)}self.at+=1;if self.at==43{self.at=0;self.phase=1}},
   1=>{self.crc=super::original_work::crc(self.crc,byte);self.at+=1;if self.at==5{self.block_length=(self.total-self.cursor).min(4096);self.block_final=self.cursor+self.block_length==self.total;self.block_at=0;self.at=0;self.phase=2}},
   2=>{self.crc=super::original_work::crc(self.crc,byte);self.adler_a=(self.adler_a+u32::from(byte))%65521;self.adler_b=(self.adler_b+self.adler_a)%65521;self.cursor+=1;self.block_at+=1;if self.block_at==self.block_length{self.phase=if self.block_final{3}else{1};self.at=0}},
   3=>{if self.at<4{self.crc=super::original_work::crc(self.crc,byte)}self.at+=1;if self.at==20{self.phase=4}},
   _=>return Err(fault("png.paged-phase"))
  }
  progress.copied_bytes+=extra;if self.phase==4{self.writer.as_mut().unwrap().finish()}Ok(RetainedCloneStep::Progress(progress))
 }
 pub fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Bytes,RetainedCloneProgress)>>{if !self.output_ready(){return RetainedWorkOutcome{result:Err(fault("png.paged-output-unavailable")),work:0}}let n=size_of::<Bytes>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<n{return RetainedWorkOutcome{result:Ok(None),work:0}}let output=std::mem::take(&mut self.data.as_mut().unwrap().output);self.taken=true;RetainedWorkOutcome{result:Ok(Some((output,RetainedCloneProgress{copied_items:1,copied_bytes:n,..Default::default()}))),work:1}}
 pub fn cancel(&mut self){self.closing=true;if let Some(writer)=&mut self.writer{writer.finish()}}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(writer)=&self.writer{let mut d=if writer.ready(){PagedByteOwnedAppend::<{usize::MAX}>::take_demand()}else{writer.demand()?};if writer.ready(){d.copy_bytes=d.copy_bytes.checked_add(size_of::<Option<PagedByteOwnedAppend<{usize::MAX}>>>()).ok_or_else(||fault("png.paged-extent-overflow"))?}return Ok(d)}if let Some(data)=self.data.as_ref(){if let Some(d)=data.source.byte_read_close_demand(&self.source_read){return Ok(d)}}self.close.next_owner_demands::<Data<S>>(self.data.is_some(),&None,body)}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("png.paged-close-intent-required").into()),work:0})}
  if let Some(writer)=&mut self.writer{let before=effect.performed_work();let result=if writer.ready(){let extra=size_of::<Option<PagedByteOwnedAppend<{usize::MAX}>>>();let mut demand=PagedByteOwnedAppend::<{usize::MAX}>::take_demand();demand.copy_bytes+=extra;let grant=effect.grant();if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand){Ok(RetainedCloneStep::Progress(Default::default()))}else{let mut child=effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant});writer.return_into(self.data.as_mut().unwrap().output.retained_bytes_mut(),&mut child).map(|(returned,mut p)|{if returned{p.copied_bytes+=extra;self.writer=None}RetainedCloneStep::Progress(p)})}}else{writer.step(&[],effect).map(|(p,_)|RetainedCloneStep::Progress(p))};return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()-before})}
  if let Some(data)=self.data.as_ref(){if data.source.byte_read_close_demand(&self.source_read).is_some(){let before=effect.performed_work();let result=data.source.byte_read_close(&mut self.source_read,effect).map(RetainedCloneStep::Progress);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()-before})}}
  if !self.close.is_empty(){return self.close.step_granted(body,effect)}let turn=self.close.begin_granted(&mut self.data,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|s|s.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})
 }
 pub fn terminal_is_empty(&self)->bool{self.writer.is_none()&&self.data.is_none()&&self.close.is_empty()}

}
impl<S:PagedPngRasterSource> Drop for PagedPngEncodeWork<S>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged PNG original roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.data)}}}}
