// Detached child of the real RequestRegistry module, included by the native test harness.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext,OperationId,Generation};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

/// 🔒️ A non-Effect outbox member constructible only by the actor registry owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct ClipboardSealedPacket{instance:u32,operation:OperationId,generation:Generation,req:u64}
/// 🪪️ Holds one real registry receiver and its separately sealed outbox member.
pub(crate) struct ClipboardSealedGate{registry:RequestRegistry,binding:OriginalSourceBinding,receiver:Option<SharedRequestReceiver>,outbound:Option<ClipboardSealedPacket>,req:Option<RequestId>}
impl ClipboardSealedGate{
 /// 🌱️ Captures the actual registry instance and original Source.
 pub(crate) fn new(registry:&RequestRegistry,cx:&StepContext<'_>)->Result<Self,ValueError>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;if cx.is_cancelled(){return Err(ValueError::invariant("clipboard source cancelled"));}
  Ok(Self{registry:registry.clone(),binding:OriginalSourceBinding::borrow(cx),receiver:None,outbound:None,req:None})
 }
 fn validate(&self,cx:&StepContext<'_>)->Result<(),ValueError>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if cx.is_cancelled()||!self.binding.matches(cx){return Err(ValueError::invariant("clipboard source mismatch"));}Ok(())}
 /// 🎟️ Atomically admits a real Source-bound shared receiver and a non-Effect outbox member.
 pub(crate) fn admit(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.receiver.is_some()||self.outbound.is_some()||self.req.is_some(){return Ok(false)}
  let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.admit_inner(effect))? else{return Ok(false)};
  cx.consume_work(work);if let Some(progress)=result?{cx.consume_retained(progress)?;return Ok(true)}Ok(false)
 }
 fn admit_inner(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Ok(mut inner)=self.registry.inner.try_borrow_mut() else{return Ok(None)};
  let Some(raw)=inner.next_id.checked_add(1) else{return Err(ValueError::invariant("clipboard request exhausted"))};
  let bytes=retained::pair_allocation_bytes();
  let copied=size_of::<SlotEntry>()+size_of::<SharedRequestReceiver>()+size_of::<Option<SharedRequestReceiver>>()+size_of::<Option<ClipboardSealedPacket>>()+size_of::<Option<RequestId>>();
  let demand=RetirementDemand{copy_bytes:copied,capacity_bytes:bytes,depth:1,..Default::default()};
  let Some(source)=effect.work_source_turn() else{return Err(ValueError::invariant("clipboard request lacks original Source"))};
  if !inner.allocation_admitted||inner.occupied(Inner::index(raw))||effect.actual().is_some()||!retained_clone_grant_admits(effect.grant(),demand)||!matches!(effect.remaining_work_units(),Ok(n) if n>=1){return Ok(None)}
  if !effect.performed(1)?{return Ok(None)}
  *effect.actual()=Some(0);let(sender,receiver)=retained::pair(Waker::noop().clone(),raw,Some(source.issuer()),true);*effect.actual()=Some(bytes);
  let packet=ClipboardSealedPacket{instance:self.registry.instance,operation:self.binding.operation(),generation:self.binding.generation(),req:raw};
  inner.next_id=raw;inner.insert_admitted(SlotEntry{id:raw,instance:self.registry.instance,value:Slot::Shared{sender,partial:Vec::new(),cancel_partial:None,cancel_effect:None,queue_scan:0,queue_version:0}});
  self.receiver=Some(receiver);self.req=Some(RequestId(raw));self.outbound=Some(packet);
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:bytes,..Default::default()}))
 }
 /// 📤️ The actor runtime receives the original private member only once.
 pub(crate) fn take(&mut self,cx:&mut StepContext<'_>)->Result<Option<ClipboardSealedPacket>,OriginalTurnFailure>{
  self.validate(cx)?;if self.outbound.is_none(){return Ok(None)}let bytes=2*size_of::<Option<ClipboardSealedPacket>>();let grant=cx.retained_grant();
  if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(None)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(self.outbound.take())
 }
}
