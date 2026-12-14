//! 📚️ Original-funded page output for the borrowed JSON sink.
use super::{JsonBorrowedSinkCursor,JsonWriteSource};
use semio_framework_value::{NativeEncodeControl,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

type Bytes=PagedBytes<{usize::MAX}>;
const SCRATCH:usize=64;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn progress(p:RetainedCloneProgress)->RetainedCloneStep{RetainedCloneStep::Progress(p)}
fn continuing(poll:OriginalRetirementPoll)->OriginalRetirementPoll{match poll{RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|progress(step.progress())),work:turn.work}),pending=>pending}}

/// 🔒️ Holds the exact cursor frontier, private output and any unappended paid sink prefix.
pub struct JsonBorrowedPagedOutput{
 cursor:JsonBorrowedSinkCursor,output:ManuallyDrop<Option<Bytes>>,close:RetainedCloneClose,
 scratch:[u8;SCRATCH],at:usize,len:usize,maximum:usize,closing:bool,failed:bool,taken:bool,
}
impl JsonBorrowedPagedOutput{
 /// 🌱️ Starts with no output-page or traversal-frontier allocation.
 pub fn new(maximum_depth:usize,maximum:usize)->Result<Self,ValueError>{
  if maximum==0{return Err(invalid("paged-json.empty-limit"))}
  Ok(Self{cursor:JsonBorrowedSinkCursor::empty(maximum_depth)?,output:ManuallyDrop::new(Some(Bytes::default())),close:RetainedCloneClose::default(),scratch:[0;SCRATCH],at:0,len:0,maximum,closing:false,failed:false,taken:false})
 }
 pub fn output_ready(&self)->bool{!self.closing&&!self.failed&&!self.taken&&self.at==self.len&&self.cursor.is_complete()}
 pub fn written_bytes(&self)->usize{self.output.as_ref().map_or(0,Bytes::len)}
 /// 👁️ Lends only a complete private output while this owner retains it.
 pub fn completed(&self)->Option<&Bytes>{if self.output_ready(){self.output.as_ref()}else{None}}
 fn action_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !(1..=32768).contains(&body){return Err(invalid("paged-json.invalid-body"))}
  if self.closing||self.failed||self.taken||self.output_ready(){return Err(invalid("paged-json.inactive"))}
  let output=self.output.as_ref().ok_or_else(||invalid("paged-json.output-missing"))?;
  if self.at<self.len{
   if !output.retained_bytes().has_reserved_slot(){return output.byte_backing_demand()}
   let (_,mut demand,_)=output.retained_bytes().reserved_byte_span_quote(1).map_err(ValueError::from)?;
   demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<usize>()).ok_or_else(||invalid("paged-json.copy-overflow"))?;return Ok(demand)
  }
  if self.cursor.pending_bytes()>0&&self.cursor.written_bytes()>=self.maximum{return Err(invalid("paged-json.output-limit"))}
  let output_bytes=SCRATCH.min(body).min(self.maximum.saturating_sub(self.cursor.written_bytes()));
  let mut demand=self.cursor.next_demands(output_bytes,body)?;
  demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<usize>()).ok_or_else(||invalid("paged-json.copy-overflow"))?;Ok(demand)
 }
 /// 📏️ Quotes the next action and reserves failing-state copy credit. Cursor and span actions need three items.
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{let mut demand=self.action_demand(body)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(||invalid("paged-json.copy-overflow"))?;Ok(demand)}
 /// ▶️ Borrows the caller-held unchanged source for one paid cursor, backing or span action.
 /// The caller must retain the exact immutable source across all calls and until completion or cancellation.
 pub fn advance<S:JsonWriteSource+?Sized>(&mut self,source:&S,body:usize,effect:&mut RetainedAllocationEffect<'_>,control:&mut NativeEncodeControl<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();let bytes=size_of::<bool>();
  if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||effect.remaining_work_units()?<2{return Ok(progress(Default::default()))}
  let work=effect.remaining_work_units()?.saturating_sub(1);let mut child=effect.nested_within(RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant},work);
  let result=self.advance_inner(source,body,&mut child,control);
  drop(child);match result{Ok(step)=>Ok(step),Err(error)=>{if !effect.performed(1)?{return Err(error)}self.failed=true;let p=error.retained_progress().checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Err(error.with_retained_progress(p))}}
 }
 fn advance_inner<S:JsonWriteSource+?Sized>(&mut self,source:&S,body:usize,effect:&mut RetainedAllocationEffect<'_>,control:&mut NativeEncodeControl<'_>)->Result<RetainedCloneStep,ValueError>{
  let demand=self.action_demand(body)?;let grant=effect.grant();
  if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand){return Ok(progress(Default::default()))}
  if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(progress(Default::default()))}
  control.checkpoint()?;
  if self.at<self.len{
   let output=self.output.as_mut().unwrap();
   if !output.retained_bytes().has_reserved_slot(){let turn=output.retained_bytes_mut().reserve_one_funded(effect);return turn.result.map(|value|match value{semio_framework_value_persistent::list::PagedListReservationOutcome::Denied=>progress(Default::default()),semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(p)=>progress(p)}).map_err(|failure|match failure{semio_framework_value_persistent::list::PagedListReservationFailure::Work(error)=>error,semio_framework_value_persistent::list::PagedListReservationFailure::Allocation{error,copied_bytes}=>ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0||error.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()})})}
   if grant.maximum_items<2{return Ok(progress(Default::default()))}
   if effect.remaining_work_units()?<1{return Ok(progress(Default::default()))}
   if !effect.performed(1)?{return Ok(progress(Default::default()))}
   let limit=self.len.min(self.at.saturating_add(body));let mut child=effect.nested(RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<usize>(),..grant});
   let turn=output.retained_bytes_mut().append_reserved_byte_span_effect(&self.scratch[self.at..limit],&mut child);
   return match turn.result?{None=>Ok(progress(Default::default())),Some((written,mut p))=>{self.at+=written;p.copied_items+=1;p.copied_bytes+=size_of::<usize>();Ok(progress(p))}};
  }
  if grant.maximum_items<2||effect.remaining_work_units()?<1{return Ok(progress(Default::default()))}
  let output_bytes=SCRATCH.min(body).min(self.maximum.saturating_sub(self.cursor.written_bytes()));
  let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-2*size_of::<usize>(),..grant};
  let actual=self.cursor.next_demands(output_bytes,child.maximum_copy_bytes)?;
  if child.maximum_items==0||!retained_clone_grant_admits(child,actual)||(self.cursor.pending_bytes()>0&&output_bytes==0){return Ok(progress(Default::default()))}
  if !effect.performed(1)?{return Ok(progress(Default::default()))}
  let turn=self.cursor.step(source,&mut self.scratch[..output_bytes],child,1,control);
  if turn.work!=1{let p=match &turn.result{Ok(step)=>step.progress,Err(error)=>error.retained_progress()};if p.retained_capacity_bytes>0{*effect.actual()=Some(p.retained_capacity_bytes)}return Err(invalid("paged-json.cursor-work-mismatch").with_retained_progress(p))}
  let step=match turn.result{Ok(step)=>step,Err(error)=>{let p=error.retained_progress();if p.retained_capacity_bytes>0{*effect.actual()=Some(p.retained_capacity_bytes)}return Err(error)}};let mut p=step.progress;
  if step.written_bytes>0{self.at=0;self.len=step.written_bytes;p.copied_items+=1;p.copied_bytes+=2*size_of::<usize>()}
  if p.retained_capacity_bytes>0{*effect.actual()=Some(p.retained_capacity_bytes)}
  Ok(if self.output_ready(){RetainedCloneStep::Complete(p)}else{progress(p)})
 }
 /// 📤️ Moves the completed backing only after an admitted source operation.
 pub fn take_output(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Bytes,RetainedCloneProgress)>,ValueError>{
  if !self.output_ready(){return Err(invalid("paged-json.output-unavailable"))}
  let bytes=size_of::<Option<Bytes>>()+size_of::<bool>();let grant=effect.grant();
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?<1{return Ok(None)}
  if !effect.performed(1)?{return Ok(None)}self.taken=true;
  Ok(Some((self.output.take().unwrap(),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
 }
 pub fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.closing{return Ok(Some(Default::default()))}let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<size_of::<bool>()||grant.maximum_depth==0||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}self.closing=true;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()}))}
 /// 🚪️ Reports whether the paid close intent has been committed.
 pub fn close_requested(&self)->bool{self.closing}
 pub fn terminal_is_empty(&self)->bool{self.cursor.terminal_is_empty()&&self.output.is_none()&&self.close.is_empty()}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.cursor.terminal_is_empty(){return self.cursor.close_demands(body)}
  self.close.next_owner_demands::<Bytes>(self.output.is_some(),&None,body)
 }
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("paged-json.close-intent-required").into()),work:0})}
  if !self.cursor.terminal_is_empty(){return continuing(self.cursor.close_step(effect))}
  if !self.close.is_empty(){return self.close.step_granted(body,effect)}
  let turn=self.close.begin_granted(&mut self.output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})
 }
}
impl Drop for JsonBorrowedPagedOutput{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"paged JSON original roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.output)}}}}

