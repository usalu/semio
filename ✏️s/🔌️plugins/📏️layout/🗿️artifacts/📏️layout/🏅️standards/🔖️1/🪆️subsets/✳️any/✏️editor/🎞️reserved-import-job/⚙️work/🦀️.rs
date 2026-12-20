//! 🎞️ Layout import work borrows its original reserved media and authority until paid terminal close.
use semio_plugin::{ArtifactApp, Emit};
use semio_plugin::app::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest};
use semio_framework_job::StepContext;
use std::marker::PhantomData;
#[path = "../📡️upload-round.rs"] mod upload_round;
#[path = "../🖼️jpeg-metadata.rs"] mod jpeg_metadata;
use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetirementPollExit,retained_clone::RetainedCloneClose};

//#region 🎞️ReservedImport
/// 🧩 Supplies application-owned mutations without transferring the original request.
pub trait ImportAdapter<A: ArtifactApp>: Send + 'static {
 fn decode(request: &ArtifactReservedToolJobRequest<A>) -> Result<Vec<A::Mutation>, &'static str>;
 fn committed_image(request: &ArtifactReservedToolJobRequest<A>, target:[u64;8], hash: [u8;32], media_type: &str, width: u32, height: u32) -> Result<Vec<A::Mutation>, &'static str>;
}
#[cfg(test)]
const PICKER_PROBE_BYTES:usize=16;
const PICKER_SCAN_BYTES:usize=4096;
const PICKER_METADATA_BYTES:usize=4096;

#[cfg(test)]
fn supported_picker_image(header:&[u8])->bool{
 header.starts_with(b"\x89PNG\r\n\x1a\n") || header.starts_with(&[0xff,0xd8,0xff]) || header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") || (header.len()>=12 && &header[..4]==b"RIFF" && &header[8..12]==b"WEBP")
}

#[derive(Debug,PartialEq,Eq)]
enum PickerMetadata { More, Invalid, Image { media_type: &'static str, width: u32, height: u32 } }

fn picker_metadata(b:&[u8],source_length:u64)->PickerMetadata {
 use PickerMetadata::*;
 let image=|media_type,width,height| if width==0||height==0 { Invalid } else { Image{media_type,width,height} };
 if b.len()<12 { return More }
 if b.starts_with(b"\x89PNG\r\n\x1a\n") {
  if b.len()<24{return More} if &b[8..12]!=[0,0,0,13]||&b[12..16]!=b"IHDR"{return Invalid}
  return image("image/png",u32::from_be_bytes(b[16..20].try_into().unwrap()),u32::from_be_bytes(b[20..24].try_into().unwrap()))
 }
 if b.starts_with(b"GIF87a")||b.starts_with(b"GIF89a") {return image("image/gif",u16::from_le_bytes([b[6],b[7]]) as u32,u16::from_le_bytes([b[8],b[9]]) as u32)}
 if &b[..4]==b"RIFF" && &b[8..12]==b"WEBP" {
  if u64::from(u32::from_le_bytes(b[4..8].try_into().unwrap())) + 8 != source_length { return Invalid }
  return match semio_framework_intrinsic_size::raster_dimensions(b) {
   Ok((width,height))=>image("image/webp",width,height),
   Err(semio_framework_intrinsic_size::IntrinsicSizeError::Truncated) if b.len()<30=>More,
   Err(_)=>Invalid
  }
 }
 if b.starts_with(&[0xff,0xd8]) {
  return match jpeg_metadata::JpegMetadata::new().advance(&b[2..]){jpeg_metadata::Result::More=>More,jpeg_metadata::Result::Invalid=>Invalid,jpeg_metadata::Result::Image{width,height}=>image("image/jpeg",width,height)}
 }
 Invalid
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum UploadExpected { Open { owner:Option<u64> }, Page { owner:u64, next_offset:u64 }, Commit { owner:u64, length:u64 }, Cancel { owner:u64 } }

fn verified_upload_receipt(expected:UploadExpected, receipt:semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt)->Option<semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt>{
 use semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt as R;
 let valid=match (&expected,&receipt) {
  (UploadExpected::Open{owner:expected},R::Pending{owner}|R::Opened{owner})=>*owner!=0&&expected.is_none_or(|value|value==*owner),
  (UploadExpected::Page{owner,..}|UploadExpected::Commit{owner,..}|UploadExpected::Cancel{owner},R::Pending{owner:actual})=>*owner!=0&&owner==actual,
  (UploadExpected::Page{owner,next_offset},R::Accepted{owner:actual,next_offset:offset})=>*owner!=0&&owner==actual&&next_offset==offset,
  (UploadExpected::Commit{owner,length},R::Committed{owner:actual,length:actual_length,..})=>*owner!=0&&owner==actual&&length==actual_length,
  (UploadExpected::Cancel{owner},R::Closed{owner:actual})=>*owner!=0&&owner==actual,
  _=>false
 };
 valid.then_some(receipt)
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum UploadPhase { Scan, Rewind, Open, Read, Page, Commit, Done }
pub struct ImportJob<A: ArtifactApp, B: ImportAdapter<A>>{
 marker:PhantomData<B>,
 mutations:Option<Vec<A::Mutation>>,
 picker:Option<semio_plugin::original_media::PickerPagedRead>,
 upload_phase:UploadPhase,
 upload_round:Option<upload_round::UploadRound>,
 upload_host:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin::host::RetainedOriginalHost>>,
 upload_owner:Option<u64>,
 upload_poll:bool,
 upload_cancelling:bool,
 upload_length:u64,
 upload_offset:u64,
 upload_page:Option<Vec<u8>>,
 upload_page_len:usize,
 picker_metadata:Option<(&'static str,u32,u32)>,
 picker_jpeg:Option<jpeg_metadata::JpegMetadata>,
 picker_header_len:usize,
 picker_checked:bool,
 picker_scratch:[u8;PICKER_SCAN_BYTES],
 active:RetainedCloneClose,
 checkpoint_publication:semio_framework_job_publication::RetainedJobPublication,
 checkpoint_delivered:bool,
 fault_publication:semio_framework_job_publication::RetainedJobPublication,
 fault_detail:Option<Vec<u8>>,
 decoded:bool,
 completed:bool,
 closing:bool,
 pending_completion_rejection:Option<semio_plugin::app::ArtifactToolCompletionRejection<A>>,
}
type LayoutJobTurn<'a>=Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_job::OriginalTurnFailure>;
impl<A: ArtifactApp, B: ImportAdapter<A>> Default for ImportJob<A,B>{
 fn default()->Self{Self{marker:PhantomData,mutations:None,picker:None,upload_phase:UploadPhase::Scan,upload_round:None,upload_host:None,upload_owner:None,upload_poll:false,upload_cancelling:false,upload_length:0,upload_offset:0,upload_page:None,upload_page_len:0,picker_metadata:None,picker_jpeg:None,picker_header_len:0,picker_checked:false,picker_scratch:[0;PICKER_SCAN_BYTES],active:Default::default(),checkpoint_publication:semio_framework_job_publication::RetainedJobPublication::new(),checkpoint_delivered:false,fault_publication:semio_framework_job_publication::RetainedJobPublication::new(),fault_detail:None,decoded:false,completed:false,closing:false,pending_completion_rejection:None}}
}
impl<A: ArtifactApp, B: ImportAdapter<A>> ImportJob<A,B>{
 fn fault<'a>(&'a mut self,cx:&mut StepContext<'_>,detail:&str)->LayoutJobTurn<'a>{
  if self.fault_detail.is_none(){let bytes=detail.as_bytes();self.fault_detail=Some(bytes[..bytes.len().min(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES)].to_vec());}
  if self.upload_owner.is_some()||self.upload_round.is_some(){return Ok(None)}
  self.fault_publication.advance_from_source(semio_framework_job_publication::JobPublicationKind::Fault,self.fault_detail.as_deref().unwrap_or_default(),cx)
 }
 fn decode(&mut self,request:&ArtifactReservedToolJobRequest<A>)->Result<(),&'static str>{
  self.mutations=Some(B::decode(request)?);self.decoded=true;Ok(())
 }
 fn demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
  if let Some(round)=self.upload_round.as_ref(){return if self.upload_cancelling&&self.upload_owner.is_some(){round.cancel_demand(body)}else{round.close_demand(body)}}
  if self.upload_owner.is_some(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_plugin::host::requests::SharedRequestReceiver>>(),capacity_bytes:semio_plugin::host::requests::SharedRequestReceiver::admission_capacity_bytes(),depth:1,..Default::default()})}
  if let Some(host)=self.upload_host.as_ref(){return host.next_demand(body)}
  if self.picker.is_some(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_plugin::original_media::PickerPagedRead>>(),depth:1,..Default::default()})}
  if !self.fault_publication.terminal_is_empty(){return self.fault_publication.retirement_demands()}
  if !self.checkpoint_publication.terminal_is_empty(){return self.checkpoint_publication.retirement_demands()}
  if !self.active.is_empty()||self.pending_completion_rejection.is_some(){return self.active.next_owner_demands::<semio_plugin::app::ArtifactToolCompletionRejection<A>>(self.pending_completion_rejection.is_some(),&None,body)}
  if self.upload_page.is_some(){return self.active.next_owner_demands::<Vec<u8>>(true,&None,body)}
  if self.mutations.is_some(){return self.active.next_owner_demands::<Vec<A::Mutation>>(true,&None,body)}
  if self.fault_detail.is_some(){return self.active.next_owner_demands::<Vec<u8>>(true,&None,body)}
  Ok(Default::default())
 }
 fn close_value(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
  if self.picker.is_some(){let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_plugin::original_media::PickerPagedRead>>(),depth:1,..Default::default()};if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.picker.take();return Ok(RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
  if !self.fault_publication.terminal_is_empty(){return Ok(self.fault_publication.close_step(effect).result?)}
  if !self.checkpoint_publication.terminal_is_empty(){return Ok(self.checkpoint_publication.close_step(effect).result?)}
  if !self.active.is_empty(){return RetirementPollExit::resume(self.active.step_granted(body,effect))}
  let turn=if self.upload_page.is_some(){self.active.begin_granted(&mut self.upload_page,effect)}
  else if self.pending_completion_rejection.is_some(){self.active.begin_granted(&mut self.pending_completion_rejection,effect)}
  else if self.mutations.is_some(){self.active.begin_granted(&mut self.mutations,effect)}
  else if self.fault_detail.is_some(){self.active.begin_granted(&mut self.fault_detail,effect)}
  else{return Ok(RetainedCloneStep::Complete(Default::default()))};
  Ok(turn.result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))
 }
 /// 📄️ Scans the original picker without detaching its page owner or publishing an unverified link.
 fn step_picker<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->LayoutJobTurn<'a>{
  let Some(ArtifactReservedToolInput::OriginalPicker{input})=request.input.as_mut() else{return self.fault(cx,"layout picker source disappeared")};
  if request.original_host.as_ref().is_none_or(|host|host.instance_id()!=request.app_instance_id){return self.fault(cx,"layout picker host authority is unavailable")}
  if self.upload_host.is_none(){
   let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<semio_plugin::host::RetainedOriginalHost>(),depth:1,..Default::default()};
   if !cx.retained_work_can_enter(demand){return Ok(None)}
   let host=request.original_host.as_ref().expect("validated picker authority");
   self.upload_host=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(host.alias()));
   cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;return Ok(None)
  }
  let (operation_id,generation)={let loan=input.loan();(loan.operation_id,loan.generation)};
  let current=semio_plugin::original_media::OriginalMediaLoan{operation_id,generation,instance_id:request.app_instance_id,document_id:&request.parent_document_id,base_revision:&request.canonical_base_revision};
  let (target,source_length)=match input.current_input(current,cx)?{Some(source)=>(source.target,source.bytes.original().ok_or_else(||semio_framework_value::ValueError::invariant("picker original source is closing"))?.len() as u64),None=>return Ok(None)};
  if self.picker.is_none(){
   cx.set_stage("layout-original-admit");
   if !semio_plugin::original_media::PickerPagedRead::admit(input,current,&mut self.picker,cx)?{return Ok(None)}
   return Ok(None)
  }
  if matches!(self.upload_phase,UploadPhase::Open|UploadPhase::Page|UploadPhase::Commit){
   use upload_round::{UploadRequest,UploadRound};
   use semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt as R;
   let host=request.original_host.as_ref().expect("validated picker authority");
   let (media_type,width,height)=self.picker_metadata.expect("validated image metadata");
   let expected=match self.upload_phase{
    UploadPhase::Open=>UploadExpected::Open{owner:self.upload_owner},
    UploadPhase::Page=>UploadExpected::Page{owner:self.upload_owner.expect("opened upload"),next_offset:self.upload_offset+self.upload_page_len as u64},
    UploadPhase::Commit=>UploadExpected::Commit{owner:self.upload_owner.expect("opened upload"),length:self.upload_length},
    _=>unreachable!()
   };
   let round=self.upload_round.get_or_insert_with(UploadRound::new);
   let command=if self.upload_poll{UploadRequest::Poll{owner:self.upload_owner.expect("pending upload owner")}}else{match self.upload_phase{
    UploadPhase::Open=>UploadRequest::Open{document:&request.parent_document_id,length:self.upload_length,media_type},
    UploadPhase::Page=>UploadRequest::Page{owner:self.upload_owner.expect("opened upload"),offset:self.upload_offset,bytes:&mut self.upload_page},
    UploadPhase::Commit=>UploadRequest::Commit{owner:self.upload_owner.expect("opened upload")},
    _=>unreachable!()
   }};
   let Some(receipt)=round.advance(host,command,cx)? else{return Ok(None)};
   let Some(receipt)=verified_upload_receipt(expected,receipt) else{return self.fault(cx,"layout upload authority receipt is invalid")};
   self.upload_round=None;
   match receipt{
    R::Pending{owner}=>{self.upload_owner=Some(owner);self.upload_poll=true},
    R::Opened{owner}=>{self.upload_owner=Some(owner);self.upload_poll=false;self.upload_phase=UploadPhase::Read},
    R::Accepted{next_offset,..}=>{self.upload_offset=next_offset;self.upload_poll=false;self.upload_phase=UploadPhase::Read},
    R::Committed{hash,..}=>{self.upload_owner=None;self.upload_poll=false;self.upload_phase=UploadPhase::Done;match B::committed_image(request,target,hash,media_type,width,height){Ok(mutations)=>{self.mutations=Some(mutations);self.decoded=true},Err(detail)=>return self.fault(cx,detail)}},
    _=>return self.fault(cx,"layout upload authority refused the image")
   }
   return Ok(None)
  }
  let reader=self.picker.as_mut().expect("admitted picker reader");
  if self.upload_phase==UploadPhase::Rewind{if reader.rewind(input,current,cx)?{self.upload_phase=UploadPhase::Open}return Ok(None)}
  if self.upload_phase==UploadPhase::Read{
   if self.upload_offset==self.upload_length{self.upload_phase=UploadPhase::Commit;return Ok(None)}
   let maximum=PICKER_SCAN_BYTES.min(cx.retained_grant().maximum_copy_bytes.saturating_sub(64)/2).min(cx.retained_grant().maximum_capacity_bytes);
   if maximum==0{return Ok(None)}
   let demand=semio_framework_value::RetirementDemand{copy_bytes:2*maximum+64,capacity_bytes:maximum,depth:2,..Default::default()};
   if !cx.retained_work_can_enter(demand){return Ok(None)}
   let Some(count)=reader.advance(input,current,&mut self.picker_scratch[..maximum],cx)? else{return Ok(None)};
   if count==0{return self.fault(cx,"layout upload source ended early")}
   let page=self.picker_scratch[..count].to_vec();let capacity=page.capacity();
   cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:count,retained_capacity_bytes:capacity,..Default::default()})?;
   self.upload_page=Some(page);self.upload_page_len=count;self.upload_phase=UploadPhase::Page;return Ok(None)
  }
  cx.set_stage("layout-original-scan");
  if !self.picker_checked{
   let Some(count)=reader.advance(input,current,&mut self.picker_scratch[self.picker_header_len..],cx)? else{return Ok(None)};
   self.picker_header_len+=count;
   if self.picker_jpeg.is_none()&&self.picker_header_len>=2&&self.picker_scratch[..2]==[0xff,0xd8]{
    self.picker_jpeg=Some(jpeg_metadata::JpegMetadata::new());
    self.picker_scratch.copy_within(2..self.picker_header_len,0);self.picker_header_len-=2;
   }
   let metadata=if let Some(jpeg)=self.picker_jpeg.as_mut(){
    let result=jpeg.advance(&self.picker_scratch[..self.picker_header_len]);self.picker_header_len=0;
    match result{jpeg_metadata::Result::More=>PickerMetadata::More,jpeg_metadata::Result::Invalid=>PickerMetadata::Invalid,jpeg_metadata::Result::Image{width,height}=>PickerMetadata::Image{media_type:"image/jpeg",width,height}}
   }else{picker_metadata(&self.picker_scratch[..self.picker_header_len],source_length)};
   match metadata{
    PickerMetadata::Image{media_type,width,height}=>{self.picker_metadata=Some((media_type,width,height));self.picker_checked=true;self.upload_length=source_length;if self.upload_length==0{return self.fault(cx,"layout original image is empty")}self.upload_phase=UploadPhase::Rewind},
    PickerMetadata::Invalid=>return self.fault(cx,"layout original image metadata is invalid"),
    PickerMetadata::More if count==0=>return self.fault(cx,"layout original image metadata is truncated"),
    PickerMetadata::More if self.picker_header_len==PICKER_METADATA_BYTES=>return self.fault(cx,"layout original image metadata exceeds its bound"),
    PickerMetadata::More=>{}
   }
   return Ok(None)
  }
  self.fault(cx,"layout original image metadata state is invalid")
 }
 fn cancel_upload<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->LayoutJobTurn<'a>{
  use upload_round::{UploadRequest,UploadRound};
  use semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt as R;
  if !self.upload_cancelling {
   if let Some(round)=self.upload_round.as_mut(){
    if self.upload_owner.is_none(){self.upload_owner=round.collect_owner(cx)?;if self.upload_owner.is_none()&&round.waiting(){return Ok(None)}}
    if !round.empty(){round.close(cx)?;return Ok(None)}
    self.upload_round=None;
   }
   if self.upload_owner.is_none(){return if self.fault_detail.is_some(){self.fault(cx,"")}else{Ok(semio_framework_job::JobOutcomeBorrow::admit_cancelled(cx)?)}}
   self.upload_cancelling=true;self.upload_poll=false;
  }
  let owner=self.upload_owner.expect("cancel owner");
  let Some(host)=request.original_host.as_ref().filter(|host|host.instance_id()==request.app_instance_id) else{self.upload_owner=None;return if self.fault_detail.is_some(){self.fault(cx,"")}else{Ok(semio_framework_job::JobOutcomeBorrow::admit_cancelled(cx)?)}};
  let round=self.upload_round.get_or_insert_with(UploadRound::new);
  let command=if self.upload_poll{UploadRequest::Poll{owner}}else{UploadRequest::Cancel{owner}};
  let Some(receipt)=round.advance(host,command,cx)? else{return Ok(None)};
  let Some(receipt)=verified_upload_receipt(UploadExpected::Cancel{owner},receipt) else{self.upload_owner=None;self.upload_round=None;return self.fault(cx,"layout upload cancellation receipt is invalid")};
  self.upload_round=None;
  match receipt{R::Pending{..}=>{self.upload_poll=true;Ok(None)},R::Closed{..}=>{self.upload_owner=None;if self.fault_detail.is_some(){self.fault(cx,"")}else{Ok(semio_framework_job::JobOutcomeBorrow::admit_cancelled(cx)?)}},_=>self.fault(cx,"layout upload cancellation failed")}
 }
 /// 🪜️ Reads media and completion directly from the same retained source request.
 fn step_value<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->LayoutJobTurn<'a>{
  if cx.is_cancelled(){return self.cancel_upload(request,cx)}
  if self.fault_detail.is_some(){if self.upload_owner.is_some()||self.upload_round.is_some(){return self.cancel_upload(request,cx)}return self.fault(cx,"")}
  if self.pending_completion_rejection.is_some(){return self.fault(cx,"layout import completion remains rejected")}
  if !self.decoded&&matches!(request.input.as_ref(),Some(ArtifactReservedToolInput::OriginalPicker{..})){return self.step_picker(request,cx)}
  if !self.decoded{cx.set_stage("layout-import-decode");if let Err(detail)=self.decode(request){return self.fault(cx,detail)}cx.consume_fuel(1);}
  if !self.checkpoint_delivered{let outcome=self.checkpoint_publication.advance_from_source(semio_framework_job_publication::JobPublicationKind::Checkpoint{applied_progress:1},&[1],cx)?;if outcome.is_some(){self.checkpoint_delivered=true;}return Ok(outcome)}
  cx.set_stage("layout-import-publish");
  if !self.completed{let completion=&request.completion;if !completion.has_mounted_consumer(){return self.fault(cx,"layout import completion consumer is absent")}
   let mutations=self.mutations.take().unwrap_or_default();
   if let Err(rejected)=completion.complete(Ok(Emit{artifact_mutations:mutations,ui_scope:semio_framework::kernel::UiDirtyScope::Full,..Default::default()}),semio_plugin::EphemeralEmit::default()){let message=rejected.fault.message.clone();self.pending_completion_rejection=Some(rejected);return self.fault(cx,&message)}
   self.completed=true;
  }
  Ok(semio_framework_job::JobOutcomeBorrow::admit_complete(cx,None,None)?)
 }
}
impl<A: ArtifactApp, B: ImportAdapter<A>> ArtifactReservedWork<A> for ImportJob<A,B>{
 fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(request,cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,semio_framework_value::ValueError>{
  match descriptor.kind(){semio_framework_job::JobOutcomeKind::Yield=>descriptor.yielded(),semio_framework_job::JobOutcomeKind::Cancelled=>descriptor.cancelled(),semio_framework_job::JobOutcomeKind::Complete=>descriptor.complete(None,None),semio_framework_job::JobOutcomeKind::CheckpointReady{..}=>self.checkpoint_publication.borrow_outcome(descriptor),semio_framework_job::JobOutcomeKind::Fault=>self.fault_publication.borrow_outcome(descriptor),semio_framework_job::JobOutcomeKind::PreviewReady=>Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout import publishes no preview"))}
 }
 fn begin_close(&mut self){self.closing=true;}
 fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{self.demands(body)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
  self.begin_close();
  if !self.upload_cancelling {
   if let Some(round)=self.upload_round.as_mut(){
    if self.upload_owner.is_none(){self.upload_owner=round.collect_owner(cx)?;if self.upload_owner.is_none()&&round.waiting(){return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}}
    if !round.empty(){round.close(cx)?;return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
    self.upload_round=None;return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})
   }
   if self.upload_owner.is_some(){self.upload_cancelling=true;self.upload_poll=false}
  }
  if let Some(owner)=self.upload_owner{
   use upload_round::{UploadRequest,UploadRound};
   use semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt as R;
   let Some(host)=self.upload_host.as_ref().and_then(|host|host.original()) else{self.upload_owner=None;return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})};
   let round=self.upload_round.get_or_insert_with(UploadRound::new);
   let command=if self.upload_poll{UploadRequest::Poll{owner}}else{UploadRequest::Cancel{owner}};
   match round.advance(host,command,cx){
    Ok(Some(R::Pending{owner:actual})) if actual==owner=>{self.upload_poll=true;self.upload_round=None},
    Ok(Some(R::Closed{owner:actual})) if actual==owner=>{self.upload_owner=None;self.upload_round=None},
    Ok(None)=>{},
    _=>{self.upload_owner=None}
   }
   return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})
  }
  if let Some(round)=self.upload_round.as_mut(){if round.empty(){self.upload_round=None}else{round.close(cx)?}return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
  if let Some(host)=self.upload_host.as_mut(){
   if host.terminal_is_empty(){self.upload_host=None;return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
   let body=cx.retained_grant().maximum_copy_bytes;let demand=host.next_demand(body)?;
   let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|host.step(body,effect))?;
   return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:step.progress()})
  }
  let body=cx.retained_grant().maximum_copy_bytes;
  let demand=self.demands(body)?;
  let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{
   let result=self.close_value(body,effect);
   RetirementPollExit::settle(effect,result)
  })?;
  Ok(if self.terminal_is_empty(){semio_framework_job::InteractiveJobCloseStep::Complete{progress:step.progress()}}else{semio_framework_job::InteractiveJobCloseStep::Pending{progress:step.progress()}})
 }
 fn terminal_is_empty(&self)->bool{self.closing&&self.upload_host.is_none()&&self.upload_round.is_none()&&self.upload_page.is_none()&&self.picker.is_none()&&self.mutations.is_none()&&self.active.is_empty()&&self.pending_completion_rejection.is_none()&&self.fault_detail.is_none()&&self.fault_publication.terminal_is_empty()&&self.checkpoint_publication.terminal_is_empty()}
}
//#endregion 🎞️ReservedImport

#[cfg(test)]
mod picker_tests{
 use super::*;
 #[test]
 fn upload_receipts_require_the_same_owner_and_extent(){
  use semio_framework::kernel::document_original_upload::DocumentOriginalUploadReceipt as R;
  assert!(verified_upload_receipt(UploadExpected::Open{owner:None},R::Opened{owner:1}).is_some());
  assert!(verified_upload_receipt(UploadExpected::Open{owner:Some(1)},R::Opened{owner:2}).is_none());
  assert!(verified_upload_receipt(UploadExpected::Page{owner:1,next_offset:4},R::Accepted{owner:1,next_offset:3}).is_none());
  assert!(verified_upload_receipt(UploadExpected::Commit{owner:1,length:4},R::Committed{owner:1,length:5,hash:[0;32]}).is_none());
  assert!(verified_upload_receipt(UploadExpected::Commit{owner:1,length:4},R::Committed{owner:1,length:4,hash:[7;32]}).is_some());
  assert!(verified_upload_receipt(UploadExpected::Cancel{owner:1},R::Closed{owner:2}).is_none());
 }
 #[test]
 fn jpeg_metadata_skips_app_segments_across_pages(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/jpeg-stream.json")).unwrap();
  let law:serde_json::Value=serde_json::from_str(include_str!("../picker-signatures.json")).unwrap();
  let hex=law["cases"].as_array().unwrap().iter().find(|row|row["name"]=="jpeg").unwrap()["hex"].as_str().unwrap();
  let original:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
  let mut bytes=original[..2].to_vec();
  for segment in fixture["segments"].as_array().unwrap(){
   let length=segment["payloadLength"].as_u64().unwrap() as usize;let prefix=segment["prefixHex"].as_str().unwrap();
   bytes.extend_from_slice(&[0xff,segment["marker"].as_u64().unwrap() as u8]);bytes.extend_from_slice(&((length+2) as u16).to_be_bytes());
   bytes.extend((0..prefix.len()).step_by(2).map(|i|u8::from_str_radix(&prefix[i..i+2],16).unwrap()));
   bytes.resize(bytes.len()+length-prefix.len()/2,segment["fill"].as_u64().unwrap() as u8);
  }
  bytes.extend_from_slice(&original[2..]);
  for malformed in fixture["invalidSegments"].as_array().unwrap(){
   let hex=malformed.as_str().unwrap();let bytes:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
   assert!(matches!(jpeg_metadata::JpegMetadata::new().advance(&bytes),jpeg_metadata::Result::Invalid));
  }
  for chunk in fixture["chunkSizes"].as_array().unwrap(){
   let mut parser=jpeg_metadata::JpegMetadata::new();let mut result=jpeg_metadata::Result::More;
   for page in bytes[2..].chunks(chunk.as_u64().unwrap() as usize){result=parser.advance(page);if !matches!(result,jpeg_metadata::Result::More){break}}
   assert_eq!(result,jpeg_metadata::Result::Image{width:fixture["width"].as_u64().unwrap() as u32,height:fixture["height"].as_u64().unwrap() as u32});
  }
 }
 #[test]
 fn webp_metadata_rejects_a_foreign_source_extent() {
  let law:serde_json::Value=serde_json::from_str(include_str!("../picker-signatures.json")).unwrap();
  let row=law["cases"].as_array().unwrap().iter().find(|row|row["name"]=="webp").unwrap();
  let hex=row["hex"].as_str().unwrap();
  let bytes:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
  assert_eq!(picker_metadata(&bytes,bytes.len() as u64+law["webpLengthDelta"].as_u64().unwrap()),PickerMetadata::Invalid);
 }
 #[test]
 fn picker_image_signatures_match_neutral_fixture(){
  let law:serde_json::Value=serde_json::from_str(include_str!("../picker-signatures.json")).unwrap();
  for row in law["cases"].as_array().unwrap(){
   let hex=row["hex"].as_str().unwrap();let bytes:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
   assert_eq!(supported_picker_image(&bytes[..bytes.len().min(PICKER_PROBE_BYTES)]),row["accepted"].as_bool().unwrap(),"{}",row["name"]);
   if row["accepted"].as_bool().unwrap(){assert_eq!(picker_metadata(&bytes,bytes.len() as u64),PickerMetadata::Image{media_type:match row["media_type"].as_str().unwrap(){"image/png"=>"image/png","image/jpeg"=>"image/jpeg","image/gif"=>"image/gif",_=>"image/webp"},width:row["width"].as_u64().unwrap() as u32,height:row["height"].as_u64().unwrap() as u32});}
   else{assert_eq!(picker_metadata(&bytes,bytes.len() as u64),PickerMetadata::Invalid);}
  }
 }
}
