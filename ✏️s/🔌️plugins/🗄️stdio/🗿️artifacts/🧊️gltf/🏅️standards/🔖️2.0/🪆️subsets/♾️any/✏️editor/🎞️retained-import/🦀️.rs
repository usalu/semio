//! 📥️ Funded original-command withdrawal and bounded glTF file decoding.
use semio_framework_io_base64::Base64ControlError;
use semio_framework_job::{admit_original_construction_settled,close_original_effect_step,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use semio_plugin::retained_command::base64_ingress::Base64Ingress;
use std::mem::size_of;

const SCAN_UNITS:usize=16_384;
const MARKER:&[u8]=b";base64,";

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"the file is not valid base64")}
fn file_limit()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"the file is too large")}
fn pick_limit()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"the files are too large")}
fn file_refusal(error:&Base64ControlError)->ValueError{match error{Base64ControlError::OutputLimit=>file_limit(),Base64ControlError::Cancelled=>ValueError::literal(ValueRefusalKind::Canceled,"the file import was cancelled"),_=>invalid()}}
fn pick_refusal(error:&Base64ControlError)->ValueError{match error{Base64ControlError::OutputLimit=>pick_limit(),_=>file_refusal(error)}}

/// 🧺️ Owns one original payload until its bytes are admitted to a receiving owner or retired.
pub struct PayloadIntake{
 file_limit:usize,remaining:usize,scan:Option<usize>,offset:Option<usize>,matched:usize,withdrawn:bool,advanced:bool,handed:bool,handoff_raw:Option<bool>,
 construction:OriginalConstructionAdmission,base64:Base64Ingress,raw:Option<Vec<u8>>,handoff_candidate:Option<Vec<u8>>,retirement:RetainedCloneClose,
}
impl PayloadIntake{
 /// 📏️ Sets the per-file and remaining pick byte limits for this one command.
 pub fn new(file_limit:usize,remaining:usize)->Self{Self{file_limit,remaining,scan:None,offset:None,matched:0,withdrawn:false,advanced:false,handed:false,handoff_raw:None,construction:Default::default(),base64:Default::default(),raw:None,handoff_candidate:None,retirement:Default::default()}}
 pub fn withdrawn(&self)->bool{self.withdrawn}
 pub fn ready(&self)->bool{self.withdrawn&&!self.handed&&self.handoff_raw.is_none()&&(self.raw.is_some()||self.base64.output().is_some())}
 pub fn source(&self)->Option<&str>{self.base64.source()}
 pub fn handoff_started(&self)->bool{self.handoff_raw.is_some()}
 /// 📦️ Lends the settled handoff slot to the same retained work owner.
 pub fn output_mut(&mut self)->Option<&mut Option<Vec<u8>>>{if self.handed{Some(&mut self.handoff_candidate)}else{None}}
 /// 📦️ Borrows the same command payload on each turn and moves it only after admission.
 pub fn receive(&mut self,payload:&mut String,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.withdrawn{return Ok(true)}
  if cx.fuel_remaining()==0{return Ok(false)}
  if cx.borrowed_original_cancel_token()?.is_cancelled_now(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"the file import was cancelled").into())}
  if self.scan.is_none()&&!payload.starts_with("data:"){
   if payload.len()>self.file_limit{return Err(file_limit().into())}if payload.len()>self.remaining{return Err(pick_limit().into())}
   let copy=size_of::<String>()+size_of::<Vec<u8>>();
   let done=admit_original_construction_settled(cx,&mut self.construction,&mut self.raw,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let bytes=std::mem::take(payload).into_bytes();RetainedWorkOutcome{result:Ok((bytes,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;
   self.withdrawn=done;return Ok(done)
  }
  if let Some(offset)=self.offset{let done=self.base64.begin_at(payload,offset,cx)?;self.withdrawn=done;return Ok(done)}
  let start=self.scan.unwrap_or(5);let available=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(SCAN_UNITS);let end=start.saturating_add(available).min(payload.len());
  let mut found=None;let mut at=start;
  while at<end{let byte=payload.as_bytes()[at];at+=1;if byte==MARKER[self.matched]{self.matched+=1}else{self.matched=usize::from(byte==MARKER[0])}if self.matched==MARKER.len(){found=Some(at);break}}
  cx.consume_work((at-start) as u128);self.scan=Some(at);
  let Some(offset)=found else{if at==payload.len(){return Err(invalid().into())}return Ok(false)};
  if payload.len()-offset>self.file_limit.div_ceil(3).saturating_mul(4){return Err(file_limit().into())}
  self.offset=Some(offset);let done=self.base64.begin_at(payload,offset,cx)?;self.withdrawn=done;Ok(done)
 }
 /// 📏️ Tightens the aggregate budget before the first decode or raw handoff.
 pub fn tighten_remaining(&mut self,remaining:usize)->Result<(),ValueError>{if self.advanced||self.handoff_raw.is_some(){return Err(ValueError::invariant("glTF payload budget is already in use"))}if self.raw.as_ref().is_some_and(|bytes|bytes.len()>remaining){return Err(pick_limit())}self.remaining=self.remaining.min(remaining);Ok(())}
 /// ⚙️ Decodes with the original cancellation token and the tighter of the two limits.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.ready(){return Ok(true)}if !self.withdrawn||self.handed{return Err(ValueError::invariant("glTF payload is not available").into())}
  self.advanced=true;let refusal=if self.file_limit<=self.remaining{file_refusal}else{pick_refusal};self.base64.step(cx,self.file_limit.min(self.remaining),refusal)
 }
 /// 🤝️ Moves the completed vector into an empty, already admitted receiving slot.
 pub fn handoff(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.handed{return Ok(true)}if self.handoff_raw.is_none(){if !self.ready(){return Ok(false)}self.handoff_raw=Some(self.raw.is_some())}
  let source=if self.handoff_raw.unwrap(){&mut self.raw}else{self.base64.output_mut().ok_or_else(||ValueError::invariant("glTF base64 output is not settled"))?};let copy=size_of::<Option<Vec<u8>>>();
  let done=admit_original_construction_settled(cx,&mut self.construction,&mut self.handoff_candidate,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let bytes=source.take().ok_or_else(||ValueError::invariant("glTF payload vanished"));RetainedWorkOutcome{result:bytes.map(|bytes|(bytes,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;
  self.handed=done;Ok(done)
 }
 /// 📏️ Quotes the next admission or original owner retirement step.
 pub fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
  if !self.construction.terminal_is_empty(){return Ok(self.construction.close_demand())}if !self.base64.construction.terminal_is_empty(){return Ok(self.base64.construction.close_demand())}if !self.base64.empty(){return self.base64.close_demands(body)}if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.raw.is_some()||self.handoff_candidate.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}Ok(Default::default())
 }
 /// ♻️ Pays construction and incremental retirement before relinquishing this owner.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.construction.terminal_is_empty(){self.construction.close_step(cx)?;return Ok(false)}
  if !self.base64.construction.terminal_is_empty(){self.base64.construction.close_step(cx)?;return Ok(false)}
  if !self.base64.empty(){let demand=self.base64.close_demands(cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,demand,|effect|self.base64.close_step(effect.grant().maximum_copy_bytes,effect))?;return Ok(false)}
  if self.raw.is_some()||self.handoff_candidate.is_some()||!self.retirement.is_empty(){let body=cx.retained_grant().maximum_copy_bytes;let demand=if self.retirement.is_empty(){self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)?}else{self.retirement.demands(body)?};close_original_effect_step(cx,demand,|effect|{if !self.retirement.is_empty(){return self.retirement.step_granted(effect.grant().maximum_copy_bytes,effect)}let source=if self.raw.is_some(){&mut self.raw}else{&mut self.handoff_candidate};let turn=self.retirement.begin_granted(source,effect);semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})})?;return Ok(false)}
  Ok(true)
 }
 pub fn empty(&self)->bool{self.construction.terminal_is_empty()&&self.base64.construction.terminal_is_empty()&&self.base64.empty()&&self.raw.is_none()&&self.handoff_candidate.is_none()&&self.retirement.is_empty()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[path="🗃️pending/🦀️.rs"]
pub mod pending;

#[path="🧾️arguments/🦀️.rs"]
pub mod arguments;

#[path="🪜️file-stage/🦀️.rs"]
pub mod file_stage;

#[path="📥️command-input/🦀️.rs"]
pub mod command_input;

#[path="🪪️metadata/🦀️.rs"]
pub mod metadata;

#[path="🧵️file-transaction/🦀️.rs"]
pub mod file_transaction;

#[path="🕹️pick-control/🦀️.rs"]
pub mod pick_control;

#[path="👷️file-work/🦀️.rs"]
pub mod file_work;
#[path = "archive-assembly.rs"]
mod archive_assembly;
#[path = "archive-resources.rs"]
mod archive_resources;


#[path="♻️retirement/🦀️.rs"]
mod retirement;

#[path="🪨️stable-source/🦀️.rs"]
pub mod stable_source;

#[path="🧭️descriptor/🦀️.rs"]
pub mod descriptor;

#[path="🪟️wire-source/🦀️.rs"]
pub mod wire_source;

#[cfg(test)]
#[path = "🧾️wire-receive/🦀️.rs"]
mod wire_receive;

#[cfg(test)]
#[path = "🪚️bin-window/🦀️.rs"]
mod bin_window;

#[cfg(test)]
#[path = "🧺️direct-resources/🦀️.rs"]
mod direct_resources;

#[cfg(test)]
#[path = "📚️buffer-rows/🦀️.rs"]
mod buffer_rows;

#[cfg(test)]
#[path = "📸️snapshot-candidate/🦀️.rs"]
mod snapshot_candidate;

#[cfg(test)]
#[path = "placement.rs"]
mod placement;

#[cfg(test)]
#[path = "view-copy.rs"]
mod view_copy;

#[cfg(test)]
#[path = "view-admission.rs"]
mod view_admission;

#[cfg(test)]
#[path = "append-reference.rs"]
mod append_reference;

#[cfg(test)]
#[path = "append-destination.rs"]
mod append_destination;

#[cfg(test)]
#[path = "snapshot-complete.rs"]
mod snapshot_complete;

#[cfg(test)]
#[path = "📡️buffer-uri/🦀️.rs"]
mod buffer_uri;

#[cfg(test)]
#[path = "📤️snapshot-publication/🦀️.rs"]
mod snapshot_publication;

#[cfg(test)]
#[path="📥️natural/🦀️.rs"]
mod natural;

#[cfg(test)]
#[path = "image-admission.rs"]
mod image_admission;

#[cfg(test)]
#[path = "image-target.rs"]
mod image_target;

#[cfg(test)]
#[path = "image-compatibility.rs"]
mod image_compatibility;

#[cfg(test)]
#[path = "image-placement.rs"]
mod image_placement;

#[cfg(test)]
#[path = "image-bytes.rs"]
mod image_bytes;

#[cfg(test)]
#[path = "image-transfer.rs"]
mod image_transfer;

#[cfg(test)]
#[path = "image-replacement-plan.rs"]
mod image_replacement_plan;

#[cfg(test)]
#[path = "image-replacement-input.rs"]
mod image_replacement_input;

#[cfg(test)]
#[path = "image-name.rs"]
mod image_name;

#[cfg(test)]
#[path = "image-text.rs"]
mod image_text;

#[cfg(test)]
#[path = "image-payloads.rs"]
mod image_payloads;

#[cfg(test)]
#[path = "image-edit-input.rs"]
mod image_edit_input;

#[cfg(test)]
#[path = "archive-opaque-tests.rs"]
mod archive_opaque_tests;
