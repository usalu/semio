//! 📡️ One retained staged-upload request and its authority receipt.
use std::{mem::size_of,task::Waker};
use semio_framework::{Fault,kernel::document_original_upload::DocumentOriginalUploadReceipt};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,retirement::controlled::ControlledRetirement};
use semio_plugin::host::{RetainedOriginalHost,requests::SharedRequestReceiver};

pub(super) enum UploadRequest<'a>{Open{document:&'a str,length:u64,media_type:&'a str},Poll{owner:u64},Page{owner:u64,offset:u64,bytes:&'a mut Option<Vec<u8>>},Commit{owner:u64},Cancel{owner:u64}}

pub(super) struct UploadRound{receiver:Option<SharedRequestReceiver>,reply:Option<Result<Vec<u8>,Fault>>,retiring:Option<ControlledRetirement<Result<Vec<u8>,Fault>>>,started:bool}
impl UploadRound{
 pub fn new()->Self{Self{receiver:None,reply:None,retiring:None,started:false}}
 pub fn waiting(&self)->bool{self.reply.is_none()&&self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending)}
 pub fn empty(&self)->bool{self.receiver.is_none()&&self.reply.is_none()&&self.retiring.is_none()}
 pub fn cancel_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(r)=self.receiver.as_ref(){return if r.terminal_is_empty(){Ok(fixed(size_of::<Option<SharedRequestReceiver>>()))}else if self.reply.is_none(){Ok(fixed(size_of::<Option<Result<Vec<u8>,Fault>>>()))}else{r.close_demands(body)}}
  if let Some(reply)=self.reply.as_ref(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Result<Vec<u8>,Fault>>>()+size_of::<DocumentOriginalUploadReceipt>(),release_bytes:reply.as_ref().ok().map_or(0,Vec::capacity),depth:1,..Default::default()})}
  Ok(RetirementDemand{copy_bytes:size_of::<Option<SharedRequestReceiver>>(),capacity_bytes:SharedRequestReceiver::admission_capacity_bytes(),depth:1,..Default::default()})
 }
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(r)=self.receiver.as_ref(){return if r.terminal_is_empty(){Ok(fixed(size_of::<Option<SharedRequestReceiver>>()))}else{r.close_demands(body)}}
  if let Some(r)=self.retiring.as_ref(){return if r.terminal_is_empty(){Ok(fixed(size_of::<Option<ControlledRetirement<Result<Vec<u8>,Fault>>>>()))}else{r.next_demand(body)}}
  if self.reply.is_some(){return Ok(fixed(size_of::<Option<Result<Vec<u8>,Fault>>>()+size_of::<Option<ControlledRetirement<Result<Vec<u8>,Fault>>>>()))}
  Ok(Default::default())
 }
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demand(body)?;
  if !cx.retained_work_can_enter(demand)||cx.retirement_should_yield(){return Ok(())}
  if let Some(r)=self.receiver.as_mut(){
   if r.terminal_is_empty(){self.receiver=None;return spend(cx,demand,0,0)}
   semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=r.close_step(effect).map_err(Into::into);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})})?;
  }else if let Some(r)=self.retiring.as_mut(){
   if r.terminal_is_empty(){self.retiring=None;return spend(cx,demand,0,0)}
   semio_framework_job::close_original_effect_step(cx,demand,|effect|r.step(body,effect))?;
  }else if let Some(reply)=self.reply.take(){self.retiring=Some(ControlledRetirement::retain(reply));return spend(cx,demand,0,0)}
  Ok(())
 }
 pub fn collect_owner(&mut self,cx:&mut StepContext<'_>)->Result<Option<u64>,OriginalTurnFailure>{
  if self.reply.is_none(){if let Some(r)=self.receiver.as_mut(){self.reply=r.take_original(cx)?}}
  Ok(match self.reply.as_ref(){Some(Ok(frame))=>match DocumentOriginalUploadReceipt::decode(frame){Some(DocumentOriginalUploadReceipt::Pending{owner}|DocumentOriginalUploadReceipt::Opened{owner}) if owner!=0=>Some(owner),_=>None},_=>None})
 }
 pub fn advance(&mut self,host:&RetainedOriginalHost,request:UploadRequest<'_>,cx:&mut StepContext<'_>)->Result<Option<DocumentOriginalUploadReceipt>,OriginalTurnFailure>{
  let body=cx.retained_grant().maximum_copy_bytes;
  let demand=if let Some(r)=self.receiver.as_ref(){if r.terminal_is_empty(){fixed(size_of::<Option<SharedRequestReceiver>>())}else if self.reply.is_none(){fixed(size_of::<Option<Result<Vec<u8>,Fault>>>())}else{r.close_demands(body)?}}else if let Some(reply)=self.reply.as_ref(){RetirementDemand{copy_bytes:size_of::<Option<Result<Vec<u8>,Fault>>>()+size_of::<DocumentOriginalUploadReceipt>(),release_bytes:reply.as_ref().ok().map_or(0,Vec::capacity),depth:1,..Default::default()}}else{let strings=match &request{UploadRequest::Open{document,media_type,..}=>document.len()+media_type.len(),_=>0};let release=match &request{UploadRequest::Page{bytes,..}=>bytes.as_ref().map_or(0,Vec::capacity),_=>0};RetirementDemand{copy_bytes:size_of::<Option<SharedRequestReceiver>>()+strings,capacity_bytes:SharedRequestReceiver::admission_capacity_bytes()+strings,release_bytes:release,depth:1,..Default::default()}};
  if cx.retirement_should_yield()||!cx.retained_work_can_enter(demand){return Ok(None)}
  if let Some(r)=self.receiver.as_mut(){
   if r.terminal_is_empty(){self.receiver=None;spend(cx,demand,0,0)?}else if self.reply.is_none(){self.reply=r.take_original(cx)?;if self.reply.is_none()&&r.is_disconnected(){return Err(ValueError::invariant("upload receipt disconnected").into())}}else{let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|r.close_step(effect))? else{return Ok(None)};cx.consume_work(work);cx.consume_retained(result?.progress())?;}
   return Ok(None)
  }
  if let Some(reply)=self.reply.as_ref(){let frame=reply.as_ref().map_err(|_|ValueError::invariant("upload host request failed"))?;let answer=DocumentOriginalUploadReceipt::decode(frame).ok_or_else(||ValueError::invariant("upload receipt malformed"))?;let released=frame.capacity();self.reply=None;spend(cx,demand,0,released)?;return Ok(Some(answer))}
  if self.started{return Err(ValueError::invariant("upload round already settled").into())}
  let wake=Waker::noop().clone();
  let receiver=match request{
   UploadRequest::Open{document,length,media_type}=>host.original_upload_open_retained(document.to_owned(),length,media_type.to_owned(),wake),
   UploadRequest::Poll{owner}=>host.original_upload_poll_retained(owner,wake),
   UploadRequest::Page{owner,offset,bytes}=>host.original_upload_page_retained(owner,offset,bytes.take().ok_or_else(||ValueError::invariant("upload page missing"))?,wake),
   UploadRequest::Commit{owner}=>host.original_upload_commit_retained(owner,wake),
   UploadRequest::Cancel{owner}=>host.original_upload_cancel_retained(owner,wake),
  }.map_err(|_|ValueError::invariant("upload host refused request"))?;
  self.receiver=Some(receiver);self.started=true;spend(cx,demand,demand.capacity_bytes,demand.release_bytes)?;Ok(None)
 }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn spend(cx:&mut StepContext<'_>,demand:RetirementDemand,capacity:usize,release:usize)->Result<(),OriginalTurnFailure>{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,released_bytes:release})?;cx.consume_fuel(1);Ok(())}
