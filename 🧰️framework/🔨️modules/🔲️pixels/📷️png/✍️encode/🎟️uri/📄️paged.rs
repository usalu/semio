//! 🧵️ Incremental page-backed PNG data URI construction.
use semio_framework_value::{paged::PagedBytes,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use std::{mem::{ManuallyDrop,size_of},cmp::max};
type Bytes=PagedBytes<{usize::MAX}>;
const PREFIX:&[u8]=b"data:image/png;base64,";
const ALPHABET:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct UriData{source:Bytes,output:Bytes}
#[derive(semio_framework_value::RetireOwned)]
pub struct PagedPngDataUri{bytes:Bytes}
impl PagedPngDataUri{pub fn bytes(&self)->&Bytes{&self.bytes}pub fn len(&self)->usize{self.bytes.len()}pub fn is_empty(&self)->bool{self.bytes.len()==0}}
impl semio_framework_value::paged::Utf8Text for PagedPngDataUri {
 fn text_bytes(&self)->usize { self.bytes.len() }
 fn text_chunk_count(&self)->usize { self.bytes.len().div_ceil(self.bytes.retained_bytes().whole_page_extent(1)) }
 fn text_chunk(&self,index:usize)->Option<&str> {
  let offset=index.checked_mul(self.bytes.retained_bytes().whole_page_extent(1))?;
  std::str::from_utf8(self.bytes.contiguous_at(offset)?).ok()
 }
}
pub struct PagedPngUriWork{data:ManuallyDrop<Option<UriData>>,close:RetainedCloneClose,extent:usize,at:usize,closing:bool,failed:bool,taken:bool}
impl PagedPngUriWork{
 pub fn new(source:Bytes,maximum:usize)->Result<Self,(ValueError,Bytes)>{let extent=source.len().checked_add(2).and_then(|n|n.checked_div(3)).and_then(|n|n.checked_mul(4)).and_then(|n|n.checked_add(PREFIX.len()));let Some(extent)=extent else{return Err((fault("png.paged-uri-extent-overflow"),source))};if extent>maximum{return Err((fault("png.paged-uri-output-limit"),source))}Ok(Self{data:ManuallyDrop::new(Some(UriData{source,output:Bytes::default()})),close:Default::default(),extent,at:0,closing:false,failed:false,taken:false})}
 pub fn output_ready(&self)->bool{!self.closing&&!self.failed&&!self.taken&&self.at==self.extent}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !(1..=32768).contains(&body)||self.closing||self.failed||self.taken||self.at==self.extent{return Err(fault("png.paged-uri-inactive"))}let data=self.data.as_ref().ok_or_else(||fault("png.paged-uri-missing"))?;let list=data.output.retained_bytes();if !list.has_reserved_slot(){return data.output.byte_backing_demand()}let mut demand=list.push_reserved_source_demand().map_err(ValueError::from)?;if self.at>=PREFIX.len(){let group=(self.at-PREFIX.len())/4*3;for i in group..(group+3).min(data.source.len()){demand.depth=max(demand.depth,data.source.retained_bytes().next_get_depth_demand(i).map_err(ValueError::from)?);demand.copy_bytes=demand.copy_bytes.checked_add(1).ok_or_else(||fault("png.paged-uri-extent-overflow"))?;}}Ok(demand)}
 pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let demand=self.demands(body)?;if !retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedCloneStep::Progress(Default::default()))}let data=self.data.as_mut().ok_or_else(||fault("png.paged-uri-missing"))?;if !data.output.retained_bytes().has_reserved_slot(){return data.output.retained_bytes_mut().reserve_one_funded(effect).result.map(|outcome|match outcome{semio_framework_value_persistent::list::PagedListReservationOutcome::Denied=>RetainedCloneStep::Progress(Default::default()),semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(progress)=>RetainedCloneStep::Progress(progress)}).map_err(super::original_work::reservation_failure)}
 let group=if self.at<PREFIX.len(){None}else{Some((self.at-PREFIX.len())/4*3)};let lookup=if let Some(group)=group{let mut n=0u64;for i in group..(group+3).min(data.source.len()){n=n.checked_add(data.source.retained_bytes().next_get_depth_demand(i).map_err(ValueError::from)? as u64).ok_or_else(||fault("png.paged-uri-work-overflow"))?}n}else{0};let append=data.output.retained_bytes().push_reserved_source_work_demand().map_err(ValueError::from)?;if effect.remaining_work_units()?<lookup.saturating_add(append){return Ok(RetainedCloneStep::Progress(Default::default()))}if lookup>0&&!effect.performed(lookup)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let value=if let Some(group)=group{let get=|i:usize|data.source.retained_bytes().get(i).copied().unwrap_or(0) as usize;let n=(get(group)<<16)|(get(group+1)<<8)|get(group+2);match (self.at-PREFIX.len())%4{0=>ALPHABET[n>>18],1=>ALPHABET[(n>>12)&63],2=>if group+1<data.source.len(){ALPHABET[(n>>6)&63]}else{b'='},_=>if group+2<data.source.len(){ALPHABET[n&63]}else{b'='}}}else{PREFIX[self.at]};let mut donor=Some(value);let turn=data.output.retained_bytes_mut().push_reserved_effect(&mut donor,effect);let step=turn.result?;if donor.is_none(){self.at+=1}let mut progress=step.progress();if donor.is_none(){progress.copied_bytes+=if let Some(group)=group{(data.source.len()-group).min(3)}else{0}}Ok(if self.output_ready(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})}
 pub fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(PagedPngDataUri,RetainedCloneProgress)>>{if !self.output_ready(){return RetainedWorkOutcome{result:Err(fault("png.paged-uri-output-unavailable")),work:0}}let bytes=size_of::<Bytes>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return RetainedWorkOutcome{result:Ok(None),work:0}}let bytes=std::mem::take(&mut self.data.as_mut().unwrap().output);self.taken=true;RetainedWorkOutcome{result:Ok(Some((PagedPngDataUri{bytes},RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Bytes>(),..Default::default()}))),work:1}}
 pub fn cancel(&mut self){self.closing=true}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close.next_owner_demands::<UriData>(self.data.is_some(),&None,body)}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("png.paged-uri-close-intent-required").into()),work:0})}if !self.close.is_empty(){return self.close.step_granted(body,effect)}let turn=self.close.begin_granted(&mut self.data,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})}
 pub fn terminal_is_empty(&self)->bool{self.data.is_none()&&self.close.is_empty()}
}
impl Drop for PagedPngUriWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged PNG URI roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.data)}}}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
