//! 🧵️ Resumable interactive job protocol and its original caller authority.
//!
//! See `README.md`.

pub use semio_framework_job_receiving::{OriginalNativeReceivingOutcome,OriginalJobConstructionDriver,OriginalJobConstructionRecipient,OriginalJobWorkDriver,OriginalJobWorkRecipient};
pub use semio_framework_job_replacement::{ReplacementIdentity,ReplacementStaleness};
/// 🌿️ The original decoder loan lent by the job's native retirement callbacks.
pub use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
pub use semio_framework_job_failure::{OriginalNativeDecodeSource,OriginalNativeFrameOutcome,OriginalNativeFrameSource,OriginalNativeFrameStatus,key_original_native_decoder_failure,project_original_native_decoder_failure};
use semio_framework_job_receiving::{retained_delta,retained_remaining,retained_min,retained_is_subset};
use semio_framework_trace::TraceEvent;
use semio_framework_job_context_ledger::{StepLedger,ParkedState,TurnFloor,TurnReserve,OriginalBirthBaseline,SourceTurnReference,JobPayloadLedgerReference,StepCancelReference};
pub use semio_framework_job_context_ledger::{NativeReadinessInterruption,NativeReadinessWitness};
use std::future::Future;
use std::mem::ManuallyDrop;
use std::sync::Arc;
pub use semio_framework_value_retained_clone::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
pub use semio_framework_value_retained_clone::RetirementDemand;
pub use semio_framework_value_control_contract::{OriginalSourceTurn,OriginalSourceTurnIssuer,OriginalSourceTurnIdentity,OriginalSourceTurnWitness};

use semio_framework_value_retained_clone::{ValueError, ValueRefusalKind};
#[path="../📬️outcome/⏸️continuation/🦀️.rs"]
pub(crate) mod original_job_continuation;
#[doc(hidden)]
pub use original_job_continuation::source as original_return_source;
pub use semio_framework_job_failure::{OriginalSourceCloseFailure,project_original_source_close_failure,key_original_source_close_failure,OriginalFailureContext,OriginalWorkFailure,OriginalTurnFailure,OriginalTurnPrimary,OriginalReceivingPrimary,OriginalRetirementReceivingPrimary,OriginalClosureFailure,OriginalDomainFailure,OriginalDomainPrimary,OriginalDomainReservation,OriginalDomainProjection,OriginalDomainView,admit_original_domain_failure,original_domain_failure_demand,project_original_turn_failure,key_original_turn_failure,project_original_value_error,key_original_value_error,project_original_fault,key_original_fault,project_original_retirement_failure,key_original_retirement_failure,project_original_retirement_receiving,key_original_retirement_receiving,project_original_receiving_primary,key_original_receiving_primary};
#[path="../♻️retirement/🎟️context/🦀️.rs"]
mod original_close_context;
pub use original_close_context::{close_original_source_effect_step,close_original_quoted_retained_step,receive_original_retained_work,receive_original_receiving_work,close_original_granted_step,close_original_nested_step,close_original_retained_step,close_original_retained_turn,close_original_effect_step,close_original_retained_effect_step};

#[cfg(test)]
use std::time::Instant;

#[cfg(test)] use semio_framework_trace::{record_operation_started};

pub use semio_framework_async::{CancelToken,CancelTokenAlias,CancelTokenRetirement,CancelTokenRetirementError,OriginalCancelRootAdmission,OriginalCancelRootIdentity};
pub use semio_framework_async::{Lane, ProcessKind, WorkerPool, WorkerPoolConfig};
pub use semio_framework_trace::{Generation, InteractiveStage, OperationId, allocate_operation_id, allocate_operation_id_in_slot, interactive_step_contract_violated, runtime_diagnostics_enabled, set_runtime_diagnostics, INTERACTIVE_STEP_CEILING_US, RUNTIME_DIAGNOSTICS_ENV, SUSTAINED_OVERRUN_QUARANTINE_STEPS};

pub use semio_framework_job_payload::{JobPayloadStep, OriginalJobPayloadAdmission, JobPayloadAuthority, JobPayloadOperationLedger, JobPayloadPage, JobPayloadPageSource, JobPayloadStream, JobPayloadAdmissionFault, JobPayloadRejectedPage, RetainedJobPayload, RetainedJobPayloadReader, RetainedPayloadBuilder, OriginalPayloadSourceIdentity, OriginalPayloadBuilderIdentity, JOB_PAYLOAD_PROCESS_OWNED_BYTES, JOB_PAYLOAD_PAGE_BYTES, JOB_PAYLOAD_OPERATION_PAGES, JOB_PAYLOAD_OPERATION_BYTES, JOB_PAYLOAD_PROCESS_BYTES};

pub use semio_framework_job_clock::{BACKGROUND_LANE_FUEL, BACKGROUND_LANE_WALL_US, CommitPolicy, CommitValidation, INTERACTIVE_LANE_FUEL, INTERACTIVE_LANE_WALL_US, JobSequenceExhausted, CALLBACK_TURN_FUEL_FLOOR, MAINTENANCE_LANE_FUEL, MAINTENANCE_LANE_WALL_US, Operation, RevisionId, StepBudget, USER_VISIBLE_LANE_FUEL, USER_VISIBLE_LANE_WALL_US, child_cancel_token, default_now_ms, default_now_us, install_microsecond_clock, logical_now_us, microseconds_from_milliseconds, root_cancel_token, validate_commit, validate_commit_with};

pub use semio_framework_job_outcome::{Checkpoint,CommitCandidate,InteractiveJobCloseStep,JobFault,StepOutcome};
pub use semio_framework_job_clock::{ClockStride,InstantDeadline};
pub use semio_framework_job_clock::{OriginalClockAction,OriginalClockAuthority,OriginalClockDeadline,OriginalClockObservation,OriginalClockDecisionFrame,OriginalClockDecisionStatus,OriginalClockProducer,OriginalClockReply,OriginalClockReplyComplete,OriginalSystemClockContext};
pub use semio_framework_job_clock::OriginalSystemClock;

//#region 🕰️Clock

#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
pub use semio_framework_async::install_browser_monotonic_clock;

//#endregion 🕰️Clock

//#region 📄️RetainedPayload

pub use semio_framework_job_outcome::{close_step_outcome_slot,step_outcome_slot_retirement_demands,step_outcome_slot_retirement_work,JobOutcomeSlot,JobPayloadSlot};

pub use semio_framework_job_work_grant as retained_work;

pub use semio_framework_job_outcome_borrow::{JobOutcomeAdmission,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeKind,JobOutcomeView,JobOutcomeDescriptorSlot};
impl semio_framework_job_outcome_borrow::JobOutcomeContext for StepContext<'_>{
 fn retained_grant(&self)->RetainedCloneGrant{self.retained_grant()}fn should_yield(&self)->bool{self.should_yield()}fn retirement_should_yield(&self)->bool{self.retirement_should_yield()}fn consume_retained(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{self.consume_retained(progress)}fn consume_fuel(&mut self,work:u64){self.consume_fuel(work)}fn operation(&self)->OperationId{self.operation()}fn generation(&self)->Generation{self.generation()}fn original_retirement_active(&self)->bool{self.original_retirement_active()}
}
#[path="🪪️binding/🦀️.rs"]
mod original_source_binding;
pub use original_source_binding::OriginalSourceBinding;





#[path="🎟️source/🦀️.rs"]
mod owned_source;
pub use owned_source::{OriginalCallerCloseReturn,OriginalCallerSourceParent,OriginalCallerSourceLoan,ORIGINAL_NATIVE_SOURCE_CAPACITY,OriginalNativeLease,OriginalNativeRetirement,OriginalNativeBorrow,OriginalNativeBorrowed,OriginalNativeRecipientIdentity,OriginalNativeRecipientClosed,OriginalNativeRetiredWitness,OriginalNativeRetirementScope};
#[path="🛬️owned/🦀️.rs"]
mod original_job_decoder;
pub use original_job_decoder::{OriginalJobDecodeOwner,OriginalCreditedOutput};
#[path="🛬️observed/🦀️.rs"]
mod original_observed_receiving;
pub use original_observed_receiving::{OriginalObservedReceivingPoll,OriginalObservedReceivingReceipt,OriginalObservedReceivingOutcomeExt,OriginalSourceReceivingChild};
//#endregion 📄️RetainedPayload

#[path="📦️return/🪶️weak/🦀️.rs"]
mod original_native_weak_return;


//#region 🧭️StepContext
/// 🧭️ Borrows one job step’s identity, budget, cancellation, clock and preview cursor; its plain accounting lives in the dereferenced [`StepLedger`], the Source parent, decoder owner and Weak parent it holds stay here.
pub struct StepContext<'a> {
    ledger:StepLedger<'a>,
    original_decoder:Option<&'a mut OriginalJobDecodeOwner>,
    source_parent: Option<&'a OriginalCallerSourceParent>,
    native_weak_parent:Option<original_native_weak_return::OriginalNativeWeakParent>,
    retained_loan_storage_ceiling:Option<(usize,usize)>,
}
impl<'a> std::ops::Deref for StepContext<'a>{type Target=StepLedger<'a>;fn deref(&self)->&Self::Target{&self.ledger}}
impl<'a> std::ops::DerefMut for StepContext<'a>{fn deref_mut(&mut self)->&mut Self::Target{&mut self.ledger}}

impl Drop for StepContext<'_>{fn drop(&mut self){let this=&mut self.ledger;if let Some((recipient,start))=this.original_physical_recipient.as_mut(){let delta=retained_delta(*this.retained_progress,*start);**recipient=recipient.checked_add(delta).expect("original physical receipt exceeds usize");}if this.reserved_observer.is_some(){*this.retained_progress=semio_framework_job_return_budget::source_fresh_progress(*this.retained_progress,this.reserved_return_progress).expect("actual reserved effects exceed their aggregate observer");}let business=this.original_work_units_spent();if let Some(recipient)=this.original_work_recipient.as_mut(){**recipient=recipient.checked_add(business).expect("original source work counter exceeds u128");}}}

fn replaced_context<R>(result:Result<R,OriginalTurnFailure>,message:std::borrow::Cow<'static,str>)->Result<R,OriginalTurnFailure>{let refusal=||{let mut refusal=ValueError::invariant("");refusal.message=message.clone();refusal};Err(match result{Ok(_)=>{let mut failure=OriginalTurnFailure::from(refusal());failure.context_refusal=Some(refusal());failure},Err(mut failure)=>{if failure.context_refusal.is_none(){failure.context_refusal=Some(refusal())}failure}})}
#[derive(Clone,Copy)]
/// 🪪️ Pins the exact turn context a loan or parked wallet was lent from.
pub struct OriginalRetainedLoanIdentity{turn:Option<OriginalSourceTurnIdentity>,parent:Option<usize>,recipient:usize,cursor:usize,ledger:usize,operation:OperationId,generation:Generation,clock:fn()->Option<u64>,deadline:u64}
impl OriginalRetainedLoanIdentity{
 pub fn capture(cx:&StepContext<'_>)->Self{Self{turn:cx.original_source_turn_identity(),parent:cx.source_parent.map(|parent|parent as*const _ as usize),recipient:cx.retained_progress as*const _ as usize,cursor:cx.preview_sequence as*const _ as usize,ledger:Arc::as_ptr(&cx.payload_ledger)as usize,operation:cx.operation,generation:cx.generation,clock:cx.now_us,deadline:cx.deadline_us}}
 pub fn matches(&self,cx:&StepContext<'_>)->bool{self.turn==cx.original_source_turn_identity()&&self.parent==cx.source_parent.map(|parent|parent as*const _ as usize)&&self.recipient==cx.retained_progress as*const _ as usize&&self.cursor==cx.preview_sequence as*const _ as usize&&self.ledger==Arc::as_ptr(&cx.payload_ledger)as usize&&self.operation==cx.operation&&self.generation==cx.generation&&std::ptr::fn_addr_eq(self.clock,cx.now_us)&&self.deadline==cx.deadline_us}
}
struct OriginalRetainedLoan<'a>{target:*mut StepContext<'a>,original:RetainedCloneGrant,storage_ceiling:Option<(usize,usize)>,identity:OriginalRetainedLoanIdentity}
struct OriginalRetirementLoan<'a>{target:*mut StepContext<'a>,original:bool,identity:OriginalRetainedLoanIdentity}
impl Drop for OriginalRetirementLoan<'_>{fn drop(&mut self){unsafe{if self.identity.matches(&*self.target){(*self.target).ledger.original_retirement=self.original}}}}
impl OriginalRetainedLoan<'_>{fn matches_original(&self)->bool{unsafe{self.identity.matches(&*self.target)}}}
impl Drop for OriginalRetainedLoan<'_>{fn drop(&mut self){
 if self.matches_original(){unsafe{
  (*self.target).ledger.retained=self.original;
  (*self.target).retained_loan_storage_ceiling=self.storage_ceiling;
 }}
}}
struct OriginalWorkLoan<'a>{target:*mut StepContext<'a>,fuel:u64,semantic_step_limit:Option<u64>,deadline:u64,loaned:Option<u64>,issued:u64,spent:u128,reserved:u64,cancel:usize,identity:OriginalRetainedLoanIdentity}
impl OriginalWorkLoan<'_>{fn matches_source(&self)->bool{let cx=unsafe{&*self.target};self.identity.matches(cx)&&self.cancel==cx.original_cancel_token()as*const CancelToken as usize&&cx.work_units_spent>=self.spent&&cx.reserved_return_work>=self.reserved}fn matches_original(&self)->bool{if !self.matches_source(){return false}let cx=unsafe{&*self.target};let physical=cx.work_units_spent-self.spent;let reserved=u128::from(cx.reserved_return_work-self.reserved);physical.checked_sub(reserved).is_some_and(|work|work<=u128::from(self.issued))&&cx.fuel_remaining<=self.issued}}
/// 🗣️ Says whether the loan lost its context or which stage overspent its issued work.
impl OriginalWorkLoan<'_>{fn refusal_message(&self)->std::borrow::Cow<'static,str>{if !self.matches_source(){return "original work loan callback replaced its initiating context".into()}let cx=unsafe{&*self.target};format!("original work loan callback spent {} of {} issued work units with {} reserved and {} left (stage {})",cx.work_units_spent-self.spent,self.issued,cx.reserved_return_work-self.reserved,cx.fuel_remaining,cx.stage).into()}}
impl Drop for OriginalWorkLoan<'_>{fn drop(&mut self){if self.matches_source(){let cx=unsafe{&mut*self.target};let physical=cx.work_units_spent-self.spent;let reserved=cx.reserved_return_work.saturating_sub(self.reserved);let spent=physical.saturating_sub(u128::from(reserved));cx.fuel_remaining=self.fuel.saturating_sub(u64::try_from(spent).unwrap_or(u64::MAX));cx.semantic_step_limit=self.semantic_step_limit;cx.deadline_us=self.deadline;cx.loan_deadline_us=self.loaned;}}}

impl JobPayloadStep for StepContext<'_> {
    fn payload_ledger(&self) -> &Arc<JobPayloadOperationLedger> { &self.payload_ledger }
    fn payload_page_granted(&self) -> bool { self.payload_page_granted }
    fn grant_payload_page(&mut self) { self.payload_page_granted = true; }
    fn is_cancelled(&self) -> bool { StepContext::is_cancelled(self) }
    fn should_yield(&self) -> bool { StepContext::should_yield(self) }
    fn retained_grant(&self) -> RetainedCloneGrant { StepContext::retained_grant(self) }
    fn consume_retained(&mut self, progress: RetainedCloneProgress) -> Result<(), ValueError> { StepContext::consume_retained(self, progress) }
}



impl<'a> StepContext<'a> {
    pub fn is_cancelled(&self)->bool{self.ledger.is_cancelled()}
    pub fn should_yield(&self)->bool{self.ledger.should_yield()}
    pub fn retirement_should_yield(&self)->bool{self.ledger.retirement_should_yield()}
    pub fn retained_grant(&self)->RetainedCloneGrant{self.ledger.retained_grant()}
    #[track_caller]
    pub fn consume_retained(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{self.ledger.consume_retained(progress)}
    pub fn consume_fuel(&mut self,units:u64){self.ledger.consume_fuel(units)}
    pub fn operation(&self)->OperationId{self.ledger.operation()}
    pub fn generation(&self)->Generation{self.ledger.generation()}
    pub fn original_retirement_active(&self)->bool{self.ledger.original_retirement_active()}
    pub fn consume_receiving_retained(&mut self,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(),ValueError>{self.ledger.consume_receiving_retained(grant,progress)}
    pub fn park_take(&mut self,posted:RetainedCloneProgress)->(u64,ParkedState){self.ledger.park_take(posted)}
    pub fn park_restore(&mut self,state:ParkedState){self.ledger.park_restore(state)}
    pub fn park_return(&mut self,sequence:u64,clock:Option<ClockStride>){self.ledger.park_return(sequence,clock)}
    pub fn with_native_encoder_work<T,E:From<ValueError>>(&mut self,native:&mut semio_framework_value::NativeEncodeControl<'_>,operation:impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>)->Result<T,E>)->Result<T,E>{self.ledger.with_native_encoder_work(native,operation)}
    pub fn settle_original_birth(&mut self,declared:usize,before:RetainedCloneProgress)->Result<usize,ValueError>{self.ledger.settle_original_birth(declared,before)}
    pub fn charge_retained_item(&mut self,copy:usize,capacity:usize,release:usize)->Result<bool,ValueError>{self.ledger.charge_retained_item(copy,capacity,release)}
    pub fn charge_retirement_retained_item(&mut self,copy:usize,capacity:usize,release:usize)->Result<bool,ValueError>{self.ledger.charge_retirement_retained_item(copy,capacity,release)}
    pub fn charge_work_units(&mut self,units:u64)->bool{self.ledger.charge_work_units(units)}
    pub fn charge_work_unit(&mut self)->bool{self.ledger.charge_work_unit()}
    pub fn settle_receiving_scope(&mut self)->Result<(),ValueError>{self.ledger.settle_receiving_scope()}
    pub fn reserve_turn_floor(&mut self,floor:TurnFloor)->TurnReserve{self.ledger.reserve_turn_floor(floor)}
    pub fn renew_payload_page_grant(&mut self){self.ledger.renew_payload_page_grant()}
    pub fn release_turn_reserve(&mut self,reserve:TurnReserve)->usize{self.ledger.release_turn_reserve(reserve)}
    pub fn exclude_original_birth(&mut self,baseline:OriginalBirthBaseline){self.ledger.exclude_original_birth(baseline)}
    pub fn acknowledge_return_rows_locally(&mut self)->Result<(),ValueError>{self.ledger.acknowledge_return_rows_locally()}
    pub fn select_original_return_acknowledgement(&mut self,local:bool)->Result<(),ValueError>{self.ledger.select_original_return_acknowledgement(local)}
    pub fn receive_original_reserved_return(&mut self,progress:RetainedCloneProgress,work:u64)->Result<(),ValueError>{self.ledger.receive_original_reserved_return(progress,work)}
    pub fn consume_work(&mut self,work:u128){self.ledger.consume_work(work)}
    pub fn set_stage(&mut self,label:&'static str)->Option<TraceEvent>{self.ledger.set_stage(label)}
    pub fn next_preview_sequence(&mut self)->Result<u64,JobSequenceExhausted>{self.ledger.next_preview_sequence()}
    /// 🎟️ Borrows the Source return budget this context holds, if any.
    #[doc(hidden)]
    pub fn source_parent_ref(&self)->Option<&'a OriginalCallerSourceParent>{self.source_parent}
    pub fn admit_original_core_wire_delivery(&mut self)->Result<bool,OriginalTurnFailure>{original_job_continuation::source::admit_original_core_wire_delivery(self)}
    /// 🗂️ Requests the return table's birth, which the resident birth service does inside the turn; true only if this very call admitted a table.
    pub fn admit_original_return_table(&mut self)->Result<bool,OriginalTurnFailure>{original_job_continuation::source::admit_original_return_table(self)}
    /// 🌱️ Requests the return table's birth and answers whether the table is born and the Source origin current for this turn, the explicit predicate a caller waits on.
    pub fn admit_original_return_origin(&mut self)->Result<bool,OriginalTurnFailure>{original_job_continuation::source::admit_original_return_table(self)?;Ok(self.return_budget.as_ref().is_some_and(|budget|budget.get().table().is_some())&&self.original_return_origin_current()?)}
    /// 🔭️ Whether the Source origin is current for this turn.
    pub fn original_return_origin_current(&mut self)->Result<bool,OriginalTurnFailure>{let parent=self.original_source_parent()?;parent.admit_return_origin(self)}
    pub fn admit_original_escrow_publisher(&mut self)->Result<bool,OriginalTurnFailure>{original_job_continuation::source::admit_original_escrow_publisher(self)}
    pub fn publish_original_escrow(&mut self,header:usize,expose:impl for<'loan> FnOnce(&'loan [u8])->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{original_job_continuation::source::publish_original_escrow(self,header,expose)}
    pub fn native_receiving_identity(&self)->Option<(semio_framework_value_native_owned::NativeAllocationIdentity,u64)>{self.original_decoder.as_deref().and_then(|owner|owner.receiving_identity())}
    /// 📊️ Reads what the borrowed original decoder has admitted and not yet been credited.
    pub fn decoder_owned_bytes(&self)->usize{self.original_decoder.as_deref().map_or(0,|owner|owner.owned_bytes())}
    /// ♻️ Credits one retired command's admission back to the borrowed original decoder.
    pub fn release_decoder_ownership(&mut self,bytes:usize)->Result<(),semio_framework_value_native_owned::ValueError>{if bytes==0{return Ok(())}self.original_decoder.as_deref_mut().ok_or_else(||semio_framework_value_native_owned::ValueError::invariant("original decoder absent for its credit"))?.release_owned(bytes)}
    /// 🧮️ Adds what this body admitted on the original decoder to its owner's charge.
    pub fn charge_decoder<T>(&mut self,charge:&mut usize,body:impl FnOnce(&mut Self)->T)->T{let before=self.decoder_owned_bytes();let result=body(self);*charge=charge.saturating_add(self.decoder_owned_bytes().saturating_sub(before));result}
    pub fn with_original_decoder(mut self,original:&'a mut OriginalJobDecodeOwner)->Self{self.original_decoder=Some(original);self}
    /// 🫴️ Loans original cancellation, clock, remaining credits and the shared construction receipt; with no quote its scope claims at most half of the turn, so it never starves the turn that drives it.
    pub fn with_native_receiving(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation=Some(operation);self.original_receiving_outcome(out,None,Default::default(),semio_framework_job_receiving::OriginalReceivingOperation::Receive(&mut |native,grant|operation.take().unwrap()(native,grant)))
    }
    /// 🤝️ Lends the decoder, grant and work available to its receiving body; the scope's share is raised to cover `floor`, the next indivisible action, never above the whole turn.
    pub fn with_native_receiving_work(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,floor:semio_framework_value_retained_clone::RetirementDemand,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        if self.receiving_floor_exceeds_turn(floor){return Ok(false)}
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation=Some(operation);let quote=self.covering_receiving_quote(floor);self.original_receiving_outcome(out,quote,Self::floor_grant(floor),semio_framework_job_receiving::OriginalReceivingOperation::ReceiveWithWork(&mut |native,grant,units|operation.take().unwrap()(native,grant,units)))
    }
    /// 🔪️ Like [`Self::with_native_receiving_work`], but the automatic claim never exceeds `slice` on any axis, so a held scope credit stays a bounded share of Source stock; `floor` raises it to cover the next indivisible action.
    pub fn with_native_receiving_slice(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,floor:semio_framework_value_retained_clone::RetirementDemand,slice:RetainedCloneGrant,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        if self.receiving_floor_exceeds_turn(floor){return Ok(false)}
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation=Some(operation);let quote=self.sliced_receiving_quote(floor,slice);self.original_receiving_outcome(out,Some(quote),Self::floor_grant(floor),semio_framework_job_receiving::OriginalReceivingOperation::ReceiveWithWork(&mut |native,grant,units|operation.take().unwrap()(native,grant,units)))
    }
    /// 🎯️ Like [`Self::with_native_receiving`], but its scope claims exactly the quoted grant and work plus its own control.
    pub fn with_native_receiving_quoted(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,quote:(RetainedCloneGrant,u64),operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation=Some(operation);let floor=Self::quote_floor(quote.0);self.original_receiving_outcome(out,Some(quote),floor,semio_framework_job_receiving::OriginalReceivingOperation::Receive(&mut |native,grant|operation.take().unwrap()(native,grant)))
    }
    /// 🎯️ Like [`Self::with_native_receiving_quoted`], but the quote is the caller's whole indivisible need on every axis, work included: a held scope credit that cannot cover all of it is topped up from fresh stock (or the call waits) instead of serving a shrunken grant whose first action nobody can fund.
    pub fn with_native_receiving_exact(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,quote:(RetainedCloneGrant,u64),operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation=Some(operation);let floor=Self::quote_floor(quote.0);self.original_receiving_outcome_exact(out,Some(quote),floor,semio_framework_job_receiving::OriginalReceivingOperation::Receive(&mut |native,grant|operation.take().unwrap()(native,grant)),true,None,None)
    }
    /// ⏰️ Reports the actual deadline refusal of this invocation's native readiness predicate.
    pub fn with_native_receiving_exact_interruption(
        &mut self,
        out: &mut Option<OriginalNativeReceivingOutcome>,
        quote: (RetainedCloneGrant, u64),
        operation: impl FnOnce(
            &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
            RetainedCloneGrant,
            &NativeReadinessWitness,
        ) -> Result<(), ValueError>,
    ) -> Result<Option<NativeReadinessInterruption>, OriginalTurnFailure> {
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let witness = NativeReadinessWitness::default();
        let mut operation = Some(operation);
        self.original_receiving_outcome_exact(
            out,
            Some(quote),
            Self::quote_floor(quote.0),
            semio_framework_job_receiving::OriginalReceivingOperation::Receive(
                &mut |native, grant| operation.take().unwrap()(native, grant, &witness),
            ),
            true,
            Some(&witness),
            None,
        )?;
        Ok(witness.interruption())
    }
    /// 🎯️ Like [`Self::with_native_receiving_quoted`], and the callback receives the scope body fuel so its effect stays inside that fuel.
    pub fn with_native_receiving_quoted_work(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,quote:(RetainedCloneGrant,u64),operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation=Some(operation);let floor=Self::quote_floor(quote.0);self.original_receiving_outcome(out,Some(quote),floor,semio_framework_job_receiving::OriginalReceivingOperation::ReceiveWithWork(&mut |native,grant,units|operation.take().unwrap()(native,grant,units)))
    }
    /// ⛽️ Offers at most the quoted Work from the actual fresh and held Source credit, and passes the admitted amount to the callback.
    pub fn with_native_receiving_adaptive_work(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,quote:(RetainedCloneGrant,u64),work_refusal:&mut Option<(u64,bool)>,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        *work_refusal=None;
        self.refuse_impossible_receiving_need(quote.0)?;
        let source_credit = self.adaptive_native_receiving_work(quote.1)?;
        let work = source_credit.map_or(quote.1, |(offered, _)| offered);
        if work == 0 {
            if source_credit.is_some_and(|(_, maximum)| maximum == 0) {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "original native receiving Source has no spendable work").into());
            }
            self.note_silent_gate("receiving:adaptive-work-zero",None);if runtime_diagnostics_enabled(){eprintln!("[TRACE] receiving adaptive-work-zero quote={:?} credit={source_credit:?} fuel={}",quote,self.fuel_remaining)}
            return Ok(false);
        }
        let mut operation=Some(operation);let floor=Self::quote_floor(quote.0);let mut refused=None;
        let result=self.original_receiving_outcome_exact(out,Some((quote.0,work)),floor,semio_framework_job_receiving::OriginalReceivingOperation::ReceiveWithWork(&mut |native,grant,units|operation.take().unwrap()(native,grant,units)),false,None,Some(&mut refused));
        *work_refusal = refused.map(|required| (required, source_credit.is_some_and(|(_, maximum)| required > maximum)));
        if matches!(result,Ok(false)){let found=if runtime_diagnostics_enabled(){Some(StepLedger::silent_gate_text())}else{None};self.note_silent_gate("receiving:adaptive-not-admitted",None);if let Some(found)=found{eprintln!("[TRACE] receiving adaptive-not-admitted slot-before=[{found}] quote={:?} work={work} floor={floor:?} credit={source_credit:?} refused={refused:?} grant={:?} fuel={}",quote,self.retained_grant(),self.fuel_remaining)}}
        result
    }
    /// ♻️ Loans retirement-only authority after cancellation while retaining the original deadline, fuel and physical credits.
    pub fn with_native_retirement<T>(&mut self,operation:impl FnOnce(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<T,ValueError>)->Result<T,ValueError>{
        if self.fuel_remaining==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original retirement turn has no fuel"));}
        let grant=self.retained_grant();let mut observed=0;let source=self.original_source_turn_identity();let Self{original_decoder,ledger,..}=self;let StepLedger{deadline_us,now_us,original_retirement,fuel_remaining,clock,source_turn,..}=ledger;let witness=source_turn.as_ref().map(|turn|turn.token().witness());let owner=original_decoder.as_deref_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native retirement requires the original Job decoder issuer"))?;let retirement=&*original_retirement;let original_deadline=&*deadline_us;let now=*now_us;let seed=clock.get().nested();let(mut callback_stride,mut deadline_stride,mut ready_stride)=(seed,seed,seed);let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|*retirement||callback_stride.before_deadline(now,*original_deadline);let mut deadline=||*retirement||deadline_stride.before_deadline(now,*original_deadline);let mut ready=||*retirement||ready_stride.before_deadline(now,*original_deadline);let mut work=OriginalJobWorkRecipient::new(fuel_remaining,&mut ready).with_source(source);semio_framework_job_receiving::native_call_result(owner.retire(grant,&mut callback,&mut deadline,&mut work,&mut observed,witness,operation))
    }
    /// 🌉️ Runs one non-suspending unit step and retains every original receiving refusal.
    pub fn with_native_receiving_ready(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,step:impl AsyncFnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
        self.with_native_receiving(out,|control,grant|{let mut task=std::task::Context::from_waker(std::task::Waker::noop());let mut future=std::pin::pin!(step(control,grant));match future.as_mut().poll(&mut task){std::task::Poll::Ready(result)=>result,std::task::Poll::Pending=>Err(ValueError::invariant("original receiving scope cannot span a suspension"))}})
    }
    pub fn new(operation: OperationId, generation: Generation, budget: StepBudget, cancel: CancelToken, now_us: fn() -> Option<u64>, preview_sequence: &'a mut u64,retained_progress:&'a mut RetainedCloneProgress) -> StepContext<'a> {
        StepContext::with_payload_ledger(budget, cancel, now_us, ClockStride::new(), preview_sequence, Arc::new(JobPayloadOperationLedger::new(operation, generation)),retained_progress)
    }
    #[doc(hidden)]
    pub fn with_payload_ledger(budget: StepBudget, cancel: CancelToken, now_us: fn() -> Option<u64>, clock: ClockStride, preview_sequence: &'a mut u64, payload_ledger: Arc<JobPayloadOperationLedger>,retained_progress:&'a mut RetainedCloneProgress) -> StepContext<'a> {
        let (operation, generation) = (payload_ledger.operation, payload_ledger.generation);
        StepContext::assemble(operation,generation,budget,clock,StepCancelReference::Owned(cancel),JobPayloadLedgerReference::Owned(payload_ledger),now_us,preview_sequence,retained_progress)
    }
    fn assemble(operation: OperationId, generation: Generation, budget: StepBudget, clock: ClockStride, cancel: StepCancelReference<'a>, payload_ledger: JobPayloadLedgerReference<'a>, now_us: fn() -> Option<u64>, preview_sequence: &'a mut u64, retained_progress:&'a mut RetainedCloneProgress) -> StepContext<'a> {
        StepContext { ledger:StepLedger::assemble(operation,generation,budget,clock,cancel,payload_ledger,now_us,preview_sequence,retained_progress),original_decoder:None,source_parent:None,native_weak_parent:None,retained_loan_storage_ceiling:None }
    }
    pub fn with_payload_authority(operation:OperationId,generation:Generation,budget:StepBudget,cancel:&'a CancelToken,now_us:fn()->Option<u64>,preview_sequence:&'a mut u64,retained_progress:&'a mut RetainedCloneProgress,authority:&'a JobPayloadAuthority)->Result<Self,ValueError>{
        let Some(original)=authority.original()else{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original payload authority has already closed"))};
        if original.operation!=operation||original.generation!=generation{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original payload authority identity does not match caller turn"))}
        if !retained_progress.fits(budget.retained){return Err(ValueError::invariant("original job recipient exceeds incoming retained grant"))}
        Ok(Self::assemble(operation,generation,budget,ClockStride::new(),StepCancelReference::Borrowed(cancel),JobPayloadLedgerReference::Borrowed(authority),now_us,preview_sequence,retained_progress))
    }
    pub fn with_retained_loan<R:Copy>(&mut self,requested:RetainedCloneGrant,run:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{
        self.with_retained_loan_limit(Some(requested),run)
    }
    fn with_retained_loan_limit<R:Copy>(&mut self,requested:Option<RetainedCloneGrant>,run:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{
        let original=self.retained;let posted=retained_delta(self.retained_progress(),self.reserved_return_progress);
        if !posted.fits(original){return Err(ValueError::invariant("original retained loan recipient already exceeds its ceiling").into())}
        let available=self.retained_grant_at(posted,self.visible_source_remaining().map(|(grant,_)|grant));
        let remaining=requested.map_or(available,|grant|grant.restricted_by(available));
        let ceiling=|paid:usize,remaining:usize|paid.checked_add(remaining).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"original retained loan ceiling overflow"));
        let narrowed=RetainedCloneGrant{maximum_items:ceiling(posted.copied_items,remaining.maximum_items)?,maximum_copy_bytes:ceiling(posted.copied_bytes,remaining.maximum_copy_bytes)?,maximum_capacity_bytes:ceiling(posted.retained_capacity_bytes,remaining.maximum_capacity_bytes)?,maximum_release_bytes:ceiling(posted.released_bytes,remaining.maximum_release_bytes)?,maximum_depth:remaining.maximum_depth};
        let storage_ceiling=self.retained_loan_storage_ceiling;
        let outer=storage_ceiling.unwrap_or((original.maximum_capacity_bytes,original.maximum_release_bytes));
        let storage=requested.map_or(outer,|grant|(
            outer.0.min(posted.retained_capacity_bytes.saturating_add(grant.maximum_capacity_bytes)),
            outer.1.min(posted.released_bytes.saturating_add(grant.maximum_release_bytes)),
        ));
        let restore=OriginalRetainedLoan{target:std::ptr::addr_of_mut!(*self),original,storage_ceiling,identity:OriginalRetainedLoanIdentity::capture(self)};
        self.retained=narrowed;
        self.retained_loan_storage_ceiling=Some(storage);
        let result=run(self);
        if restore.matches_original(){return result}
        replaced_context(result,"original retained loan callback replaced its initiating context".into())
    }
    pub fn with_original_work_loan<R:Copy>(&mut self,requested_fuel:u64,absolute_deadline_us:u64,run:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{
        self.with_work_loan(requested_fuel, absolute_deadline_us, self.semantic_step_limit, run)
    }
    /// 👣️ Funds original work for one user-requested unit beyond the tool's published progress.
    pub fn with_original_work_loan_for_step<R: Copy>(&mut self, requested_fuel: u64, absolute_deadline_us: u64, completed: u64, run: impl FnOnce(&mut Self) -> Result<R, OriginalTurnFailure>) -> Result<R, OriginalTurnFailure> {
        let limit = completed.saturating_add(1);
        self.with_work_loan(requested_fuel, absolute_deadline_us, Some(self.semantic_step_limit.map_or(limit, |outer| outer.min(limit))), run)
    }
    fn with_work_loan<R: Copy>(&mut self, requested_fuel: u64, absolute_deadline_us: u64, semantic_step_limit: Option<u64>, run: impl FnOnce(&mut Self) -> Result<R, OriginalTurnFailure>) -> Result<R, OriginalTurnFailure> {
        self.with_retained_loan_limit(None,|cx|{
            let fuel=cx.fuel_remaining;let deadline=cx.deadline_us;let loaned=cx.loan_deadline_us;let issued=requested_fuel.min(cx.fuel_remaining());cx.fuel_remaining=issued;cx.deadline_us=absolute_deadline_us.min(deadline);cx.loan_deadline_us=Some(loaned.map_or(absolute_deadline_us,|held|held.min(absolute_deadline_us)));
            let previous_step_limit = std::mem::replace(&mut cx.semantic_step_limit, semantic_step_limit);
            let restore=OriginalWorkLoan{target:std::ptr::addr_of_mut!(*cx),fuel,semantic_step_limit:previous_step_limit,deadline,loaned,issued,spent:cx.work_units_spent,reserved:cx.reserved_return_work,cancel:cx.original_cancel_token()as*const CancelToken as usize,identity:OriginalRetainedLoanIdentity::capture(cx)};let result=run(cx);
            if restore.matches_original(){return result}
            let message=restore.refusal_message();drop(restore);
            replaced_context(result,message)
        })
    }
    /// 🪙️ Runs one closure inside one original effect settled against this turn's own fuel, up to all of it (a synchronous [`semio_framework_value_control_contract::with_original_invocation`] charges no handoff); `None` means the Work quote was not admitted and nothing ran.
    pub fn with_original_effect<R>(&mut self,grant:RetainedCloneGrant,run:impl FnOnce(&mut Self,&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{StepLedger::with_original_effect_at(self,None,grant,run)}
    /// 🪙️ Runs one closure inside one original effect whose Work carries this resident Source's own turn.
    pub fn with_original_source_effect<R>(&mut self,grant:RetainedCloneGrant,run:impl FnOnce(&mut Self,&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{let turn=self.original_source_turn_identity().ok_or_else(||ValueError::invariant("original Source turn is absent"))?;StepLedger::with_original_effect_at(self,Some(turn),grant,run)}
    /// 🔄 Installs a replacement identity for the duration of `run`, then restores the previous one.
    pub fn with_replacement_current<R>(&mut self,current:ReplacementIdentity,run:impl FnOnce(&mut Self)->R)->R{let previous=self.replacement_current.replace(current);let result=run(self);self.replacement_current=previous;result}
    pub fn bind_original_clock_binding(&mut self,binding:u64)->Result<(),ValueError>{self.original_source_parent()?.validate_borrowed_context(self).map_err(|_|ValueError::invariant("original clock binding requires its genuine source context"))?;if binding==0||self.original_clock_binding.is_some_and(|original|original!=binding){return Err(ValueError::invariant("original source clock authority cannot be absent or rebound"))}self.original_clock_binding=Some(binding);Ok(())}
    pub fn bind_original_source_epoch(&mut self,epoch:u64)->Result<(),ValueError>{
        self.original_source_parent()?;
        if epoch==0||self.source_epoch.is_some_and(|original|original!=epoch){return Err(ValueError::invariant("original source epoch cannot be absent or rebound"))}
        self.source_epoch=Some(epoch);Ok(())
    }
    pub fn original_source_parent(&self)->Result<&'a OriginalCallerSourceParent,ValueError>{self.source_parent.ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original caller has no parent source supplier"))}
    pub fn admit_original_cancel_alias(&mut self,output:&mut Option<CancelToken>)->Result<bool,OriginalTurnFailure>{
        self.original_source_parent()?.validate_borrowed_context(self)?;if let Some(alias)=output{if !alias.is_same_node(self.original_cancel_token()){return Err(ValueError::invariant("original cancellation alias slot belongs to another source").into())}return Ok(true)}let grant=self.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||self.is_cancelled()||self.should_yield(){return Ok(false)}let turn=self.original_cancel_token().admit_alias(grant);let result=match turn.result{Ok(Some((alias,progress)))=>{*output=Some(alias);Ok(RetainedCloneStep::Progress(progress))},Ok(None)=>Ok(RetainedCloneStep::Progress(Default::default())),Err(error)=>Err(error)};
        #[cfg(any(test,feature="testkit"))]if output.is_some(){crate::testkit::narrow_cancel_receipt(self);}
        receive_original_retained_work(self,semio_framework_value_retained_clone::RetainedWorkOutcome{result,work:turn.work})?;Ok(output.is_some())
    }
    pub fn narrow_original_work_budget(&mut self,budget:StepBudget)->Result<(),ValueError>{self.original_source_parent()?;if self.original_clock_binding.is_none()||!retained_is_subset(budget.retained,self.retained_grant())||budget.fuel>self.fuel_remaining||budget.deadline_us>self.deadline_us{return Err(ValueError::invariant("original work view cannot change source currencies or increase its work/deadline"))}self.retained_policy=Some((budget.retained,retained_delta(*self.retained_progress,self.reserved_return_progress)));self.fuel_remaining=budget.fuel;self.deadline_us=budget.deadline_us;Ok(())}
    /// 🧷️ Binds the caller's total against the physical ledger and preserves any earlier narrowing.
    pub fn bind_original_retained_total(&mut self,total:RetainedCloneGrant)->Result<(),ValueError>{
        self.original_source_parent()?;
        let current=retained_delta(*self.retained_progress,self.reserved_return_progress);
        let mut ceiling=self.retained_turn_remaining(current);
        if self.original_total_retained_bound {
            let bound=retained_remaining(self.original_total_retained,retained_delta(current,self.original_total_retained_start));
            ceiling=retained_min(ceiling,bound);
        }
        if !retained_is_subset(total,ceiling) {
            return Err(ValueError::invariant("original retained total exceeds its physical source or narrowed authority"));
        }
        self.original_total_retained=total;
        self.original_total_retained_start=current;
        self.original_total_retained_bound=true;
        Ok(())
    }
    pub fn bind_original_physical_recipient(&mut self,recipient:&'a mut RetainedCloneProgress)->Result<(),ValueError>{self.original_source_parent()?;if self.original_physical_recipient.is_some(){return Err(ValueError::invariant("original physical delta already has its external recipient"))}self.original_physical_recipient=Some((recipient,*self.retained_progress));Ok(())}
    pub fn bind_original_work_recipient(&mut self,recipient:&'a mut u128)->Result<(),ValueError>{self.original_source_parent()?;if self.original_clock_binding.is_none()||self.original_work_recipient.is_some(){return Err(ValueError::invariant("original work return requires its one source-bound clock and external recipient"))}self.original_work_recipient=Some(recipient);Ok(())}
    /// 🧾️ Observes authentic redemptions in the persistent actor without narrowing their aggregate wire receipt.
    pub fn bind_original_reserved_recipient(&mut self,progress:&'a mut RetainedCloneProgress,work:&'a mut u128)->Result<(),ValueError>{self.original_source_parent()?;if self.original_physical_recipient.is_none()||self.original_work_recipient.is_none()||self.reserved_observer.is_some()||self.reserved_return_progress!=Default::default()||self.reserved_return_work!=0{return Err(ValueError::invariant("reserved observer must bind before any redemption"))}self.reserved_observer=Some((progress,work));Ok(())}
    pub fn with_original_retirement<T>(&mut self,run:impl FnOnce(&mut Self)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{self.original_source_parent()?.validate_borrowed_context(self)?;let restore=OriginalRetirementLoan{target:std::ptr::addr_of_mut!(*self),original:self.original_retirement,identity:OriginalRetainedLoanIdentity::capture(self)};self.original_retirement=true;let result=run(self);drop(restore);result}
    /// 🛑️ Entry gate shared by every job step: `Some` is the typed Cancelled turn (or its admission refusal) to return before any work or state change; `None` means the step may run.
    pub fn cancelled_turn<'job>(&mut self)->Option<Result<Option<JobOutcomeBorrow<'job>>,OriginalTurnFailure>>{
        self.is_cancelled().then(||JobOutcomeBorrow::admit_cancelled(self).map_err(OriginalTurnFailure::from))
    }
    pub fn observe_original_cancellation(&mut self)->Result<(),ValueError>{self.original_source_parent()?;if self.original_clock_binding.is_none(){return Err(ValueError::invariant("original cancellation observation requires its bound source clock"))}let original=self.borrowed_original_cancel_token()?;self.cancel=StepCancelReference::Observed(original);Ok(())}
}
//#endregion 🧭️StepContext

//#region 🐕️Drive
/// ▶️ Runs one watched step, prechecks cancellation, records its terminal trace and advances the retained preview sequence.
//#endregion 🐕️Drive

#[cfg(test)]
pub(crate) const TEST_RETAINED_POLICY:RetainedCloneGrant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:128};

//#region 🧪️Tests

#[cfg(any(test,feature="testkit"))]
#[path="🧪️testkit/🦀️.rs"]
pub mod testkit;
//#endregion 🧪️Tests


#[path="📦️return/🎟️place/🦀️.rs"]
mod original_return_place;
pub use original_return_place::{OriginalCallerReturnPlace,OriginalSizedClaimReserve};

#[path="⚠️failure/🦀️.rs"]
mod original_failure_context;






pub use semio_framework_job_return_escrow_publication::OriginalEscrowHeaderLoanCell;


/// 🔏️ The private custody surface the facade mounts for the Source children and return places built over the step context.
#[doc(hidden)]
pub mod sealed{pub use super::owned_source::{SourceRoots,refused,delta,metadata,metadata_fits,cancel_refusal};}

