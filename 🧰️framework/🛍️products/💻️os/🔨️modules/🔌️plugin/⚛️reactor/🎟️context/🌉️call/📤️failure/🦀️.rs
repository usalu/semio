//! 📤️ Entry borrows its whole original failure while bounded Pack windows become paid fault pages.
use semio_framework_job::OriginalDomainProjection;
use semio_framework_job::{receive_original_retained_work, OriginalTurnFailure, StepContext, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeView};
use semio_framework_job_payload::{RetainedPayloadBuilder, JobPayloadStream};
use semio_framework_job_fault_publication::OriginalFaultPayloadStep;
use semio_framework_pack_record_encode_cursor::BorrowedProjectedPackCursor;
use semio_framework_value::{RetainedAllocationEffect,ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};

const FAILURE_PUBLICATION_STEPS_PER_TURN:usize=32;

/// 🏛️ The enclosing Entry admission owns this fixed window and metadata before the same cause is lent.
pub(super) struct RetainedOriginalFailurePublication{builder:RetainedPayloadBuilder,cursor:BorrowedProjectedPackCursor,buffer:[u8;64],binding:Option<(usize,semio_framework_job::OriginalSourceBinding)>,length:usize,offset:usize,delivered:bool,closing:bool}
impl RetainedOriginalFailurePublication{
 pub(super) fn new()->Self{Self{builder:RetainedPayloadBuilder::new(JobPayloadStream::Fault),cursor:Default::default(),buffer:[0;64],binding:None,length:0,offset:0,delivered:false,closing:false}}
 fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original Entry failure publication requires its same immutable cause and caller")}
 fn identity(original:&impl OriginalDomainProjection,cx:&StepContext<'_>)->(usize,semio_framework_job::OriginalSourceBinding){(original.projection_identity(),semio_framework_job::OriginalSourceBinding::borrow(cx))}
 fn nested(mut demand:RetirementDemand)->Result<RetirementDemand,ValueError>{demand.depth=demand.depth.checked_add(1).ok_or_else(Self::invalid)?;Ok(demand)}
 fn permits(grant:RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
 pub(super) fn terminal_is_empty(&self)->bool{self.binding.is_none()&&self.builder.terminal_is_empty()&&!self.closing}
 fn fill_publication_window(&self,accumulate:bool)->bool{
  !self.cursor.is_complete()&&(self.length==0||accumulate&&self.offset==0&&self.length<self.buffer.len())
 }
 pub(super) fn advance_demands(&self,original:&impl OriginalDomainProjection,cx:&StepContext<'_>)->Result<RetirementDemand,ValueError>{
  self.advance_demands_for(original,cx,false)
 }
 fn advance_demands_for(&self,original:&impl OriginalDomainProjection,cx:&StepContext<'_>,accumulate:bool)->Result<RetirementDemand,ValueError>{
  if self.closing||self.binding.is_some_and(|bound|bound!=Self::identity(original,cx)){return Err(Self::invalid())}
  if self.delivered{return Ok(Default::default())}if self.binding.is_none(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of_val(&self.binding),depth:1,..Default::default()})}
  if !self.builder.is_initialized(){return Self::nested(self.builder.initialization_demand())}
  let fill=self.fill_publication_window(accumulate);
  if !fill&&self.offset<self.length{return Self::nested(self.builder.append_demand(cx.retained_grant())?)}
  if !fill&&self.length>0{return Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<usize>(),depth:1,..Default::default()})}
  if fill{return Self::nested(RetirementDemand{copy_bytes:self.cursor.next_minimum_copy_bytes().checked_add(std::mem::size_of::<usize>()).ok_or_else(Self::invalid)?,capacity_bytes:self.cursor.next_capacity_byte_demand()?,depth:self.cursor.next_advance_depth_demand()?,..Default::default()})}
  if self.builder.published().is_none(){return Self::nested(RetainedPayloadBuilder::seal_demand())}
  Ok(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:2,..Default::default()})
 }
 /// 🪙️ Every encoding, copy, page, seal and descriptor action consumes the same original context once.
 pub(super) fn advance<'a>(&'a mut self,original:&OriginalTurnFailure,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{self.advance_with_cursor(original,cx,0)}
 /// 📤️ Funds the caller's descriptor slot on the exact fault-admission turn.
 pub(super) fn advance_with_cursor<'a>(&'a mut self,original:&OriginalTurnFailure,cx:&mut StepContext<'_>,cursor:usize)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  self.advance_projection_with_cursor(original,PublicationCause::Turn(original),cx,cursor,1)
 }
 /// 📦️ Progresses several paid publication stages inside the same original caller borrow.
 pub(super) fn advance_batched_with_cursor<'a>(&'a mut self,original:&OriginalTurnFailure,cx:&mut StepContext<'_>,cursor:usize)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  self.advance_projection_with_cursor(original,PublicationCause::Turn(original),cx,cursor,FAILURE_PUBLICATION_STEPS_PER_TURN)
 }
 pub(super) fn advance_input_with_cursor<'a>(&'a mut self,view:&crate::original_input::OriginalActorInputFailureView<'_>,cx:&mut StepContext<'_>,cursor:usize)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  let authority=if let Some(v)=view.outcome_refusal.or(view.settlement_refusal){PublicationCause::Turn(v)}else if let Some(v)=view.outcome.and_then(|v|v.value.as_ref().err()){match v{crate::original_input::OriginalJsonOutputFailure::Refused(error)=>PublicationCause::Value(error),crate::original_input::OriginalJsonOutputFailure::Stored(_)=>PublicationCause::Receiving(view.receiving.ok_or_else(Self::invalid)?.primary())}}else if let Some(v)=view.settlement.and_then(|v|v.value.as_ref().err()){PublicationCause::Value(v)}else{return Err(Self::invalid().into())};self.advance_projection_with_cursor(view,authority,cx,cursor,FAILURE_PUBLICATION_STEPS_PER_TURN)
 }
 fn advance_projection_with_cursor<'a>(&'a mut self,original:&impl OriginalDomainProjection,authority:PublicationCause<'_>,cx:&mut StepContext<'_>,cursor:usize,steps:usize)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  let mut descriptor_ready=false;
  for _ in 0..steps{
   let mut demand=self.advance_demands_for(original,cx,steps>1)?;
   let fill=self.fill_publication_window(steps>1);
   let descriptor=self.cursor.is_complete()&&self.length==0&&self.builder.published().is_some();
   if descriptor{demand.copy_bytes=demand.copy_bytes.checked_add(cursor).ok_or_else(Self::invalid)?;}
   let grant=cx.retained_grant();
   if self.delivered||(if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||!Self::permits(grant,demand){return Ok(None)}
   let items=if self.length>0&&self.offset>=self.length||self.builder.is_initialized()&&(fill||descriptor){2}else{1};
   if grant.maximum_items<items{return Ok(None)}
   cx.consume_fuel(1);
   if descriptor{descriptor_ready=true;break}
   let before=cx.retained_progress();
   self.advance_publication_stage(original,authority,cx,grant,fill)?;
   if steps>1&&(cx.retained_progress()==before||cx.deadline_exceeded()){return Ok(None)}
  }
  if !descriptor_ready{return Ok(None)}
  let actual=self.builder.published().ok_or_else(Self::invalid)?;
  let outcome=if cx.original_retirement_active(){JobOutcomeBorrow::admit_fault_with_cursor_retiring(cx,actual,cursor)?}else{JobOutcomeBorrow::admit_fault_with_cursor(cx,actual,cursor)?};
  if outcome.is_some(){
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()})?;
   self.delivered=true;
  }
  Ok(outcome)
 }
 fn advance_publication_stage(&mut self,original:&impl OriginalDomainProjection,authority:PublicationCause<'_>,cx:&mut StepContext<'_>,grant:RetainedCloneGrant,fill:bool)->Result<(),OriginalTurnFailure>{
  if self.binding.is_none(){cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.binding),..Default::default()})?;self.binding=Some(Self::identity(original,cx));return Ok(())}
  if !self.builder.is_initialized(){let turn=if cx.original_retirement_active(){self.builder.advance_initialization(&authority.borrow(cx)?)}else{self.builder.advance_initialization(cx)};receive_original_retained_work(cx,turn)?;return Ok(())}
  if !fill&&self.offset<self.length{let turn=if cx.original_retirement_active(){self.builder.append_original(&mut authority.borrow(cx)?,&self.buffer[..self.length],&mut self.offset)}else{self.builder.append_original(cx,&self.buffer[..self.length],&mut self.offset)};receive_original_retained_work(cx,turn)?;return Ok(())}
  if !fill&&self.length>0{cx.consume_retained(RetainedCloneProgress{copied_items:2,copied_bytes:2*std::mem::size_of::<usize>(),..Default::default()})?;self.length=0;self.offset=0;return Ok(())}
  if fill{let reserved=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-std::mem::size_of::<usize>(),maximum_depth:grant.maximum_depth-1,..grant};let cursor=&mut self.cursor;let buffer=&mut self.buffer[self.length..];let Some((result,_))=cx.with_original_effect(reserved,|_,effect|cursor.advance_intrinsic(original,1,buffer,effect))?else{return Ok(())};match result{Ok(step)=>{self.length+=step.written_bytes;cx.consume_retained(step.progress)?;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),..Default::default()})?},Err(error)=>{self.length+=error.written_bytes;let _=cx.consume_retained(error.reason.retained_progress());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),..Default::default()})?;return Err(error.reason.into())}}return Ok(())}
  let turn=if cx.original_retirement_active(){self.builder.seal(&authority.borrow(cx)?)}else{self.builder.seal(cx)};
  receive_original_retained_work(cx,turn)?;
  Ok(())
 }
 pub(super) fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{if !self.delivered||self.closing{return Err(Self::invalid())}descriptor.fault(self.builder.published().ok_or_else(Self::invalid)?)}
 pub(super) fn retirement_demands(&self)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()})}if !self.cursor.terminal_is_empty(){return Self::nested(self.cursor.retirement_demands()?)}if !self.builder.terminal_is_empty(){return Self::nested(self.builder.retirement_demands()?)}Ok(RetirementDemand{copy_bytes:std::mem::size_of_val(&self.binding)+2*std::mem::size_of::<usize>()+2*std::mem::size_of::<bool>(),depth:1,..Default::default()})}
 /// ♻️ Symbols and original publication pages finish before Entry may move the whole cause into retirement.
 pub(super) fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;if self.binding.is_some_and(|(_,binding)|!binding.matches(cx)){return Err(Self::invalid().into())}if self.terminal_is_empty(){return Ok(true)}
  cx.with_original_retirement(|cx|{
   if self.closing&&!self.cursor.terminal_is_empty(){let demand=Self::nested(self.cursor.retirement_demands()?)?;semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|{let grant=effect.grant();self.cursor.close(&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant})).map(|step|RetainedCloneStep::Progress(step.progress)).map_err(|error|error.reason)})?;return Ok(false)}
   if self.closing&&!self.builder.terminal_is_empty(){let demand=Self::nested(self.builder.retirement_demands()?)?;semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|{let grant=effect.grant();self.builder.close_step(&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant})).result})?;return Ok(false)}
   let final_step=self.closing&&self.length==0&&self.offset==0&&!self.delivered;let items=if final_step{2}else{1};let bytes=if final_step{std::mem::size_of_val(&self.binding)+std::mem::size_of::<bool>()}else if !self.closing||self.delivered&&self.length==0&&self.offset==0{std::mem::size_of::<bool>()}else{std::mem::size_of::<usize>()};let progress=RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()<items as u64||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.retained_progress().checked_add(progress)?;
   if !self.closing{self.closing=true}else if self.length!=0{self.length=0}else if self.offset!=0{self.offset=0}else if self.delivered{self.delivered=false}else{self.binding=None;self.closing=false}let posted=cx.consume_retained(progress);cx.consume_fuel(items as u64);posted?;Ok(self.terminal_is_empty())
  })
 }
 pub(super) fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}let demand=self.retirement_demands()?;if !Self::permits(grant,demand)||self.closing&&self.cursor.terminal_is_empty()&&self.builder.terminal_is_empty()&&grant.maximum_items<5{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if !self.closing{self.closing=true;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()}))}let child=RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant};
  if !self.cursor.terminal_is_empty(){return self.cursor.close(&mut effect.nested(child)).map(|step|RetainedCloneStep::Progress(step.progress)).map_err(|error|error.reason)}if !self.builder.terminal_is_empty(){return self.builder.close_step(&mut effect.nested(child)).result.map(|step|RetainedCloneStep::Progress(step.progress()))}
  self.binding=None;self.length=0;self.offset=0;self.delivered=false;self.closing=false;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:5,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
}

#[derive(Clone,Copy)]enum PublicationCause<'a>{Turn(&'a OriginalTurnFailure),Receiving(&'a semio_framework_job::OriginalReceivingPrimary),Value(&'a ValueError)}
impl PublicationCause<'_>{fn borrow<'a,'b>(&'a self,cx:&'a mut StepContext<'b>)->Result<OriginalFaultPayloadStep<'a,'b>,ValueError>{match self{Self::Turn(v)=>OriginalFaultPayloadStep::borrow_failure(cx,v),Self::Receiving(v)=>OriginalFaultPayloadStep::borrow_receiving(cx,v),Self::Value(v)=>OriginalFaultPayloadStep::borrow_value(cx,v)}}}
impl Drop for RetainedOriginalFailurePublication{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original Entry failure publication requires funded terminal closure")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
mod fault_batch_tests {
use super::{RetainedOriginalFailurePublication,OriginalTurnFailure,RetainedCloneGrant,RetainedCloneProgress,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView};
use semio_framework_job::OriginalJobFixtureCaller;
use semio_framework_diagnostic::Fault;
use semio_framework_value::FromValue;
fn original_clock()->Option<u64>{Some(1000)}
fn observe<T>(body:impl FnOnce()->T)->(T,(usize,usize)){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(body);(value,(heap.requested_bytes,heap.released_bytes))}
fn delta(before:RetainedCloneProgress,after:RetainedCloneProgress)->RetainedCloneProgress{RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}}

pub(super) fn fault_publication_batches_paid_original_note_projection(){
 let transcript:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/../../../../../../🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🧪️tests/lifecycle-retry.json")).unwrap();
 let hex=transcript["packHex"].as_str().unwrap();
 let expected:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
 assert_eq!(expected.len(),395);
 let decoded:serde_json::Value=semio_os_pack::pack_rt::decode_wire_value(&expected).unwrap().into();
 let original=OriginalTurnFailure::from(Fault::from_value(serde_json::from_value(decoded["primary"]["original"].clone()).unwrap()).unwrap());
 let stock=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:32_000_000,maximum_capacity_bytes:32_000_000,maximum_release_bytes:32_000_000,maximum_depth:64};
 let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:262144,maximum_capacity_bytes:262144,maximum_release_bytes:262144,..stock};
 let run=|batched|{
  let mut caller=OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(795),semio_framework_job::Generation(1),stock,original_clock,100_000_000,10_000_000);
  caller.admit_return_table();
  let mut publication=RetainedOriginalFailurePublication::new();
  let mut descriptor=None;
  let destination=std::mem::size_of::<Option<JobOutcomeDescriptor>>();
  caller.retirement_turn(RetainedCloneGrant{maximum_items:0,..grant},|cx|{
   let before=(cx.retained_progress(),cx.fuel_remaining());
   assert!(publication.advance_batched_with_cursor(&original,cx,destination)?.is_none());
   assert_eq!((cx.retained_progress(),cx.fuel_remaining()),before);
   assert!(publication.terminal_is_empty());
   Ok(())
  }).unwrap();
  caller.retirement_turn(grant,|cx|{
   cx.with_original_work_loan(32,original_clock().unwrap(),|cx|{
    let before=(cx.retained_progress(),cx.fuel_remaining());
    assert!(cx.deadline_exceeded());
    let outcome=if batched{publication.advance_batched_with_cursor(&original,cx,destination)?}else{publication.advance_with_cursor(&original,cx,destination)?};
    assert!(outcome.is_none());
    let paid=delta(before.0,cx.retained_progress());
    assert_eq!((paid.copied_items,paid.retained_capacity_bytes,paid.released_bytes,before.1-cx.fuel_remaining()),(1,0,0,1));
    Ok(())
   })
  }).unwrap();
  let mut turns=1;let mut charged=RetainedCloneProgress::default();
  for _ in 0..4096{
   turns+=1;
   let (result,heap)=observe(||caller.retirement_turn(grant,|cx|{
    let before=cx.retained_progress();
    let outcome=if batched{publication.advance_batched_with_cursor(&original,cx,destination)?}else{publication.advance_with_cursor(&original,cx,destination)?};
    descriptor=outcome.map(JobOutcomeBorrow::into_descriptor);
    Ok(delta(before,cx.retained_progress()))
   }));
   let progress=result.unwrap();
   assert!(progress.fits(grant));assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));
   charged=charged.checked_add(progress).unwrap();
   if descriptor.is_some(){break}
  }
  let mut descriptor=descriptor.expect("same Source published the actual fault");
  let bytes={
   let JobOutcomeView::Fault{detail,..}=publication.borrow_outcome(&descriptor).unwrap()else{panic!("expected the real fault payload")};
   assert_eq!(detail.page_count(),1);
   detail.page(0).unwrap().to_vec()
  };
  caller.retirement_turn(grant,|cx|{
   let step=descriptor.acknowledge(cx.retained_grant()).result?;
   cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(())
  }).unwrap();
  assert!(descriptor.is_acknowledged());
  assert!((0..4096).any(|_|caller.retirement_turn(grant,|cx|publication.close_on_source(cx)).unwrap()));
  caller.retire(stock);
  (bytes,turns,charged)
 };
 let(single,old_turns,old_charge)=run(false);
 let(batched,new_turns,new_charge)=run(true);
 assert_eq!(single,expected);assert_eq!(batched,expected);
 assert_eq!(new_charge.retained_capacity_bytes,old_charge.retained_capacity_bytes);
 assert_eq!(new_charge.released_bytes,old_charge.released_bytes);
 assert!(new_charge.copied_items<old_charge.copied_items&&new_charge.copied_bytes<old_charge.copied_bytes);
 assert!(new_turns*6<old_turns,"expected materially fewer funded calls: {old_turns} -> {new_turns}");
 println!("authentic fault bytes={} paid calls {old_turns} -> {new_turns}",batched.len());
}

#[test]
fn batched_original_failure_publication_matches_the_genuine_note_packet(){fault_publication_batches_paid_original_note_projection()}

}
