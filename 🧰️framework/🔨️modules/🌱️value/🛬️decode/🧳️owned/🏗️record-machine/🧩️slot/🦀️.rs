//! 🧩️ The receive slot is one field slot of the record machine.
use super::{OwnedFrame,SharedFrame,native_close_settle};
use crate::retirement::RetireOwned;
use super::tree::{NativeValueSource,invalid};
use crate::native_decoding::NativeReceivingFailure;
use crate::retained_clone::RetainedCloneRef;
use crate::{NativeDecodeControl,OriginalReceivingPrimary,OriginalRetirementCloseLoan,OriginalRetirementPoll,OriginalSourceTurnWitness,RetainedAllocationEffect,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value_native_record_machine::machine::{RecordSlot,RecordSlotView,Source,Frame,Step,Close,progress,close_plan_of};
use super::tree::{NativeReceiveSlot,NativeReceiveFactory};
fn reset_shared<T:RetireOwned,A:NativeReceiveFactory<dyn NativeValueSource,T>>(slot:&mut NativeReceiveSlot<dyn NativeValueSource,T,SharedFrame,A>,frame:*mut Frame){if slot.terminal_is_empty(){*slot=Default::default();slot.anchor_frame(frame)}}
fn reset_owned<T:RetireOwned,A:NativeReceiveFactory<dyn NativeValueSource,T>>(_:&mut NativeReceiveSlot<dyn NativeValueSource,T,OwnedFrame,A>,_:*mut Frame){}
macro_rules! slot_impls{($frame:ty,$reset:path)=>{

impl<T:RetireOwned,A:NativeReceiveFactory<dyn NativeValueSource,T>> RecordSlotView for NativeReceiveSlot<dyn NativeValueSource,T,$frame,A>{
 fn view_empty(&self)->bool{self.terminal_is_empty()}
 fn view_birth(&self)->bool{self.requires_original_birth()}
 fn view_control(&self)->bool{self.requires_original_control()}
 fn view_pending(&self)->bool{self.advance_pending()}
 fn view_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.close_original_birth_step(original,grant)}
}
impl<T:RetireOwned,A:NativeReceiveFactory<dyn NativeValueSource,T>> RecordSlot<T> for NativeReceiveSlot<dyn NativeValueSource,T,$frame,A>{
 fn slot_work(&self,source:Option<RetainedCloneRef<'_,dyn NativeValueSource>>,body:usize)->Result<u64,ValueError>{self.advance_work_demand(source.ok_or_else(invalid)?,body)}
 fn slot_nests(&self)->bool{!self.ready()&&!self.advance_pending()}
 fn slot_nested(&mut self,source:Option<RetainedCloneRef<'_,dyn NativeValueSource>>,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<Step,NativeReceivingFailure>{
  let source=match source.ok_or_else(invalid){Ok(s)=>s,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
  self.advance(source,control,witness,body,maximum,grant).map(|s|Step::Progress(s.progress()))}
 fn slot_recover(&mut self,source:Option<RetainedCloneRef<'_,dyn NativeValueSource>>,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<Step,NativeReceivingFailure>{
  match source{Some(source)=>self.recover_pending_advance(source,control),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}}
 fn slot_retire(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Close{native_close_settle(effect,|effect,reply|self.close_into(body,effect,reply)).map(progress)}
 fn slot_begin(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Close{native_close_settle(effect,|effect,reply|self.begin_close_into(effect,reply)).map(progress)}
 fn slot_close_plan(&self,body:usize)->Option<Result<(RetirementDemand,u64),ValueError>>{close_plan_of(self.terminal_is_empty(),self.is_closing(),||Ok((self.close_demands(body)?,self.close_work_demand(body)?)),||Ok((self.begin_close_demand()?,self.begin_close_work_demand()?)))}
 fn slot_close_step(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Option<Close>{
  if self.terminal_is_empty(){return None}
  Some(if self.is_closing(){native_close_settle(effect,|effect,reply|match original.as_deref_mut(){Some(loan)=>self.close_original_into(loan,body,effect,reply),None=>self.close_into(body,effect,reply)})}else{native_close_settle(effect,|effect,reply|self.begin_close_into(effect,reply))}.map(progress))}
 fn slot_take(&mut self,pending:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<Step,OriginalReceivingPrimary>{self.take(pending,effect)}
 fn slot_reset(&mut self,frame:*mut Frame){$reset(self,frame)}
}
}}
slot_impls!(SharedFrame,reset_shared);
slot_impls!(OwnedFrame,reset_owned);
