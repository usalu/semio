//! 🛬️ One original Pack/SPR receiver feeds its native history, typed operations and replay initializer without cold replay.
use super::*;
use crate::{WindowConfigHistorySource,WindowConfigNativePairReceiving,WindowConfigPackSource};
use store::{ErasedSnapshotRetirement,ArtifactStoreInitializationAuthority};
use crate::store_owners::{WindowConfigInitialization,WindowConfigStore};
use semio_framework_job::{StepContext,OriginalTurnFailure,OriginalTurnPrimary,OriginalSourceBinding,OriginalConstructionDemand,OriginalConstructionAdmission,OriginalConstructionFailure,OriginalConstructionStatus,OriginalNativeReceivingOutcome,admit_original_construction,close_original_effect_step,close_original_retained_step,receive_original_retained_work,receive_original_receiving_work,JobOutcomeDescriptorSlot,JobOutcomeKind};
use semio_framework_value::{ReplyStash,retained_clone::RetainedOwnedProjectionAdmission,RetainedCloneSource,RetainedOwnedProjection,FactoryAuthority,RetainedWorkOutcome,RetainedWorkPoll,RetainedAllocationEffect,OriginalRetirementPoll,OriginalRetirementFailure,RetirementPollExit};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeConstructionStepOutcome,NativeConstructionStepResult,OriginalReceivingPrimary,NativeReceivingFailure};use semio_framework_value_native_decoding_loan::{NativeDecodeCloseControl, NativeRetirementDecodeControl};
use semio_os_store_codec_registry::native_snapshot::OriginalArtifactPairFailure;
use store::os_spr::history::{HistoryLog,HistoryEdit,HistoryOpMeta,HistoryMessage,RetainedHistoryFold};
use std::mem::{size_of,ManuallyDrop,MaybeUninit};
type FoldJob=protocol::HistoryFoldJob<'static,RetainedHistoryFold>;
type OperationReceiver<M>=Box<dyn semio_os_store_operation_wire::ArtifactOriginalOperationReceiving<M>>;
type Native<'a,'b>=NativeRetirementDecodeControl<'a,'b>;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<T>(),depth:1,..Default::default()}}
fn moved(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
fn fits(cx:&StepContext<'_>,d:RetirementDemand)->bool{crate::registry::fits(cx.retained_grant(),d)}
fn physical(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
/// 🏗️ Closes one effect-shaped cursor inside the context's own performed-work effect.
fn retire(cx:&mut StepContext<'_>,d:RetirementDemand,advance:impl FnOnce(&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<(),OriginalTurnFailure>{close_original_effect_step(cx,d,advance).map(|_|())}
fn settle_step(effect:&mut RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,ValueError>)->OriginalRetirementPoll{RetirementPollExit::settle(effect,result.map_err(RetirementPollExit::from))}
fn retire_unit(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce()->Result<(),ValueError>)->Result<(),OriginalTurnFailure>{retire(cx,d,|effect|settle_step(effect,run().map(|()|RetainedCloneStep::Progress(moved(d)))))}
fn grant_close(cx:&mut StepContext<'_>,d:RetirementDemand,advance:impl FnOnce(RetainedCloneGrant)->RetainedWorkOutcome)->Result<(),OriginalTurnFailure>{close_original_retained_step(cx,d,advance).map(|_|())}
/// 🛫️ Closes one cursor that needs the original retirement decoder next to its performed-work effect.
fn retire_native(cx:&mut StepContext<'_>,d:RetirementDemand,advance:impl FnOnce(&mut Native<'_,'_>,&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<(),OriginalTurnFailure>{
 if cx.retirement_should_yield()||!fits(cx,d){return Ok(())}
 let grant=RetainedCloneGrant{maximum_items:1,..cx.retained_grant()};
 let Some((polled,performed))=cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|native|Ok::<_,ValueError>(advance(native,effect))))? else{return Ok(())};
 let turn=match polled?{RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},RetainedWorkPoll::Complete(turn)=>turn};
 if performed>turn.work{return Err(invalid("original Window effect close performed more work than it settled").into())}
 receive_original_retained_work(cx,turn).map(|_|())
}
/// 📬️ Settles one finished receiving scope: its accepted physical spend is its receipt.
fn settled<R>(cx:&mut StepContext<'_>,scope:Option<OriginalNativeReceivingOutcome>,stepped:Option<Result<Option<R>,ValueError>>)->Result<Option<R>,OriginalTurnFailure>{
 let scope=scope.ok_or_else(||invalid("original Window receiving scope vanished"))?;cx.settle_receiving_scope()?;
 scope.into_result()?;
 Ok(stepped.ok_or_else(||invalid("original Window receiving step vanished"))??)
}
/// 🪡️ Runs one receiving action whose native work the decoder commits itself.
fn received<R>(cx:&mut StepContext<'_>,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<R,ValueError>)->Result<Option<R>,OriginalTurnFailure>{
 if cx.should_yield(){return Ok(None)}
 let(mut scope,mut stepped,mut committed)=(None,None,0);
 if !cx.with_native_receiving_work(&mut scope, Default::default(), |native,grant,work|{let before=native.actual_work();stepped=Some(run(native,grant,work).map(Some));committed=native.actual_work().saturating_sub(before);Ok(())})?{return Ok(None)}
 cx.consume_fuel(u64::try_from(committed).unwrap_or(u64::MAX));settled(cx,scope,stepped)
}
/// 🪙️ Runs one allocating receiving action inside the decoder's own performed-work effect.
fn effected<R>(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>)->Result<R,ValueError>)->Result<Option<R>,OriginalTurnFailure>{
 if !fits(cx,d){return Ok(None)}
 received(cx,|native,_,work|{
  let maximum=work.saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
  if maximum==0{return Ok(None)}
  native.with_allocated_effect(d,maximum,run)?.transpose()
 }).map(Option::flatten)
}
/// 🪙️ Runs one allocating receiving action inside the decoder's performed-work effect and posts its physical progress as the construction receipt.
fn effected_posted(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>)->Result<(),OriginalTurnFailure>{
 if cx.should_yield()||!fits(cx,d){return Ok(())}
 native_step(cx,|native,units|native.receive_construction_step_typed::<RetainedCloneProgress,OriginalReceivingPrimary>(d,|native,_|{
  let before=native.actual_work();let maximum=units.saturating_sub(1).saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
  let result=if maximum==0{Ok(Default::default())}else{native.with_allocated_effect(d,maximum,run).and_then(|turn|turn.transpose()).map(Option::unwrap_or_default)};
  let progress=result.as_ref().map_or_else(|error|error.retained_progress(),|progress|*progress);
  NativeConstructionStepResult{result:result.map_err(OriginalReceivingPrimary::from),progress,work:1+native.actual_work().saturating_sub(before)}
 }))
}
/// 🧾️ A construction step quotes its demand, runs against the decoder and posts its complete physical receipt.
fn native_step<T>(cx:&mut StepContext<'_>,run:impl FnOnce(&mut NativeDecodeControl<'_>,u64)->NativeConstructionStepOutcome<T,OriginalReceivingPrimary>)->Result<(),OriginalTurnFailure>{
 let mut scope:Option<OriginalNativeReceivingOutcome>=None;let mut stepped=None;
 if !cx.with_native_receiving_work(&mut scope, Default::default(), |native,_,units|{let outcome=run(native,units);let p=outcome.progress;let work=outcome.work;let result=NativeConstructionStepOutcome{result:outcome.result.map(|result|result.map(|_|RetainedCloneStep::Progress(p))),receipt_refusal:outcome.receipt_refusal,progress:p,work}.into_step_outcome().result;stepped=Some(RetainedWorkOutcome{result,work});Ok(())})?{return Ok(())}
 let scope=scope.ok_or_else(||invalid("original Window receiving scope vanished"))?;
 scope.into_result()?;
 let turn=stepped.ok_or_else(||invalid("original Window receiving step vanished"))?;
 let turn=RetainedWorkOutcome{work:turn.work,result:turn.result.map_err(|failure|match failure.primary{Some(primary)=>OriginalTurnPrimary::Receiving(primary),None=>OriginalTurnPrimary::Value(failure.receipt_refusal.unwrap_or_else(||invalid("original Window receiving step failed without a cause")).with_retained_progress(failure.progress))})};
 receive_original_receiving_work(cx,turn).map(|_|())
}
fn receive(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>)->Result<(),OriginalTurnFailure>{
 receive_progress(cx,d,|native,grant,_|run(native,grant))
}
/// 🎬️ Runs one window action with the work its actual receiving scope issued. Nested
/// decoder effects post their performed work alongside the parent construction.
pub fn receive_progress(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<RetainedCloneProgress,ValueError>)->Result<(),OriginalTurnFailure>{
 if cx.should_yield()||!fits(cx,d){return Ok(())}
 native_step(cx,|native,units|native.receive_construction_step_typed::<RetainedCloneProgress,OriginalReceivingPrimary>(d,|native,grant|{
  let before=native.actual_work();let result=run(native,grant,units.saturating_sub(1));
  let progress=result.as_ref().map_or_else(|error|error.retained_progress(),|progress|*progress);
  NativeConstructionStepResult{result:result.map_err(OriginalReceivingPrimary::from),progress,work:1+native.actual_work().saturating_sub(before)}
 }))
}
fn primary(failure:OriginalReceivingPrimary)->ValueError{failure.primary.or(failure.quote_refusal).or(failure.allocation_refusal).unwrap_or_else(||invalid("original Window receiver refused without a cause"))}
fn refused(failure:NativeReceivingFailure)->ValueError{let progress=failure.retained_progress();match failure{
 NativeReceivingFailure::Primary(failure)=>primary(failure),
 NativeReceivingFailure::ValueEffect(effect)=>effect.child.or(effect.producer_refusal).or(effect.work_refusal).unwrap_or_else(||primary(effect.receiving)),
 NativeReceivingFailure::RetirementEffect(effect)=>effect.child.map(OriginalRetirementFailure::into_value_error).or(effect.producer_refusal).or(effect.work_refusal).unwrap_or_else(||primary(effect.receiving)),
 NativeReceivingFailure::ReceivingEffect(effect)=>effect.child.map(primary).or(effect.producer_refusal).or(effect.work_refusal).unwrap_or_else(||primary(effect.receiving))
}.with_retained_progress(progress)}
/// 🪆️ Runs one nested receiving action under its own original turn, issued exactly what it quoted.
fn nested_receiving(cx:&mut StepContext<'_>,issued:RetainedCloneGrant,work:u64,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>)->Result<(),OriginalTurnFailure>{
 let mut scope:Option<semio_framework_job::OriginalNativeDecodeSource>=None;
 if !cx.with_native_receiving_exact_value(&mut scope,(issued,work+semio_framework_value::ORIGINAL_INVOCATION_WORK),|native,offered|Ok(run(native,offered).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))?{return Ok(())}
 nested_settled(cx,issued,scope)
}
/// 🚑️ Recovers one refused callback of a nested receiving action before its owner closes.
fn nested_recovery(cx:&mut StepContext<'_>,run:impl FnOnce(&mut Native<'_,'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>)->Result<(),OriginalTurnFailure>{
 let issued=cx.retained_grant();let work=cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
 if cx.retirement_should_yield()||work==0{return Ok(())}
 let mut scope:Option<semio_framework_job::OriginalNativeDecodeSource>=None;
 if !cx.with_native_retirement_receiving_value(&mut scope,(issued,work),|native,_,_|Ok(run(native).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))?{return Ok(())}
 nested_settled(cx,issued,scope)
}
/// 📬️ Posts the receipt and work of one nested turn, or returns its retained refusal.
fn nested_settled(cx:&mut StepContext<'_>,issued:RetainedCloneGrant,scope:Option<semio_framework_job::OriginalNativeDecodeSource>)->Result<(),OriginalTurnFailure>{
 let scope=scope.ok_or_else(||invalid("original Window nested receiving lost its Source outcome"))?;
 let progress=scope.retained_output().map_or_else(Default::default,|poll|poll.retained_progress());
 if scope.is_refused(){return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoderSource(scope),receipt_refusal:None,context_refusal:None,work_refusal:None})}
 let Ok(call)=scope.call else{return Err(invalid("original Window nested receiving lost its call").into())};
 match call.into_poll(){
  RetainedWorkPoll::Pending{work}=>{cx.consume_work(work);Ok(())},
  RetainedWorkPoll::Complete(turn)=>{let receipt=cx.consume_receiving_retained(issued,progress);cx.consume_work(turn.work);if let Err(failure)=turn.result{return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoder(failure),receipt_refusal:receipt.err(),context_refusal:None,work_refusal:None})}Ok(receipt?)}
 }
}
/// ♻️ Moves one owner into its controlled retirement, closes it and drops its empty frame.
fn close_owned<T:RetireOwned>(cx:&mut StepContext<'_>,slot:&mut Option<T>,owner:&mut Option<ControlledRetirement<T>>)->Result<(),OriginalTurnFailure>{
 if owner.as_ref().is_some_and(ControlledRetirement::terminal_is_empty){retire_unit(cx,header::<Option<ControlledRetirement<T>>>(),||{*owner=None;Ok(())})}
 else if let Some(open)=owner.as_mut(){let d=open.selected_demand(4096)?;retire(cx,d,|effect|open.step(4096,effect))}
 else if slot.is_some(){retire_unit(cx,header::<(T,Option<ControlledRetirement<T>>)>(),||match ControlledRetirement::new(slot.take().unwrap()){Ok(open)=>{*owner=Some(open);Ok(())},Err((error,original))=>{*slot=Some(original);Err(error)}})}
 else{Ok(())}
}
/// 🪙️ Runs one allocation-free same-turn unit and posts its receipt and one work unit once; `false` means nothing ran.
pub fn direct_unit(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>)->Result<bool,OriginalTurnFailure>{
 cx.original_source_parent()?;
 if d.capacity_bytes!=0||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0||!fits(cx,d){return Ok(false)}
 let progress=run(cx.retained_grant())?;cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(true)
}
/// 🏗️ One caller-resident construction frame, its unplaced unit output and every retained refusal survive across turns.
#[derive(Default)]
pub struct Construction{admission:OriginalConstructionAdmission,refusal:Option<OriginalConstructionFailure>,refusal_close:Option<ControlledRetirement<OriginalConstructionFailure>>,unit:Option<()>,resume:bool}
impl Construction{
 const EMPTY_FIELD_COUNT:usize=OriginalConstructionAdmission::EMPTY_FIELD_COUNT+4;
 fn empty_field_demand(index:usize,offset:usize,maximum:usize)->Result<usize,ValueError>{
  use semio_framework_value::initialization::absent_chunk_bytes;
  let n=OriginalConstructionAdmission::EMPTY_FIELD_COUNT;
  if index<n{return Ok(OriginalConstructionAdmission::empty_field_demand(index)?.copy_bytes)}
  let extent=match index-n{0=>size_of::<Option<OriginalConstructionFailure>>(),1=>size_of::<Option<ControlledRetirement<OriginalConstructionFailure>>>(),2=>size_of::<Option<()>>(),3=>return Ok(2*size_of::<bool>()),_=>return Err(invalid("vacant Window construction field index is invalid"))};
  absent_chunk_bytes(extent,offset,maximum)
 }
 unsafe fn initialize_empty_field(target:*mut Self,index:usize,offset:usize,bytes:usize)->Result<bool,ValueError>{
  use semio_framework_value::initialization::initialize_absent_field_at;
  let n=OriginalConstructionAdmission::EMPTY_FIELD_COUNT;
  if index<n{if offset!=0{return Err(invalid("vacant admission field offset is invalid"))}unsafe{OriginalConstructionAdmission::initialize_empty_field(std::ptr::addr_of_mut!((*target).admission),index,bytes)?};return Ok(true)}
  unsafe{match index-n{
   0=>initialize_absent_field_at(std::ptr::addr_of_mut!((*target).refusal),offset,bytes),
   1=>initialize_absent_field_at(std::ptr::addr_of_mut!((*target).refusal_close),offset,bytes),
   2=>initialize_absent_field_at(std::ptr::addr_of_mut!((*target).unit),offset,bytes),
   3 if offset==0&&bytes==2*size_of::<bool>()=>{std::ptr::addr_of_mut!((*target).resume).write(false);Ok(true)},
   _=>Err(invalid("vacant Window construction field quote is invalid")),
  }}
 }
 pub fn resume(&self)->bool{self.resume}
 pub fn refused(&self)->bool{self.refusal.is_some()||self.refusal_close.is_some()}
 pub fn terminal_is_empty(&self)->bool{self.admission.terminal_is_empty()&&self.refusal.is_none()&&self.refusal_close.is_none()&&self.unit.is_none()&&!self.resume}
 /// 🏗️ Runs one same-turn construction; `true` means its output is placed and its attempt is reset.
 pub fn run<O>(&mut self,cx:&mut StepContext<'_>,output:&mut Option<O>,d:RetirementDemand,construct:impl FnOnce(RetainedCloneGrant,&mut Option<usize>)->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{
  if self.refused(){return Err(invalid("original Window construction was refused").into())}
  let resume=&mut self.resume;
  let status=admit_original_construction(cx,output,&mut self.admission,physical(d),1,|scope,actual|{*resume=true;let grant=scope.retained_grant();let result=construct(grant,actual).map(|(value,progress)|{if actual.is_none()&&progress.retained_capacity_bytes!=0{*actual=Some(progress.retained_capacity_bytes)}(value,progress)});RetainedWorkOutcome{result,work:1}})?;
  match status{
   OriginalConstructionStatus::Ready=>{let reset=self.admission.reset_step(cx)?;if reset{self.resume=false}Ok(reset)}
   OriginalConstructionStatus::Pending=>Ok(false),
   OriginalConstructionStatus::Failed=>{let refusal=self.admission.failure_refusal("saved Window");if !self.admission.take_failure_into_step(&mut self.refusal,cx)?{return Ok(false)}self.resume=false;Err(refusal.into())}
  }
 }
 pub fn run_unit(&mut self,cx:&mut StepContext<'_>,d:RetirementDemand,construct:impl FnOnce(RetainedCloneGrant,&mut Option<usize>)->Result<((),RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{
  let mut unit=self.unit.take();let done=self.run(cx,&mut unit,d,construct);self.unit=if matches!(done,Ok(true)){None}else{unit};done
 }
 /// 🔁️ Finishes a construction whose constructor already ran; its output was placed before the first resume.
 pub fn settle(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.run_unit(cx,RetirementDemand::default(),|_,_|Err(invalid("original Window construction resumed without its constructor")))}
 /// ♻️ Settles a pending attempt, retires its refusal and releases the frame.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.resume{if let Err(error)=self.settle(cx){if self.refusal.is_none(){return Err(error)}}return Ok(false)}
  if self.refused(){close_owned(cx,&mut self.refusal,&mut self.refusal_close)?;return Ok(false)}
  if self.admission.take_failure_into_step(&mut self.refusal,cx)?{return Ok(false)}
  if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}
  Ok(true)
 }
}
/// 🎟️ The caller keeps this resident from the first actor lease until the Window load is born and settled.
#[derive(Default)]
pub struct WindowConfigLoadAdmission {
    construction: Construction,
    actor: Option<protocol::ActorId>,
    actor_close: Option<ControlledRetirement<protocol::ActorId>>,
    frame: Option<WindowLoadFrame>,
    settled: bool,
}
impl WindowConfigLoadAdmission{
    pub fn terminal_is_empty(&self) -> bool {
        self.construction.terminal_is_empty() && self.actor.is_none() && self.actor_close.is_none() && self.frame.is_none()
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.construction.close(cx)? { return Ok(false); }
        if let Some(frame) = self.frame.as_ref() {
            if !frame.binding.matches(cx) {
                return Err(invalid("saved Window frame close changed its original mounted source").into());
            }
            let demand = RetirementDemand { release_bytes: std::mem::size_of_val(frame.storage.as_ref()), ..header::<Option<WindowLoadFrame>>() };
            retire_unit(cx, demand, || { self.frame = None; Ok(()) })?;
            return Ok(false);
        }
        if self.actor.is_some() || self.actor_close.is_some() {
            close_owned(cx, &mut self.actor, &mut self.actor_close)?;
            return Ok(false);
        }
        self.settled = false;
        Ok(true)
    }
}
#[derive(semio_framework_value::RetireOwned)]
struct Pending<M:RetireOwned+Send+Sync+'static>{id:String,actor:Option<protocol::ActorId>,line:Option<String>,forwards:Vec<M>,inverse:semio_framework_value_persistent::list::PagedList<M,{usize::MAX}>,metadata:Vec<protocol::MutationMeta>,verb:Option<String>,started:String,finished:Option<String>,messages:Vec<protocol::MutationMessage>,message_id:String}
impl<M:RetireOwned+Send+Sync+'static> Default for Pending<M>{fn default()->Self{Self{id:String::new(),actor:None,line:None,forwards:Vec::new(),inverse:Default::default(),metadata:Vec::new(),verb:None,started:String::new(),finished:None,messages:Vec::new(),message_id:String::new()}}}
#[derive(semio_framework_value::RetireOwned)]
struct Sources<P:RetireOwned+Send+Sync+'static,M:RetireOwned+Send+Sync+'static>{wire:Option<WindowConfigPackSource>,pack:Option<Vec<u8>>,initial:Option<P>,history:Option<HistoryLog>,fold:Option<RetainedHistoryFold>,transition_rows:Option<std::collections::VecDeque<protocol::MutationEnvelope>>,edit:Option<HistoryEdit>,pending:Pending<M>,operation:Option<M>,metadata:Option<HistoryOpMeta>,typed_meta:Option<protocol::MutationMeta>,schema:Option<String>,expected:Option<String>,actor:Option<protocol::ActorId>,failure:Option<OriginalArtifactPairFailure>}
impl<P:RetireOwned+Send+Sync+'static,M:RetireOwned+Send+Sync+'static> Sources<P,M>{
 fn empty()->Self{Self{wire:None,pack:None,initial:None,history:None,fold:None,transition_rows:None,edit:None,pending:Default::default(),operation:None,metadata:None,typed_meta:None,schema:None,expected:None,actor:None,failure:None}}
 semio_framework_value::initialization::original_empty_fields!(EMPTY_FIELDS,empty_field_demand,initialize_empty_field;
  wire=None,pack=None,fold=None,transition_rows=None,edit=None,pending=Default::default(),metadata=None,typed_meta=None,schema=None,expected=None,actor=None
 );
}
pub struct TypedWindowConfigPackLoad<O:WindowConfigOwner>{
 pub candidate_authority:Option<WindowConfigAuthorityIdentity>,pub candidate:ManuallyDrop<Option<WindowConfigPartition<O>>>,pub displaced:ManuallyDrop<Option<WindowConfigPartition<O>>>,
 pub window_id:ManuallyDrop<Option<String>>,pub window_kind_id:ManuallyDrop<Option<String>>,pub registry_lifetime:u64,pub partition_generation:Option<u64>,pub phase:WindowConfigPackLoadPhase,pub diagnostic:Option<WindowConfigPackLoadDiagnostic>,pub completed_bytes:u64,pub total_bytes:u64,pub registry_address:Option<semio_framework_value::SharedUtf8>,pub registry_inserting:bool,pub committed:bool,
 sources:ManuallyDrop<Sources<O::State,O::Mutation>>,sources_close:Option<ControlledRetirement<Sources<O::State,O::Mutation>>>,pair:Option<Box<dyn WindowConfigNativePairReceiving<O::State>>>,history_source:Option<WindowConfigHistorySource>,fold_job:Option<FoldJob>,initializer:Option<Box<WindowConfigInitialization<O>>>,outcome:JobOutcomeDescriptorSlot,construction:Construction,wire:Option<RetainedCloneSource<Vec<u8>>>,wire_admission:Option<semio_framework_value::retained_clone::RetainedCloneSourceAdmission<Vec<u8>,Vec<u8>,()>>,wire_projection:Option<RetainedOwnedProjection<Vec<u8>>>,wire_projecting:RetainedOwnedProjectionAdmission<Vec<u8>>,wire_reply:ReplyStash<ValueError>,wire_take_reply:ReplyStash<ValueError>,receiver:Option<OperationReceiver<O::Mutation>>,factory:Option<std::sync::Arc<dyn store::ArtifactOwnedValueRetirementFactory<O::Mutation>>>,factory_close:Option<FactoryAuthority>,metadata_close:Option<ControlledRetirement<(Option<String>,Option<String>,Option<semio_framework_value::SharedUtf8>)>>,pair_failure_close:Option<ControlledRetirement<OriginalArtifactPairFailure>>,binding:OriginalSourceBinding,digest:Option<[u8;32]>,stage:u8,edit_index:usize,operation_index:usize,metadata_phase:u8,taking_operation:bool,dependency_index:usize,message_index:usize,ready:bool,closing:bool,terminal:bool,stall_note:u64,
}

/// 🧱️ The frame contains only empty fields until the final paid placement of the original inputs.
struct WindowLoadFrame {
    storage: Box<dyn Any + Send>,
    binding: OriginalSourceBinding,
    field: usize,
    offset: usize,
}

impl<O: WindowConfigOwner> TypedWindowConfigPackLoad<O> {
    semio_framework_value::initialization::original_empty_fields!(
        EMPTY_FIELDS, empty_field_demand, initialize_empty_field;
        phase = WindowConfigPackLoadPhase::EnvelopeIdentity,
        diagnostic = None,
        completed_bytes = 0,
        registry_address = None,
        registry_inserting = false,
        committed = false,
        pair = None,
        history_source = None,
        fold_job = None,
        initializer = None,
        outcome = JobOutcomeDescriptorSlot::empty(),
        wire = None,
        wire_admission = None,
        wire_projection = None,
        wire_projecting = Default::default(),
        wire_reply = Default::default(),
        wire_take_reply = Default::default(),
        receiver = None,
        factory = None,
        factory_close = None,
        metadata_close = None,
        pair_failure_close = None,
        digest = None,
        stage = 0,
        stall_note = 0,
        edit_index = 0,
        operation_index = 0,
        metadata_phase = 0,
        taking_operation = false,
        dependency_index = 0,
        message_index = 0,
        ready = false,
        closing = false,
        terminal = false
    );
}

impl WindowLoadFrame {
    fn complete<O: WindowConfigOwner>(&self) -> bool {
        self.field == 7 + Construction::EMPTY_FIELD_COUNT + Sources::<O::State,O::Mutation>::EMPTY_FIELDS + TypedWindowConfigPackLoad::<O>::EMPTY_FIELDS
    }

    fn initialize_next<O: WindowConfigOwner>(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        use semio_framework_value::initialization::{absent_chunk_bytes, initialize_absent_field_at};
        type Load<O> = TypedWindowConfigPackLoad<O>;
        type LoadSources<O> = Sources<<O as WindowConfigOwner>::State, <O as WindowConfigOwner>::Mutation>;
        let target = self.storage.downcast_mut::<MaybeUninit<Load<O>>>()
            .ok_or_else(|| invalid("saved Window frame differs from its registered vocabulary"))?.as_mut_ptr();
        let sources = unsafe { std::ptr::addr_of_mut!((*target).sources).cast::<LoadSources<O>>() };
        let cursor_bytes = size_of::<(usize, usize)>();
        let remaining = cx.retained_grant().maximum_copy_bytes.saturating_sub(cursor_bytes);
        let absence_size = match self.field {
            0 | 1 => Some(size_of::<Option<WindowConfigPartition<O>>>()),
            2 => Some(size_of::<Option<ControlledRetirement<LoadSources<O>>>>()),
            3 => Some(size_of::<Option<O::State>>()),
            4 => Some(size_of::<Option<HistoryLog>>()),
            5 => Some(size_of::<Option<O::Mutation>>()),
            6 => Some(size_of::<Option<OriginalArtifactPairFailure>>()),
            _ => None,
        };
        let copy_bytes = match absence_size {
            Some(extent) => absent_chunk_bytes(extent, self.offset, remaining)?,
            None if self.field < 7 + Construction::EMPTY_FIELD_COUNT => Construction::empty_field_demand(self.field - 7,self.offset,remaining)?,
            None if self.field < 7 + Construction::EMPTY_FIELD_COUNT + LoadSources::<O>::EMPTY_FIELDS => LoadSources::<O>::empty_field_demand(self.field - 7 - Construction::EMPTY_FIELD_COUNT)?.copy_bytes,
            None => Load::<O>::empty_field_demand(self.field - 7 - Construction::EMPTY_FIELD_COUNT - LoadSources::<O>::EMPTY_FIELDS)?.copy_bytes,
        };
        if remaining == 0 { return Ok(false); }
        let demand = RetirementDemand { copy_bytes: copy_bytes + cursor_bytes, depth: 1, ..Default::default() };
        if demand.copy_bytes > cx.original_turn_ceiling().0.maximum_copy_bytes {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "saved Window field exceeds the mounted copy ceiling").into());
        }
        direct_unit(cx, demand, |_| {
            let complete = unsafe {
                match self.field {
                    0 => initialize_absent_field_at(std::ptr::addr_of_mut!((*target).candidate).cast::<Option<WindowConfigPartition<O>>>(), self.offset, copy_bytes),
                    1 => initialize_absent_field_at(std::ptr::addr_of_mut!((*target).displaced).cast::<Option<WindowConfigPartition<O>>>(), self.offset, copy_bytes),
                    2 => initialize_absent_field_at(std::ptr::addr_of_mut!((*target).sources_close), self.offset, copy_bytes),
                    3 => initialize_absent_field_at(std::ptr::addr_of_mut!((*sources).initial), self.offset, copy_bytes),
                    4 => initialize_absent_field_at(std::ptr::addr_of_mut!((*sources).history), self.offset, copy_bytes),
                    5 => initialize_absent_field_at(std::ptr::addr_of_mut!((*sources).operation), self.offset, copy_bytes),
                    6 => initialize_absent_field_at(std::ptr::addr_of_mut!((*sources).failure), self.offset, copy_bytes),
                    index if index < 7 + Construction::EMPTY_FIELD_COUNT => Construction::initialize_empty_field(std::ptr::addr_of_mut!((*target).construction),index - 7,self.offset,copy_bytes),
                    index if index < 7 + Construction::EMPTY_FIELD_COUNT + LoadSources::<O>::EMPTY_FIELDS => LoadSources::<O>::initialize_empty_field(sources, index - 7 - Construction::EMPTY_FIELD_COUNT, self.offset, copy_bytes),
                    index => Load::<O>::initialize_empty_field(target, index - 7 - Construction::EMPTY_FIELD_COUNT - LoadSources::<O>::EMPTY_FIELDS, self.offset, copy_bytes),
                }?
            };
            if complete {
                self.field += 1;
                self.offset = 0;
            } else {
                self.offset += copy_bytes;
            }
            Ok(moved(demand))
        })
    }
}
fn close_fold(cx:&mut StepContext<'_>,job:&mut FoldJob,d:RetirementDemand)->Result<(),OriginalTurnFailure>{
 cx.with_native_retirement(|native|Ok::<_,ValueError>(job.validate_original(native)))??;
 retire(cx,d,|effect|job.close_step(4096,effect))
}
fn pair_failure_demand()->RetirementDemand{header::<(OriginalArtifactPairFailure,Option<OriginalArtifactPairFailure>)>()}
fn pair_body(cx:&StepContext<'_>)->Option<usize>{cx.retained_grant().maximum_copy_bytes.checked_sub(pair_failure_demand().copy_bytes).filter(|body|*body>0).map(|body|body.min(4096))}
fn pair_child_grant(mut grant:RetainedCloneGrant)->RetainedCloneGrant{grant.maximum_copy_bytes-=pair_failure_demand().copy_bytes;grant}
fn pair_error(slot:&mut Option<OriginalArtifactPairFailure>,error:OriginalArtifactPairFailure)->ValueError{
 assert!(slot.is_none(),"complete pair failure destination must be vacant before its producer runs");let mut progress=error.progress;progress.copied_bytes=progress.copied_bytes.checked_add(pair_failure_demand().copy_bytes).expect("prequoted pair failure copy fits");*slot=Some(error);invalid("original Window Pack/SPR receiving refused; complete cause remains retained").with_retained_progress(progress)
}
thread_local!{static PAIR_QUOTE:std::cell::Cell<(usize,usize,usize,usize,usize)>=const{std::cell::Cell::new((0,0,0,0,0))};}
/// 🔬️ The last pair quote the stage-1 gate judged, for stall diagnostics.
pub fn diagnostic_pair_quote()->(usize,usize,usize,usize,usize){PAIR_QUOTE.with(std::cell::Cell::get)}
fn pair_demand(cx:&mut StepContext<'_>,slot:&mut Option<OriginalArtifactPairFailure>,query:impl FnOnce(&mut dyn NativeDecodeCloseControl)->Result<RetirementDemand,OriginalArtifactPairFailure>)->Result<Option<RetirementDemand>,OriginalTurnFailure>{
 if cx.retirement_should_yield()||slot.is_some()||!fits(cx,pair_failure_demand()){return Ok(None)}
 match cx.with_native_retirement(|native|Ok::<_,ValueError>(query(native)))?{Ok(demand)=>{let mut total=demand;total.copy_bytes=total.copy_bytes.checked_add(pair_failure_demand().copy_bytes).ok_or_else(||invalid("pair failure capture quote overflow"))?;PAIR_QUOTE.with(|quote|quote.set((total.copy_bytes,total.capacity_bytes,total.release_bytes,total.depth,total.copy_bytes)));Ok(fits(cx,total).then_some(demand))},Err(error)=>{let diagnostic=pair_error(slot,error);cx.consume_retained(diagnostic.retained_progress())?;cx.consume_fuel(1);Err(diagnostic.into())}}
}
/// 🧾️ A stored pair failure pays its prequoted capture copy once after the action that produced it.
fn captured(cx:&mut StepContext<'_>,fault:&Option<OriginalArtifactPairFailure>,ran:Result<(),OriginalTurnFailure>)->Result<(),OriginalTurnFailure>{
 let posted=if fault.is_some(){cx.consume_retained(RetainedCloneProgress{copied_bytes:pair_failure_demand().copy_bytes,..Default::default()})}else{Ok(())};ran?;Ok(posted?)
}
fn vacant_edit()->HistoryEdit{HistoryEdit{id:String::new(),actor:None,started_at:String::new(),finished_at:None,verb:None,line:None,ops:Default::default(),inverse:Default::default(),meta:None,lane:None}}
fn vacant_message()->HistoryMessage{HistoryMessage{level:0,code:String::new(),message:String::new(),target:Vec::new(),op_index:None}}
impl<O:WindowConfigOwner> TypedWindowConfigPackLoad<O>{
 pub fn diagnostic_stage(&self)->u64{self.stage as u64}
 pub fn diagnostic_stall(&self)->String{format!("last pair quote {:?}; gate {} copy {} capacity {} flags {}",diagnostic_pair_quote(),self.stall_note&0xff,(self.stall_note>>8)&0xffffff,(self.stall_note>>32)&0xfffffff,self.stall_note>>60)}
 pub fn progress_now(&self)->WindowConfigPackLoadProgress{WindowConfigPackLoadProgress{phase:self.phase,completed_bytes:self.completed_bytes.min(self.total_bytes),total_bytes:self.total_bytes}}
 pub fn pending(&self)->WindowConfigPackLoadStep{WindowConfigPackLoadStep::Pending(self.progress_now())}
 pub fn reject_stale(&mut self)->WindowConfigPackLoadStep{self.reject(WindowConfigPackLoadDiagnostic::Stale)}
 pub fn reject(&mut self,d:WindowConfigPackLoadDiagnostic)->WindowConfigPackLoadStep{let d=*self.diagnostic.get_or_insert(d);self.phase=WindowConfigPackLoadPhase::RetiringRejectedCandidate;self.closing=true;WindowConfigPackLoadStep::Rejected(d)}
 fn refuse(&mut self,error:OriginalTurnFailure)->OriginalTurnFailure{self.diagnostic.get_or_insert(WindowConfigPackLoadDiagnostic::Replay);self.closing=true;error}
 /// 🪙️ Runs one quoted unit: a construction while open, a funded retirement while closing; the closure may set the allocation marker.
 fn paid_actual(&mut self,cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut Self,RetainedCloneGrant,&mut Option<usize>)->Result<RetainedCloneProgress,ValueError>)->Result<(),OriginalTurnFailure>{
  if self.closing{return retire(cx,d,|effect|{let grant=effect.grant();let mut actual=None;settle_step(effect,run(self,grant,&mut actual).map(RetainedCloneStep::Progress))})}
  let mut construction=std::mem::take(&mut self.construction);
  let done=construction.run_unit(cx,d,|grant,actual|run(self,grant,actual).map(|progress|((),progress)));
  self.construction=construction;done.map(|_|()).map_err(|error|self.refuse(error))
 }
 fn paid_with(&mut self,cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut Self,RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>)->Result<(),OriginalTurnFailure>{self.paid_actual(cx,d,|this,grant,_|run(this,grant))}
 fn paid(&mut self,cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut Self)->Result<(),ValueError>)->Result<(),OriginalTurnFailure>{self.paid_actual(cx,d,|this,_,_|run(this).map(|()|moved(d)))}
 fn settle(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{self.construction.settle(cx).map(|_|()).map_err(|error|self.refuse(error))}
 /// 📦️ Admits the original wire alias chain; the ready output moves through a construction, every allocating phase through the decoder's effect.
 fn wire_step(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let admission=self.wire_admission.as_mut().ok_or_else(||invalid("native saved Window operation wire admission absent"))?;
  let phase=admission.phase();
  if self.closing&&phase!="ready"{
   if admission.projection_result()==Some(true){
    return retire(cx,admission.discard_projection_demand(),|effect|{let turn=admission.discard_projection(effect);settle_step(effect,turn.result)});
   }
   let demand=admission.next_return_demand()?;
   let edit=self.sources.edit.as_mut().ok_or_else(||invalid("native saved Window operation source is absent"))?;
   let rows=if self.stage==14{&mut edit.ops}else{&mut edit.inverse};
   let payload=&mut rows.get_mut(self.operation_index).ok_or_else(||invalid("native saved Window operation ordinal absent"))?.binary;
   if payload.is_some(){return Err(invalid("native saved Window operation return place is occupied").into())}
   retire(cx,demand,|effect|{
    let mut returned=None;
    let turn=admission.return_inputs(&mut returned,effect);
    if let Some((bytes,()))=returned{*payload=Some(bytes);}
    settle_step(effect,turn.result)
   })?;
  }else{
   let demand=match phase{"ready"=>admission.take_output_demand(),"projectionStart"=>admission.owned_projection_demand()?,_=>admission.next_demand()?};
   let wire=&mut self.wire;
   let mut advance=|effect:&mut RetainedAllocationEffect<'_>|match phase{
    "ready"=>admission.take_output(wire,effect).result,
    "projectionStart"=>admission.project_owned(effect).result,
    _=>admission.advance(effect).result,
   };
   if self.closing{retire(cx,demand,|effect|{let result=advance(effect);settle_step(effect,result)})?;}
   else{effected_posted(cx,demand,|_,effect|advance(effect).map(|step|step.progress()))?;}
  }
  if admission.terminal_is_empty(){self.wire_admission=None;}
  Ok(())
 }
 fn advance_native(&mut self,cx:&mut StepContext<'_>)->Result<WindowConfigPackLoadStep,OriginalTurnFailure>{if !self.binding.matches(cx){return Err(invalid("saved Window load changed its original mounted source").into())}if self.closing||cx.is_cancelled(){return Ok(self.reject(WindowConfigPackLoadDiagnostic::Cancelled))}if self.sources.failure.is_some()||self.construction.refused(){return Ok(self.reject(WindowConfigPackLoadDiagnostic::Replay))}if self.diagnostic.is_some(){return Ok(WindowConfigPackLoadStep::Rejected(self.diagnostic.unwrap()))}if cx.should_yield(){return Ok(self.pending())}
  if self.construction.resume(){self.settle(cx)?;return Ok(self.pending())}
  match self.stage{
   0=>{let mut d=O::native_pair_demands()?;d.copy_bytes=d.copy_bytes.checked_add(pair_failure_demand().copy_bytes).ok_or_else(||invalid("pair failure capture quote overflow"))?;if !fits(cx,d){return Ok(self.pending())}let sources=&mut*self.sources;let(pack,spr)=sources.wire.as_ref().unwrap().pair()?;let pair=&mut self.pair;let fault=&mut sources.failure;let bytes=u32::try_from(spr.len()).map_err(|_|invalid("saved Window SPR exceeds original file policy"))?;let mut limits=protocol::PackLimits::default();limits.max_file_len=O::MAXIMUM_PUBLICATION_BYTES as u64;receive(cx,d,|native,grant|O::admit_native_pair(pack,spr,limits,window_config_history_limits(bytes),native,pair_child_grant(grant),pair).map_err(|error|pair_error(fault,error)))?;if self.pair.is_some(){self.stage=1;self.phase=WindowConfigPackLoadPhase::PackReplay;}}
   1=>{let sources=&mut*self.sources;let(pack,spr)=sources.wire.as_ref().unwrap().pair()?;let pair=self.pair.as_mut().unwrap();let fault=&mut sources.failure;let Some(body)=pair_body(cx)else{self.stall_note=1;return Ok(self.pending())};let Some(d)=pair_demand(cx,fault,|native|pair.demands(pack,spr,native,body))?else{self.stall_note=2|(pair_failure_demand().copy_bytes as u64)<<8|u64::from(cx.retirement_should_yield())<<60|u64::from(fault.is_some())<<61;return Ok(self.pending())};self.stall_note=3|(d.copy_bytes as u64)<<8|(d.capacity_bytes as u64)<<32;
    if let Some((work,items))=pair.nested_work(pack,body,cx.fuel_remaining()).map_err(|error|pair_error(fault,error))?{
     if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(),d)||cx.fuel_remaining()<work+semio_framework_value::ORIGINAL_INVOCATION_WORK{return Ok(self.pending())}
     let issued=RetainedCloneGrant{maximum_items:items.max(1),maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
     nested_receiving(cx,issued,work,|native,offered|pair.step_nested(pack,native,body,work,offered))?;
    }else{let ran=effected_posted(cx,d,|native,effect|pair.step(pack,spr,native,body,effect).result.map_err(|error|pair_error(fault,error)));captured(cx,&sources.failure,ran)?;}
    if pair.is_ready(){self.digest=pair.pack_digest();self.stage=2;self.completed_bytes=pack.len()as u64+spr.len()as u64;self.phase=WindowConfigPackLoadPhase::HistoryReplay;}}
   2=>{let sources=&mut*self.sources;let(pack,spr)=sources.wire.as_ref().unwrap().pair()?;let pair=self.pair.as_mut().unwrap();let source=&mut self.history_source;native_step(cx,|native,_|pair.admit_history_source(pack,spr,source,native))?;if self.history_source.is_some(){self.stage=3;}}
   3=>{let sources=&mut*self.sources;let(pack,spr)=sources.wire.as_ref().unwrap().pair()?;let pair=self.pair.as_mut().unwrap();let initial=&mut sources.initial;receive(cx,header::<O::State>(),|native,grant|pair.take_genesis_into(pack,spr,initial,&*native,grant))?;if self.sources.initial.is_some(){self.stage=4;}}
   4=>{if self.close_pair(cx)?{self.stage=5;}}
   5=>{let source=self.history_source.as_ref().unwrap();let history=source.history().unwrap();if history.schema!=O::SCHEMA||Some(history.doc_id.as_str())!=self.sources.expected.as_deref()||history.composition.is_some()||!history.conflicts.is_empty(){return Ok(self.reject(WindowConfigPackLoadDiagnostic::InnerIdentity))}let output=&mut self.fold_job;native_step(cx,|native,_|source.admit_fold(protocol::HistoryShape::Config,output,native))?;if self.fold_job.is_some(){self.stage=6;}}
   6=>{let job=self.fold_job.as_mut().unwrap();native_step(cx,|native,_|job.step_original(native,4096,1))?;if job.original_rejection_ready(){return Ok(self.reject(WindowConfigPackLoadDiagnostic::Replay))}if job.original_output_ready(){self.stage=7;}}
   7=>{let job=self.fold_job.as_mut().unwrap();let output=&mut self.sources.fold;native_step(cx,|native,_|job.take_original_output(output,native))?;if self.sources.fold.is_some(){self.stage=8;}}
   8=>{let job=self.fold_job.as_mut().unwrap();if !job.terminal_is_empty(){let d=job.next_original_close_demand(4096)?;close_fold(cx,job,d)?;}else{self.paid(cx,header::<Option<FoldJob>>(),|this|{this.fold_job=None;this.stage=9;Ok(())})?;}}
   9=>{let source=self.history_source.as_mut().unwrap();let output=&mut self.sources.history;native_step(cx,|native,_|source.take_history(output,native))?;if self.sources.history.is_some(){self.stage=10;}}
   10=>{self.paid(cx,header::<Option<WindowConfigHistorySource>>(),|this|{if !this.history_source.as_ref().unwrap().terminal_is_empty(){return Err(invalid("original Window history root still has live fold aliases"))}this.history_source=None;this.stage=11;Ok(())})?;}
   11=>{
    if self.sources.pack.is_none(){let wire=self.sources.wire.as_ref().unwrap();let(pack,_)=wire.pair()?;let pair=matches!(wire,WindowConfigPackSource::Pair(_));let bytes=pack.len();let d=RetirementDemand{capacity_bytes:if pair{0}else{bytes},..header::<Vec<u8>>()};self.paid(cx,d,|this|{this.sources.pack=if pair{this.sources.wire.as_mut().unwrap().take_pair_pack()}else{let mut pack=Vec::new();pack.try_reserve_exact(bytes).map_err(|_|invalid("original framed Window genesis destination refused"))?;Some(pack)};Ok(())})?;return Ok(self.pending())}
    if matches!(self.sources.wire.as_ref().unwrap(),WindowConfigPackSource::Framed(_)){let(pack,_)=self.sources.wire.as_ref().unwrap().pair()?;let start=self.sources.pack.as_ref().unwrap().len();if start<pack.len(){let count=(pack.len()-start).min(4096);let d=RetirementDemand{copy_bytes:count,depth:1,..Default::default()};self.paid(cx,d,|this|{let sources=&mut*this.sources;let(pack,_)=sources.wire.as_ref().unwrap().pair()?;sources.pack.as_mut().unwrap().extend_from_slice(&pack[start..start+count]);Ok(())})?;return Ok(self.pending())}}
    if self.initializer.is_none(){let d=WindowConfigInitialization::<O>::awaiting_envelope_birth_demands();let(operation,generation)=(cx.operation(),cx.generation());self.paid(cx,d,|this|{let actor=this.sources.actor.take().ok_or_else(||invalid("original initializer birth requires its actor"))?;let storage=Box::<WindowConfigInitialization<O>>::new_uninit();this.initializer=Some(Box::write(storage,WindowConfigInitialization::<O>::awaiting_envelope(O::SCHEMA,operation,generation,actor)));Ok(())})?;return Ok(self.pending())}
    let birth=store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis::<O::State>::verified_pack_birth_demand()?;let d=RetirementDemand{copy_bytes:4*size_of::<store::os_store::store_schema::ArtifactEnvelopeOwners<O::State,O::Mutation>>(),capacity_bytes:birth.capacity_bytes,depth:2,..Default::default()};let(_,_,replay,conflicts)=self.sources.fold.as_ref().unwrap();if !replay.is_empty()||!conflicts.is_empty(){return Err(invalid("Config original fold returned document replay or conflicts").into())}
    self.paid_with(cx,d,|this,grant|{let initial=this.sources.initial.take().unwrap();let pack=this.sources.pack.take().unwrap();let(genesis,mut receipt)=match store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis::admit_verified_pack(initial,pack,this.digest.unwrap(),grant){Ok(result)=>result,Err((error,initial,pack))=>{this.sources.initial=Some(initial);this.sources.pack=Some(pack);return Err(error)}};let envelope=store::os_store::document_materialize::empty_document_envelope_from_genesis_owners(this.sources.schema.take().unwrap(),this.sources.expected.take().unwrap(),genesis,None);let mut owners=envelope.into_owners();owners.history_shape=protocol::HistoryShape::Config;let(fold,transitions,_,_)=this.sources.fold.as_mut().unwrap();owners.cursor.as_mut().unwrap().checkpoint_id=fold.checkpoint.take();let _=transitions;let envelope=store::os_store::store_schema::ArtifactEnvelope::from_owners(owners);match this.initializer.as_mut().unwrap().receive_original_envelope(envelope){Ok(())=>{},Err(_)=>unreachable!("saved Window load retains its pending initializer exclusively until envelope admission")};this.stage=12;receipt.copied_bytes=d.copy_bytes;receipt.retained_capacity_bytes=d.capacity_bytes;Ok(receipt)})?;}
   12=>{let envelope=self.initializer.as_mut().ok_or_else(||invalid("window config initializer is absent"))?.envelope.as_mut().ok_or_else(||invalid("window config envelope is absent"))?;if !envelope.document_admission_is_complete(){let d=envelope.document_admission_demands()?;self.paid_with(cx,d,|this,grant|this.initializer.as_mut().unwrap().envelope.as_mut().unwrap().admit_document_next(grant))?;}else{self.stage=25;self.operation_index=0;self.phase=WindowConfigPackLoadPhase::StoreHydration;}}
   25=>{if self.sources.transition_rows.is_none(){self.paid(cx,header::<(Vec<protocol::MutationEnvelope>,std::collections::VecDeque<protocol::MutationEnvelope>)>(),|this|{this.sources.transition_rows=Some(std::mem::take(&mut this.sources.fold.as_mut().unwrap().1).into());Ok(())})?;}else if self.sources.transition_rows.as_ref().unwrap().is_empty(){self.paid(cx,header::<(u8,usize)>(),|this|{this.stage=23;this.operation_index=0;Ok(())})?;}else{let d=self.initializer.as_ref().unwrap().envelope.as_ref().unwrap().transitions.owned_row_admission_demands();self.paid_with(cx,d,|this,grant|{let rows=this.sources.transition_rows.as_mut().unwrap();this.initializer.as_mut().unwrap().envelope.as_mut().unwrap().transitions.admit_deque_front(rows,grant)})?;}}
   23|24=>{let fold=&self.sources.fold.as_ref().unwrap().0;let ids=if self.stage==23{&fold.applied}else{&fold.redo};if self.operation_index==ids.len(){self.stage=if self.stage==23{24}else{13};self.operation_index=0;return Ok(self.pending())}let cursor=self.initializer.as_ref().unwrap().envelope.as_ref().unwrap().cursor.as_ref().unwrap();let stack=if self.stage==23{&cursor.applied_edit_ids}else{&cursor.redo_edit_ids};let d=RetirementDemand{capacity_bytes:stack.next_push_allocation_bytes(),depth:2,..header::<(String,usize)>()};self.paid(cx,d,|this|{let fold=&mut this.sources.fold.as_mut().unwrap().0;let ids=if this.stage==23{&mut fold.applied}else{&mut fold.redo};let original=std::mem::take(&mut ids[this.operation_index]);let cursor=this.initializer.as_mut().unwrap().envelope.as_mut().unwrap().cursor.as_mut().unwrap();let stack=if this.stage==23{&mut cursor.applied_edit_ids}else{&mut cursor.redo_edit_ids};if let Err(original)=stack.try_push(original){ids[this.operation_index]=original;return Err(invalid("saved Window original cursor page admission refused"))}this.operation_index+=1;Ok(())})?;}
   13=>self.begin_edit(cx)?,14|15=>self.receive_operation(cx)?,16=>self.receive_metadata(cx)?,17=>self.finish_edit(cx)?,
   18=>{if self.close_sources(cx)?{self.stage=19;}}
   19=>{if !self.outcome.is_empty(){if self.outcome.original().ok_or_else(||invalid("native Window replay outcome is absent"))?.kind()==JobOutcomeKind::Complete{self.ready=true}let d=self.outcome.retirement_demands();grant_close(cx,d,|grant|self.outcome.close_step(grant))?;}else if self.ready{let mut d=O::store_disposer_birth()?;d.copy_bytes+=2*size_of::<WindowConfigPartition<O>>()+2*size_of::<Box<WindowConfigStore<O>>>();self.paid(cx,d,|this|{let store=this.initializer.as_mut().ok_or_else(||invalid("native Window replay initializer is absent"))?.take_boxed_candidate().ok_or_else(||invalid("native Window replay has no completed candidate"))?;*this.candidate=Some(WindowConfigPartition{catalog:None,address:None,semantic_preview:None,semantic_epoch:0,published_preview:None,published_epoch:0,prepared_preview:None,prepared_epoch:0,finish_preview_base:None,finish_preview_read:None,authority:this.candidate_authority.ok_or_else(||invalid("native Window replay has no candidate authority"))?,store:crate::store_owners::WindowConfigStoreBox::<O>::from_original(store),disposer:Some(O::build_store_disposer()),pending_preview:None,pending_preview_reads:None,pending_preview_projection:None,pending_preview_projection_read:None,preview_retirement:None,returned_read_retirement:None});this.initializer.as_mut().ok_or_else(||invalid("native Window replay initializer is absent"))?.begin_close();this.stage=20;Ok(())})?;}else{let initializer=self.initializer.as_mut().ok_or_else(||invalid("native Window replay initializer is absent"))?;if let Some(loan)=initializer.step(cx)?{let failed=matches!(loan,semio_framework_job::JobOutcomeBorrow::Fault{..}|semio_framework_job::JobOutcomeBorrow::Cancelled{..});self.outcome.retain(loan.into_descriptor()).map_err(|_|invalid("original Window replay descriptor slot occupied"))?;if failed{self.diagnostic=Some(WindowConfigPackLoadDiagnostic::Replay);self.closing=true;return Err(invalid("native saved Window replay refused; original diagnostic loan retained").into())}}}}
   20=>{let initializer=self.initializer.as_mut().unwrap();if !initializer.terminal_is_empty(){initializer.close_step(cx)?;}else{let d=RetirementDemand{release_bytes:size_of::<WindowConfigInitialization<O>>(),..header::<Option<Box<WindowConfigInitialization<O>>>>()};self.paid(cx,d,|this|{this.initializer=None;this.stage=21;Ok(())})?;}}
   21=>{if self.candidate.as_ref().ok_or_else(||ValueError::invariant("candidate absent"))?.address.is_some(){self.paid(cx,header::<WindowConfigPackLoadPhase>(),|this|{this.phase=WindowConfigPackLoadPhase::Ready;this.stage=22;Ok(())})?;}else{let d=semio_framework_value::SharedUtf8::admission_demand();self.paid_actual(cx,d,|this,grant,actual|{let Some(original)=this.window_id.take()else{return Err(ValueError::invariant("window_id absent"))};let turn=semio_framework_value::SharedUtf8::admit(original,grant,actual);match turn.result{Ok((address,progress))=>{let candidate=this.candidate.as_mut().ok_or_else(||ValueError::invariant("candidate absent"))?;candidate.address=Some(ControlledRetirement::retain(address));Ok(progress)},Err((error,original))=>{*this.window_id=Some(original);Err(error)}}})?;}}
   _=>return Ok(if self.phase==WindowConfigPackLoadPhase::Ready{WindowConfigPackLoadStep::Ready}else{self.pending()}),
  }Ok(self.pending())
 }
 fn begin_edit(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{if let Some(edit)=self.sources.edit.as_ref(){if edit.meta.as_ref().is_none_or(|meta|meta.len()!=edit.ops.len())||edit.actor.as_deref().is_none_or(|actor|actor.is_empty())||edit.lane.as_deref().is_some_and(|lane|lane!="document"){return Err(invalid("saved Window edit has invalid native metadata, actor or lane").into())}let capacity=edit.ops.len().checked_mul(size_of::<O::Mutation>()).and_then(|n|n.checked_add(edit.meta.as_ref().unwrap().len()*size_of::<protocol::MutationMeta>())).and_then(|n|n.checked_add(edit.id.len())).ok_or_else(||invalid("saved Window typed edit capacity overflow"))?;let d=RetirementDemand{capacity_bytes:capacity,copy_bytes:2*size_of::<Pending<O::Mutation>>()+2*size_of::<HistoryEdit>()+edit.id.len(),depth:1,..Default::default()};self.paid(cx,d,|this|{let sources=&mut*this.sources;let edit=sources.edit.as_mut().unwrap();let pending=&mut sources.pending;pending.forwards.try_reserve_exact(edit.ops.len()).map_err(|_|invalid("saved Window forwards destination refused"))?;pending.metadata.try_reserve_exact(edit.meta.as_ref().unwrap().len()).map_err(|_|invalid("saved Window metadata destination refused"))?;pending.message_id=edit.id.to_owned();pending.id=std::mem::take(&mut edit.id);pending.actor=edit.actor.take().map(protocol::ActorId);pending.line=edit.line.take();pending.verb=edit.verb.take();pending.started=std::mem::take(&mut edit.started_at);pending.finished=edit.finished_at.take();this.stage=14;this.operation_index=0;Ok(())})?;return Ok(())}let history=self.sources.history.as_ref().unwrap();if self.edit_index==history.edits.len(){self.stage=18;return Ok(())}let depth=history.edits.next_get_depth_demand(self.edit_index).map_err(|_|invalid("saved Window native edit cursor depth refused"))?;self.paid(cx,RetirementDemand{depth,..header::<HistoryEdit>()},|this|{let source=this.sources.history.as_mut().unwrap().edits.get_mut(this.edit_index).ok_or_else(||invalid("saved Window native edit ordinal absent"))?;this.sources.edit=Some(std::mem::replace(source,vacant_edit()));Ok(())})}
 fn close_receiver(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let receiver=self.receiver.as_mut().ok_or_else(||ValueError::invariant("receiver absent"))?;receiver.begin_close();
  if receiver.terminal_is_empty(){let d=RetirementDemand{release_bytes:receiver.allocation_bytes(),..header::<Option<OperationReceiver<O::Mutation>>>()};self.paid(cx,d,|this|{this.receiver=None;this.taking_operation=false;Ok(())})}
  else{let d=receiver.close_demands(4096)?;retire_native(cx,d,|native,effect|receiver.close_step(native,effect))}
 }
 fn close_wire(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let source=self.wire.as_mut().ok_or_else(||invalid("window config wire is absent"))?;
  if source.terminal_is_empty(){self.paid(cx,header::<Option<RetainedCloneSource<Vec<u8>>>>(),|this|{this.wire=None;Ok(())})}else{let d=source.next_close_demand(4096)?;retire(cx,d,|effect|source.close_step(4096,effect))}
 }
 fn receive_operation(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if let Some(receiver)=self.receiver.as_mut(){
   if !self.taking_operation&&!receiver.ready_for_owned()&&self.sources.operation.is_none(){let d=receiver.demands(4096)?;if fits(cx,d){received(cx,|native,grant,work|match receiver.advance(native,4096,work,grant){RetainedWorkPoll::Pending{..}=>Ok(()),RetainedWorkPoll::Complete(turn)=>turn.result.map(|_|()).map_err(refused)})?;}return Ok(())}
   if self.sources.operation.is_none(){self.taking_operation=true;let d=receiver.take_owned_demands(4096)?;let output=&mut self.sources.operation;effected_posted(cx,d,|native,effect|Ok(receiver.take_owned_into(output,native,4096,effect).result.map(|progress|progress.progress())?))?;return Ok(())}
   return self.close_receiver(cx)
  }
  if self.wire.is_some()&&self.sources.operation.is_some(){return self.close_wire(cx)}
  if self.sources.operation.is_some(){if self.stage==15&&!self.sources.pending.inverse.has_reserved_slot(){let rows=&mut self.sources.pending.inverse;let d=RetirementDemand{copy_bytes:rows.next_reserve_copy_byte_demand().map_err(|_|invalid("original Window inverse reserve quote refused"))?,capacity_bytes:rows.next_allocation_bytes().map_err(|_|invalid("original Window inverse page quote refused"))?,depth:rows.next_reserve_depth_demand().map_err(|_|invalid("original Window inverse depth quote refused"))?,..Default::default()};effected(cx,d,|_,effect|{rows.reserve_one_funded(effect).result.map(|_|()).map_err(|_|invalid("original Window inverse destination page refused"))})?;return Ok(())}return self.paid(cx,header::<O::Mutation>(),|this|{let mutation=this.sources.operation.take().unwrap();if this.stage==14{this.sources.pending.forwards.push(mutation);}else{this.sources.pending.inverse.push_reserved(mutation).unwrap_or_else(|_|unreachable!("original inverse reservation remains owned"));}this.operation_index+=1;Ok(())})}
  if self.wire_projection.is_some(){let codec=O::native_operation_wire();let admission=codec.original_receiving.ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Window vocabulary has no installed native operation receiver"))?;let d=(admission.demands)();let wire=&mut self.wire_projection;let receiver=&mut self.receiver;let factory=self.factory.as_ref().unwrap();return receive(cx,d,|native,grant|(admission.admit)(wire,receiver,factory,native,grant))}
  let source=self.sources.edit.as_ref().unwrap();let rows=if self.stage==14{&source.ops}else{&source.inverse};if self.operation_index==rows.len(){self.stage=if self.stage==14{15}else{16};self.operation_index=0;return Ok(())}
  if self.factory.is_none(){let bytes=semio_framework_value::factory_arc_birth_bytes::<semio_framework_value::factory::OwnedValueRetirementFactory<O::Mutation>>();return self.paid(cx,RetirementDemand{capacity_bytes:bytes,..header::<std::sync::Arc<dyn store::ArtifactOwnedValueRetirementFactory<O::Mutation>>>()},|this|{this.factory=Some(O::build_mutation_retirement_factory());Ok(())})}
  if self.wire.is_none()&&self.wire_admission.is_none(){let source=self.sources.edit.as_mut().ok_or_else(||invalid("native saved Window operation source is absent"))?;let rows=if self.stage==14{&mut source.ops}else{&mut source.inverse};let payload=&mut rows[self.operation_index];let bytes=payload.binary.as_ref().ok_or_else(||invalid("native saved Window operation requires its original binary wire"))?;if bytes.is_empty()||bytes.len()>O::MAXIMUM_PUBLICATION_BYTES{return Err(invalid("saved Window operation exceeds its original vocabulary bound").into())}let original=payload.binary.take().ok_or_else(||invalid("native saved Window operation binary is absent"))?;self.wire_admission=Some(RetainedCloneSource::admission_owned(original,()));return Ok(())}
  if self.wire_admission.is_some(){return self.wire_step(cx)}
  let wire=self.wire.as_ref().unwrap();let admission=&mut self.wire_projecting;
  if admission.terminal_is_empty(){let source=wire.try_borrow()?;let d=admission.demand(source)?;let stash=&mut self.wire_reply;effected_posted(cx,d,|_,effect|Ok(match stash.run(|reply,recover|(if recover{admission.recover_admit(reply)}else{admission.admit(source,effect,reply)}).map(drop))?{Some(answer)=>answer?.progress(),None=>Default::default()}))?;return Ok(())}
  let d=admission.take_demand()?;let stash=&mut self.wire_take_reply;let output=&mut self.wire_projection;effected_posted(cx,d,|_,effect|Ok(match stash.run(|reply,recover|(if recover{admission.recover_take(reply)}else{admission.take(output,effect,reply)}).map(drop))?{Some(answer)=>answer?.progress(),None=>Default::default()}))
 }
 fn receive_metadata(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if self.sources.metadata.is_none(){let rows=self.sources.edit.as_ref().unwrap().meta.as_ref().unwrap();if self.operation_index==rows.len(){self.stage=17;return Ok(())}return self.paid(cx,header::<HistoryOpMeta>(),|this|{let rows=this.sources.edit.as_mut().unwrap().meta.as_mut().unwrap();this.sources.metadata=Some(std::mem::take(&mut rows[this.operation_index]));this.metadata_phase=0;this.dependency_index=0;this.message_index=0;Ok(())})}
  match self.metadata_phase{
   0=>{let source=self.sources.metadata.as_ref().unwrap();let(actor,physical,logical)=source.hlt.ok_or_else(||invalid("saved Window operation clock absent"))?;let physical_ms=u64::try_from(physical).map_err(|_|invalid("saved Window operation clock is negative"))?;if source.op_id.as_deref().is_none_or(str::is_empty)||source.author_id.as_deref().is_none_or(str::is_empty){return Err(invalid("saved Window operation identity or author absent").into())}let dependency_bytes=source.dependencies.len()*size_of::<protocol::MutationId>();let messages=&self.sources.pending.messages;let needed=messages.len().checked_add(source.messages.len()).ok_or_else(||invalid("saved Window messages extent overflow"))?;let grow=needed>messages.capacity();let capacity=dependency_bytes+if grow{needed*size_of::<protocol::MutationMessage>()}else{0};let release=if grow{messages.capacity()*size_of::<protocol::MutationMessage>()}else{0};let d=RetirementDemand{capacity_bytes:capacity,release_bytes:release,..header::<(HistoryOpMeta,protocol::MutationMeta)>()};self.paid(cx,d,|this|{let sources=&mut*this.sources;let source=sources.metadata.as_mut().unwrap();let mut dependencies=Vec::new();dependencies.try_reserve_exact(source.dependencies.len()).map_err(|_|invalid("saved Window dependency backing refused"))?;if grow{sources.pending.messages.try_reserve_exact(source.messages.len()).map_err(|_|invalid("saved Window diagnostic backing refused"))?}let undo_policy=match source.undo_policy{0=>protocol::UndoPolicy::ExactBaseOnly,1=>protocol::UndoPolicy::TransformAgainstConcurrent,2=>protocol::UndoPolicy::SemanticUndo,3=>protocol::UndoPolicy::CompensatingAction,_=>return Err(invalid("saved Window undo policy invalid"))};this.sources.typed_meta=Some(protocol::MutationMeta{mutation_id:source.op_id.take().map(protocol::MutationId),dependencies,base_version:source.base_version,author_id:source.author_id.take().map(protocol::ActorId),timestamp:protocol::HybridLogicalTimestamp{actor,physical_ms,logical},undo_policy,payload_hash:source.payload_hash.take().map(protocol::PayloadHash),semantic_kind:None,label:None,group_id:source.group_id.take(),origin:std::mem::take(&mut source.origin),transaction:source.transaction.take()});this.metadata_phase=1;Ok(())})?;}
   1=>{if self.dependency_index==self.sources.metadata.as_ref().unwrap().dependencies.len(){self.metadata_phase=2;return Ok(())}self.paid(cx,header::<protocol::MutationId>(),|this|{let id=std::mem::take(&mut this.sources.metadata.as_mut().unwrap().dependencies[this.dependency_index]);this.sources.typed_meta.as_mut().unwrap().dependencies.push(protocol::MutationId(id));this.dependency_index+=1;Ok(())})?;}
   2=>{if self.message_index==self.sources.metadata.as_ref().unwrap().messages.len(){self.metadata_phase=3;return Ok(())}let message=&self.sources.metadata.as_ref().unwrap().messages[self.message_index];let level=semio_framework_diagnostic::Severity::from_u8(message.level).ok_or_else(||invalid("saved Window diagnostic severity invalid"))?;self.paid(cx,header::<(HistoryMessage,protocol::MutationMessage)>(),|this|{let source=std::mem::replace(&mut this.sources.metadata.as_mut().unwrap().messages[this.message_index],vacant_message());this.sources.pending.messages.push(protocol::MutationMessage{level,code:semio_framework_diagnostic::FaultCode(source.code),message:source.message,target:source.target,op_index:source.op_index});this.message_index+=1;Ok(())})?;}
   3=>{self.paid(cx,header::<protocol::MutationMeta>(),|this|{let metadata=this.sources.typed_meta.take().unwrap();this.sources.pending.metadata.push(metadata);this.metadata_phase=4;Ok(())})?;}
   _=>{self.paid(cx,header::<HistoryOpMeta>(),|this|{let source=this.sources.metadata.take().unwrap();let rows=this.sources.edit.as_mut().unwrap().meta.as_mut().unwrap();rows[this.operation_index]=source;this.operation_index+=1;Ok(())})?;}
  }Ok(())
 }
 fn finish_edit(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.sources.pending.message_id.is_empty(){if self.sources.pending.messages.is_empty(){return self.paid(cx,header::<String>(),|this|{let id=std::mem::take(&mut this.sources.pending.message_id);this.sources.edit.as_mut().unwrap().id=id;Ok(())})}return self.paid(cx,header::<protocol::EditMessages>(),|this|{let pending=&mut this.sources.pending;let messages=protocol::EditMessages{edit_id:std::mem::take(&mut pending.message_id),messages:std::mem::take(&mut pending.messages)};if let Err(messages)=this.initializer.as_mut().unwrap().envelope.as_mut().unwrap().edit_messages.admit(messages){pending.message_id=messages.edit_id;pending.messages=messages.messages;return Err(invalid("saved Window original diagnostic ledger refused its entry"))}Ok(())})}
  if self.sources.edit.is_some(){return self.paid(cx,header::<Option<HistoryEdit>>(),|this|{let source=this.sources.edit.take().unwrap();let slot=this.sources.history.as_mut().unwrap().edits.get_mut(this.edit_index).ok_or_else(||invalid("saved Window original edit backing ordinal lost"))?;*slot=source;Ok(())})}
  let envelope=self.initializer.as_ref().unwrap().envelope.as_ref().unwrap();let born=envelope.vcs.edits.next_reservation_allocation_bytes();let d=RetirementDemand{copy_bytes:2*size_of::<protocol::Edit<O::Mutation>>()+size_of::<Pending<O::Mutation>>(),capacity_bytes:born,depth:2,..Default::default()};self.paid(cx,d,|this|{let pending=std::mem::take(&mut this.sources.pending);let actor=pending.actor.map(|actor|actor.0);let edit=protocol::Edit{id:pending.id,actor,line:pending.line,forwards:pending.forwards,inverse:pending.inverse.into(),mutation_meta:pending.metadata,verb:pending.verb,sequence_number:i32::try_from(this.edit_index+1).map_err(|_|invalid("saved Window edit ordinal exceeds protocol"))?,started_at:pending.started,finished_at:pending.finished};match this.initializer.as_mut().unwrap().envelope.as_mut().unwrap().vcs.edits.try_push(edit){Ok(_)=>{},Err(edit)=>{this.sources.pending=Pending{id:edit.id,actor:edit.actor.map(protocol::ActorId),line:edit.line,forwards:edit.forwards,inverse:edit.inverse.into_original().ok().expect("unpublished original loaded edit inverse"),metadata:edit.mutation_meta,verb:edit.verb,started:edit.started_at,finished:edit.finished_at,messages:pending.messages,message_id:pending.message_id};return Err(invalid("saved Window typed edit ledger refused its funded original"))}}this.edit_index+=1;this.stage=13;this.operation_index=0;Ok(())})
 }
 fn close_pair_failure(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.pair_failure_close.is_some()||self.sources.failure.is_some(){close_owned(cx,&mut self.sources.failure,&mut self.pair_failure_close)?;return Ok(false)}Ok(true)
 }
 fn close_pair(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.sources.failure.is_some()||self.pair_failure_close.is_some(){return Ok(false)}
  let Some(pair)=self.pair.as_mut()else{return Ok(true)};
  if pair.terminal_is_empty(){let d=RetirementDemand{release_bytes:pair.allocation_bytes(),..header::<Option<Box<dyn WindowConfigNativePairReceiving<O::State>>>>()};self.paid(cx,d,|this|{this.pair=None;Ok(())})?;return Ok(self.pair.is_none())}
  if pair.recovery_pending(){nested_recovery(cx,|native|pair.recover_pending(native))?;return Ok(false)}
  let sources=&mut*self.sources;let(pack,spr)=sources.wire.as_ref().unwrap().pair()?;let fault=&mut sources.failure;
  let Some(body)=pair_body(cx)else{return Ok(false)};let Some(d)=pair_demand(cx,fault,|native|pair.close_demands(pack,spr,native,body))?else{return Ok(false)};
  let ran=retire_native(cx,d,|native,effect|pair.close_step(pack,spr,native,effect).map_err(|error|OriginalRetirementFailure::from(pair_error(fault,error))));captured(cx,&sources.failure,ran)?;Ok(false)
 }
 fn close_sources(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.factory.is_some(){self.paid(cx,header::<FactoryAuthority>(),|this|{this.factory_close=Some(FactoryAuthority::new(this.factory.take().unwrap()));Ok(())})?;return Ok(false)}
  if let Some(factory)=self.factory_close.as_mut(){if factory.terminal_is_empty(){self.paid(cx,header::<Option<FactoryAuthority>>(),|this|{this.factory_close=None;Ok(())})?;}else{let d=factory.demands(4096)?;retire(cx,d,|effect|factory.step(4096,effect))?;}return Ok(false)}
  if self.sources_close.is_none(){self.paid(cx,header::<Sources<O::State,O::Mutation>>(),|this|{let original=std::mem::replace(&mut*this.sources,Sources::empty());match ControlledRetirement::new(original){Ok(owner)=>this.sources_close=Some(owner),Err((error,original))=>{*this.sources=original;return Err(error)}}Ok(())})?;return Ok(false)}
  let owner=self.sources_close.as_mut().unwrap();if !owner.terminal_is_empty(){let d=owner.selected_demand(4096)?;retire(cx,d,|effect|owner.step(4096,effect))?;return Ok(false)}Ok(true)
 }
 fn close_native(&mut self,cx:&mut StepContext<'_>)->Result<PluginLifecycleStep,OriginalTurnFailure>{self.closing=true;if self.terminal{return Ok(PluginLifecycleStep::Complete(Default::default()))}let before=cx.retained_progress();
  let mut construction=std::mem::take(&mut self.construction);let settled=construction.close(cx);self.construction=construction;
  if !settled?{}
  else if !self.close_pair_failure(cx)?{}
  else if !self.outcome.is_empty(){let d=self.outcome.retirement_demands();grant_close(cx,d,|grant|self.outcome.close_step(grant))?;}
  else if self.receiver.is_some(){self.close_receiver(cx)?;}
  else if self.wire_admission.is_some(){self.wire_step(cx)?;}
  else if !self.wire_projecting.terminal_is_empty(){let d=self.wire_projecting.close_demand(4096)?;let admission=&mut self.wire_projecting;retire(cx,d,|effect|admission.close_step(4096,effect))?;}
  else if let Some(projection)=self.wire_projection.as_mut(){if projection.terminal_is_empty(){self.paid(cx,header::<Option<RetainedOwnedProjection<Vec<u8>>>>(),|this|{this.wire_projection=None;Ok(())})?;}else{let d=projection.close_demand(4096)?;retire(cx,d,|effect|projection.close_step(4096,effect))?;}}
  else if self.wire.is_some(){self.close_wire(cx)?;}
  else if let Some(job)=self.fold_job.as_mut(){if job.terminal_is_empty(){self.paid(cx,header::<Option<FoldJob>>(),|this|{this.fold_job=None;Ok(())})?;}else{let d=job.next_original_close_demand(4096)?;close_fold(cx,job,d)?;}}
  else if self.pair.is_some(){self.close_pair(cx)?;}
  else if let Some(source)=self.history_source.as_mut(){if source.terminal_is_empty(){self.paid(cx,header::<Option<WindowConfigHistorySource>>(),|this|{this.history_source=None;Ok(())})?;}else{let d=source.next_close_demand(4096)?;retire_native(cx,d,|native,effect|{let result=source.close_original(native,effect).result;settle_step(effect,result)})?;}}
  else if let Some(initializer)=self.initializer.as_mut(){initializer.begin_close();if initializer.terminal_is_empty(){let d=RetirementDemand{release_bytes:size_of::<WindowConfigInitialization<O>>(),..header::<Option<Box<WindowConfigInitialization<O>>>>()};self.paid(cx,d,|this|{this.initializer=None;Ok(())})?;}else{initializer.close_step(cx)?;}}
  else if self.displaced.is_some()||self.candidate.is_some(){let partition=if self.displaced.is_some(){self.displaced.as_mut()}else{self.candidate.as_mut()}.unwrap();semio_plugin_ownership::bounded_ownership::plugin_effect_turn(cx,|effect|partition.original_close_step(effect).map(|step|RetainedCloneStep::Progress(step.progress().unwrap_or_default())))?;if partition.original_terminal(){self.paid(cx,header::<WindowConfigPartition<O>>(),|this|{if this.displaced.is_some(){*this.displaced=None}else{*this.candidate=None}Ok(())})?;}}
  else if !self.close_sources(cx)?{}
  else{let d=header::<(Option<String>,Option<String>,Option<semio_framework_value::SharedUtf8>)>();if self.window_id.is_some()||self.window_kind_id.is_some()||self.registry_address.is_some(){self.paid(cx,d,|this|{let original=(this.window_id.take(),this.window_kind_id.take(),this.registry_address.take());match ControlledRetirement::new(original){Ok(owner)=>this.metadata_close=Some(owner),Err((error,(window,kind,address)))=>{*this.window_id=window;*this.window_kind_id=kind;this.registry_address=address;return Err(error)}}Ok(())})?;}else if self.metadata_close.is_some(){close_owned(cx,&mut None,&mut self.metadata_close)?;}else{self.sources_close=None;self.terminal=true;self.phase=WindowConfigPackLoadPhase::Complete;}}
  let after=cx.retained_progress();let p=RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes};Ok(if self.terminal{PluginLifecycleStep::Complete(p)}else{PluginLifecycleStep::Progress(p)})
 }
}
impl<O:WindowConfigOwner> ErasedWindowConfigPackLoad for TypedWindowConfigPackLoad<O>{
 fn as_any(&self)->&dyn Any{self}
 fn as_any_mut(&mut self)->&mut dyn Any{self}
 fn window_kind_id(&self)->&str{self.window_kind_id.as_deref().unwrap_or("")}
 fn registry_lifetime(&self)->u64{self.registry_lifetime}
 fn phase(&self)->WindowConfigPackLoadPhase{self.phase}
 fn progress(&self)->WindowConfigPackLoadProgress{self.progress_now()}
 fn diagnostic(&self)->Option<WindowConfigPackLoadDiagnostic>{self.diagnostic}
 fn insertion_pending(&self)->bool{self.registry_inserting}
 fn advance_context(&mut self,cx:&mut StepContext<'_>)->Result<WindowConfigPackLoadStep,OriginalTurnFailure>{self.advance_native(cx)}
 fn request_cancel(&mut self){self.reject(WindowConfigPackLoadDiagnostic::Cancelled);}
 fn reject_stale(&mut self)->WindowConfigPackLoadStep{self.reject_stale()}
 fn demand_bytes(&self)->usize{size_of::<Self>()}
 fn retirement_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{if self.terminal{Ok(Default::default())}else{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native Window load close requires its original mounted StepContext"))}}
 fn close_step_context(&mut self,cx:&mut StepContext<'_>)->Result<PluginLifecycleStep,OriginalTurnFailure>{self.close_native(cx)}
 fn terminal_is_empty(&self)->bool{self.terminal}
}
impl<O:WindowConfigOwner> Drop for TypedWindowConfigPackLoad<O>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal,"native saved Window must close every original source under actual authority");if self.terminal{unsafe{ManuallyDrop::drop(&mut self.sources);ManuallyDrop::drop(&mut self.window_id);ManuallyDrop::drop(&mut self.window_kind_id);ManuallyDrop::drop(&mut self.candidate);ManuallyDrop::drop(&mut self.displaced);}}}}
fn window_config_history_limits(spr_bytes:u32)->semio_os_store_codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits{semio_os_store_codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits{file_bytes:spr_bytes,frame_body_bytes:spr_bytes,records:store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES as u32,maximum_fields:semio_os_store_codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits::MAXIMUM_FIELDS,maximum_text_bytes:1_048_576,maximum_binary_bytes:1_048_576,maximum_json_bytes:1_048_576,maximum_json_allocation_bytes:8_388_608,maximum_json_items:65_536,maximum_json_depth:64}}
/// 🧠️ Allocates the loader in its final address and initializes it within the mounted copy allowance.
pub fn admit_typed_window_config_pack_load<O: WindowConfigOwner>(
    registry_lifetime: u64,
    partition_generation: Option<u64>,
    pack: &mut Option<WindowConfigPack>,
    opened_actor: &protocol::ActorId,
    cx: &mut StepContext<'_>,
    admission: &mut WindowConfigLoadAdmission,
    output: &mut Option<WindowConfigPackLoad>,
) -> Result<bool, OriginalTurnFailure> {
    type Load<O> = TypedWindowConfigPackLoad<O>;
    if admission.settled { return Ok(output.is_some()); }
    if output.is_some() {
        admission.settled = admission.construction.settle(cx)?;
        return Ok(admission.settled);
    }
    let input = pack.as_ref().ok_or_else(|| invalid("original Window pack source absent"))?;
    let (pack_bytes, history_bytes) = input.source.pair()?;
    if input.window_kind_id != O::WINDOW_KIND_ID || pack_bytes.len() > O::MAXIMUM_PUBLICATION_BYTES {
        return Err(invalid("original Window load vocabulary or Pack bound differs").into());
    }
    let binding = OriginalSourceBinding::borrow(cx);
    if admission.frame.as_ref().is_some_and(|frame| frame.binding != binding) {
        return Err(invalid("saved Window frame changed its original mounted source").into());
    }
    if admission.actor.is_none() {
        let actor = &mut admission.actor;
        let demand = RetirementDemand { copy_bytes: size_of::<Option<protocol::ActorId>>(), ..semio_framework_value::SharedUtf8::lease_demand() };
        effected(cx, demand, |_, effect| {
            *actor = Some(protocol::ActorId(opened_actor.0.admit_clone(effect).result?.0));
            Ok(())
        })?;
        return Ok(false);
    }
    if admission.frame.is_none() {
        let demand = RetirementDemand { capacity_bytes: size_of::<Load<O>>(), ..header::<Option<WindowLoadFrame>>() };
        admission.construction.run_unit(cx, demand, |_, _| {
            admission.frame = Some(WindowLoadFrame { storage: Box::<Load<O>>::new_uninit(), binding, field: 0, offset: 0 });
            Ok(((), moved(demand)))
        })?;
        return Ok(false);
    }
    if admission.construction.resume() {
        admission.construction.settle(cx)?;
        return Ok(false);
    }
    let frame = admission.frame.as_mut().expect("saved Window frame was allocated");
    while !frame.complete::<O>() {
        if !frame.initialize_next::<O>(cx)? { return Ok(false); }
    }
    let expected_bytes = 15usize.checked_add(O::WINDOW_KIND_ID.len()).and_then(|n| n.checked_add(input.window_id.len()))
        .ok_or_else(|| invalid("original Window load source metadata overflow"))?;
    let text = expected_bytes.checked_add(O::SCHEMA.len()).ok_or_else(|| invalid("original Window load source metadata overflow"))?;
    let total_bytes = pack_bytes.len().checked_add(history_bytes.len()).ok_or_else(|| invalid("original Window load byte extent overflow"))? as u64;
    let headers = header::<(
        Option<WindowLoadFrame>, WindowConfigPack, WindowConfigPackLoad, Option<WindowConfigAuthorityIdentity>,
        OriginalSourceBinding, u64, Option<u64>, u64, Option<protocol::ActorId>, Option<String>, Option<String>,
    )>();
    let demand = RetirementDemand {
        copy_bytes: headers.copy_bytes.checked_add(text).ok_or_else(|| invalid("original Window load header extent overflow"))?,
        capacity_bytes: text, ..headers
    };
    let frame = &mut admission.frame;
    let actor = &mut admission.actor;
    admission.settled = admission.construction.run_unit(cx, demand, |_, _| {
        let candidate_authority = WindowConfigAuthorityIdentity::issue().ok_or_else(|| invalid("Window partition authority exhausted"))?;
        let frame = frame.take().expect("completed saved Window frame");
        let mut storage = frame.storage.downcast::<MaybeUninit<Load<O>>>()
            .unwrap_or_else(|_| unreachable!("each initialized field checked the saved Window frame's vocabulary"));
        let input = pack.take().expect("saved Window source was checked before placement");
        let actor = actor.take().expect("saved Window actor lease was checked before placement");
        let mut expected = String::with_capacity(expected_bytes);
        expected.push_str("window-config:");
        expected.push_str(O::WINDOW_KIND_ID);
        expected.push(':');
        expected.push_str(&input.window_id);
        let target = storage.as_mut_ptr();
        let owner = unsafe {
            std::ptr::addr_of_mut!((*target).candidate_authority).write(Some(candidate_authority));
            std::ptr::addr_of_mut!((*target).window_id).write(ManuallyDrop::new(Some(input.window_id)));
            std::ptr::addr_of_mut!((*target).window_kind_id).write(ManuallyDrop::new(Some(input.window_kind_id)));
            std::ptr::addr_of_mut!((*target).registry_lifetime).write(registry_lifetime);
            std::ptr::addr_of_mut!((*target).partition_generation).write(partition_generation);
            std::ptr::addr_of_mut!((*target).total_bytes).write(total_bytes);
            std::ptr::addr_of_mut!((*target).binding).write(binding);
            let sources = &mut *std::ptr::addr_of_mut!((*target).sources);
            sources.wire = Some(input.source);
            sources.schema = Some(O::SCHEMA.to_owned());
            sources.expected = Some(expected);
            sources.actor = Some(actor);
            storage.assume_init()
        };
        *output = Some(WindowConfigPackLoad {
            inner: ManuallyDrop::new(Some(owner)),
            closed_progress: WindowConfigPackLoadProgress { phase: WindowConfigPackLoadPhase::Complete, completed_bytes: 0, total_bytes: 0 },
            closed_diagnostic: None,
        });
        Ok(((), moved(demand)))
    })?;
    Ok(admission.settled)
}
