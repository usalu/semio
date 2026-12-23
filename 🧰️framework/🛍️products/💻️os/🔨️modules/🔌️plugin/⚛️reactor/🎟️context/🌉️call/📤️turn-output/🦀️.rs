//! 🧹️ The actual typed turn, encoder and borrowed bytes remain until same-Source paid closure.
use semio_framework_kernel::TurnResult;
use semio_framework_job::{OriginalTurnFailure,OriginalSourceBinding,OriginalCallerReturnPlace,StepContext,close_original_retained_step};
use semio_framework_pack_json_source::SourceJsonEncoder;
use semio_framework_kernel_json::KernelTurnJsonSource;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,RetireOwned,ValueError,ValueRefusalKind};
use semio_plugin_abi::actor_input_receipt::retire_step;
use std::mem::ManuallyDrop;
#[path="🌀️turn-result.rs"]
mod inline_turn_result;
use inline_turn_result::Inline;

pub struct OriginalTurnOutput{
 input:Option<semio_framework_actor::RetainedTurnInput>,binding:Option<OriginalSourceBinding>,home_address:usize,source_identity:usize,capture:OriginalCallerReturnPlace,
 value:ManuallyDrop<Option<TurnResult>>,retirement:ManuallyDrop<Option<ControlledRetirement<TurnResult>>>,
 encoder:SourceJsonEncoder,encoded:ManuallyDrop<Option<Vec<u8>>>,encoded_retirement:ManuallyDrop<Option<ControlledRetirement<Vec<u8>>>>,inline:InlineState,inline_allowed:bool,
}
/// 🚦️ Whether the canonical inline encoder wrote, declined or has not yet seen the captured result.
#[derive(Clone,Copy,PartialEq,Eq)]
enum InlineState{Untried,Declined,Written}
impl OriginalTurnOutput{
 pub const fn empty()->Self{Self{input:None,binding:None,home_address:0,source_identity:0,capture:OriginalCallerReturnPlace::empty(),value:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),encoder:SourceJsonEncoder::new(),encoded:ManuallyDrop::new(None),encoded_retirement:ManuallyDrop::new(None),inline:InlineState::Untried,inline_allowed:true}}
 /// 🧪️ Keeps the generic encoder as the only writer, so its paid phases stay measurable.
 #[cfg(test)]
 pub const fn empty_generic()->Self{let mut output=Self::empty();output.inline=InlineState::Declined;output.inline_allowed=false;output}
 pub fn get(&self)->Option<&TurnResult>{self.value.as_ref()}
 pub fn encoded(&self)->Option<&[u8]>{(self.home_address==self.destination()&&(self.inline==InlineState::Written||self.encoder.output_is_ready(&self.encoded))).then(||self.encoded.as_deref()).flatten()}
 pub fn is_empty(&self)->bool{self.input.is_none()&&self.binding.is_none()&&self.home_address==0&&self.source_identity==0&&self.capture.terminal_is_empty()&&self.value.is_none()&&self.retirement.is_none()&&self.encoder.terminal_is_empty()&&self.encoded.is_none()&&self.encoded_retirement.is_none()}
 fn capture_bytes()->usize{size_of::<Option<TurnResult>>()+size_of::<Option<semio_framework_actor::RetainedTurnInput>>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<usize>()+size_of::<usize>()}
 fn destination(&self)->usize{&*self.value as *const Option<TurnResult> as usize}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if self.source_identity!=0&&self.source_identity!=cx.original_source_parent()?.source_identity()?||self.home_address!=0&&self.home_address!=self.destination()||self.binding.is_some_and(|binding|!binding.matches(cx))||self.input.is_some_and(|input|cx.original_source_epoch().is_none_or(|epoch|epoch<input.epoch)){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"resident turn output requires its exact original Source and a current issued epoch").into())}Ok(())
 }
 /// 📥️ Producer work starts only after its actual preborn result and metadata have held return credit.
 pub fn capture_step<E:Into<OriginalTurnFailure>>(&mut self,cx:&mut StepContext<'_>,produce:impl FnOnce(&mut StepContext<'_>)->Result<TurnResult,E>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;
  if self.value.is_some(){if self.capture.terminal_is_empty(){return Ok(true)}self.capture.qualify_sized(cx,self.destination(),Self::capture_bytes())?;return self.capture.settle_return(cx)}
  if self.retirement.is_some()||self.encoded.is_some()||self.encoded_retirement.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"prior turn output is retiring").into())}
  let destination=self.destination();if !self.capture.admit_sized(cx,destination,Self::capture_bytes())?{return Ok(false)}
  let input=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;let binding=OriginalSourceBinding::borrow(cx);let source_identity=cx.original_source_parent()?.source_identity()?;let value=produce(cx).map_err(Into::into)?;
  *self.value=Some(value);self.inline=if self.inline_allowed{InlineState::Untried}else{InlineState::Declined};self.input=Some(input);self.binding=Some(binding);self.home_address=destination;self.source_identity=source_identity;
  self.capture.record_sized_return(destination,Self::capture_bytes()).map_err(OriginalTurnFailure::from)?;Ok(false)
 }
 /// 🔤️ Each synchronous encoder slice borrows the real immutable UI arena and original result.
 pub fn encode_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if !self.capture.terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"turn capture must settle before encoding").into())}
  let value=self.value.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original turn result is absent"))?;
  if self.inline==InlineState::Written{return Ok(self.encoded.is_some())}
  if self.inline==InlineState::Untried&&self.encoded.is_none()&&self.encoder.terminal_is_empty(){
   match inline_turn_result::advance(value,&mut self.encoded,cx)?{Inline::Ready=>{self.inline=InlineState::Written;return Ok(true)}Inline::Pending=>return Ok(false),Inline::Declined=>self.inline=InlineState::Declined}
  }
  let Some(source)=KernelTurnJsonSource::try_borrow(value)?else{return Ok(false)};self.encoder.advance(&source,&mut self.encoded,cx)
 }
 /// 🧶️ Advances paid JSON phases until the encoding completes, makes no progress, or the current Poll has no time or work left, so one crossing carries every phase it can pay for instead of a fixed few.
 pub fn encode_batch_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
  loop {
   if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
   let before = (cx.retained_progress(), cx.fuel_remaining());
   if self.encode_step(cx)? { return Ok(true); }
   if before == (cx.retained_progress(), cx.fuel_remaining()) { return Ok(false); }
  }
 }
 /// 🪜️ Advances individually funded closure transitions within one original Source turn until the output is empty, a transition makes no progress, or the turn has no time or work left.
 pub fn close_batch_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.is_empty(){return Ok(true)}
  loop{
   if cx.retirement_should_yield(){return Ok(false)}
   let before=(cx.retained_progress(),cx.fuel_remaining());
   if self.close_step(cx)?{return Ok(true)}
   if before==(cx.retained_progress(),cx.fuel_remaining()){return Ok(false)}
  }
 }
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;
  if !self.capture.terminal_is_empty(){if self.capture.is_admitted(){self.capture.qualify_sized(cx,self.destination(),Self::capture_bytes())?}self.capture.settle_return(cx)?;return Ok(false)}
  if !self.encoder.terminal_is_empty(){self.encoder.close_step(cx)?;return Ok(false)}
  if self.encoded.is_some(){
   let demand=RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>()+size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()};
   close_original_retained_step(cx,demand,|_|{let value=self.encoded.take().expect("retained encoded turn");*self.encoded_retirement=Some(ControlledRetirement::retain(value));RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}})?;return Ok(false)
  }
  if let Some(owner)=self.encoded_retirement.as_mut(){
   if !owner.terminal_is_empty(){retire_step(owner,cx)?;return Ok(false)}
   let demand=RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()};close_original_retained_step(cx,demand,|_|{self.encoded_retirement.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}})?;return Ok(false)
  }
  if self.value.is_some(){
   if !TurnResult::controlled_retirement_supported(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"turn result has an unsupported original descendant").into())}
   let demand=RetirementDemand{copy_bytes:size_of::<Option<TurnResult>>()+size_of::<Option<ControlledRetirement<TurnResult>>>(),depth:1,..Default::default()};
   close_original_retained_step(cx,demand,|_|{let value=self.value.take().expect("retained turn output");*self.retirement=Some(ControlledRetirement::retain(value));RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}})?;return Ok(false)
  }
  if let Some(owner)=self.retirement.as_mut(){if !owner.terminal_is_empty(){retire_step(owner,cx)?;return Ok(false)}}
  if self.input.is_none()&&self.binding.is_none(){return Ok(self.is_empty())}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<TurnResult>>>()+size_of::<Option<semio_framework_actor::RetainedTurnInput>>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<usize>()+size_of::<usize>(),depth:1,..Default::default()};
  close_original_retained_step(cx,demand,|_|{self.retirement.take();self.input=None;self.binding=None;self.home_address=0;self.source_identity=0;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}})?;Ok(self.is_empty())
 }
}
impl Drop for OriginalTurnOutput{fn drop(&mut self){assert!(std::thread::panicking()||self.is_empty(),"resident turn output reached Drop before original acknowledgement")}}

#[cfg(test)]mod tests{
 use super::*;use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 fn clock()->Option<u64>{Some(100)}
 #[test]
 fn batched_original_turn_encoding_preserves_wire_and_paid_work() {
  let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
  let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
  let grant: semio_framework_value::RetainedCloneGrant = serde_json::from_value(law["grant"].clone()).unwrap();
  let batch = &law["batchedEncoding"];
  let tiny = batch["tinyGrantItems"].as_u64().unwrap() as usize;
  let run = |batched: bool, cancel_at: Option<usize>| {
   let mut caller = OriginalJobFixtureCaller::admit(OperationId(71), Generation(3), grant, clock, 1_000_000, 1_000_000);
   let mut output = OriginalTurnOutput::empty_generic();
   let mut wire = law["result"].clone();
   wire["uiPatches"] = law["batchedRetirement"]["uiPatches"].clone();
   let mut incoming = Some(serde_json::from_value(wire).unwrap());
   let mut epoch = 0;
   let mut capture_ready = false;
   for _ in 0..256 {
    epoch += 1;
    capture_ready = caller.turn(grant, |cx| {
     cx.bind_original_source_epoch(epoch)?;
     output.capture_step(cx, |_| Ok::<_, OriginalTurnFailure>(incoming.take().unwrap()))
    }).unwrap();
    if capture_ready { break }
   }
   assert!(capture_ready && incoming.is_none());
   let expected = serde_json::to_vec(&Ok::<_, ()>(output.get().unwrap())).unwrap();
   assert_eq!(expected.len(), batch["expectedBytes"].as_u64().unwrap() as usize);
   let mut total = RetainedCloneProgress::default();
   let mut work = 0;
   let mut turns = 0;
   let mut ready = false;
   for index in 0..10000 {
    if cancel_at == Some(index) {
     assert!(output.encoded().is_none());
     caller.cancel().cancel_now();
     epoch += 1;
     let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
      cx.bind_original_source_epoch(epoch)?;
      assert!(cx.is_cancelled());
      let before = (cx.retained_progress(), cx.fuel_remaining());
      let result = output.encode_batch_step(cx)?;
      assert_eq!((cx.retained_progress(), cx.fuel_remaining()), before);
      Ok(result)
     }).unwrap());
     assert!(!result && output.encoded().is_none());
     assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
     break;
    }
    let turn_grant = match index {
     0 => semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..grant },
     1 => semio_framework_value::RetainedCloneGrant { maximum_items: tiny, ..grant },
     _ => grant,
    };
    epoch += 1;
    turns += 1;
    let ((done, spent), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(turn_grant, |cx| {
     cx.bind_original_source_epoch(epoch)?;
     let before = cx.fuel_remaining();
     if batched && index == 2 {
      let progress = cx.retained_progress();
      let done = cx.with_original_work_loan(before, clock().unwrap(), |cx| {
       assert!(cx.deadline_exceeded());
       output.encode_batch_step(cx)
      })?;
      assert!(!done);
      assert_eq!((cx.retained_progress(), cx.fuel_remaining()), (progress, before));
     }
     let done = if batched { output.encode_batch_step(cx)? } else { output.encode_step(cx)? };
     Ok((done, before - cx.fuel_remaining()))
    }).unwrap());
    let receipt = caller.receipt();
    assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
    assert!(receipt.copied_items <= turn_grant.maximum_items);
    if index == 0 {
     assert!(!done);
     assert_eq!(receipt, RetainedCloneProgress::default());
     assert_eq!(spent, 0);
    }
    total = total.checked_add(receipt).unwrap();
    work += spent;
    if done { ready = true; break }
   }
   assert_eq!(ready, cancel_at.is_none());
   if ready { assert_eq!(output.encoded().unwrap(), expected); }
   caller.cancel().cancel_now();
   let mut released = 0;
   for _ in 0..10000 {
    epoch += 1;
    let (done, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.turn(grant, |cx| {
     cx.bind_original_source_epoch(epoch)?;
     cx.with_original_retirement(|cx| output.close_batch_step(cx))
    }).unwrap());
    let receipt = caller.receipt();
    assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
    released += heap.released_bytes;
    if done { break }
   }
   assert!(output.is_empty());
   caller.retire(grant);
   (turns, work, total, released)
  };
  let single = run(false, None);
  let batched = run(true, None);
  let factor = batch["minimumTurnReduction"].as_u64().unwrap() as usize;
  assert!(single.0 >= batched.0 * factor, "one-step {:?}, batched {:?}", single, batched);
  assert!(batched.0 <= batch["maximumBatchedTurns"].as_u64().unwrap() as usize, "one crossing must carry every phase it can pay for: {:?}", batched);
  assert!(batched.1 > 0 && batched.1 <= single.1);
  assert_eq!(batched.2.retained_capacity_bytes, single.2.retained_capacity_bytes);
  assert_eq!(batched.2.released_bytes, single.2.released_bytes);
  assert_eq!(batched.3, single.3);
  for cut in batch["cancelAfterTurns"].as_array().unwrap() {
   assert!((cut.as_u64().unwrap() as usize) < batched.0, "a cancel after the batched encoding completed would test nothing: cut {cut}, batched {:?}", batched);
   run(true, Some(cut.as_u64().unwrap() as usize));
  }
 }
 #[test]
 fn batched_original_turn_retirement_releases_the_same_owner_in_fewer_turns(){
  let _arena=semio_ui_contract_values::testkit::UiArenaFixture::new();
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
  let grant:semio_framework_value::RetainedCloneGrant=serde_json::from_value(law["grant"].clone()).unwrap();
  let run=|batched:bool|{
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),grant,clock,1000000,1000000);
   let mut output=OriginalTurnOutput::empty_generic();
   let mut wire=law["result"].clone();
   wire["uiPatches"]=law["batchedRetirement"]["uiPatches"].clone();
   let mut value=Some(serde_json::from_value(wire).unwrap());
   let mut epoch=0;
   for _ in 0..256{
    epoch+=1;
    if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;output.capture_step(cx,|_|Ok::<_,OriginalTurnFailure>(value.take().unwrap()))}).unwrap(){break}
   }
   for _ in 0..100000{
    epoch+=1;
    let(ready,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|{
     cx.bind_original_source_epoch(epoch)?;
     output.encode_step(cx)
    }).unwrap());
    let receipt=caller.receipt();
    assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
    if ready{break}
   }
   let expected=serde_json::to_vec(&Ok::<_,()>(output.get().unwrap())).unwrap();
   assert_eq!(output.encoded().unwrap(),expected);
   let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..grant};
   epoch+=1;
   let result=caller.turn(denied,|cx|{cx.bind_original_source_epoch(epoch)?;cx.with_original_retirement(|cx|output.close_batch_step(cx))}).unwrap();
   assert!(!result);
   assert_eq!(caller.receipt(),Default::default());
   caller.cancel().cancel_now();
   let mut total=RetainedCloneProgress::default();
   let mut phases=0;
   for _ in 0..10000{
    phases+=1;
    epoch+=1;
    let(done,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|{
     cx.bind_original_source_epoch(epoch)?;
     cx.with_original_retirement(|cx|if batched{output.close_batch_step(cx)}else{output.close_step(cx)})
    }).unwrap());
    let receipt=caller.receipt();
    assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
    total=total.checked_add(receipt).unwrap();
    if done{break}
   }
   assert!(output.is_empty());
   caller.retire(grant);
   (phases,total)
  };
  let (single,normal)=run(false);
  let (batched,compressed)=run(true);
  assert!(batched<single&&compressed.released_bytes==normal.released_bytes&&compressed.released_bytes>0);
  assert!(batched<=law["batchedRetirement"]["maximumBatchedTurns"].as_u64().unwrap() as usize,"one crossing must retire every transition it can pay for: {batched}");
 }
 #[test]
 fn captured_typed_turn_and_encoded_capsule_survive_denial_foreign_source_and_cancelled_paid_close(){
  let _arena=semio_ui_contract_values::testkit::UiArenaFixture::new();let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let grant=serde_json::from_value(law["grant"].clone()).unwrap();
  for cut in[0,3,19,100000]{
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),grant,clock,1000000,1000000);let mut output=OriginalTurnOutput::empty_generic();let mut incoming=Some(serde_json::from_value(law["result"].clone()).unwrap());let mut epoch=0;let mut produced=0;
   for _ in 0..10000{epoch+=1;let ready=caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;output.capture_step(cx,|_|{produced+=1;Ok::<_,OriginalTurnFailure>(incoming.take().unwrap())})}).unwrap();if ready{break}}
   assert!(incoming.is_none());assert_eq!(produced,1);epoch+=1;assert!(caller.turn(semio_framework_value::RetainedCloneGrant{maximum_items:0,..grant},|cx|{cx.bind_original_source_epoch(epoch)?;output.capture_step(cx,|_|->Result<TurnResult,OriginalTurnFailure>{panic!("cached capture reran its producer")})}).unwrap());assert_eq!(caller.receipt(),Default::default());let pointer=output.get().unwrap().effects.as_ptr();let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..grant};epoch+=1;
   let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(denied,|cx|{cx.bind_original_source_epoch(epoch)?;output.close_step(cx)}));assert!(!result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(caller.receipt(),Default::default());assert_eq!(output.get().unwrap().effects.as_ptr(),pointer);
   let mut foreign=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),grant,clock,1000000,1000000);let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||foreign.turn(grant,|cx|{cx.bind_original_source_epoch(epoch+1)?;output.close_step(cx)}));assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));foreign.retire(grant);
   let expected=serde_json::to_vec(&Ok::<_,()>(output.get().unwrap())).unwrap();for _ in 0..cut{epoch+=1;let(ready,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;output.encode_step(cx)}).unwrap());let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));if ready{break}}
   if cut==100000{assert_eq!(output.encoded().unwrap(),expected)}caller.cancel().cancel_now();let mut released=0;
   for _ in 0..100000{epoch+=1;let(done,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;cx.with_original_retirement(|cx|output.close_step(cx))}).unwrap());let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));released+=heap.released_bytes;if done{break}}
   assert!(output.is_empty());assert!(released>0);caller.retire(grant);
  }
 }
}
