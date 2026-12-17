//! 🧊️ Original-funded page custody for a signed cold parent pair.
use semio_framework::kernel::{ActorInstanceLifetime,ColdDocumentPairHeader,ColdDocumentPairPage};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{ByteReadSource,RetainedCloneProgress,ValueError,ValueRefusalKind,paged::PagedBytes};
use semio_framework_value::{PagedListReservationFailure,PagedListReservationOutcome};
use std::mem::size_of;

#[derive(Default,semio_framework_value::RetireOwned)]
pub struct SignedPairPages {pub pack:PagedBytes<{usize::MAX}>,pub spr:PagedBytes<{usize::MAX}>}
pub struct SignedPagedPair {
 lifetime:ActorInstanceLifetime,generation:u64,descriptor:[u8;32],pack_expected:[u8;32],spr_expected:[u8;32],aggregate_expected:[u8;32],
 pack_len:usize,spr_len:usize,pages_count:u32,next_page:u32,page_offset:usize,phase:u8,source:Option<OriginalSourceBinding>,
 document_id:[u8;512],document_len:usize,edit_id:[u8;512],edit_len:usize,edit_ordinal:u64,commit_seq:u64,chain:[u8;32],
 pack_hash:semio_framework_hash::Sha256,spr_hash:semio_framework_hash::Sha256,aggregate_hash:semio_framework_hash::Sha256,pages:SignedPairPages,
}
impl SignedPagedPair {
 pub(super) fn new(header:&ColdDocumentPairHeader,cx:&mut StepContext<'_>)->Result<Option<Self>,OriginalTurnFailure>{
  cx.original_source_parent()?;header.validate().map_err(|_|ValueError::invariant("invalid cold pair header"))?;
  let document=header.baseline_frontier.document_id.as_bytes();let edit=header.baseline_frontier.head_edit_id.as_bytes();
  if document.len()>512||edit.len()>512{return Err(ValueError::invariant("cold pair identity exceeds fixed fence").into())}
  let pack_len=usize::try_from(header.pack_length).map_err(|_|ValueError::invariant("cold pair Pack length"))?;
  let spr_len=usize::try_from(header.spr_length).map_err(|_|ValueError::invariant("cold pair SPR length"))?;
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()};
  if cx.should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(None)}
  cx.consume_retained(progress)?;cx.consume_fuel(1);let mut document_id=[0;512];document_id[..document.len()].copy_from_slice(document);let mut edit_id=[0;512];edit_id[..edit.len()].copy_from_slice(edit);
  Ok(Some(Self{lifetime:header.lifetime,generation:header.transfer_generation,descriptor:header.descriptor_sha256,pack_expected:header.pack_sha256,spr_expected:header.spr_sha256,aggregate_expected:header.aggregate_sha256,pack_len,spr_len,pages_count:header.page_count,next_page:0,page_offset:0,phase:0,source:Some(OriginalSourceBinding::borrow(cx)),document_id,document_len:document.len(),edit_id,edit_len:edit.len(),edit_ordinal:header.baseline_frontier.head_edit_ordinal,commit_seq:header.baseline_frontier.last_commit_seq,chain:header.baseline_frontier.chain_sha256,pack_hash:semio_framework_hash::Sha256::new(),spr_hash:semio_framework_hash::Sha256::new(),aggregate_hash:semio_framework_hash::Sha256::new(),pages:Default::default()}))
 }
 fn check(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?;if self.source.is_some_and(|s|!s.matches(cx)){return Err(ValueError::invariant("cold pair pages require their original Source").into())}Ok(())}
 fn matches_header(&self,h:&ColdDocumentPairHeader)->bool{h.lifetime==self.lifetime&&h.transfer_generation==self.generation&&h.descriptor_sha256==self.descriptor&&h.pack_sha256==self.pack_expected&&h.spr_sha256==self.spr_expected&&h.aggregate_sha256==self.aggregate_expected&&usize::try_from(h.pack_length).ok()==Some(self.pack_len)&&usize::try_from(h.spr_length).ok()==Some(self.spr_len)&&h.page_count==self.pages_count&&h.baseline_frontier.document_id.as_bytes()==&self.document_id[..self.document_len]&&h.baseline_frontier.head_edit_id.as_bytes()==&self.edit_id[..self.edit_len]&&h.baseline_frontier.head_edit_ordinal==self.edit_ordinal&&h.baseline_frontier.last_commit_seq==self.commit_seq&&h.baseline_frontier.chain_sha256==self.chain}
 pub fn page_index(&self)->u32{self.next_page}
 pub fn verified(&self)->bool{self.phase==1}
 pub fn refused(&self)->bool{self.phase==3}
 pub fn accepted(&self)->usize{self.pages.pack.byte_len()+self.pages.spr.byte_len()}
 pub fn pages<'a>(&'a self,cx:&StepContext<'_>)->Option<&'a SignedPairPages>{if self.phase==1&&self.source.is_some_and(|s|s.matches(cx)){Some(&self.pages)}else{None}}
 pub(super) fn step(&mut self,held_header:&ColdDocumentPairHeader,page:&ColdDocumentPairPage,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.check(cx)?;
  if self.phase!=0||!self.matches_header(held_header)||page.header!=*held_header||page.page_index!=self.next_page||held_header.page_length(page.page_index).ok()!=Some(page.bytes.len()){return Err(ValueError::invariant("cold pair page does not match the retained ordered authority").into())}
  let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<Option<RetainedCloneProgress>,ValueError>{
   let is_pack=self.pages.pack.byte_len()<self.pack_len;
   let target=if is_pack{&mut self.pages.pack}else{&mut self.pages.spr};
   let total=if is_pack{self.pack_len}else{self.spr_len};let list=target.retained_bytes_mut();
   if !list.has_reserved_slot(){return match list.reserve_capacity_one_funded(total,effect).result{
    Ok(PagedListReservationOutcome::Ready(progress))=>Ok(Some(progress)),Ok(PagedListReservationOutcome::Denied)=>Ok(None),
    Err(PagedListReservationFailure::Work(error))=>Err(error.into()),
    Err(PagedListReservationFailure::Allocation{error,..})=>Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0),retained_capacity_bytes:error.allocated_bytes,..Default::default()})),
   }}
   let demand=list.push_reserved_source_demand().map_err(ValueError::from)?;
   let available=page.bytes.len().saturating_sub(self.page_offset);
   let extra=3*size_of::<semio_framework_hash::Sha256>()+size_of::<usize>()+size_of::<u32>()+size_of::<u8>();
   let copy_limit=effect.grant().maximum_copy_bytes.saturating_sub(extra)/demand.copy_bytes.max(1);
   let work_limit=usize::try_from(effect.remaining_work_units()?/4).unwrap_or(usize::MAX);
   let mut count=available.min(list.capacity()-list.len()).min(total-list.len()).min(4096).min(copy_limit).min(work_limit);
   if self.next_page+1==self.pages_count&&count==available&&(count as u64).saturating_mul(4).saturating_add(512)>effect.remaining_work_units()?{count=count.saturating_sub(1)}
   let copy=demand.copy_bytes.checked_mul(count).and_then(|v|v.checked_add(extra)).ok_or_else(||ValueError::invariant("cold pair copy demand overflow"))?;
   let required=(count as u64).saturating_mul(4).saturating_add(if self.next_page+1==self.pages_count&&count==available{512}else{0});
   if count==0||effect.grant().maximum_items==0||effect.grant().maximum_depth<demand.depth||effect.grant().maximum_copy_bytes<copy||effect.remaining_work_units()?<required||!effect.performed(required)?{return Ok(None)}
   let slice=&page.bytes[self.page_offset..self.page_offset+count];for &byte in slice{list.push_reserved(byte).map_err(|_|ValueError::invariant("cold pair page lost reserved backing"))?}
   if is_pack{self.pack_hash.update(slice)}else{self.spr_hash.update(slice)}self.aggregate_hash.update(slice);self.page_offset+=count;
   if self.page_offset==page.bytes.len(){self.next_page+=1;self.page_offset=0;
    if self.next_page==self.pages_count {self.phase=if self.pack_hash.clone().finalize()==self.pack_expected&&self.spr_hash.clone().finalize()==self.spr_expected&&self.aggregate_hash.clone().finalize()==self.aggregate_expected{1}else{3};}
   }
   Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
  })? else{return Ok(false)};
  cx.consume_work(work);if let Some(progress)=result?{cx.consume_retained(progress)?}Ok(self.phase==1)
 }
 pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.check(cx)?;if self.phase==2{return Ok(true)}if self.phase==4{return Err(ValueError::invariant("cold pair pages already transferred").into())}
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<u8>(),..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_retained(progress)?;cx.consume_fuel(1);if self.source.is_none(){self.source=Some(OriginalSourceBinding::borrow(cx))}self.phase=2;Ok(true)
 }
 pub fn take(&mut self,cx:&mut StepContext<'_>)->Result<Option<SignedPairPages>,OriginalTurnFailure>{self.check(cx)?;
  if !matches!(self.phase,1|2|3)||self.source.is_none(){return Err(ValueError::invariant("cold pair pages require terminal custody").into())}
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:2*size_of::<SignedPairPages>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<u8>(),..Default::default()};
  if cx.retirement_should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(None)}cx.consume_retained(progress)?;cx.consume_fuel(1);self.phase=4;self.source=None;Ok(Some(std::mem::take(&mut self.pages)))
 }
}
impl Drop for SignedPagedPair{fn drop(&mut self){assert!(std::thread::panicking()||self.source.is_none()&&self.pages.pack.retained_bytes().terminal_is_empty()&&self.pages.spr.retained_bytes().terminal_is_empty(),"signed pair pages require funded transfer and retirement")}}
