//! 🪜️ Bounded retained decoding of an original base64 command payload.
use semio_framework_io_base64::{Base64Control,Base64ControlError,Base64DecodeCursor,Base64Input,Base64InputRange};
use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure,StepContext,admit_original_construction_settled,original_construction_settled_quote};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,RetirementPollExit,retained_clone::RetainedCloneClose};
use std::mem::size_of;

/// ⏱️ The most base64 work one step performs, about a millisecond. A step is bounded by this and never by the
/// clock: the decoder ends a run its observer refuses as a failure of the file, not as a pause.
const BASE64_STEP_UNITS:usize=262_144;

#[derive(Default)]
pub struct Base64Ingress{pub construction:OriginalConstructionAdmission,cursor:Option<Base64DecodeCursor<'static>>,cursor_ready:bool,bytes:Option<Vec<u8>>,bytes_ready:bool,decode_output:Option<()>,decode_quote:Option<(OriginalConstructionDemand,u64)>,pending_failure:Option<Base64ControlError>,text:Option<String>,retirement:RetainedCloneClose,pub failure:Option<Base64ControlError>}
impl Base64Ingress{
 pub fn started(&self)->bool{self.cursor_ready}
 /// 📦️ Borrows bytes only after their original construction has settled.
 pub fn output(&self)->Option<&[u8]>{if self.bytes_ready{self.bytes.as_deref()}else{None}}
 /// 🤝️ Lends the settled byte slot to its next funded owner.
 pub fn output_mut(&mut self)->Option<&mut Option<Vec<u8>>>{if self.bytes_ready{Some(&mut self.bytes)}else{None}}
 /// 📥️ Donates an existing byte vector and withholds it until admission settles.
 pub fn begin_bytes(&mut self,source:&mut Vec<u8>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.bytes_ready{return Ok(true)}
  if self.cursor.is_some(){return Err(ValueError::invariant("Original base64 source is already present").into())}
  let copy=size_of::<Vec<u8>>();let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.bytes,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let bytes=std::mem::take(source);RetainedWorkOutcome{result:Ok((bytes,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.bytes_ready=ready;Ok(ready)
 }
 /// ⏳️ Indicates a byte candidate whose admission is still settling.
 pub fn bytes_pending(&self)->bool{self.bytes.is_some()&&!self.bytes_ready}
 /// 🔎️ Borrows the retained original text for ownership inspection.
 pub fn source(&self)->Option<&str>{match self.cursor.as_ref()?.input(){Base64Input::OwnedText(text)=>Some(text),_=>None}}
 pub fn begin(&mut self,text:&mut String,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.begin_at(text, 0, cx)
 }
 pub fn begin_at(&mut self, text: &mut String, start: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
  if self.cursor_ready{return Ok(true)}
  let copy=size_of::<Base64DecodeCursor<'static>>()+size_of::<String>();
  let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.cursor,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
   let end = text.len();
   let cursor = Base64DecodeCursor::new_range(Base64Input::OwnedText(std::mem::take(text)), Base64InputRange { start, end });
   RetainedWorkOutcome{result:Ok((cursor,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}
  })?;
  self.cursor_ready = ready;
  Ok(ready)
 }
 /// ⚙️ Advances with the same output limit for every turn, mapping typed decoder refusals to the caller’s diagnostic.
 pub fn step(&mut self,cx:&mut StepContext<'_>,maximum_output_bytes:usize,refusal:fn(&Base64ControlError)->ValueError)->Result<bool,OriginalTurnFailure>{
  if self.bytes_ready{return Ok(true)}
  if !self.cursor_ready{return Err(ValueError::invariant("Original base64 source is not settled").into())}
  if let Some((demand,work))=self.decode_quote{
   let cancel=cx.borrowed_original_cancel_token()?;
   let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.decode_output,demand,work,|_,_|{
    let cursor=self.cursor.as_mut().unwrap();let mut observe=|_|!cancel.is_cancelled_now();let mut control=Base64Control{maximum_output_bytes,progress:&mut observe};let result=cursor.step(work as usize,&mut control);let receipt=cursor.last_turn_receipt();let progress=RetainedCloneProgress{copied_items:1,copied_bytes:receipt.copied_bytes,retained_capacity_bytes:receipt.allocated_capacity_bytes,..Default::default()};
    if let Err(error)=result{self.pending_failure=Some(error)}
    RetainedWorkOutcome{result:Ok(((),progress)),work:receipt.work_units as u128}
   })?;
   if !ready{return Ok(false)}
   self.decode_quote=None;self.decode_output=None;
   if let Some(error)=self.pending_failure.take(){self.failure=Some(error);return Err(refusal(self.failure.as_ref().unwrap()).into())}
   return Ok(false)
  }
  let cursor=self.cursor.as_ref().ok_or_else(||ValueError::invariant("Original base64 source is absent"))?;
  if cursor.refusal().is_some(){self.failure=cursor.refusal().cloned();return Err(refusal(self.failure.as_ref().unwrap()).into())}
  if cursor.is_complete(){let copy=size_of::<Option<Vec<u8>>>();let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.bytes,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let bytes=self.cursor.as_mut().unwrap().take_output().ok_or_else(||ValueError::invariant("Original decoded bytes are absent"));RetainedWorkOutcome{result:bytes.map(|bytes|(bytes,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.bytes_ready=ready;return Ok(ready)}
  let (_,overhead)=original_construction_settled_quote::<()>(OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:1},1)?;
  let available=usize::try_from(cx.fuel_remaining().saturating_sub(overhead-1)).unwrap_or(usize::MAX).min(BASE64_STEP_UNITS);let selected=cursor.next_work_demand(available);if selected==0{return Ok(false)}
  let copy=size_of::<Base64DecodeCursor<'static>>()+cursor.next_copy_byte_demand(available);let capacity=cursor.next_capacity_byte_demand();self.decode_quote=Some((OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},selected as u64));
  self.step(cx,maximum_output_bytes,refusal)
 }
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.retirement.is_empty(){return self.retirement.demands(body)}
  if self.cursor.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Base64DecodeCursor<'static>>()+size_of::<String>()+size_of::<Option<Vec<u8>>>(),depth:1,..Default::default()})}
  if self.text.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body)}
  if self.bytes.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}
  Ok(Default::default())
 }
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   if self.cursor.is_some(){
    let d=self.close_demands(body)?;
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let parts=self.cursor.take().unwrap().into_parts();self.text=Some(match parts.input{Base64Input::OwnedText(text)=>text,_=>unreachable!()});if parts.output.is_some(){self.bytes=parts.output}
    return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
   }
   macro_rules! retire{($field:ident)=>{if self.$field.is_some(){return Ok(self.retirement.begin_granted(&mut self.$field,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}};}
   retire!(text);retire!(bytes);Ok(RetainedCloneStep::Complete(Default::default()))
  })();
  RetirementPollExit::settle(effect,result)
 }
 pub fn empty(&self)->bool{self.cursor.is_none()&&self.text.is_none()&&self.bytes.is_none()&&self.retirement.is_empty()}
}

