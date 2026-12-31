//! 🫴️ Complete Pack Records and authored typed fields retain the exact genesis source through every turn.
use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
use semio_framework_dsl_record::{BorrowedDslRecord,FieldValue,receiving::{DslOwnedReceivingRecord,DslOwnedReceivingField,OwnedFieldReceiving,OwnedSlot}};
use semio_framework_value::retained_clone::NativeAllocationIdentity;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retirement::{RetireOwned, RetirementCursor, RetirementStep, erased_cursor_turn}};
use semio_framework_dsl_record::receiving::owned::OwnedAdvanceSelection;
use semio_framework_value_native_owned::native_decoding::{NativeConstructionStepResult,NativeDecodeControl,OriginalReceivingPrimary};
use std::mem::size_of;
use protocol::{OriginalWireSourceIdentity, PackLimits, RetainedWireByteSource};
use pack::record::RetainedRecordReceiving;

/// 🗿️ Native genesis declares a required persistent original receiver independently of cold Pack decoding.
pub trait OriginalArtifactPackReceiving:semio_framework_value::retirement::RetireOwned+Sync+Sized {
 type Receiving:OriginalArtifactSnapshotReceiving<Self>;
 fn original_pack_birth_demand()->RetirementDemand;
 fn admit_original_pack(source:&[u8],limits:PackLimits,native:&NativeDecodeControl<'_>,grant:RetainedCloneGrant)->Result<Option<(Self::Receiving,RetainedCloneProgress)>,ValueError>;
}

/// 🫴️ The original Pack and actual receiving ledger survive until native output and every partial owner close.
pub trait OriginalArtifactSnapshotReceiving<P>:Send {
 fn demands(&self,source:&[u8],body:usize)->Result<RetirementDemand,ValueError>;
 fn step(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>;
 /// 🪆️ The work and items of a next action that drives its own original effect, which `step` cannot fund from inside one.
 fn nested_work(&self,source:&[u8],body:usize,maximum_work_units:u64)->Result<Option<(u64,usize)>,ValueError>;
 /// 🪆️ Runs that nested action under its own original turn.
 fn step_nested(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>;
 /// 🚑️ Whether a refused action left original callbacks that must be recovered before closing.
 fn recovery_pending(&self)->bool;
 /// 🚑️ Recovers them, one turn at a time.
 fn recover_pending(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>;
 fn is_ready(&self)->bool;
 fn take_demand(&self)->Result<RetirementDemand,ValueError>;
 fn take_into(&mut self,output:&mut Option<P>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>;
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll;
 fn terminal_is_empty(&self)->bool;
}

/// 📸️ The caller retains the original full Pack bytes until typed output and all receiving metadata close.
pub struct OriginalSnapshotRecordReceiving<T:DslOwnedReceivingRecord+BorrowedDslRecord>{
 source:OriginalWireSourceIdentity,control:(NativeAllocationIdentity,Option<u64>),envelope:&'static str,prefix:usize,position:usize,phase:u8,limits:PackLimits,
 record:Option<RetainedRecordReceiving>,generic:OwnedSlot<FieldValue>,binding:Option<<T as DslOwnedReceivingField>::Cursor>,output:OwnedSlot<T>,closing:bool,closed:bool,
}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn record_progress_delta(total:RetainedCloneProgress,prior:RetainedCloneProgress)->Result<RetainedCloneProgress,ValueError>{
 let checked=|total:usize,prior:usize|total.checked_sub(prior).ok_or_else(||invalid("record construction omitted its accepted progress"));
 Ok(RetainedCloneProgress{
  copied_items:checked(total.copied_items,prior.copied_items)?,
  copied_bytes:checked(total.copied_bytes,prior.copied_bytes)?,
  retained_capacity_bytes:checked(total.retained_capacity_bytes,prior.retained_capacity_bytes)?,
  released_bytes:checked(total.released_bytes,prior.released_bytes)?,
 })
}
fn validate_record_allocation(actual:Option<usize>,accepted:RetainedCloneProgress,reported:RetainedCloneProgress,owned:Option<usize>)->Result<(),ValueError>{
 if owned!=Some(reported.retained_capacity_bytes)||actual.is_some_and(|bytes|accepted.retained_capacity_bytes!=0||bytes>reported.retained_capacity_bytes){Err(invalid("record construction progress differs from its allocation"))}else{Ok(())}
}
fn metadata<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn child(grant:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_depth:grant.maximum_depth.saturating_sub(1),..grant}}
fn nested(mut demand:RetirementDemand)->Result<RetirementDemand,ValueError>{demand.depth=demand.depth.checked_add(1).ok_or_else(||invalid("original snapshot receiving depth overflow"))?;Ok(demand)}
fn perform(effect:&mut RetainedAllocationEffect<'_>,units:u128)->Result<(),ValueError>{let units=u64::try_from(units).map_err(|_|ValueError::invariant("original snapshot receiving work exceeds a turn"))?;if units==0||effect.performed(units)?{Ok(())}else{Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original snapshot receiving work is not funded"))}}
fn unpoll<E>(poll:RetainedWorkPoll<RetainedCloneProgress,E>)->RetainedWorkOutcome<RetainedCloneProgress,E>{match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(Default::default()),work}}}
fn stepped(poll:OriginalRetirementPoll<RetainedCloneProgress>)->OriginalRetirementPoll{match poll{RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress),work:turn.work})}}
fn funds(grant:RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
fn receipt(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
const RECORD_BATCH_BYTES:usize=65536;
const RECORD_BATCH_WORK:u64=65536;
const SNAPSHOT_BATCH_STEPS:usize=256;
const SNAPSHOT_BATCH_WORK:u128=4096;
/// 📦️ What a batch of local actions leaves to its caller: the poll of everything it did and, when a later action stayed
/// pending, the exact turn that resumes it.
pub type SnapshotReceivingBatch=(RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>,Option<(RetainedCloneGrant,usize,u64,RetirementDemand)>);
fn batch_refusal(error:ValueError,progress:RetainedCloneProgress,work:u128,held:Option<(RetainedCloneGrant,usize,u64,RetirementDemand)>)->SnapshotReceivingBatch{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=progress;(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(failure),work}),held)}
impl<T:DslOwnedReceivingRecord+BorrowedDslRecord> OriginalSnapshotRecordReceiving<T>{
 /// 🎟️ Binds actual immutable source and static schema without constructing a second wire or record.
 pub fn admit<S:RetainedWireByteSource+?Sized>(source:&S,envelope:&'static str,limits:PackLimits,native:&NativeDecodeControl<'_>,grant:RetainedCloneGrant)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  Self::admit_bound(source,envelope,limits,(native.ledger_identity(),native.retirement_recipient_identity()),grant)
 }

 /// 🌱️ Binds the immutable Pack to its caller's funded native construction scope.
 pub fn admit_constructed<S:RetainedWireByteSource+?Sized>(
  source:&S,envelope:&'static str,limits:PackLimits,
  scope:&semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_, '_>,
 )->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  Self::admit_bound(source,envelope,limits,(scope.ledger_identity(),scope.retirement_recipient_identity()),scope.retained_grant())
 }

 fn admit_bound<S:RetainedWireByteSource+?Sized>(
  source:&S,envelope:&'static str,limits:PackLimits,control:(NativeAllocationIdentity,Option<u64>),grant:RetainedCloneGrant,
 )->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let demand=metadata::<Self>();if !funds(grant,demand){return Ok(None)}let prefix=semio_os_semio::declared_envelope_prefix_len(envelope,semio_os_semio::Component::Pack,1)?;
  let source=source.original_source_identity();
  if source.extent<prefix||source.extent as u64>limits.max_file_len{return Err(invalid("original snapshot Pack is outside its declared source extent"))}
  Ok(Some((Self{source,control,envelope,prefix,position:0,phase:0,limits,record:None,generic:Default::default(),binding:None,output:Default::default(),closing:false,closed:false},receipt(demand))))
 }
 fn validate<S:RetainedWireByteSource+?Sized>(&self,source:&S)->Result<(),ValueError>{if self.source!=source.original_source_identity(){return Err(invalid("original snapshot Pack source identity changed"))}Ok(())}
 /// 🔒️ Verifies the immutable backing allocation and extent even after receiving is complete.
 pub fn validate_source<S:RetainedWireByteSource+?Sized>(&self,source:&S)->Result<(),ValueError>{self.validate(source)}
 fn validate_control(&self,native:&dyn NativeDecodeCloseControl)->Result<(),ValueError>{if self.control!=(native.ledger_identity(),native.retirement_recipient_identity()){return Err(invalid("original snapshot receiving changed its actual receiving owner"))}Ok(())}
 /// 📐️ Quotes one envelope byte, a bounded Pack batch, field binding or fixed output transfer.
 pub fn demands<S:RetainedWireByteSource+?Sized>(&self,source:&S,body:usize)->Result<RetirementDemand,ValueError>{
  self.validate(source)?;if self.closing||self.closed{return Ok(Default::default())}match self.phase{
   0=>Ok(metadata::<u8>()),1=>Ok(RetirementDemand{depth:2,..Default::default()}),
   2=>if self.record.as_ref().unwrap().is_ready(){Ok(nested(metadata::<FieldValue>())?)}else{let mut demand=nested(self.record.as_ref().unwrap().demands(source)?)?;demand.copy_bytes=demand.copy_bytes.max(body.min(RECORD_BATCH_BYTES));Ok(demand)},
   3=>match &self.binding{None=>Ok(metadata::<<T as DslOwnedReceivingField>::Cursor>()),Some(binding) if binding.is_ready()=>nested(metadata::<T>()),Some(binding)=>nested(binding.demands(&self.generic.value,body)?)},
   _=>Ok(Default::default()),
  }
 }
 /// 🎯️ Distinguishes a local effect from a nested Source operation before either is opened.
 pub fn select_advance<S:RetainedWireByteSource+?Sized>(&self,source:&S,body:usize,maximum_work_units:u64)->Result<OwnedAdvanceSelection,ValueError>{
  self.validate(source)?;if self.closing||self.closed{return Err(invalid("snapshot receiver is closing"))}
  if self.phase!=3{return Ok(OwnedAdvanceSelection::Local{work:if self.phase==2&&self.record.as_ref().is_some_and(|record|!record.is_ready()){maximum_work_units.min(RECORD_BATCH_WORK).max(RetainedRecordReceiving::action_work_ceiling())}else{1}})}
  let Some(binding)=&self.binding else{return Ok(OwnedAdvanceSelection::Local{work:1})};
  if binding.is_ready(){return Ok(OwnedAdvanceSelection::Local{work:binding.take_work_demand()?})}
  binding.select_advance(&self.generic.value,body,maximum_work_units)
 }
 /// 🪆️ Drives the actual nested Source directly, without opening a second outer work effect.
 pub fn step_nested<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  let demand=match self.validate_control(native).and_then(|_|self.demands(source,body)){Ok(demand)=>demand,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
  if !funds(grant,demand)||maximum_work_units==0{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}
  match self.select_advance(source,body,maximum_work_units){Ok(OwnedAdvanceSelection::Nested{work,items}) if work<=maximum_work_units&&items<=grant.maximum_items=>{},Ok(OwnedAdvanceSelection::Nested{..})=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0}),Ok(_)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("snapshot receiver did not select nested Source work").into()),work:0}),Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  match native.source_witness(){Ok(witness)=>self.binding.as_mut().expect("nested selection requires binding").advance_nested(&mut self.generic.value,native,witness,body,maximum_work_units,child(grant)),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
 }
 /// 🪜️ Runs inside the caller's one original effect; a denied frontier preserves every source and partial destination.
 pub fn step<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{
  let result=self.step_action(source,native,body,effect);RetainedWorkOutcome{result,work:effect.performed_work()}
 }
 /// 📑️ Whether the synchronous generic record is still being assembled.
 pub fn assembling_record(&self)->bool{self.phase<3&&!self.closing&&!self.closed}
  /// ⏱️ Confirms the Pack child refused its checkpoint before mutating the next action.
  pub fn record_checkpoint_refused_before_action(&self)->bool{self.record.as_ref().is_some_and(RetainedRecordReceiving::checkpoint_refused_before_action)}
 /// ⏱️ The existing local-record batch limits for callers that fund an exact receiving turn.
 pub fn record_batch_limits()->(usize,u64){(SNAPSHOT_BATCH_STEPS,SNAPSHOT_BATCH_WORK as u64)}

 /// 🧾️ Pays one synchronous record step through the active native construction scope.
 pub fn step_scoped_record<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,work:u64)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{
   if let Some(record)=self.record.as_mut(){record.clear_checkpoint_refusal();}
  let demand=match self.demands(source,body){
   Ok(demand) if self.assembling_record()=>demand,
   Ok(_)=>return RetainedWorkOutcome{result:Err(invalid("typed snapshot binding needs its own receiving poll").into()),work:0},
   Err(error)=>return RetainedWorkOutcome{result:Err(error.into()),work:0},
  };
  let paid=native.receive_construction_step_typed(demand,|native,grant|{
   let run=(||->Result<_,ValueError>{
     let before=native.construction_submitted()?;let owned_before=native.owned_bytes();let mut captured=None;
     let paid=native.with_effect(grant,work,|native,effect|{
     let (poll,_)=self.step_local_batch_bounded(source,native,body,effect,true);
     let turn=match poll{
      RetainedWorkPoll::Complete(turn)=>turn,
      RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Err(invalid("generic record construction unexpectedly suspended").into()),work},
     };
      captured=Some((turn,*effect.actual()));
     });
     let Some((mut turn,actual))=captured else{paid?;return Ok((RetainedWorkOutcome{result:Ok(RetainedCloneProgress::default()),work:0},None,Ok(RetainedCloneProgress::default()),Some(0)))};
     if let Err(error)=paid{match &mut turn.result{Ok(progress)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=*progress;turn.result=Err(failure)},Err(failure)=>{failure.work_refusal.get_or_insert(error);}}}
     let accepted=native.construction_submitted().and_then(|after|record_progress_delta(after,before));
     Ok((turn,actual,accepted,native.owned_bytes().checked_sub(owned_before)))
   })();
    let(mut turn,actual,accepted,owned)=match run{
    Ok(run)=>run,
    Err(error)=>return NativeConstructionStepResult{result:Err(error.into()),progress:Default::default(),work:0},
   };
   let reported=turn.result.as_ref().map_or_else(|error|error.retained_progress(),|progress|*progress);
    let accepted=match accepted{Ok(accepted)=>accepted,Err(error)=>{match &mut turn.result{Ok(_)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=reported;turn.result=Err(failure)},Err(failure)=>{failure.receipt_refusal.get_or_insert(error);failure.progress=reported}}return NativeConstructionStepResult{result:turn.result,progress:Default::default(),work:turn.work}}};
    let progress=match record_progress_delta(reported,accepted){
    Ok(progress)=>progress,
     Err(error)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=reported;return NativeConstructionStepResult{result:Err(failure),progress:Default::default(),work:turn.work}},
   };
    if let Err(error)=validate_record_allocation(actual,accepted,reported,owned){
    match &mut turn.result{
     Ok(_)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=accepted.saturating_add(progress);turn.result=Err(failure);},
     Err(failure)=>{failure.allocation_refusal.get_or_insert(error);failure.progress=accepted.saturating_add(progress);},
    }
   }
   NativeConstructionStepResult{result:turn.result,progress,work:turn.work}
  });
  let mut result=paid.result.unwrap_or(Ok(RetainedCloneProgress::default()));
  if let Some(refusal)=paid.receipt_refusal{
   match &mut result{
    Ok(progress)=>{let mut failure=OriginalReceivingPrimary::from(refusal);failure.progress=*progress;result=Err(failure);},
    Err(failure)=>{failure.receipt_refusal.get_or_insert(refusal);},
   }
  }
  RetainedWorkOutcome{result,work:paid.work}
 }
 /// ⏯️ Preserves local Pending; selected nested Source work uses `step_nested` directly.
 pub fn step_poll<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  if self.phase!=3||self.binding.is_none(){return RetainedWorkPoll::Complete(self.step(source,native,body,effect))}
  let checked=self.validate_control(native).and_then(|_|self.demands(source,body));
  let demand=match checked{Ok(demand)=>demand,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:effect.performed_work()})};
  if self.closing||self.closed||effect.maximum_work_units()==0||!funds(effect.grant(),demand){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:effect.performed_work()})}
  let child=child(effect.grant());
  let binding=self.binding.as_mut().expect("binding admitted");
  if !binding.is_ready(){
   let selected=match binding.select_advance(&self.generic.value,body,effect.maximum_work_units()){Ok(selected)=>selected,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:effect.performed_work()})};
   return match selected{
    OwnedAdvanceSelection::Local{..}=>binding.advance_local(&mut self.generic.value,body,&mut effect.nested(child)),
    OwnedAdvanceSelection::Nested{..}=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"nested snapshot work requires its original Source turn").into()),work:effect.performed_work()}),
   }
  }
  match binding.take_into(&mut self.output.value,&mut effect.nested(child)){
   RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},
   RetainedWorkPoll::Complete(turn)=>{if turn.result.is_ok()&&self.output.value.is_some(){self.phase=4;}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalReceivingPrimary::from),work:turn.work})}
  }
 }
 /// 🧱️ Relays the actual local field poll; nested Source actions require a recovery-capable caller.
 pub fn step_local_poll<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  if self.phase!=3||self.binding.is_none(){return RetainedWorkPoll::Complete(self.step(source,native,body,effect))}
  let checked=self.validate_control(native).and_then(|_|self.demands(source,body));
  let demand=match checked{Ok(demand)=>demand,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:effect.performed_work()})};
  if self.closing||self.closed||effect.maximum_work_units()==0||!funds(effect.grant(),demand){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:effect.performed_work()})}
  let child=child(effect.grant());
  let binding=self.binding.as_mut().expect("binding admitted");
  if !binding.is_ready(){
   let selected=match binding.select_advance(&self.generic.value,body,effect.maximum_work_units()){Ok(selected)=>selected,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:effect.performed_work()})};
   return match selected{OwnedAdvanceSelection::Local{..}=>binding.advance_local(&mut self.generic.value,body,&mut effect.nested(child)),OwnedAdvanceSelection::Nested{..}=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"local snapshot receiver cannot drive nested Source actions").into()),work:effect.performed_work()})}
  }
  match binding.take_into(&mut self.output.value,&mut effect.nested(child)){
   RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},
   RetainedWorkPoll::Complete(turn)=>{if turn.result.is_ok()&&self.output.value.is_some(){self.phase=4;}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalReceivingPrimary::from),work:turn.work})}
  }
 }
 /// 🧺️ Repeats local actions inside one effect until the grant, the step bound or one allocation ends the batch: an effect
 /// records one allocation, and a member snapshot takes so many tiny actions that a turn each kept every document opening
 /// for seconds. A later action the batch cannot run stays for the next turn, which words its refusal as before.
 pub fn step_local_batch<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->SnapshotReceivingBatch{
  self.step_local_batch_bounded(source,native,body,effect,false)
 }
 /// 🧺️ Runs bounded typed local effects sequentially under the same original native scope.
 pub fn step_scoped_local_batch<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,grant:RetainedCloneGrant,maximum_work:u64)->SnapshotReceivingBatch{
   self.step_scoped_local_batch_until(source,native,body,grant,maximum_work,&mut |native|native.checkpoint().map(|()|true))
  }
  /// ⏱️ Stops after a settled prefix when the caller's boundary predicate yields.
  pub fn step_scoped_local_batch_until<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,grant:RetainedCloneGrant,maximum_work:u64,boundary:&mut dyn FnMut(&mut NativeDecodeControl<'_>)->Result<bool,ValueError>)->SnapshotReceivingBatch{
  let start=native.actual_work();let limit=u128::from(maximum_work)+u128::from(semio_framework_value::ORIGINAL_INVOCATION_WORK);let mut total=RetainedCloneProgress::default();let mut left=grant;
  for index in 0..SNAPSHOT_BATCH_STEPS{
   let spent=native.actual_work().saturating_sub(start);let work=if index==0{maximum_work}else{u64::try_from(limit.saturating_sub(spent).saturating_sub(u128::from(semio_framework_value::ORIGINAL_INVOCATION_WORK))).unwrap_or(u64::MAX)};
   let next_body=if index==0{body}else{body.min(left.maximum_copy_bytes)};
   let demand=match self.demands(source,next_body){Ok(demand)=>demand,Err(error)=>return batch_refusal(error,total,spent,None)};
   if index>0{
    if self.phase!=3||self.is_ready()||work==0{break}
    if !funds(left,demand){break}
    match self.select_advance(source,next_body,work){Ok(OwnedAdvanceSelection::Local{work:needed}) if needed<=work=>{},Ok(_)=>break,Err(error)=>return batch_refusal(error,total,spent,None)}
     match boundary(native){Ok(true)=>{},Ok(false)=>break,Err(error)=>return batch_refusal(error,total,spent,None)}
   }
    let mut captured=None;let paid=native.with_effect(left,work,|native,effect|{captured=Some(self.step_local_batch_bounded_until(source,native,next_body,effect,false,boundary));});
   let elapsed=native.actual_work().saturating_sub(start);
   let Some((poll,held))=captured else{if let Err(error)=paid{return batch_refusal(error,total,elapsed,None)}break};
   match poll{
    RetainedWorkPoll::Pending{..}=>{let pending=Some((left,next_body,work,demand));if let Err(error)=paid{return batch_refusal(error,total,elapsed,pending)}if index==0{return(RetainedWorkPoll::Pending{work:elapsed},None)}return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:elapsed}),pending)},
    RetainedWorkPoll::Complete(turn)=>match turn.result{
     Err(mut failure)=>{failure.progress=total.saturating_add(failure.progress);if let Err(error)=paid{failure.work_refusal.get_or_insert(error);}return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(failure),work:elapsed}),None)},
     Ok(progress)=>{
      total=total.saturating_add(progress);
      if let Err(error)=paid{return batch_refusal(error,total,elapsed,held)}
      if let Some(held)=held{return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:elapsed}),Some(held))}
      if progress==RetainedCloneProgress::default(){break}
      left=RetainedCloneGrant{maximum_items:left.maximum_items.saturating_sub(progress.copied_items),maximum_copy_bytes:left.maximum_copy_bytes.saturating_sub(progress.copied_bytes),maximum_capacity_bytes:left.maximum_capacity_bytes.saturating_sub(progress.retained_capacity_bytes),maximum_release_bytes:left.maximum_release_bytes.saturating_sub(progress.released_bytes),..left};
     }
    }
   }
  }
  (RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:native.actual_work().saturating_sub(start)}),None)
 }
 fn step_local_batch_bounded<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,record_only:bool)->SnapshotReceivingBatch{
   self.step_local_batch_bounded_until(source,native,body,effect,record_only,&mut |native|native.checkpoint().map(|()|true))
  }
  fn step_local_batch_bounded_until<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,record_only:bool,boundary:&mut dyn FnMut(&mut NativeDecodeControl<'_>)->Result<bool,ValueError>)->SnapshotReceivingBatch{
   let start=effect.performed_work();let mut left=effect.grant();let mut total=RetainedCloneProgress::default();let mut held=None;let mut typed_completed=false;
  for step in 0..SNAPSHOT_BATCH_STEPS{
   if record_only&&!self.assembling_record(){break}
   let body=body.min(left.maximum_copy_bytes);
   if step>0{
    if self.is_ready()||effect.actual().is_some()||effect.performed_work().saturating_sub(start)>=SNAPSHOT_BATCH_WORK{break}
     let(demand,units)=match self.demands(source,body).and_then(|demand|effect.remaining_work_units().map(|units|(demand,units))){Ok(value)=>value,Err(error)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=total;return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(failure),work:effect.performed_work()}),None)}};
    if units==0||!funds(left,demand){break}
     if self.phase==3&&!self.binding.as_ref().is_some_and(|binding|binding.is_ready()){match self.select_advance(source,body,units){Ok(OwnedAdvanceSelection::Local{..})=>{},Ok(_)=>break,Err(error)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=total;return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(failure),work:effect.performed_work()}),None)}}}
      if typed_completed&&self.phase==3{match boundary(native){Ok(true)=>{},Ok(false)=>break,Err(error)=>{let mut failure=OriginalReceivingPrimary::from(error);failure.progress=total;return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(failure),work:effect.performed_work()}),None)}}}
    held=Some((left,body,units,demand));
   }
    let typed=self.phase==3;
   match self.step_local_poll(source,native,body,&mut effect.nested(left)){
    RetainedWorkPoll::Pending{..} if step==0=>return(RetainedWorkPoll::Pending{work:effect.performed_work()},None),
    RetainedWorkPoll::Pending{..}=>return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:effect.performed_work()}),held),
    RetainedWorkPoll::Complete(turn)=>match turn.result{
     Err(mut error)=>{error.progress=total.saturating_add(error.progress);return(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error),work:effect.performed_work()}),None)}
     Ok(progress)=>{
      if progress==RetainedCloneProgress::default(){break}
       typed_completed|=typed;
      total=total.saturating_add(progress);
      left=RetainedCloneGrant{maximum_items:left.maximum_items.saturating_sub(progress.copied_items),maximum_copy_bytes:left.maximum_copy_bytes.saturating_sub(progress.copied_bytes),maximum_capacity_bytes:left.maximum_capacity_bytes.saturating_sub(progress.retained_capacity_bytes),maximum_release_bytes:left.maximum_release_bytes.saturating_sub(progress.released_bytes),..left};
     }
    }
   }
  }
  (RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(total),work:effect.performed_work()}),None)
 }
 fn step_action<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,OriginalReceivingPrimary>{
  self.validate_control(native)?;let grant=effect.grant();let demand=self.demands(source,body)?;if self.phase>=4||self.closing||self.closed||!funds(grant,demand){return Ok(Default::default())}
  let child=child(grant);
  match self.phase{
   0=>{native.checkpoint()?;perform(effect,1)?;let expected=semio_os_semio::declared_binary_prefix_byte(self.envelope,semio_os_semio::Component::Pack,1,self.position)?;if source.byte_at(self.position)!=expected{return Err(invalid("original snapshot Pack envelope differs from its authored identity").into())}self.position+=1;if self.position==self.prefix{self.phase=1;}Ok(receipt(demand))},
   1=>{let turn=RetainedRecordReceiving::admit_document(source,(self.prefix,self.source.extent),T::RECORD,self.limits.clone(),child);perform(effect,turn.work)?;let Some((record,progress))=turn.result?else{return Ok(Default::default())};self.record=Some(record);self.phase=2;Ok(progress)},
   2=>{let record=self.record.as_mut().ok_or_else(||invalid("native snapshot record is absent"))?;if !record.is_ready(){let work=effect.remaining_work_units()?.min(RECORD_BATCH_WORK);if work<RetainedRecordReceiving::action_work_ceiling(){return Ok(Default::default())}return record.advance(source,native,&mut effect.nested(child),work).result}let mut original=None;let turn=record.take_into(&mut original,child);perform(effect,turn.work)?;let progress=turn.result?;if let Some(record)=original{*self.generic.value=Some(FieldValue::Record(record));self.phase=3;}Ok(progress)},
    3=>{
     if self.binding.is_none(){perform(effect,1)?;self.binding=Some(T::receiving_cursor());return Ok(receipt(demand))}
     let binding=self.binding.as_mut().expect("binding admitted");
     if !binding.is_ready(){return match binding.select_advance(&self.generic.value,body,effect.maximum_work_units())?{
      OwnedAdvanceSelection::Local{..}=>unpoll(binding.advance_local(&mut self.generic.value,body,&mut effect.nested(child))).result,
      OwnedAdvanceSelection::Nested{..}=>{let witness=native.source_witness()?;unpoll(binding.advance_nested(&mut self.generic.value,native,witness,body,effect.maximum_work_units(),child)).result}
    }}
     let turn=unpoll(binding.take_into(&mut self.output.value,&mut effect.nested(child)));if self.output.value.is_some(){self.phase=4;}turn.result.map_err(OriginalReceivingPrimary::from)
   },
   _=>unreachable!(),
  }
 }
 /// 📑️ The schema-checked original Record may be projected in bounded domain rows before whole-owner binding.
 pub fn record_is_ready(&self)->bool{self.phase==3&&!self.closing&&!self.closed&&matches!(self.generic.value.as_ref(),Some(FieldValue::Record(_)))}
 /// 📬️ Transfers that exact generic Record once; its recipient owns all domain projection and retirement.
 pub fn take_record_into(&mut self,output:&mut Option<semio_framework_dsl_record::RecordValue>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  let demand=metadata::<semio_framework_dsl_record::RecordValue>();if output.is_some()||!self.record_is_ready()||!funds(grant,demand){return Ok(Default::default())}
  let Some(FieldValue::Record(record))=self.generic.value.take()else{unreachable!()};*output=Some(record);self.phase=5;Ok(receipt(demand))
 }
 /// 👁️ Completion includes the actual authored typed destination, independently of later source cleanup.
 pub fn is_ready(&self)->bool{self.phase==4&&!self.closing&&!self.closed&&self.output.value.is_some()}
 /// 📬️ Moves the same typed owner after a separately funded recipient admission.
 pub fn take_demand(&self)->Result<RetirementDemand,ValueError>{Ok(metadata::<T>())}
 pub fn take_into(&mut self,output:&mut Option<T>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{let demand=metadata::<T>();if output.is_some()||!self.is_ready()||!funds(grant,demand){return Ok(Default::default())}*output=self.output.value.take();self.phase=5;Ok(receipt(demand))}
 pub fn recovery_pending(&self)->bool{self.binding.as_ref().is_some_and(|binding|binding.recovery_pending())}
 pub fn recover_pending(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{if let Err(error)=self.validate_control(control){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}match self.binding.as_mut(){Some(binding)=>binding.recover_pending(control),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("snapshot binding is absent").into()),work:0})}}
 /// 🧹️ Each retained typed, generic and physical parser owner closes under its own next demand.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.recovery_pending(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"snapshot receiving requires its pending Source recovery before close"))}if self.closed{return Ok(Default::default())}if !self.closing{return Ok(metadata::<bool>())}if !self.output.terminal_is_empty(){return nested(self.output.close_demands(body)?)}if let Some(binding)=&self.binding{if !binding.terminal_is_empty(){return nested(binding.close_demands(body)?)}}if !self.generic.terminal_is_empty(){return nested(self.generic.close_demands(body)?)}if let Some(record)=&self.record{if !record.terminal_is_empty(){return nested(record.close_demands(body)?)}return Ok(metadata::<bool>())}Ok(metadata::<bool>())
 }
 /// ♻️ Every partial value remains resident when admission refuses or cancellation starts closure.
 /// ♻️ Settles the close poll as the erased cursor step.
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetirementStep{erased_cursor_turn(self.close_poll(body,effect))}
 pub fn close_poll(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let grant=effect.grant();let child=child(grant);
  let settle=|effect:&RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,ValueError>|RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(OriginalRetirementFailure::from),work:effect.performed_work()});
  if self.closed{return settle(effect,Ok(RetainedCloneStep::Complete(Default::default())))}
  let demand=match self.close_demands(body){Ok(demand)=>demand,Err(error)=>return settle(effect,Err(error))};if !funds(grant,demand){return settle(effect,Ok(RetainedCloneStep::Progress(Default::default())))}
  if !self.closing{if let Err(error)=perform(effect,1){return settle(effect,Err(error))}self.closing=true;return settle(effect,Ok(RetainedCloneStep::Progress(receipt(demand))))}
  if !self.output.terminal_is_empty(){return stepped(self.output.close_step(&mut effect.nested(child)))}
  if let Some(binding)=&mut self.binding{if !binding.terminal_is_empty(){return stepped(binding.close_step(&mut effect.nested(child)))}}
  if !self.generic.terminal_is_empty(){return stepped(self.generic.close_step(&mut effect.nested(child)))}
  if let Some(record)=&mut self.record{if !record.terminal_is_empty(){return match record.close_step(body,&mut effect.nested(child)){RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work})}}if let Err(error)=perform(effect,1){return settle(effect,Err(error))}self.record=None;return settle(effect,Ok(RetainedCloneStep::Progress(receipt(demand))))}
  if let Err(error)=perform(effect,1){return settle(effect,Err(error))}self.closed=true;settle(effect,Ok(RetainedCloneStep::Complete(receipt(demand))))
 }
 /// 🕳️ Terminal means no typed, generic or Pack backing can be released by implicit destruction.
 pub fn terminal_is_empty(&self)->bool{self.closed&&self.record.is_none()&&self.generic.terminal_is_empty()&&self.binding.as_ref().is_none_or(|binding|binding.terminal_is_empty())&&self.output.terminal_is_empty()}
}
impl<T:DslOwnedReceivingRecord+BorrowedDslRecord> Drop for OriginalSnapshotRecordReceiving<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original snapshot receiver abandoned paid source or partial typed owners")}}

impl<T:DslOwnedReceivingRecord+BorrowedDslRecord> RetireOwned for OriginalSnapshotRecordReceiving<T>{
 type RetirementCursor=Self;
 fn retirement_seed(mut self)->Self{self.closing=true;self}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
 fn controlled_retirement_supported()->bool{true}
}
impl<T:DslOwnedReceivingRecord+BorrowedDslRecord> RetirementCursor for OriginalSnapshotRecordReceiving<T>{
 fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demands(body)}
 semio_framework_value::native_retirement_reply!();
 fn terminal_is_empty(&self)->bool{Self::terminal_is_empty(self)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}

/// 🛂️ An inline validation owner checks a decoded snapshot and retires its own resources under the original caller.
/// The empty constructor must only initialize inline metadata: it must not allocate, release, call out or unwind.
/// Verification stays true after successful retirement; an empty terminal policy can be dropped without further work.
pub trait SnapshotValidationPolicy<T>:Send+'static{
 type Config:Copy;
 fn empty(config:Self::Config)->Self;
 fn demands(&self,value:&T,body:usize)->Result<RetirementDemand,ValueError>;
 fn select_advance(&self,value:&T,body:usize,maximum_work_units:u64)->Result<OwnedAdvanceSelection,ValueError>;
 fn step_local(&mut self,value:&T,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>;
 fn step_nested(&mut self,_:&T,_:&mut NativeDecodeControl<'_>,_:usize,_:u64,_:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("snapshot validation did not select nested work").into()),work:0})}
 fn recovery_pending(&self)->bool{false}
 fn recover_pending(&mut self,_:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("snapshot validation has no pending recovery").into()),work:0})}
 fn is_verified(&self)->bool;
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>;
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll;
 fn terminal_is_empty(&self)->bool;
}

/// 🔢️ An indexed checkpoint policy for bounded stateless validators.
pub struct IndexedSnapshotValidation<T>{checkpoint:fn(&T,usize)->Result<bool,ValueError>,position:usize,verified:bool}
impl<T:'static> SnapshotValidationPolicy<T> for IndexedSnapshotValidation<T>{
 type Config=fn(&T,usize)->Result<bool,ValueError>;
 fn empty(checkpoint:Self::Config)->Self{Self{checkpoint,position:0,verified:false}}
 fn demands(&self,_:&T,_:usize)->Result<RetirementDemand,ValueError>{Ok(metadata::<(usize,bool)>())}
 fn select_advance(&self,_:&T,_:usize,_:u64)->Result<OwnedAdvanceSelection,ValueError>{Ok(OwnedAdvanceSelection::Local{work:1})}
 fn step_local(&mut self,value:&T,_:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  let result: Result<RetainedCloneProgress, ValueError>=(||{let demand=metadata::<(usize,bool)>();if self.verified||!funds(effect.grant(),demand)||effect.maximum_work_units()==0{return Ok(Default::default())}perform(effect,1)?;if (self.checkpoint)(value,self.position)?{self.verified=true}else{self.position=self.position.checked_add(1).ok_or_else(||invalid("snapshot validation frontier overflow"))?}Ok(receipt(demand))})();
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()})
 }
 fn is_verified(&self)->bool{self.verified}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})}
 fn terminal_is_empty(&self)->bool{true}
}

/// ✅️ The stateless checkpoint spelling remains the indexed policy specialization.
pub type ValidatedSnapshotRecordReceiving<T> = StatefulValidatedSnapshotRecordReceiving<T,IndexedSnapshotValidation<T>>;

/// 🧳️ Holds decoded output until a stateful policy verifies it and retires all of its own resources.
pub struct StatefulValidatedSnapshotRecordReceiving<T:DslOwnedReceivingRecord+BorrowedDslRecord,V:SnapshotValidationPolicy<T>>{
 receiver:OriginalSnapshotRecordReceiving<T>,policy:V,
}
impl<T:DslOwnedReceivingRecord+BorrowedDslRecord,V:SnapshotValidationPolicy<T>> StatefulValidatedSnapshotRecordReceiving<T,V>{
 /// 📐️ Quotes the receiver, inline empty policy and original box before allocation.
 pub fn box_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Self>()+2*size_of::<Option<Box<Self>>>()+size_of::<OriginalSnapshotRecordReceiving<T>>()+size_of::<V>(),capacity_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 /// 📦️ Places the admitted original receiver and its empty validation owner in one paid box.
 pub fn admit_box<S:RetainedWireByteSource+?Sized>(source:&S,envelope:&'static str,limits:PackLimits,native:&NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>,config:V::Config)->RetainedWorkOutcome<Option<(Box<Self>,RetainedCloneProgress)>,ValueError>{
  let result=(||{let demand=Self::box_birth_demand();let grant=effect.grant();if !funds(grant,demand)||effect.maximum_work_units()==0{return Ok(None)}if effect.actual().is_some(){return Err(invalid("snapshot receiver allocation marker is occupied"))}perform(effect,1)?;let placement=2*size_of::<Self>()+2*size_of::<Option<Box<Self>>>();let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-placement,maximum_capacity_bytes:grant.maximum_capacity_bytes-demand.capacity_bytes,..grant};let Some((receiver,progress))=Self::admit(source,envelope,limits,native,child,config)?else{return Ok(None)};*effect.actual()=Some(0);let receiver=Box::new(receiver);*effect.actual()=Some(demand.capacity_bytes);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:placement+progress.copied_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()};Ok(Some((receiver,progress)))})();
  RetainedWorkOutcome{result,work:effect.performed_work()}
 }
 pub fn admit<S:RetainedWireByteSource+?Sized>(source:&S,envelope:&'static str,limits:PackLimits,native:&NativeDecodeControl<'_>,grant:RetainedCloneGrant,config:V::Config)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let overhead=size_of::<V>();if grant.maximum_copy_bytes<overhead{return Ok(None)}
  let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
  let Some((receiver,mut progress))=OriginalSnapshotRecordReceiving::admit(source,envelope,limits,native,child)?else{return Ok(None)};
  progress.copied_bytes+=overhead;Ok(Some((Self{receiver,policy:V::empty(config)},progress)))
 }
 pub fn demands<S:RetainedWireByteSource+?Sized>(&self,source:&S,body:usize)->Result<RetirementDemand,ValueError>{
  self.receiver.validate(source)?;if !self.receiver.is_ready(){return self.receiver.demands(source,body)}
  if !self.policy.is_verified(){return self.policy.demands(self.receiver.output.value.as_ref().ok_or_else(||invalid("validated snapshot output is absent"))?,body)}
  if !self.policy.terminal_is_empty(){return self.policy.close_demands(body)}Ok(Default::default())
 }
 pub fn select_advance<S:RetainedWireByteSource+?Sized>(&self,source:&S,body:usize,maximum_work_units:u64)->Result<OwnedAdvanceSelection,ValueError>{
  self.receiver.validate(source)?;if !self.receiver.is_ready(){return self.receiver.select_advance(source,body,maximum_work_units)}
  if !self.policy.is_verified(){return self.policy.select_advance(self.receiver.output.value.as_ref().ok_or_else(||invalid("validated snapshot output is absent"))?,body,maximum_work_units)}
  Ok(OwnedAdvanceSelection::Local{work:if self.policy.terminal_is_empty(){0}else{self.policy.close_work_demand(body)?}})
 }
 pub fn step_nested<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  if !self.receiver.is_ready(){return self.receiver.step_nested(source,native,body,maximum_work_units,grant)}
  if let Err(error)=self.receiver.validate(source).and_then(|()|self.receiver.validate_control(native)){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  if self.policy.is_verified(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("verified snapshot policy selected nested work").into()),work:0})}
  let Some(value)=self.receiver.output.value.as_ref()else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("validated snapshot output is absent").into()),work:0})};
  self.policy.step_nested(value,native,body,maximum_work_units,grant)
 }
 pub fn step_poll<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{
  if !self.receiver.is_ready(){return self.receiver.step_poll(source,native,body,effect)}
  if let Err(error)=self.receiver.validate(source).and_then(|()|self.receiver.validate_control(native)){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  if self.policy.is_verified(){if self.policy.terminal_is_empty(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}return self.policy.close_step(effect).map(|step|step.progress()).map_err(Into::into)}
  let Some(value)=self.receiver.output.value.as_ref()else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("validated snapshot output is absent").into()),work:0})};
  self.policy.step_local(value,body,effect)
 }
 pub fn is_ready(&self)->bool{self.receiver.is_ready()&&self.policy.is_verified()&&self.policy.terminal_is_empty()}
 pub fn recovery_pending(&self)->bool{self.receiver.recovery_pending()||self.policy.recovery_pending()}
 pub fn recover_pending(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{if self.policy.recovery_pending(){self.policy.recover_pending(control)}else{self.receiver.recover_pending(control)}}
 pub fn take_demand(&self)->Result<RetirementDemand,ValueError>{self.receiver.take_demand()}
 pub fn take_into(&mut self,output:&mut Option<T>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{if !self.is_ready(){return Ok(Default::default())}self.receiver.take_into(output,grant)}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.policy.terminal_is_empty(){self.policy.close_demands(body)}else{self.receiver.close_demands(body)}}
 pub fn close_poll(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{if !self.policy.terminal_is_empty(){self.policy.close_step(effect)}else{self.receiver.close_poll(body,effect)}}
 pub fn terminal_is_empty(&self)->bool{self.policy.terminal_is_empty()&&self.receiver.terminal_is_empty()}
}
impl<T:DslOwnedReceivingRecord+BorrowedDslRecord+Send+'static,V:SnapshotValidationPolicy<T>> semio_os_store_text_io::PagedSnapshotReceiver<T> for StatefulValidatedSnapshotRecordReceiving<T,V>{
 fn demands(&self,source:&dyn RetainedWireByteSource,body:usize)->Result<RetirementDemand,ValueError>{self.demands(source,body)}
 fn select_advance(&self,source:&dyn RetainedWireByteSource,body:usize,work:u64)->Result<semio_os_store_text_io::PagedSnapshotAction,ValueError>{Ok(match self.select_advance(source,body,work)?{OwnedAdvanceSelection::Local{work}=>semio_os_store_text_io::PagedSnapshotAction::Local{work},OwnedAdvanceSelection::Nested{work,items}=>semio_os_store_text_io::PagedSnapshotAction::Nested{work,items}})}
 fn step_local(&mut self,source:&dyn RetainedWireByteSource,native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.step_poll(source,native,body,effect)}
 fn step_nested(&mut self,source:&dyn RetainedWireByteSource,native:&mut NativeDecodeControl<'_>,body:usize,work:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.step_nested(source,native,body,work,grant)}
 fn recovery_pending(&self)->bool{self.recovery_pending()}
 fn recover_pending(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.recover_pending(control)}
 fn is_ready(&self)->bool{self.is_ready()}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{self.take_demand()}
 fn take_into(&mut self,output:&mut Option<T>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{self.take_into(output,grant)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demands(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let body=effect.grant().maximum_copy_bytes;self.close_poll(body,effect)}
 fn terminal_is_empty(&self)->bool{self.terminal_is_empty()}
}
impl<T:DslOwnedReceivingRecord+BorrowedDslRecord> OriginalArtifactSnapshotReceiving<T> for OriginalSnapshotRecordReceiving<T>{
 fn demands(&self,source:&[u8],body:usize)->Result<RetirementDemand,ValueError>{self.demands(source,body)}
 fn step(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{OriginalSnapshotRecordReceiving::step(self,source,native,body,effect)}
 fn nested_work(&self,source:&[u8],body:usize,maximum_work_units:u64)->Result<Option<(u64,usize)>,ValueError>{if self.phase!=3||self.closing||self.binding.as_ref().is_none_or(|binding|binding.is_ready()){return Ok(None)}Ok(match self.select_advance(source,body,maximum_work_units)?{OwnedAdvanceSelection::Nested{work,items}=>Some((work,items)),OwnedAdvanceSelection::Local{..}=>None})}
 fn step_nested(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.step_nested(source,native,body,maximum_work_units,grant)}
 fn recovery_pending(&self)->bool{self.recovery_pending()}
 fn recover_pending(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.recover_pending(control)}
 fn is_ready(&self)->bool{self.is_ready()}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{self.take_demand()}
 fn take_into(&mut self,output:&mut Option<T>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{self.take_into(output,grant)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demands(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let body=effect.grant().maximum_copy_bytes;OriginalSnapshotRecordReceiving::close_poll(self,body,effect)}
 fn terminal_is_empty(&self)->bool{self.terminal_is_empty()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[path="📜️pair/🦀️.rs"]
mod pair;
pub use pair::{OriginalArtifactHistoryReadLimits,OriginalArtifactPairBirth,OriginalArtifactPairReceiving,OriginalArtifactPairFailure,OriginalArtifactPairCause,OriginalOwnedPairJob,OriginalPairIdentity,OriginalPairStage,OriginalTypedPairStage,OriginalVerifiedPair};

#[cfg(test)]
#[path="../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs"]
pub(crate) mod original_close;
