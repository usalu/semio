//! 🧩 PNG data URIs with independently funded source and output pages.
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use semio_framework_value_persistent::list::{PagedByteOwnedCursor,PagedListReservationOutcome};
use std::mem::{ManuallyDrop,size_of};
use super::original_work::reservation_failure;
const PREFIX:&[u8]=b"data:image/png;base64,";
const ALPHABET:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn extra(mut demand:RetirementDemand,bytes:usize)->Result<RetirementDemand,ValueError>{demand.copy_bytes=demand.copy_bytes.checked_add(bytes).ok_or_else(||fault("png.paged-uri-copy-overflow"))?;Ok(demand)}
fn narrow<'a,'b>(effect:&'a mut RetainedAllocationEffect<'b>,bytes:usize)->Result<RetainedAllocationEffect<'a>,ValueError>{let mut grant=effect.grant();grant.maximum_copy_bytes=grant.maximum_copy_bytes.checked_sub(bytes).ok_or_else(||fault("png.paged-uri-copy-refused"))?;let work=effect.remaining_work_units()?;effect.reborrow(grant,work)}
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct PagedUriData<const N:usize>{source:PagedBytes<N>,output:PagedBytes<{usize::MAX}>}
/// 🧾 Independently retired ASCII bytes; no contiguous URI allocation is required.
#[derive(semio_framework_value::RetireOwned)]
pub struct PagedPngDataUri{bytes:PagedBytes<{usize::MAX}>}
impl PagedPngDataUri{
 pub fn len(&self)->usize{self.bytes.len()}
 pub fn is_empty(&self)->bool{self.bytes.is_empty()}
 pub fn bytes(&self)->&PagedBytes<{usize::MAX}>{&self.bytes}
}
/// 🪢 Retains the original PNG pages and the growing URI until their paid handoff or close.
pub struct PagedPngUriWork<const N:usize>{data:ManuallyDrop<Option<PagedUriData<N>>>,close:RetainedCloneClose,cursor:Option<PagedByteOwnedCursor<N>>,source_len:usize,read:usize,group:[u8;3],group_len:usize,group_at:usize,extent:usize,at:usize,phase:u8,closing:bool}
impl<const N:usize> PagedPngUriWork<N>{
 pub fn new(source:PagedBytes<N>,maximum_bytes:usize)->Result<Self,(ValueError,PagedBytes<N>)>{
  let source_len=source.len();let extent=source_len.checked_add(2).and_then(|n|n.checked_div(3)).and_then(|n|n.checked_mul(4)).and_then(|n|n.checked_add(PREFIX.len()));
  let Some(extent)=extent else{return Err((fault("png.paged-uri-extent-overflow"),source))};
  if extent>maximum_bytes{return Err((fault("png.paged-uri-output-limit"),source))}
  Ok(Self{data:ManuallyDrop::new(Some(PagedUriData{source,output:Default::default()})),close:Default::default(),cursor:None,source_len,read:0,group:[0;3],group_len:0,group_at:0,extent,at:0,phase:0,closing:false})
 }
 pub fn output_ready(&self)->bool{self.phase==1&&!self.closing}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !(1..=32768).contains(&body){return Err(fault("png.paged-uri-body-invalid"))}
  if self.closing||self.phase!=0{return Err(fault("png.paged-uri-inactive"))}
  let data=self.data.as_ref().ok_or_else(||fault("png.paged-uri-source-missing"))?;
  if self.at<PREFIX.len()||self.group_len>0&&(self.group_len==3||self.read==self.source_len){
   if data.output.cold_free_slots()==0{return data.output.byte_backing_demand()}
   let metadata=if self.at<PREFIX.len(){size_of::<usize>()}else{size_of::<usize>()*(2+usize::from(self.group_at==3))};
   return Ok(RetirementDemand{copy_bytes:1+metadata,depth:1,..Default::default()})
  }
  let Some(cursor)=&self.cursor else{return extra(PagedByteOwnedCursor::<N>::birth_demand(),size_of::<Option<PagedByteOwnedCursor<N>>>())};
  if cursor.ready(){return extra(PagedByteOwnedCursor::<N>::take_demand(),size_of::<Option<PagedByteOwnedCursor<N>>>()+size_of::<u8>())}
  extra(cursor.demand()?,2*size_of::<usize>())
 }
 fn one(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let demand=self.demands(body)?;let grant=effect.grant();
  if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<1{return Ok(Default::default())}
  let data=self.data.as_mut().ok_or_else(||fault("png.paged-uri-source-missing"))?;
  if self.at<PREFIX.len()||self.group_len>0&&(self.group_len==3||self.read==self.source_len){
   if data.output.cold_free_slots()==0{
    let turn=data.output.retained_bytes_mut().reserve_one_funded(effect);
    return Ok(match turn.result.map_err(reservation_failure)?{PagedListReservationOutcome::Denied=>Default::default(),PagedListReservationOutcome::Ready(progress)=>progress})
   }
   if !effect.performed(1)?{return Err(fault("png.paged-uri-work-refused"))}
   let value=if self.at<PREFIX.len(){PREFIX[self.at]}else{
    let n=(usize::from(self.group[0])<<16)|(usize::from(if self.group_len>1{self.group[1]}else{0})<<8)|usize::from(if self.group_len>2{self.group[2]}else{0});
    let v=match self.group_at{0=>ALPHABET[n>>18],1=>ALPHABET[(n>>12)&63],2=>if self.group_len>1{ALPHABET[(n>>6)&63]}else{b'='},_=>if self.group_len>2{ALPHABET[n&63]}else{b'='}};
    self.group_at+=1;if self.group_at==4{self.group_at=0;self.group_len=0}v
   };
   data.output.push_reserved_byte(value)?;self.at+=1;
   return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
  }
  if self.cursor.is_none(){let overhead=size_of::<Option<PagedByteOwnedCursor<N>>>();let mut sub=narrow(effect,overhead)?;let (cursor,mut p)=PagedByteOwnedCursor::begin(data.source.retained_bytes_mut(),&mut sub)?;if cursor.is_some(){p.copied_bytes+=overhead}self.cursor=cursor;return Ok(p)}
  let cursor=self.cursor.as_mut().unwrap();
  if cursor.ready(){let overhead=size_of::<Option<PagedByteOwnedCursor<N>>>()+size_of::<u8>();let mut sub=narrow(effect,overhead)?;let (returned,mut p)=cursor.return_into(data.source.retained_bytes_mut(),&mut sub)?;if returned{p.copied_bytes+=overhead;self.cursor=None;if self.at!=self.extent{return Err(fault("png.paged-uri-output-extent").with_retained_progress(p))}self.phase=1}return Ok(p)}
  let mut sub=narrow(effect,2*size_of::<usize>())?;let (mut p,count)=cursor.step(&mut self.group[self.group_len..],&mut sub)?;if count>0{self.group_len+=count;self.read+=count;p.copied_bytes+=2*size_of::<usize>()}Ok(p)
 }
 pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  self.demands(body)?;let grant=effect.grant();let mut total=RetainedCloneProgress::default();
  for _ in 0..body{
   if self.phase!=0{break}
   let remaining=RetainedCloneGrant{maximum_items:grant.maximum_items.saturating_sub(total.copied_items),maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),maximum_depth:grant.maximum_depth};
   let work=effect.remaining_work_units()?;let mut sub=effect.reborrow(remaining,work)?;
   let p=self.one(body,&mut sub).map_err(|e|{let progress=total.saturating_add(e.retained_progress());e.with_retained_progress(progress)})?;if p==RetainedCloneProgress::default(){break}total=total.checked_add(p)?;if p.retained_capacity_bytes!=0||p.released_bytes!=0||effect.actual().is_some(){break}
  }
  if self.phase==1{Ok(RetainedCloneStep::Complete(total))}else{Ok(RetainedCloneStep::Progress(total))}
 }
 pub fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(PagedPngDataUri,RetainedCloneProgress)>>{
  if !self.output_ready(){return RetainedWorkOutcome{result:Err(fault("png.paged-uri-output-unavailable")),work:0}}
  let bytes=size_of::<PagedBytes<{usize::MAX}>>();
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return RetainedWorkOutcome{result:Ok(None),work:0}}
  let output=std::mem::take(&mut self.data.as_mut().unwrap().output);self.phase=2;
  RetainedWorkOutcome{result:Ok(Some((PagedPngDataUri{bytes:output},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))),work:1}
 }
 pub fn cancel(&mut self){self.closing=true;if let Some(cursor)=&mut self.cursor{cursor.cancel()}}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(cursor)=&self.cursor{return if cursor.ready(){extra(PagedByteOwnedCursor::<N>::take_demand(),size_of::<Option<PagedByteOwnedCursor<N>>>())}else{cursor.demand()}}
  self.close.next_owner_demands::<PagedUriData<N>>(self.data.is_some(),&None,body)
 }
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("png.paged-uri-close-intent-required").into()),work:0})}
  if self.cursor.is_some(){let demand=match self.close_demands(body){Ok(d)=>d,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};let work=match effect.remaining_work_units(){Ok(w)=>w,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};if effect.grant().maximum_items==0||!retained_clone_grant_admits(effect.grant(),demand)||work<1{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}}
  if let Some(cursor)=&mut self.cursor{
   let before=effect.performed_work();let result=if cursor.ready(){let data=self.data.as_mut().expect("cursor retains source container");let overhead=size_of::<Option<PagedByteOwnedCursor<N>>>();match narrow(effect,overhead){Ok(mut sub)=>cursor.return_into(data.source.retained_bytes_mut(),&mut sub).map(|(returned,mut p)|{if returned{p.copied_bytes+=overhead;self.cursor=None}RetainedCloneStep::Progress(p)}),Err(error)=>Err(error)}}else{cursor.step(&mut [],effect).map(|(p,_)|RetainedCloneStep::Progress(p))};
   return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()-before})
  }
  if !self.close.is_empty(){return self.close.step_granted(body,effect)}
  let turn=self.close.begin_granted(&mut self.data,effect);
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})
 }
 pub fn terminal_is_empty(&self)->bool{self.cursor.is_none()&&self.data.is_none()&&self.close.is_empty()}
}
impl<const N:usize> Drop for PagedPngUriWork<N>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged PNG URI roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.data)}}}}
