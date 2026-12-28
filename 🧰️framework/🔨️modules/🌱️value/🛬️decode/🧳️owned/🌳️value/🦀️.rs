//! 🌳️ Native receiving projects genuine heterogeneous children without constructing an intermediate wire owner.
use crate::OriginalReceivingPrimary;
use crate::RetainedWorkOutcome;
use crate::{DslValue,Number,NativeDecodeControl,RetirementDemand,ValueError,ValueRefusalKind,retirement::RetireOwned,retained_clone::{RetainedCloneBinding,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,RetainedFieldCursor,RetainedCloneCursor,retained_clone_grant_admits}};
use super::{NativeReceive,NativeReceiver,NativeReceiveTryMap,NativeTryMappedReceiver};
use crate::retirement::NativeOctets;
pub use semio_framework_value_native_receiving_contract::{native_work_limit,work_sum,selected_native_work};
use crate::native_decoding::NativeReceivingEffect;
use crate::OriginalRetirementFailure;
use std::mem::{ManuallyDrop,size_of};
pub use semio_framework_value_native_schema_engine::source::{NativeTreeKind,NativeValueSource,NativeScalarQuery,NativeSourceScalar,NativeScalarQueryProducer,NativeScalarQueryOperation,invalid,fixed,receipt,nested,child_grant,add_receipt,NativeScalarQueryFrame};
use semio_framework_value_native_receiver_protocol::{NativeAdvanceSelection,NativeSlotOperation,NativeSlotProducer,OriginalEffectReply,OriginalEffectReplyComplete};
#[cfg(feature="testkit")]
thread_local!{static SLOT_QUOTES:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
/// 🧮️ Takes how many resident-child quotes the receive slots of this thread computed since the last take.
#[cfg(feature="testkit")]
pub fn take_slot_quotes()->u64{SLOT_QUOTES.replace(0)}
/// 🏭️ Selects an original receiver that publishes the field's exact owned type.
/// Seed and template methods obey the same allocation-free, callback-free, non-unwinding contract as NativeReceive.
pub trait NativeReceiveFactory<I:NativeValueSource+?Sized,T:RetireOwned>{
 type Receiver:NativeReceiver<I,T>;
 fn receiver()->Self::Receiver;
 fn record_subset_receiver()->Option<Self::Receiver>{None}
 fn receiver_template(_subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<Self::Receiver>>{None}
}
/// ➡️ Uses the receiver authored by the field type itself.
pub struct DirectNativeReceive;
impl<I:NativeValueSource+?Sized,T:NativeReceive<I>> NativeReceiveFactory<I,T> for DirectNativeReceive{
 type Receiver=T::Receiver;
 fn receiver()->Self::Receiver{T::receiver()}
 fn record_subset_receiver()->Option<Self::Receiver>{T::record_subset_receiver()}
 fn receiver_template(subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<Self::Receiver>>{T::receiver_template(subset)}
}
fn native_slot_seed<I:NativeValueSource+?Sized,T:RetireOwned,A:NativeReceiveFactory<I,T>>(subset:bool)->Result<A::Receiver,ValueError>{if subset{A::record_subset_receiver().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native owner has no original record subset receiving port"))}else{Ok(A::receiver())}}
pub struct NativeReceiveSlot<I:NativeValueSource+?Sized,T:RetireOwned,F:semio_framework_value_native_receiver_protocol::SlotFrame=semio_framework_value_native_receiver_protocol::OwnedFrame,A:NativeReceiveFactory<I,T>=DirectNativeReceive>{binding:Option<RetainedCloneBinding>,receiver:semio_framework_value_native_storage::NativeOwnedStorage<A::Receiver>,retired_header:Option<Box<A::Receiver>>,backing:semio_framework_value_native_receiver_protocol::NativeReceiverBackingCloseState,output:ManuallyDrop<Option<T>>,retirement:RetainedCloneClose,action:F,authority:ManuallyDrop<Option<crate::native_decoding::OriginalEffectAuthority<NativeSlotProducer<I,T,A::Receiver>>>>,closing:bool,subset:bool,checkpoint_unresolved:bool}
unsafe impl<I:NativeValueSource+?Sized,T:RetireOwned,F:semio_framework_value_native_receiver_protocol::SlotFrame,A:NativeReceiveFactory<I,T>> Send for NativeReceiveSlot<I,T,F,A>{}
impl<I:NativeValueSource+?Sized,T:RetireOwned,F:semio_framework_value_native_receiver_protocol::SlotFrame,A:NativeReceiveFactory<I,T>> Default for NativeReceiveSlot<I,T,F,A>{fn default()->Self{Self{binding:None,receiver:semio_framework_value_native_storage::NativeOwnedStorage::empty(),retired_header:None,backing:semio_framework_value_native_receiver_protocol::NativeReceiverBackingCloseState::vacant(),output:ManuallyDrop::new(None),retirement:Default::default(),action:Default::default(),authority:ManuallyDrop::new(Some(crate::native_decoding::OriginalEffectAuthority::new(NativeSlotProducer::new()))),closing:false,subset:false,checkpoint_unresolved:false}}}
impl<I:NativeValueSource+?Sized,T:RetireOwned,F:semio_framework_value_native_receiver_protocol::SlotFrame,A:NativeReceiveFactory<I,T>> NativeReceiveSlot<I,T,F,A>{
 pub fn original_record_subset()->Self{let mut slot=Self::default();slot.subset=true;slot}
 pub fn advance_pending(&self)->bool{self.checkpoint_unresolved||self.action.frame_pending()||self.receiver.get().is_some_and(|receiver|receiver.advance_pending())}
 /// 🛟️ Recovers only this slot's already-pending original action or its pending nested receiver.
 pub fn recover_pending_advance(&mut self,input:RetainedCloneRef<'_,I>,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>{
  use crate::RetainedWorkPoll::Complete;
  let result=(||->Result<crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>,ValueError>{
   if self.checkpoint_unresolved{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native slot checkpoint needs its original recovery"))}
   if !self.action.frame_pending(){return match self.receiver.get_mut(){Some(receiver) if receiver.advance_pending()=>Ok(receiver.recover_pending_advance(input,control)),_=>Err(invalid())}}
   let witness=control.source_witness()?;let tag=self.action.tag;let subset=self.subset;let authority=self.authority.as_mut().ok_or_else(invalid)?;
   Ok(match tag{
    1=>self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Capture(input).with_witness(witness),effect,action)),
    2=>self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Bind(input,&mut self.binding).with_witness(witness),effect,action)),
    3=>self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Reserve(input,&mut self.receiver).with_witness(witness),effect,action)),
    4=>self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Seed(input,&mut self.receiver,subset,native_slot_seed::<I,T,A>,None).with_witness(witness),effect,action)),
    5=>{let receiver=self.receiver.get_mut().ok_or_else(invalid)?;self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Publish(input,receiver,&mut self.output).with_witness(witness),effect,action))},
    6=>{let(body,_)=self.action.request.ok_or_else(invalid)?;let receiver=self.receiver.get_mut().ok_or_else(invalid)?;self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Advance(input,receiver,body).with_witness(witness),effect,action))},
    _=>return Err(invalid()),
   })
  })();result.unwrap_or_else(|error|Complete(RetainedWorkOutcome{result:Err(error.into()),work:0}))
 }
 /// 🪙️ Quotes the one-step release of the idle authority that only remembers its captured source coordinates.
 pub fn authority_release_demand()->RetirementDemand{fixed(std::mem::size_of::<Option<crate::native_decoding::OriginalEffectAuthority<NativeSlotProducer<I,T,A::Receiver>>>>())}
 pub fn ready(&self)->bool{!self.closing&&self.output.is_some()}
 pub fn demands(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{if (self.closing||self.output.is_some())&&!self.advance_pending()&&!self.receiver.get().is_some_and(|receiver|receiver.requires_original_birth()){return Err(invalid())}let bound=F::BORROWED||input.check_binding(&self.binding)?;let captured=self.authority.as_ref().ok_or_else(invalid)?.inspect(|producer|producer.identity());if captured.is_some_and(|identity|identity!=input.reference_identity()){return Err(ValueError::invariant("original native slot source changed"))}if let Some(d)=self.action.demand{return Ok(d)}if captured.is_none(){return Ok(fixed(std::mem::size_of::<Option<(u64,usize,usize,usize)>>()))}if !bound{return Ok(fixed(input.binding_copy_bytes()))}if !self.receiver.reserved(){return Ok(semio_framework_value_native_storage::NativeOwnedStorage::<A::Receiver>::reserve_demand())}if !self.receiver.initialized(){return match A::receiver_template(self.subset){Some(template)=>self.receiver.template_seed_demand(template),None=>Ok(semio_framework_value_native_storage::NativeOwnedStorage::<A::Receiver>::seed_demand())}}let receiver=self.receiver.get().ok_or_else(||ValueError::invariant("get target absent"))?;if receiver.output_ready(){nested(receiver.take_demand()?,0)}else{
  #[cfg(feature="testkit")]
  SLOT_QUOTES.set(SLOT_QUOTES.get()+1);
  nested(receiver.demands(input,body,maximum_work_units)?,0)}}
 /// 🛤️ Reports that the next action only passes through this born slot to a child slot below it, under unchanged source custody, with nothing pending and with the depth every passed level takes.
 fn forwards(&self,input:RetainedCloneRef<'_,I>,depth:usize)->bool{
  !self.closing&&self.output.is_none()&&self.action.tag==0&&self.action.demand.is_none()&&!self.advance_pending()
  &&(F::BORROWED||self.binding.is_some()&&input.check_binding(&self.binding).is_ok_and(|bound|bound))
  &&self.authority.as_ref().is_some_and(|authority|authority.inspect(|producer|producer.identity())==Some(input.reference_identity()))
  &&self.receiver.get().is_some_and(|receiver|!receiver.output_ready()&&receiver.forwards_child(input).is_some_and(|levels|depth>levels))
 }
 /// 🧷️ Continues recorded custody without any cancellation point, so a cancelled receiver never holds a half-settled original action.
 pub fn advance(&mut self,input:RetainedCloneRef<'_,I>,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>{if self.advance_pending(){control.settle_original(|control|self.advance_turn(input,control,witness,body,maximum_work_units,g))}else{self.advance_turn(input,control,witness,body,maximum_work_units,g)}}
 fn advance_turn(&mut self,input:RetainedCloneRef<'_,I>,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>{
  if self.checkpoint_unresolved{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native receiver checkpoint requires its original recorded recovery").into()),work:0})}
  match control.original_work_source_turn(){Ok(Some(turn)) if witness.matches(turn)=>{},Ok(_)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("native receiver witness changed original Work Source").into()),work:0}),Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  if self.closing&&!self.advance_pending()&&!control.failure_storage_birth_pending(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::InvalidValue,"closed native slot has no original action to recover").into()),work:0})}
  if maximum_work_units>0&&self.action.request.is_none()&&!control.failure_storage_birth_pending()&&self.forwards(input,g.maximum_depth){
   if let Some(receiver)=self.receiver.get_mut(){return receiver.advance_nested(input,control,witness,body,maximum_work_units,child_grant(g,0)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  }
  if self.action.request.is_some_and(|request|request!=(body,maximum_work_units)){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("original local receiver request changed").into()),work:0})}if let Some(receiver)=self.receiver.get().filter(|receiver|receiver.advance_pending()){if let Err(error)=receiver.select_advance(input,body,maximum_work_units){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}}if maximum_work_units==0&&!self.receiver.get().is_some_and(|receiver|matches!(receiver.select_advance(input,body,0),Ok(semio_framework_value_native_receiver_protocol::NativeAdvanceSelection::Nested))){return if self.advance_pending()||control.failure_storage_birth_pending(){crate::RetainedWorkPoll::Pending{work:0}}else{crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}}let result:Result<crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>,crate::native_decoding::NativeReceivingFailure>=(||{let d=self.demands(input,body,maximum_work_units)?;if !retained_clone_grant_admits(g,d){return Ok(if self.advance_pending()||control.failure_storage_birth_pending(){crate::RetainedWorkPoll::Pending{work:0}}else{crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})})}if self.action.demand.is_none()&&!self.advance_pending()&&!control.failure_storage_birth_pending(){self.checkpoint_unresolved=true;let checkpoint=control.checkpoint();self.checkpoint_unresolved=false;checkpoint?;crate::owned::receiving_capacity(control,d.capacity_bytes)?}let authority=self.authority.as_mut().ok_or_else(invalid)?;
   if authority.inspect(|producer|producer.identity().is_none())||self.action.tag==1{self.action.tag=1;return Ok(self.action.poll_local(control,d,g,1,body,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Capture(input).with_witness(witness),effect,action)))}
   if (self.binding.is_none()&&!F::BORROWED)||self.action.tag==2{self.action.tag=2;let units=match self.action.work{Some(work)=>work,None=>input.binding_work_demand(&self.binding)?};return Ok(self.action.poll_local(control,d,g,units,body,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Bind(input,&mut self.binding).with_witness(witness),effect,action)))}
   if !self.receiver.reserved()||self.action.tag==3{self.action.tag=3;let units=self.action.work.unwrap_or_else(||self.receiver.reserve_work_demand());return Ok(self.action.poll_local(control,d,g,units,body,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Reserve(input,&mut self.receiver).with_witness(witness),effect,action)))}
   if !self.receiver.initialized()||self.action.tag==4{self.action.tag=4;let units=self.action.work.unwrap_or_else(||self.receiver.seed_work_demand());return Ok(self.action.poll_local(control,d,g,units,body,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Seed(input,&mut self.receiver,self.subset,native_slot_seed::<I,T,A>,A::receiver_template(self.subset)).with_witness(witness),effect,action)))}
   let receiver=self.receiver.get_mut().ok_or_else(||ValueError::invariant("get_mut target absent"))?;if receiver.output_ready()||self.action.tag==5{self.action.tag=5;let units=match self.action.work{Some(work)=>work,None=>receiver.take_work_demand()?};return Ok(self.action.poll_local(control,d,g,units,body,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Publish(input,receiver,&mut self.output).with_witness(witness),effect,action)))}
   let selection=if self.action.tag==6{semio_framework_value_native_receiver_protocol::NativeAdvanceSelection::Local{work:self.action.work.ok_or_else(||ValueError::invariant("original local receiver action lost its work quote"))?}}else{receiver.select_advance(input,body,maximum_work_units)?};match selection{semio_framework_value_native_receiver_protocol::NativeAdvanceSelection::Nested=>Ok(receiver.advance_nested(input,control,witness,body,maximum_work_units,child_grant(g,0)).map(|step|RetainedCloneStep::Progress(step.progress()))),semio_framework_value_native_receiver_protocol::NativeAdvanceSelection::Local{work}=>{if self.action.demand.is_none()&&work>maximum_work_units{return Ok(crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}))}self.action.tag=6;Ok(self.action.poll_local(control,d,g,work,body,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeSlotOperation::Advance(input,receiver,body).with_witness(witness),effect,action)))}}})();match result{Ok(turn)=>turn,Err(error)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error),work:0})}
 }
 /// ⏱️ Quotes the exact work of the next capture, binding, reservation, seed, publication or child action.
 pub fn advance_work_demand(&self,input:RetainedCloneRef<'_,I>,body:usize)->Result<u64,ValueError>{if let Some(work)=self.action.work{return Ok(work)}if self.authority.as_ref().ok_or_else(invalid)?.inspect(|producer|producer.identity().is_none()){return Ok(1)}if self.binding.is_none()&&!F::BORROWED{return input.binding_work_demand(&self.binding)}if !self.receiver.reserved(){return Ok(self.receiver.reserve_work_demand())}if !self.receiver.initialized(){return Ok(self.receiver.seed_work_demand())}let receiver=self.receiver.get().ok_or_else(||ValueError::invariant("get target absent"))?;if receiver.output_ready(){return receiver.take_work_demand()}receiver.advance_work_demand(input,body)}
 /// 📐️ Quotes publication of the actual retained child to its caller's original slot.
 pub fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.ready(){return Err(invalid())}semio_framework_value_native_receiver_protocol::native_output_demand::<T>(0)}
 /// ⏱️ Quotes the selected actual output publication work.
 pub fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand().map(|_|1)}
 /// 📤️ Publishes without returning an unowned child across a producer boundary.
 pub fn take(&mut self,output:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>{if !self.ready(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}semio_framework_value_native_receiver_protocol::native_output_take(&mut self.output,output,0,effect)}
 /// 🚪️ Observes the real parent close state.
 pub fn is_closing(&self)->bool{self.closing}
 /// 📐️ Quotes close only after the original resident action has settled.
 pub fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>{if self.advance_pending(){return Err(invalid())}Ok(if self.closing{Default::default()}else{fixed(std::mem::size_of::<bool>())})}
 /// ⏱️ Quotes the close-start work under the same settled parent.
 pub fn begin_close_work_demand(&self)->Result<u64,ValueError>{self.begin_close_demand()?;Ok(u64::from(!self.closing))}
 /// 🪢️ Records the actual paid parent close start.
 pub fn begin_close_into<'r>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{let demand=match self.begin_close_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error.into())))};if self.closing{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native receiver close start exceeded its work authority").into())))}self.closing=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(receipt(demand)))))}
 /// 🔁️ Recovers the same recorded close-start action.
 pub fn recover_begin_close_into<'r>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.begin_close_into(effect,reply)}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return self.begin_close_demand()}if !self.backing.terminal_is_empty()||self.receiver.reserved()||self.retired_header.is_some(){return self.backing.demands::<I,T,A::Receiver>(&self.receiver,&self.retired_header,body)}if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<T>(false,&None,body)}if self.output.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,body)}if let Some(authority)=self.authority.as_ref(){return if authority.has_pending_action(){self.retirement.next_owner_demands::<crate::native_decoding::OriginalEffectAuthority<NativeSlotProducer<I,T,A::Receiver>>>(true,&None,body)}else{Ok(Self::authority_release_demand())}}RetainedCloneBinding::close_demand(&self.binding,body)}
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return self.begin_close_work_demand()}if !self.backing.terminal_is_empty()||self.receiver.reserved()||self.retired_header.is_some(){return self.backing.work_demand::<I,T,A::Receiver>(&self.receiver,&self.retired_header,body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if let Some(authority)=self.authority.as_ref(){return if authority.has_pending_action(){self.retirement.next_owner_work::<crate::native_decoding::OriginalEffectAuthority<NativeSlotProducer<I,T,A::Receiver>>>(true,&None,body)}else{Ok(1)}}RetainedCloneBinding::close_work_demand(&self.binding,body)}
 /// 📬️ Closes the original private slot using the caller's borrowed reply.
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_borrowed(None,body,effect,reply,false)}
 /// 🔁️ Recovers the same original private slot close.
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_borrowed(None,body,effect,reply,true)}
 /// 🪢️ Closes the same private slot with its original retirement loan.
 pub fn close_original_into<'r>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_borrowed(Some(original),body,effect,reply,false)}
 /// 🔁️ Recovers the same original-loan slot close.
 pub fn recover_close_original_into<'r>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_borrowed(Some(original),body,effect,reply,true)}
 fn close_borrowed<'r>(&mut self,mut original:Option<&mut crate::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::native_decoding::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<crate::native_decoding::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.action.frame_pending()||self.requires_original_birth(){return Err(invalid())}if self.terminal_is_empty(){return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
  if !self.closing{return if recover{self.recover_begin_close_into(effect,reply)}else{self.begin_close_into(effect,reply)}}
  if !self.backing.terminal_is_empty()||self.receiver.reserved()||self.retired_header.is_some(){let answer=self.retirement.vacant_ticket_reply_slot()?;return match(original.as_deref_mut(),recover){(Some(loan),false)=>self.backing.close_original_into::<I,T,A::Receiver>(answer,&mut self.receiver,&mut self.retired_header,body,loan,effect,reply),(Some(loan),true)=>self.backing.recover_close_original_into::<I,T,A::Receiver>(answer,&mut self.receiver,&mut self.retired_header,body,loan,effect,reply),(None,false)=>self.backing.close_into::<I,T,A::Receiver>(answer,&mut self.receiver,&mut self.retired_header,body,effect,reply),(None,true)=>self.backing.recover_close_into::<I,T,A::Receiver>(answer,&mut self.receiver,&mut self.retired_header,body,effect,reply)}}
  if !self.retirement.is_empty(){return match(original.as_deref_mut(),recover){(Some(loan),false)=>self.retirement.step_original_into(loan,body,effect,reply),(Some(loan),true)=>self.retirement.recover_step_original_into(loan,body,effect,reply),(None,false)=>self.retirement.step_into(body,effect,reply),(None,true)=>self.retirement.recover_step_into(body,effect,reply)}}
  if recover{return Err(invalid())}if self.output.is_some(){let turn=self.retirement.begin_granted(&mut self.output,effect);return Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))}if let Some(authority)=self.authority.as_ref(){if !authority.has_pending_action(){let demand=Self::authority_release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native slot authority release exceeded its work authority").into())))}if let Some(owner)=self.authority.take(){match owner.into_producer(){Ok(producer)=>drop(producer),Err(owner)=>*self.authority=Some(owner)}}return Ok(reply.complete(Ok(RetainedCloneStep::Progress(receipt(demand)))))}let turn=self.retirement.begin_granted(&mut self.authority,effect);return Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))}Ok(match RetainedCloneBinding::close_one(&mut self.binding,body,effect){crate::RetainedWorkPoll::Pending{..}=>reply.pending(),crate::RetainedWorkPoll::Complete(turn)=>reply.complete(turn.result.map_err(Into::into))})
 }
 pub fn requires_original_birth(&self)->bool{if let Some(receiver)=self.receiver.get(){if !receiver.terminal_is_empty(){return receiver.requires_original_birth()}}if self.receiver.reserved()||self.retired_header.is_some(){return false}self.retirement.requires_original_birth()}
 pub fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if grant.maximum_items==0||grant.maximum_depth==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}if let Some(receiver)=self.receiver.get_mut(){if !receiver.terminal_is_empty()&&receiver.requires_original_birth(){return receiver.close_original_birth_step(original,child_grant(grant,0))}}if !self.receiver.reserved()&&self.retired_header.is_none()&&self.retirement.requires_original_birth(){return self.retirement.step_original_birth(original,grant)}crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native child has no original birth to settle").into()),work:0})}
 pub fn requires_original_control(&self)->bool{if let Some(original)=self.backing.original_route(){return original}if self.action.frame_pending(){return true}if let Some(receiver)=self.receiver.get(){if !receiver.terminal_is_empty(){return receiver.requires_original_control()}}if self.receiver.reserved()||self.retired_header.is_some(){return false}self.retirement.requires_original_control()}
 pub fn terminal_is_empty(&self)->bool{self.backing.terminal_is_empty()&&self.receiver.terminal_is_empty()&&self.retired_header.is_none()&&self.output.is_none()&&self.retirement.is_empty()&&self.action.frame_idle()&&!self.checkpoint_unresolved&&self.authority.as_ref().is_none_or(|authority|authority.inspect(|producer|producer.identity().is_none()))&&self.binding.is_none()}
}
impl<I:NativeValueSource+?Sized,T:RetireOwned,F:semio_framework_value_native_receiver_protocol::SlotFrame,A:NativeReceiveFactory<I,T>> Drop for NativeReceiveSlot<I,T,F,A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native child receiving requires funded closure");}}
impl<I:NativeValueSource+?Sized,T:RetireOwned,A:NativeReceiveFactory<I,T>> NativeReceiveSlot<I,T,semio_framework_value_native_receiver_protocol::SharedFrame,A>{/// ⚓️ Anchors the slot to its record's one frame.
 pub fn anchor_frame(&mut self,frame:*mut semio_framework_value_native_receiver_protocol::NativeReceivingChild<OriginalReceivingPrimary>){self.action.anchor(frame)}}
macro_rules! receive_scalars {($($t:ty),*)=>{$(impl<I:NativeValueSource+?Sized> NativeReceive<I> for $t{type Receiver=NativeScalarReceiver<I,Self>;fn receiver()->Self::Receiver{Self::Receiver::new()}})*};}
receive_scalars!(bool,(),f64,f32,u8,u16,u32,u64,usize,i8,i16,i32,i64,isize);
pub use semio_framework_value_native_record_machine::tree::{NativeScalarValue,NativeScalarReceiver,NativeFieldPlanSlot,plan_field_stage,plan_leaf_stage};
/// 🔤️ Copies one text field into its own byte buffer without binding a source alias or borrowing a cursor: short text is one funded step, long text one step per page.
pub struct NativeStringReceiver<I:NativeValueSource+?Sized>{bytes:ManuallyDrop<Option<Vec<u8>>>,output:ManuallyDrop<Option<String>>,retirement:RetainedCloneClose,copied:usize,closing:bool,input:std::marker::PhantomData<fn(&I)>}
impl<I:NativeValueSource+?Sized> NativeReceive<I> for String{type Receiver=NativeStringReceiver<I>;fn receiver()->Self::Receiver{NativeStringReceiver{bytes:ManuallyDrop::new(None),output:ManuallyDrop::new(None),retirement:Default::default(),copied:0,closing:false,input:std::marker::PhantomData}}}
impl<I:NativeValueSource+?Sized> NativeStringReceiver<I>{
 fn birth_copy()->usize{size_of::<Vec<u8>>()+size_of::<Option<Vec<u8>>>()}
 fn conversion_copy()->usize{size_of::<Option<Vec<u8>>>()+size_of::<String>()+size_of::<Option<String>>()}
 fn plan(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<Option<(RetirementDemand,u64,usize)>,ValueError>{
  if self.closing||self.output.is_some(){return Err(invalid())}
  let text=match input.get().text(){Ok(text)=>text,Err(_)=>return Ok(None)};
  let first=self.bytes.is_none();let remaining=text.len().checked_sub(self.copied).ok_or_else(invalid)?;
  let overhead=if first{Self::birth_copy()}else{0}+Self::conversion_copy();
  let page=body.saturating_sub(overhead).min(usize::try_from(maximum_work_units.saturating_sub(2)).unwrap_or(usize::MAX)).min(semio_framework_value_control_contract::RETAINED_CLONE_BULK_PAGE_BYTES);
  let count=remaining.min(page.max(usize::from(remaining!=0)));let last=count==remaining;
  let copy_bytes=count.checked_add(if first{Self::birth_copy()}else{0}).and_then(|n|n.checked_add(if last{Self::conversion_copy()}else{size_of::<usize>()})).ok_or_else(invalid)?;
  let work=u64::try_from(count).map_err(|_|invalid())?.checked_add(u64::from(first)+u64::from(last)).ok_or_else(invalid)?.max(1);
  Ok(Some((RetirementDemand{copy_bytes,capacity_bytes:if first{text.len()}else{0},depth:1,..Default::default()},work,count)))
 }
}
impl<I:NativeValueSource+?Sized> NativeReceiver<I,String> for NativeStringReceiver<I>{
 fn demands(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{Ok(self.plan(input,body,maximum_work_units)?.map_or_else(||fixed(0),|(demand,_,_)|demand))}
 fn select_advance(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<NativeAdvanceSelection,ValueError>{let work=self.plan(input,body,maximum_work_units)?.map_or(1,|(_,work,_)|work);if work>maximum_work_units{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native text action exceeds its original work ceiling"))}Ok(NativeAdvanceSelection::Local{work})}
 fn advance_nested(&mut self,_:RetainedCloneRef<'_,I>,_:&mut NativeDecodeControl<'_>,_:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,_:usize,_:u64,_:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>{crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}
 fn advance_local<'reply>(&mut self,input:RetainedCloneRef<'_,I>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{
  let result:Result<RetainedCloneStep,OriginalReceivingPrimary>=(||{
   let text=input.get().text()?;
   let Some((demand,work,count))=self.plan(input,body,effect.maximum_work_units())?else{return Err(invalid().into())};
   if effect.maximum_work_units()==0||!retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let first=self.bytes.is_none();let mut capacity=0;
   if first{
    if !text.is_empty()&&effect.actual().is_some(){return Err(ValueError::invariant("string allocation marker occupied").into())}
    let mut bytes=Vec::new();if !text.is_empty(){*effect.actual()=Some(0)}
    if bytes.try_reserve_exact(text.len()).is_err(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"string byte allocation failed").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:Self::birth_copy(),..Default::default()}).into())}
    capacity=bytes.capacity();if !text.is_empty(){*effect.actual()=Some(capacity)}
    *self.bytes=Some(bytes);
    if capacity>effect.grant().maximum_capacity_bytes{return Err(ValueError::invariant("string byte allocator exceeded original capacity").into())}
   }
   if !effect.performed(work)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native text action exceeded its original work").into())}
   let bytes=self.bytes.as_mut().ok_or_else(invalid)?;bytes.extend_from_slice(&text.as_bytes()[self.copied..self.copied+count]);self.copied+=count;
   if self.copied==text.len(){*self.output=Some(unsafe{String::from_utf8_unchecked(self.bytes.take().ok_or_else(invalid)?)});self.copied=0;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()}))}
   Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()}))
  })();
  Ok(reply.complete(result))
 }
 fn advance_pending(&self)->bool{false}
 fn output_ready(&self)->bool{!self.closing&&self.output.is_some()}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.output_ready(){return Err(invalid())}semio_framework_value_native_receiver_protocol::native_output_demand::<String>(0)}
 fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand().map(|_|1)}
 fn take<'reply>(&mut self,output:&mut Option<String>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{if !self.output_ready(){return Ok(reply.complete(Err(invalid().into())))}semio_framework_value_native_receiver_protocol::native_record_pure_take(semio_framework_value_native_receiver_protocol::native_output_take(&mut self.output,output,0,effect),reply)}
 semio_framework_value_native_receiver_protocol::native_receiver_close_start!(closing);
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<String>(false,&None,body)}if self.output.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body)}if self.bytes.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}Ok(Default::default())}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.retirement.is_empty(){return self.retirement.next_owner_work::<String>(false,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}if self.bytes.is_some(){return self.retirement.next_owner_work::<Vec<u8>>(true,&None,body)}Ok(0)}
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_route(body,effect,reply,false)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_route(body,effect,reply,true)}
 fn close_original_step<'reply>(&mut self,_:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_route(body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,_:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_route(body,effect,reply,true)}
 fn requires_original_birth(&self)->bool{self.retirement.requires_original_birth()}
 fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{self.retirement.step_original_birth(original,grant)}
 fn requires_original_control(&self)->bool{self.retirement.requires_original_control()}
 fn native_terminal_release(&self)->Option<semio_framework_value_native_receiver_protocol::RetainedCursorRelease<Self>>{self.terminal_is_empty().then(||unsafe{semio_framework_value_native_receiver_protocol::RetainedCursorRelease::native(|value:&Self|value.terminal_is_empty())})}
 fn terminal_is_empty(&self)->bool{self.bytes.is_none()&&self.output.is_none()&&self.retirement.is_empty()}
}
impl<I:NativeValueSource+?Sized> NativeStringReceiver<I>{
 fn close_route<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let demand=match self.close_demands(body){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error.into())))};
  if !retained_clone_grant_admits(effect.grant(),demand){return semio_framework_value_native_receiver_protocol::native_close_denied(reply)}
  if !self.retirement.is_empty(){return if recover{self.retirement.recover_step_into(body,effect,reply)}else{self.retirement.step_into(body,effect,reply)}}
  if recover{return Err(invalid())}
  if self.output.is_some(){return semio_framework_value_native_receiver_protocol::native_close_begun(self.retirement.begin_granted(&mut self.output,effect),reply)}
  if self.bytes.is_some(){return semio_framework_value_native_receiver_protocol::native_close_begun(self.retirement.begin_granted(&mut self.bytes,effect),reply)}
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
 }
}
impl<I:NativeValueSource+?Sized> Drop for NativeStringReceiver<I>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native text receiving requires funded closure");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.bytes);ManuallyDrop::drop(&mut self.output)}}}}


/// 🧱️ Octets are received as one base64 text through the paged string receiver, validated allocation-free and decoded in place.
impl NativeReceiveTryMap<String> for NativeOctets{
 fn validate_native(text:&String)->Result<(),ValueError>{
  let bytes=text.as_bytes();let refused=||ValueError::literal(ValueRefusalKind::InvalidValue,"expected padded canonical base64 octets");
  if bytes.len()%4!=0{return Err(refused())}
  for(group,quad)in bytes.as_chunks::<4>().0.iter().enumerate(){semio_framework_io_base64::decode_standard_quad(*quad,group*4,(group+1)*4==bytes.len()).map_err(|_|refused())?;}
  Ok(())
 }
 fn from_valid_native(text:String)->Self{
  let mut bytes=text.into_bytes();let total=bytes.len();let mut written=0;
  for group in 0..total/4{let quad=[bytes[group*4],bytes[group*4+1],bytes[group*4+2],bytes[group*4+3]];let(word,count)=semio_framework_io_base64::decode_standard_quad(quad,group*4,(group+1)*4==total).expect("validated base64 octets");bytes[written..written+count].copy_from_slice(&word[..count]);written+=count}
  bytes.truncate(written);Self(bytes)
 }
}
impl<I:NativeValueSource+?Sized> NativeReceive<I> for NativeOctets{type Receiver=NativeTryMappedReceiver<I,String,Self>;fn receiver()->Self::Receiver{Self::Receiver::new()}}


pub struct NativeOptionReceiver<I:NativeValueSource+?Sized,T:NativeReceive<I>>{binding:Option<RetainedCloneBinding>,child:NativeReceiveSlot<I,T,semio_framework_value_native_receiver_protocol::SharedFrame>,frame:semio_framework_value_native_receiver_protocol::NativeReceivingChild<OriginalReceivingPrimary>,staged:ManuallyDrop<Option<T>>,retirement:RetainedCloneClose,phase:u8,closing:bool}
impl<I:NativeValueSource+?Sized,T:NativeReceive<I>> NativeOptionReceiver<I,T>{
 fn born()->Self{let mut receiver=Self{binding:None,child:Default::default(),frame:Default::default(),staged:ManuallyDrop::new(None),retirement:Default::default(),phase:0,closing:false};let frame=::std::ptr::addr_of_mut!(receiver.frame);receiver.child.anchor_frame(frame);receiver}
 unsafe fn seed_size(_:*mut ::std::mem::MaybeUninit<Self>,index:usize)->Option<usize>{(index==0).then_some(size_of::<Self>().min(semio_framework_value_native_record_machine::machine::SEED_WRITE_BYTES))}
 unsafe fn seed_write(target:*mut ::std::mem::MaybeUninit<Self>,index:usize)->bool{if index!=0{return false}unsafe{target.cast::<Self>().write(Self::born())}true}
 /// 🌱️ One funded part writes the whole vacant receiver, which carries no custody.
 fn template()->semio_framework_value_native_storage::NativeSeedTemplate<Self>{unsafe{semio_framework_value_native_storage::NativeSeedTemplate::fields("decode.value.option-receiver",1,Self::seed_size,Self::seed_write)}}
}
impl<I:NativeValueSource+?Sized,T:NativeReceive<I>> NativeReceive<I> for Option<T>{type Receiver=NativeOptionReceiver<I,T>;fn receiver()->Self::Receiver{Self::Receiver::born()}fn receiver_template(subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<Self::Receiver>>{(!subset).then(Self::Receiver::template)}}
impl<I:NativeValueSource+?Sized,T:NativeReceive<I>> NativeReceiver<I,Option<T>> for NativeOptionReceiver<I,T>{
 fn demands(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{if self.closing||self.phase>=2{return Err(invalid())}if !input.check_binding(&self.binding)?{return Ok(fixed(input.binding_copy_bytes()))}if self.phase==0{return Ok(fixed(size_of::<u8>()))}if self.child.ready(){Ok(fixed(size_of::<u8>()))}else{nested(self.child.demands(input,body,maximum_work_units)?,0)}}
 fn forwards_child(&self,input:RetainedCloneRef<'_,I>)->Option<usize>{(!self.closing&&self.phase==1&&!self.child.ready()&&!self.child.advance_pending()&&input.check_binding(&self.binding).is_ok_and(|bound|bound)).then_some(1)}
 fn select_advance(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<semio_framework_value_native_receiver_protocol::NativeAdvanceSelection,ValueError>{use semio_framework_value_native_receiver_protocol::NativeAdvanceSelection::{Local,Nested};if !input.check_binding(&self.binding)?{return Ok(Local{work:input.binding_work_demand(&self.binding)?})}if self.phase==0{return Ok(Local{work:1})}if self.child.ready(){Ok(Local{work:1})}else{Ok(Nested)}}
 fn advance_work_demand(&self,input:RetainedCloneRef<'_,I>,body:usize)->Result<u64,ValueError>{
  match self.select_advance(input,body,u64::MAX)?{
   NativeAdvanceSelection::Local{work}=>Ok(work),
   NativeAdvanceSelection::Nested=>self.child.advance_work_demand(input,body),
  }
 }
 fn advance_nested(&mut self,input:RetainedCloneRef<'_,I>,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>{if self.phase==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}self.child.advance(input,control,witness,body,maximum_work_units,child_grant(grant,0)).map(|step|RetainedCloneStep::Progress(step.progress()))}
 fn advance_local<'reply>(&mut self,input:RetainedCloneRef<'_,I>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_native_receiver_protocol::OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<semio_framework_value_native_receiver_protocol::OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{let d=self.demands(input,body,effect.maximum_work_units())?;if !retained_clone_grant_admits(effect.grant(),d)||effect.maximum_work_units()==0{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !input.check_binding(&self.binding)?{let turn=input.bind(&mut self.binding,effect);return Ok(reply.complete(turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)))}if self.phase==0{if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"optional selection exceeded its work authority").into())))}self.phase=if input.get().is_null(){2}else{1};return Ok(reply.complete(Ok(RetainedCloneStep::Progress(receipt(d)))))}if !self.child.ready(){return Err(ValueError::invariant("optional local selection changed"))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"optional selection exceeded its work authority").into())))}self.phase=3;Ok(reply.complete(Ok(RetainedCloneStep::Complete(receipt(d)))))}
 fn advance_pending(&self)->bool{self.child.advance_pending()}
 semio_framework_value_native_receiver_protocol::option_output_engine!();
 semio_framework_value_native_receiver_protocol::native_receiver_close_start!(closing);
 semio_framework_value_native_receiver_protocol::option_close_engine!();
 fn native_terminal_release(&self)->Option<semio_framework_value_native_receiver_protocol::RetainedCursorRelease<Self>>{self.terminal_is_empty().then(||unsafe{semio_framework_value_native_receiver_protocol::RetainedCursorRelease::native(|value:&Self|value.terminal_is_empty())})}
  fn terminal_is_empty(&self)->bool{self.child.terminal_is_empty()&&self.staged.is_none()&&self.retirement.is_empty()&&self.binding.is_none()}
}
impl<I:NativeValueSource+?Sized,T:NativeReceive<I>> Drop for NativeOptionReceiver<I,T>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native optional receiving requires funded closure");}}

pub use semio_framework_value_native_reservation::{NativeSequenceCollection,NativeSequenceReservation,push_native_sequence_value};
pub trait NativeSequenceInput<I:NativeValueSource+?Sized>:Send+'static{fn length(input:&I)->Result<usize,ValueError>;fn child(input:&I,index:usize)->Result<&dyn NativeValueSource,ValueError>;}
pub struct SequenceRows;
impl<I:NativeValueSource+?Sized> NativeSequenceInput<I> for SequenceRows{fn length(input:&I)->Result<usize,ValueError>{input.sequence_len()}fn child(input:&I,index:usize)->Result<&dyn NativeValueSource,ValueError>{input.sequence_child(index)}}
pub struct RecordEntries;
impl<I:NativeValueSource+?Sized> NativeSequenceInput<I> for RecordEntries{fn length(input:&I)->Result<usize,ValueError>{input.record_len()}fn child(input:&I,index:usize)->Result<&dyn NativeValueSource,ValueError>{input.record_entry(index)}}
pub struct NativeSequenceReceiver<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,C:NativeSequenceCollection<T>,S:NativeSequenceInput<I>=SequenceRows>{binding:Option<RetainedCloneBinding>,child:NativeReceiveSlot<dyn NativeValueSource,T>,pending:ManuallyDrop<Option<T>>,storage:ManuallyDrop<Option<C::Storage>>,output:ManuallyDrop<Option<C>>,retirement:RetainedCloneClose,frame:NativeReceivingEffect,reservation:C::Reservation,count:usize,index:usize,phase:u8,closing:bool,input:std::marker::PhantomData<fn(&I,S)>}
impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,C:NativeSequenceCollection<T>,S:NativeSequenceInput<I>> NativeSequenceReceiver<I,T,C,S>{
 unsafe fn seed_size(_:*mut ::std::mem::MaybeUninit<Self>,index:usize)->Option<usize>{(index==0).then_some(size_of::<Self>().min(semio_framework_value_native_record_machine::machine::SEED_WRITE_BYTES))}
 unsafe fn seed_write(target:*mut ::std::mem::MaybeUninit<Self>,index:usize)->bool{if index!=0{return false}unsafe{target.cast::<Self>().write(Self::new())}true}
 /// 🌱️ One funded part writes the whole vacant receiver, which carries no custody.
 pub fn template()->semio_framework_value_native_storage::NativeSeedTemplate<Self>{unsafe{semio_framework_value_native_storage::NativeSeedTemplate::fields("decode.value.sequence-receiver",1,Self::seed_size,Self::seed_write)}}
}
impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,C:NativeSequenceCollection<T>,S:NativeSequenceInput<I>> NativeSequenceReceiver<I,T,C,S>{pub fn new()->Self{Self{binding:None,child:Default::default(),pending:ManuallyDrop::new(None),storage:ManuallyDrop::new(None),output:ManuallyDrop::new(None),retirement:Default::default(),frame:Default::default(),reservation:Default::default(),count:0,index:0,phase:0,closing:false,input:std::marker::PhantomData}}fn source<'a>(&self,input:RetainedCloneRef<'a,I>)->Result<RetainedCloneRef<'a,dyn NativeValueSource>,ValueError>{S::child(input.get(),self.index)?;let index=self.index;Ok(input.project(index,move|v|S::child(v,index).expect("validated original sequence child")))}}
impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,C:NativeSequenceCollection<T>,S:NativeSequenceInput<I>> NativeSequenceReceiver<I,T,C,S>{
 fn close_dispatch<'reply>(&mut self,mut original:Option<&mut crate::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{
  let g=effect.grant();let d=match self.close_demands(body){Ok(d)=>d,Err(error)=>return Ok(reply.complete(Err(error.into())))};if !retained_clone_grant_admits(g,d){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !self.child.terminal_is_empty(){let mut nested=effect.nested(g);let reply=reply.progress();if !self.child.is_closing(){return if recover{self.child.recover_begin_close_into(&mut nested,reply)}else{self.child.begin_close_into(&mut nested,reply)}}let control=self.child.requires_original_control();return match(original.as_deref_mut().filter(|_|control),recover){(Some(original),false)=>self.child.close_original_into(original,body,&mut nested,reply),(Some(original),true)=>self.child.recover_close_original_into(original,body,&mut nested,reply),(None,false)=>self.child.close_into(body,&mut nested,reply),(None,true)=>self.child.recover_close_into(body,&mut nested,reply)}}
  if !self.retirement.is_empty(){let reply=reply.progress();let control=self.retirement.requires_original_control();return match(original.as_deref_mut().filter(|_|control),recover){(Some(original),false)=>self.retirement.step_original_into(original,body,effect,reply),(Some(original),true)=>self.retirement.recover_step_original_into(original,body,effect,reply),(None,false)=>self.retirement.step_into(body,effect,reply),(None,true)=>self.retirement.recover_step_into(body,effect,reply)}}
  if !self.reservation.terminal_is_empty(){if recover{return Err(invalid())}let reservation=&mut self.reservation;return match semio_framework_value_native_receiver_protocol::native_grant_step(effect,|grant,_|reservation.close_step(grant)){crate::RetainedWorkPoll::Complete(turn)=>Ok(reply.complete(turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into))),crate::RetainedWorkPoll::Pending{..}=>Err(invalid())}}
  if self.binding.is_some()&&self.pending.is_none()&&self.output.is_none()&&self.storage.is_none(){return if recover{RetainedCloneBinding::recover_close_into(&mut self.binding,body,effect,reply)}else{RetainedCloneBinding::close_into(&mut self.binding,body,effect,reply)}}
  if recover{return Err(invalid())}
  if self.pending.is_some(){return semio_framework_value_native_receiver_protocol::native_close_begun(self.retirement.begin_granted(&mut self.pending,effect),reply)}
  if self.output.is_some(){return semio_framework_value_native_receiver_protocol::native_close_begun(self.retirement.begin_granted(&mut self.output,effect),reply)}
  if self.storage.is_some(){return semio_framework_value_native_receiver_protocol::native_close_begun(self.retirement.begin_granted(&mut self.storage,effect),reply)}
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
 }
}
impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,C:NativeSequenceCollection<T>,S:NativeSequenceInput<I>> NativeReceiver<I,C> for NativeSequenceReceiver<I,T,C,S>{
 fn demands(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{let bound=input.check_binding(&self.binding)?;if self.closing||self.phase==7{return Err(invalid())}match self.phase{0=>if bound{Ok(fixed(0))}else{Ok(fixed(input.binding_copy_bytes()))},1=>Ok(fixed(0)),8=>if self.storage.is_some(){Ok(fixed(0))}else{C::storage_demand(self.count)},2=>if self.child.ready(){Ok(fixed(0))}else{nested(self.child.demands(self.source(input)?,body,maximum_work_units)?,0)},3=>{let storage=self.storage.as_ref().ok_or_else(invalid)?;if let Some(d)=C::reserve_demand(storage,self.index,self.count,&self.reservation)?{Ok(d)}else{Ok(RetirementDemand{copy_bytes:C::push_copy_bytes(storage,self.index)?,depth:C::push_depth(storage,self.index)?,..Default::default()})}},4=>if self.child.terminal_is_empty(){Ok(fixed(0))}else if self.child.is_closing(){self.child.close_demands(body)}else{self.child.begin_close_demand()},6=>Ok(fixed(C::finish_copy_bytes(self.storage.as_ref().ok_or_else(invalid)?)?)),9=>self.child.take_demand(),5=>Ok(fixed(0)),_=>Err(invalid())}}
 fn forwards_child(&self,input:RetainedCloneRef<'_,I>)->Option<usize>{(!self.closing&&self.phase==2&&!self.child.ready()&&!self.child.advance_pending()&&input.check_binding(&self.binding).is_ok_and(|bound|bound)).then_some(1)}
 fn select_advance(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<NativeAdvanceSelection,ValueError>{
  if self.closing||self.phase==7{return Err(invalid())}
  let work=if !input.check_binding(&self.binding)?{input.binding_work_demand(&self.binding)?}else{match self.phase{0|1|5|6=>1,8=>if self.storage.is_some(){1}else{return Ok(NativeAdvanceSelection::Nested)},2=>if self.child.ready(){1}else{return Ok(NativeAdvanceSelection::Nested)},9=>self.child.take_work_demand()?,3=>{let storage=self.storage.as_ref().ok_or_else(invalid)?;if C::reserve_demand(storage,self.index,self.count,&self.reservation)?.is_some(){return Ok(NativeAdvanceSelection::Nested)}C::push_work_demand(storage,self.index)?},4=>if self.child.terminal_is_empty(){1}else if self.child.is_closing(){self.child.close_work_demand(body)?}else{self.child.begin_close_work_demand()?},_=>return Err(invalid())}};
  if work>maximum_work_units{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native sequence action exceeds its original work ceiling"))}Ok(NativeAdvanceSelection::Local{work})
 }
 fn advance_work_demand(&self,input:RetainedCloneRef<'_,I>,body:usize)->Result<u64,ValueError>{match self.select_advance(input,body,u64::MAX)?{NativeAdvanceSelection::Local{work}=>Ok(work),NativeAdvanceSelection::Nested=>match self.phase{8=>C::storage_work_demand(self.count),2=>self.child.advance_work_demand(self.source(input)?,body),3=>C::reserve_work_demand(self.storage.as_ref().ok_or_else(invalid)?,self.index,self.count,&self.reservation,u64::MAX),_=>Err(invalid())}}}
 fn advance_nested(&mut self,input:RetainedCloneRef<'_,I>,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,crate::native_decoding::NativeReceivingFailure>{
  use crate::RetainedWorkPoll::Complete;
  if self.closing||self.binding.is_none(){return Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}
  match self.phase{
   8 if self.storage.is_none()=>{let turn=C::admit_storage(&mut self.storage,self.count,&mut self.frame,control,maximum_work_units,g);Complete(RetainedWorkOutcome{result:turn.result.map(|s|RetainedCloneStep::Progress(s.progress())).map_err(Into::into),work:turn.work})},
   2 if !self.child.ready()=>{let source=match self.source(input){Ok(source)=>source,Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};self.child.advance(source,control,witness,body,maximum_work_units,child_grant(g,0)).map(|s|RetainedCloneStep::Progress(s.progress()))},
   3 if self.storage.is_some()=>{let storage=self.storage.as_mut().expect("selected sequence storage");let turn=C::reserve_step(storage,self.index,self.count,&mut self.reservation,control,maximum_work_units,g);Complete(RetainedWorkOutcome{result:turn.result.map(|s|RetainedCloneStep::Progress(s.progress())).map_err(Into::into),work:turn.work})},
   _=>Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}
 }
 fn advance_local<'reply>(&mut self,input:RetainedCloneRef<'_,I>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{
  let pre:Result<Option<Option<RetainedCloneStep>>,OriginalReceivingPrimary>=(||{
   macro_rules! perform{($n:expr)=>{if !effect.performed($n)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native sequence action exceeded its original work").into())}}}
   let d=self.demands(input,body,effect.maximum_work_units())?;if !retained_clone_grant_admits(effect.grant(),d){return Ok(Some(Some(RetainedCloneStep::Progress(Default::default()))))}
   if self.binding.is_none(){let turn=input.bind(&mut self.binding,effect);return turn.result.map(|p|Some(Some(RetainedCloneStep::Progress(p.unwrap_or_default())))).map_err(Into::into)}
   match self.phase{
    9=>{return match self.child.take(&mut *self.pending,effect){crate::RetainedWorkPoll::Pending{..}=>Ok(Some(None)),crate::RetainedWorkPoll::Complete(turn)=>{let step=turn.result?;if self.pending.is_none(){return Err(invalid().into())}self.phase=3;Ok(Some(Some(RetainedCloneStep::Progress(step.progress()))))}}},
    3=>{let storage=self.storage.as_mut().ok_or_else(invalid)?;let index=self.index;let pending=&mut *self.pending;let turn=semio_framework_value_native_receiver_protocol::native_grant_step(effect,|grant,maximum|C::push_step(storage,index,pending,maximum,grant));let crate::RetainedWorkPoll::Complete(turn)=turn else{return Ok(Some(None))};let step=turn.result?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(Some(Some(RetainedCloneStep::Progress(step.progress()))))}self.index+=1;self.phase=4;return Ok(Some(Some(RetainedCloneStep::Progress(step.progress()))))},
    4 if !self.child.terminal_is_empty()=>return Ok(None),
    _=>{}}
   perform!(1);
   match self.phase{0=>self.phase=1,1=>{self.count=S::length(input.get())?;self.phase=8;},8=>{self.phase=if self.count==0{6}else{2};},2=>{if !self.child.ready(){return Err(invalid().into())}self.phase=9;},4=>self.phase=5,5=>{self.child=Default::default();self.phase=if self.index==self.count{6}else{2};},6=>{*self.output=Some(C::finish(self.storage.take().ok_or_else(invalid)?));self.phase=7;},_=>return Err(invalid().into())}
   Ok(Some(Some(if self.phase==7{RetainedCloneStep::Complete(receipt(d))}else{RetainedCloneStep::Progress(receipt(d))})))
  })();
  match pre{Ok(Some(Some(step)))=>Ok(reply.complete(Ok(step))),Ok(Some(None))=>Ok(reply.pending()),Err(error)=>Ok(reply.complete(Err(error))),Ok(None)=>{let child=&mut self.child;semio_framework_value_native_receiver_protocol::native_relay(reply.progress(),|inner|if !child.is_closing(){child.begin_close_into(effect,inner)}else{child.close_into(body,effect,inner)})}}
 }
 fn recover_advance_local<'reply>(&mut self,_input:RetainedCloneRef<'_,I>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{
  if self.phase==4&&!self.child.terminal_is_empty(){let child=&mut self.child;return semio_framework_value_native_receiver_protocol::native_relay(reply.progress(),|inner|if !child.is_closing(){child.recover_begin_close_into(effect,inner)}else{child.recover_close_into(body,effect,inner)})}Ok(reply.pending())
 }
 fn advance_pending(&self)->bool{self.child.advance_pending()}
 fn output_ready(&self)->bool{!self.closing&&self.output.is_some()}
 semio_framework_value_native_receiver_protocol::native_owned_output!(C,invalid);
 semio_framework_value_native_receiver_protocol::native_receiver_close_start!(closing);
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.child.terminal_is_empty(){return if self.child.is_closing(){self.child.close_demands(body)}else{self.child.begin_close_demand()}}if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<C>(false,&None,body)}if !self.reservation.terminal_is_empty(){return self.reservation.close_demand()}if self.pending.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,body)}if self.output.is_some(){return self.retirement.next_owner_demands::<C>(true,&None,body)}if self.storage.is_some(){return self.retirement.next_owner_demands::<C::Storage>(true,&None,body)}RetainedCloneBinding::close_demand(&self.binding,body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.child.terminal_is_empty(){return if self.child.is_closing(){self.child.close_work_demand(body)}else{self.child.begin_close_work_demand()}}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<C>(false,&None,body)}if !self.reservation.terminal_is_empty(){return self.reservation.close_work_demand()}if self.pending.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<C>(true,&None,body)}if self.storage.is_some(){return self.retirement.next_owner_work::<C::Storage>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_dispatch(None,body,effect,reply,false)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_dispatch(None,body,effect,reply,true)}
 fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_dispatch(Some(original),body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,crate::OriginalRetirementFailure>,ValueError>{self.close_dispatch(Some(original),body,effect,reply,true)}
 fn requires_original_birth(&self)->bool{if !self.child.terminal_is_empty(){return self.child.requires_original_birth()}self.retirement.requires_original_birth()}
 fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if !self.child.terminal_is_empty()&&self.child.requires_original_birth(){return self.child.close_original_birth_step(original,grant)}if self.child.terminal_is_empty()&&self.retirement.requires_original_birth(){return self.retirement.step_original_birth(original,grant)}crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native sequence has no original birth to settle").into()),work:0})}
 fn requires_original_control(&self)->bool{if !self.child.terminal_is_empty(){return self.child.requires_original_control()}self.retirement.requires_original_control()}
 fn native_terminal_release(&self)->Option<semio_framework_value_native_receiver_protocol::RetainedCursorRelease<Self>>{self.terminal_is_empty().then(||unsafe{semio_framework_value_native_receiver_protocol::RetainedCursorRelease::native(|value:&Self|value.terminal_is_empty())})}
  fn terminal_is_empty(&self)->bool{self.child.terminal_is_empty()&&self.frame.phase()==crate::native_decoding::construction::NativeReceivingEffectPhase::Empty&&self.reservation.terminal_is_empty()&&self.pending.is_none()&&self.storage.is_none()&&self.output.is_none()&&self.retirement.is_empty()&&self.binding.is_none()}
}
impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,C:NativeSequenceCollection<T>,S:NativeSequenceInput<I>> Drop for NativeSequenceReceiver<I,T,C,S>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native sequence requires funded closure")}}
impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>> NativeReceive<I> for Vec<T>{type Receiver=NativeSequenceReceiver<I,T,Self>;fn receiver()->Self::Receiver{Self::Receiver::new()}fn receiver_template(subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<Self::Receiver>>{(!subset).then(Self::Receiver::template)}}

#[path="👥️tuple/🦀️.rs"]pub mod tuple;
pub use semio_framework_value_native_tree_engine as bulk;
impl<I:NativeValueSource+?Sized> NativeReceive<I> for DslValue{type Receiver=bulk::NativeTreeReceiver<I,Self>;fn receiver()->Self::Receiver{Self::Receiver::new()}}


impl<I:NativeValueSource+?Sized,T:NativeReceive<dyn NativeValueSource>,const N:usize> NativeReceive<I> for semio_framework_value_persistent::list::PagedList<T,N>{type Receiver=NativeSequenceReceiver<I,T,Self>;fn receiver()->Self::Receiver{Self::Receiver::new()}fn receiver_template(subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<Self::Receiver>>{(!subset).then(Self::Receiver::template)}}


#[path="🔀️variant/🦀️.rs"]pub mod variant;

#[path="🔢️array/🦀️.rs"]mod array;pub use array::NativeArrayReceiver;


#[path="⚠️refusal/🦀️.rs"]
#[doc(hidden)]
pub mod refusal;


impl<T:RetireOwned,F:semio_framework_value_native_receiver_protocol::SlotFrame,A:NativeReceiveFactory<dyn NativeValueSource,T>> NativeFieldPlanSlot for NativeReceiveSlot<dyn NativeValueSource,T,F,A>{
 fn plan_ready(&self)->bool{self.ready()}
 fn plan_demands(&self,child:Option<crate::retained_clone::RetainedCloneRef<'_,dyn NativeValueSource>>,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{self.demands(child.ok_or_else(invalid)?,body,maximum)}
 fn plan_take_demand(&self)->Result<RetirementDemand,ValueError>{self.take_demand()}
 fn plan_take_work_demand(&self)->Result<u64,ValueError>{self.take_work_demand()}
 fn plan_terminal_is_empty(&self)->bool{self.terminal_is_empty()}
 fn plan_is_closing(&self)->bool{self.is_closing()}
 fn plan_begin_close_demand(&self)->Result<RetirementDemand,ValueError>{self.begin_close_demand()}
 fn plan_begin_close_work_demand(&self)->Result<u64,ValueError>{self.begin_close_work_demand()}
 fn plan_close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demands(body)}
 fn plan_close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_work_demand(body)}
}
