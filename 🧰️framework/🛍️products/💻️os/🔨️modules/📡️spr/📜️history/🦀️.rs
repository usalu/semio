//! 🗂️ History stream verification, whole-file encoding and incremental hydration.
use std::{convert::Infallible, ops::ControlFlow};
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
pub use semio_os_history_schema::*;
pub use semio_os_history_codec::*;
pub use semio_os_history_record_decode::*;
#[path="🛬️decode/🗂️file/📚️frames/🦀️.rs"]
mod retained_history_source_frames;
pub use retained_history_source_frames::{RetainedHistorySourceFrames,RetainedHistorySourceFrame,RetainedHistorySourceFramesStep,RetainedAtomicHistoryFrame,AtomicHistoryBody,RetainedAtomicHistoryPrepared,AtomicHistoryBatch};
#[path="🛬️decode/🗂️file/🦀️.rs"]
mod retained_history_source;
pub use retained_history_source::{RetainedHistorySourceBirth,RetainedHistorySourceDecode,RetainedHistorySourcePartial,RetainedHistorySourceStep};
#[cfg(feature="deflate")]
pub use semio_os_history_deflate::{RetainedHistoryDeflateDecode,RetainedHistoryDeflatePayload,RetainedHistoryDeflateStep};

use semio_os_pack::{ByteReader, ByteWriter, CodecId};
use semio_framework_pack_source::{PackSink};
use protocol::format::{Blake3Hasher, FrameCursor, RecoveryMode, ReverseFrameCursor, SprWriter, VerificationLevel, WriteOptions, HEADER_SIZE};
use protocol::ProtocolError;
use protocol::wire::{DictBuilder, DictReader, ProtocolLimits, RecordHasher};
use std::collections::{HashMap, HashSet};
use protocol::codec::{HistoryReadLimits, OriginalWireSourceIdentity, RetainedWireByteSource};
use semio_framework_value_native_owned::{NativeAllocationEvent,NativeAllocationBudget};
use semio_framework_value_native_owned::native_decoding::allocation::NativeForwardedDecodeReceipt;
use semio_framework_value_native_owned::native_decoding::{NativeAllocationAuthority,NativeAllocationAuthorityPort,NativeAllocationRefusal,NativeAllocationReply,NativeAllocationReplyComplete,OriginalSourceTurnIdentity,OriginalWorkLoan};
use semio_framework_value_native_owned::{native_decoding::NativeForwardedDecodeControl};
use semio_framework_value::retained_clone::{admit_retained_clone_close, admit_retained_clone_progress};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::{admit_owned_retirement, close_factory_ticket_controlled, ErasedSnapshotRetirement, OriginalRetirementFailure, RetainedAllocationEffect, RetainedWorkPoll, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::{native_decoding::NativeDecodeControl, native_decoding::NativeDecodeRetirementRecipient};
use std::mem::{size_of_val, ManuallyDrop};


// Whole-file compile: HistoryLog <-> .spr bytes, using protocol::format::SprWriter/FrameCursor.
//
// 🎯️ Design choice: dictionaries are flushed INCREMENTALLY (a REC_STR_DICT delta record right
// before whichever record first needed the new entries), not in a separate pre-pass — this keeps
// encode_history a single forward pass while still satisfying "dict records come before the
// records that reference them"; determinism (and therefore canonical-stability) falls out of the
// fact that DictBuilder's first-use interning order is itself deterministic.

#[derive(Clone, Debug)]
pub struct EncodeOptions {
    pub canonical: bool,
    pub write_backwards_section: bool,
    pub limits: ProtocolLimits,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self { canonical: true, write_backwards_section: false, limits: ProtocolLimits::default() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DecodeOptions {
    pub verification: VerificationLevel,
    pub limits: ProtocolLimits,
}

/// 🚦️ Caller authority of one actual receiving turn: the decoder asks it at every checkpoint and never owns it.
pub trait RetainedHistoryTurn:Sync {
    fn should_yield(&self) -> bool;
    fn is_cancelled(&self) -> bool;
}

/// 🛤️ A turn that never yields and is never cancelled, for callers that bound their work through the grant alone.
#[derive(Clone, Copy, Debug, Default)]
pub struct RetainedHistoryUninterrupted;

impl RetainedHistoryTurn for RetainedHistoryUninterrupted {
    fn should_yield(&self) -> bool {
        false
    }
    fn is_cancelled(&self) -> bool {
        false
    }
}

/// 📥️ Original retained History decoder: one cumulative native ledger and one retirement recipient carry the borrowed-range receiving frontier across caller turns, so every typed receiver is quoted by `demands` before it moves.
pub struct RetainedHistoryDecode {
    largest: RetainedCloneGrant,
    last_work: u128,
    last_native_work:u128,
    receipt: Option<NativeForwardedDecodeReceipt>,
    allocation:ManuallyDrop<Option<NativeAllocationAuthority<HistoryAllocationPort>>>,
    recipient: NativeDecodeRetirementRecipient,
    decoder: ManuallyDrop<Option<RetainedHistorySourceDecode>>,
    partial: ManuallyDrop<Option<RetainedHistorySourcePartial>>,
    fault: ManuallyDrop<Option<RetainedHistoryOpMetaFault>>,
    inner_fault: ManuallyDrop<Option<RetainedHistoryOpMetaFault>>,
    active: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    demand: RetirementDemand,
    issued: Option<(RetainedCloneGrant, RetainedCloneProgress)>,
    maximum: usize,
    range: (usize, usize),
    limits: HistoryReadLimits,
    persisted_document: bool,
    admitted: bool,
    closing: bool,
    closed: bool,
    last_step: &'static str,
    last_block: &'static str,
    last_quote: Option<(RetirementDemand, RetainedCloneGrant)>,
}

fn invariant(reason: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, reason)
}

fn permits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool {
    grant.maximum_depth >= demand.depth && grant.maximum_copy_bytes >= demand.copy_bytes && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_release_bytes >= demand.release_bytes
}

/// 📏️ Componentwise largest of two grants: the most any turn has supplied so far.
fn widest(a: RetainedCloneGrant, b: RetainedCloneGrant) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: a.maximum_items.max(b.maximum_items), maximum_copy_bytes: a.maximum_copy_bytes.max(b.maximum_copy_bytes), maximum_capacity_bytes: a.maximum_capacity_bytes.max(b.maximum_capacity_bytes), maximum_release_bytes: a.maximum_release_bytes.max(b.maximum_release_bytes), maximum_depth: a.maximum_depth.max(b.maximum_depth) }
}

fn box_demands(owner: &dyn ErasedSnapshotRetirement, body: usize) -> Result<RetirementDemand, ValueError> {
    if owner.terminal_is_empty() {
        return Ok(RetirementDemand { release_bytes: size_of_val(owner), depth: 1, ..Default::default() });
    }
    let mut demand = owner.next_demand(body)?;
    demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "original History retirement depth overflows"))?;
    Ok(demand)
}

fn birth_demands<T: RetireOwned>(pending: &Option<T>) -> Result<RetirementDemand, ValueError> {
    if pending.is_none() {
        return Ok(Default::default());
    }
    if !T::controlled_retirement_supported() {
        return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "original History owner has no controlled retirement authority"));
    }
    let birth = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(pending.as_ref().ok_or_else(|| invariant("original History retirement admission lost its owner"))?)?;
    Ok(RetirementDemand { depth: 2, ..birth })
}

fn admit_owned<T: RetireOwned>(pending: &mut Option<T>, active: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>, work: &mut u128) -> Result<RetainedCloneStep, ValueError> {
    let grant = effect.grant();
    if active.is_some() {
        return Err(invariant("original History retirement admission requires an empty child slot"));
    }
    let demand = birth_demands(pending)?;
    if pending.is_none() {
        return Err(invariant("original History retirement admission lost its owner"));
    }
    let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
    let turn = admit_owned_retirement(pending, &mut effect.nested(child));
    *work = turn.work;
    match turn.result {
        Ok(Some((owner, progress))) => {
            *active = Some(owner);
            admit_retained_clone_progress(child, progress, "original History child birth")?;
            if progress.retained_capacity_bytes != demand.capacity_bytes {
                return Err(invariant("original History child birth receipt differs from its quote"));
            }
            Ok(RetainedCloneStep::Progress(progress))
        }
        Ok(None) => Ok(RetainedCloneStep::Progress(Default::default())),
        Err(error) => Err(error),
    }
}

fn polled(poll:RetainedWorkPoll<RetainedCloneStep,OriginalRetirementFailure>,work:&mut u128)->Result<RetainedCloneStep,OriginalRetirementFailure>{
 *work=poll.work();
 match poll{RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default())),RetainedWorkPoll::Complete(turn)=>turn.result}
}

/// 📏️ Quotes exactly the allocated capacity of the demand while the copy, release and depth axes stay the supplied grant's.
fn quoted(demand:RetirementDemand,grant:RetainedCloneGrant)->RetirementDemand{RetirementDemand{copy_bytes:grant.maximum_copy_bytes.max(demand.copy_bytes),release_bytes:grant.maximum_release_bytes.max(demand.release_bytes),depth:grant.maximum_depth.max(demand.depth),..demand}}

/// 🧰️ Runs one funded decoder turn: the closure's children record their performed work in the turn effect and only the owed remainder of the claimed work is added, once.
/// 🧺️ The most decoder actions, and the most work, one control scope repeats before it returns: each action keeps its own
/// funded effect, and a turn of its own for every one of millions of actions kept a long history opening for seconds.
const HISTORY_BATCH_STEPS:usize=256;
const HISTORY_BATCH_WORK:u128=4096;
fn funded<T>(control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,last_work:&mut u128,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>,&mut u128)->T)->Result<Option<T>,ValueError>{
 let ran=control.with_allocated_effect_reported(quoted(demand,grant),RetainedHistorySourceDecode::work_demand(grant),|control,effect|{
  let start=effect.performed_work();
  let output=run(control,effect,&mut *last_work);
  *last_work=settle_since(effect,start,*last_work)?;
  Ok::<_,ValueError>(output)
 })?;
 let Some((output,spent))=ran else{return Ok(None)};
 *last_work=spent;
 output.map(Some)
}

/// 🔁️ Answers a decoder receipt, issued for the funded effect grant, with the grant this turn was supplied.
fn supplied(issued:Option<(RetainedCloneGrant,RetainedCloneProgress)>,effect:&RetainedAllocationEffect<'_>,grant:RetainedCloneGrant)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{
 issued.map(|(original,progress)|if original==effect.grant(){(grant,progress)}else{(original,progress)})
}

fn close_recipient(control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,last_work:&mut u128)->Result<Option<RetainedCloneStep>,OriginalRetirementFailure>{
 match control.with_allocated_effect_reported(quoted(demand,grant),RetainedHistorySourceDecode::work_demand(grant),|control,effect|control.close_retirement_recipient(effect.grant().maximum_copy_bytes,effect)){
  Ok(Some((poll,spent)))=>{let idle=poll.work()==0&&match &poll{RetainedWorkPoll::Pending{..}=>true,RetainedWorkPoll::Complete(turn)=>matches!(&turn.result,Ok(RetainedCloneStep::Progress(progress)) if *progress==RetainedCloneProgress::default())};let step=polled(poll,last_work);*last_work=spent;if idle{Ok(None)}else{step.map(Some)}},
  Ok(None)=>Ok(None),
  Err(error)=>Err(OriginalRetirementFailure::from_work_refusal(error)),
 }
}

fn close_box(control:&mut NativeDecodeControl<'_>,slot:&mut Option<Box<dyn ErasedSnapshotRetirement>>,demand:RetirementDemand,grant:RetainedCloneGrant,last_work:&mut u128)->Result<RetainedCloneStep,OriginalRetirementFailure>{
 let nonterminal=slot.as_ref().is_some_and(|owner|!owner.terminal_is_empty());
 match control.with_allocated_effect_reported(quoted(demand,grant),RetainedHistorySourceDecode::work_demand(grant),|control,effect|{
  let funded=effect.grant();
  let child=if nonterminal{RetainedCloneGrant{maximum_depth:funded.maximum_depth.saturating_sub(1),..funded}}else{funded};
  control.with_retirement(child,|original|Ok::<_,ValueError>(close_factory_ticket_controlled(slot,child.maximum_copy_bytes,&mut effect.nested(child),original)))
 }){
  Ok(Some((Ok(poll),spent)))=>{let step=polled(poll,last_work);*last_work=spent;step},
  Ok(Some((Err(error),spent)))=>{*last_work=spent;Err(OriginalRetirementFailure::from_work_refusal(error))},
  Ok(None)=>Ok(RetainedCloneStep::Progress(Default::default())),
  Err(error)=>Err(OriginalRetirementFailure::from_work_refusal(error)),
 }
}

fn recipient_demands(recipient: &NativeDecodeRetirementRecipient, body: usize) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand { copy_bytes: recipient.next_copy_byte_demand()?, capacity_bytes: recipient.next_capacity_byte_demand(body)?, release_bytes: recipient.next_release_byte_demand()?, depth: recipient.next_depth_demand()? })
}

fn receive(issued: Option<(RetainedCloneGrant, RetainedCloneProgress)>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
    let Some((original, progress)) = issued else { return Ok(Default::default()) };
    if original == grant {
        Ok(progress)
    } else {
        Err(invariant("original History cursor changed its supplied grant").with_retained_progress(progress))
    }
}

fn receive_failure(issued:Option<(RetainedCloneGrant,RetainedCloneProgress)>,grant:RetainedCloneGrant,primary:ValueError)->semio_framework_value::OriginalRetirementFailure{
 let progress=issued.map_or_else(||primary.retained_progress(),|(_,progress)|progress);
 let receipt=issued.filter(|(original,_)|*original!=grant).map(|_|invariant("original History failure changed its supplied grant"));
 semio_framework_value::OriginalRetirementFailure::from_causes(Some(primary),None,receipt,None).with_retained_progress(progress)
}

/// 🪙️ The allocation port admits through the cumulative budget and the caller's turn without owning either.
struct HistoryAllocationPort{budget:NativeAllocationBudget}
struct HistoryAllocationContext<'turn>{turn:&'turn dyn RetainedHistoryTurn,grant:RetainedCloneGrant,closing:bool,hop:bool}
impl NativeAllocationAuthorityPort for HistoryAllocationPort{
    type Context<'turn,'source>=HistoryAllocationContext<'turn> where 'source:'turn;
    fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{Ok(())}
    fn source_turn<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity> where 'source:'turn{None}
    fn receive<'reply,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,event:NativeAllocationEvent,reply:NativeAllocationReply<'reply>)->Result<NativeAllocationReplyComplete<'reply>,ValueError> where 'source:'turn{
        if !context.hop{self.budget.begin_hop();context.hop=true}
        let may_quote=!matches!(event,NativeAllocationEvent::Quote(_)|NativeAllocationEvent::Admit(_))||!context.turn.should_yield()&&(context.closing||!context.turn.is_cancelled());
        let verdict=self.budget.receive(event,context.grant,may_quote).map_err(NativeAllocationRefusal::from);
        Ok(reply.complete(verdict))
    }
    fn recover<'reply,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,_:NativeAllocationEvent,reply:NativeAllocationReply<'reply>)->Result<NativeAllocationReplyComplete<'reply>,ValueError> where 'source:'turn{Ok(reply.pending())}
}

fn with_control<T>(
    receipt: &mut Option<NativeForwardedDecodeReceipt>,
    recipient: &mut NativeDecodeRetirementRecipient,
    allocation:&mut Option<NativeAllocationAuthority<HistoryAllocationPort>>,
    maximum: usize,
    turn: &dyn RetainedHistoryTurn,
    grant:RetainedCloneGrant,
    closing: bool,
    work: &mut OriginalWorkLoan<'_>,
    observed:&mut u128,
    run: impl FnOnce(&mut NativeDecodeControl<'_>) -> T,
) -> Result<T, ValueError> {
    let mut progress = |_| !turn.should_yield() && (closing || !turn.is_cancelled());
    let authority=allocation.as_mut().ok_or_else(||invariant("original History allocation authority was returned"))?;
    let mut context=HistoryAllocationContext{turn,grant,closing,hop:false};
    authority.with_send_loan(&mut context,|allocation_loan|{
        let mut control = if let Some(original) = receipt.take() {
            match NativeForwardedDecodeControl::rebind(original, &mut progress, allocation_loan, recipient) {
                Ok(control) => control,
                Err((error, original)) => {
                    *receipt = Some(original);
                    return Err(error);
                }
            }
        } else {
            let mut control = NativeDecodeControl::new_forwarded(maximum, &mut progress, allocation_loan);
            control.install_retirement_recipient(recipient)?;
            control
        };
        let before=control.actual_work();
        let result = control.with_work_recipient(work,|original|original.scoped_stage(|native|Ok::<_,ValueError>(run(native))))?;
        *observed=control.actual_work().saturating_sub(before);
        *receipt = Some(control.detach().unwrap_or_else(|_| panic!("original History decode continuation violated canonical control invariants")));
        Ok(result)
    })?
}

impl RetainedHistoryDecode {
    pub fn new(range: (usize, usize), limits: HistoryReadLimits, persisted_document: bool, maximum_allocation_bytes: usize) -> Result<Self, ValueError> {
        limits.validate()?;
        if maximum_allocation_bytes == 0 || range.0 > range.1 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "original History receiving bounds are invalid"));
        }
        Ok(Self {
            largest: RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 },
            last_work: 0,
            last_native_work:0,
            receipt: None,
            allocation:ManuallyDrop::new(Some(NativeAllocationAuthority::new(HistoryAllocationPort{budget:NativeAllocationBudget::default()}))),
            recipient: NativeDecodeRetirementRecipient::new(),
            decoder: ManuallyDrop::new(None),
            partial: ManuallyDrop::new(None),
            fault: ManuallyDrop::new(None),
            inner_fault: ManuallyDrop::new(None),
            active: ManuallyDrop::new(None),
            demand: RetirementDemand { depth: 2, ..Default::default() },
            issued: None,
            maximum: maximum_allocation_bytes,
            range,
            limits,
            persisted_document,
            admitted: false,
            closing: false,
            closed: false,
            last_step: "none",
            last_block: "none",
            last_quote: None,
        })
    }

    /// 🩺️ One bounded line naming the decoder's frontier: its own quote on every axis, owner presence, last step and the first reason its latest step ended empty, and the close path state.
    pub fn diagnostic(&self, body: usize) -> String {
        let quote = self.demands(body).map_or_else(|error| format!("err({error:?})"), |demand| format!("c{}/k{}/r{}/d{}", demand.copy_bytes, demand.capacity_bytes, demand.release_bytes, demand.depth));
        let denied = self.last_quote.map_or_else(String::new, |(demand, grant)| format!(" denied=c{}/k{}/r{}/d{} grant=c{}/k{}/r{}/d{}/i{}", demand.copy_bytes, demand.capacity_bytes, demand.release_bytes, demand.depth, grant.maximum_copy_bytes, grant.maximum_capacity_bytes, grant.maximum_release_bytes, grant.maximum_depth, grant.maximum_items));
        let owner = self.decoder.as_ref().map_or_else(|| String::from("taken"), |owner| owner.diagnostic());
        format!("history[quote={quote} owner={owner} admitted={} closing={} closed={} fault={} last_step={} blocked_by={}{denied} close[pending_close={} recipient_empty={} storage_needed={} receipt={}]]", self.admitted, self.closing, self.closed, self.fault.is_some() || self.inner_fault.is_some(), self.last_step, self.last_block, self.recipient.has_pending_close(), self.recipient.terminal_is_empty(), self.failure_storage_needed(), self.receipt.is_some())
    }

    /// ⛽️ Keeps the selected child's actual work visible even when its result refuses.
    pub fn last_turn_work(&self) -> u128 { self.last_work }

    /// 🔭️ Observes the actual native counter separately from the selected producer report.
    pub fn last_turn_native_work(&self)->u128{self.last_native_work}

    pub fn source_identity(&self) -> Option<OriginalWireSourceIdentity> {
        self.decoder.as_ref().map(RetainedHistorySourceDecode::source_identity)
    }

    pub fn consumed_end(&self) -> usize {
        self.decoder.as_ref().map_or(self.range.1, RetainedHistorySourceDecode::consumed_end)
    }

    pub fn fault(&self) -> Option<&RetainedHistoryOpMetaFault> {
        self.fault.as_ref().or(self.inner_fault.as_ref()).or_else(|| self.decoder.as_ref().and_then(RetainedHistorySourceDecode::fault))
    }

    pub fn take_receipt(&mut self) -> Option<(RetainedCloneGrant, RetainedCloneProgress)> {
        self.issued.take()
    }

    fn failure_storage_needed(&self)->bool{!self.recipient.has_failure_storage()&&(self.active.is_some()||self.decoder.as_ref().is_some_and(|owner|!owner.terminal_is_empty())||self.recipient.has_pending_close())}

    fn refill_failure_storage(&mut self,turn:&dyn RetainedHistoryTurn,grant:RetainedCloneGrant,work:&mut semio_framework_value_native_owned::native_decoding::OriginalWorkLoan<'_>,closing:bool)->semio_framework_value::OriginalRetirementOutcome{
        let result=with_control(&mut self.receipt,&mut self.recipient,&mut self.allocation,self.maximum,turn,grant,closing,work,&mut self.last_native_work,|control|control.with_retirement(grant,|original|{let funding:&mut dyn semio_framework_value::OriginalRetirementControl=original;Ok::<_,semio_framework_value::OriginalRetirementFailure>(semio_framework_value::refill_original_failure_storage(funding,grant))}));
        let outcome=match result{Ok(Ok(RetainedWorkPoll::Complete(outcome)))=>outcome,Ok(Ok(RetainedWorkPoll::Pending{work}))=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},Ok(Err(error))=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
        self.last_work=outcome.work;let progress=outcome.result.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());self.issued=Some((grant,progress));outcome
    }

    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.failure_storage_needed(){return Ok(semio_framework_value::original_failure_storage_birth_demand())}
        if let Some(active) = self.active.as_ref() {
            return box_demands(active.as_ref(), body);
        }
        if self.fault.is_some() {
            return birth_demands(&self.fault);
        }
        if self.inner_fault.is_some() {
            return birth_demands(&self.inner_fault);
        }
        if !self.closing && (self.recipient.has_pending_close()||self.admitted&&self.decoder.is_none()&&!self.recipient.terminal_is_empty()) {
            return recipient_demands(&self.recipient, body);
        }
        if self.decoder.is_some() {
            return Ok(RetirementDemand { depth: self.demand.depth.max(2), ..self.demand });
        }
        if self.partial.is_some() {
            return birth_demands(&self.partial);
        }
        if !self.recipient.terminal_is_empty() {
            return recipient_demands(&self.recipient, body);
        }
        Ok(RetirementDemand { depth: if self.closed { 0 } else if !self.admitted && !self.closing { 2 } else { 1 }, ..Default::default() })
    }

    pub fn step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, turn: &dyn RetainedHistoryTurn, grant: RetainedCloneGrant, history: &mut Option<HistoryLog>, work: &mut semio_framework_value_native_owned::native_decoding::OriginalWorkLoan<'_>) -> semio_framework_value::RetainedWorkOutcome<RetainedHistorySourceStep, semio_framework_value::OriginalRetirementFailure> {self.last_work=0;self.last_native_work=0;let result=self.step_result(source,turn,grant, history,work);semio_framework_value::RetainedWorkOutcome{work:self.last_work.max(self.last_native_work),result}}

    fn step_result<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, turn: &dyn RetainedHistoryTurn, grant: RetainedCloneGrant, history: &mut Option<HistoryLog>, work: &mut OriginalWorkLoan<'_>) -> Result<RetainedHistorySourceStep, OriginalRetirementFailure> {
        self.last_block = "none";
        let result = self.step_traced(source, turn, grant, history, work);
        self.last_step = match &result { Ok(RetainedHistorySourceStep::Blocked) => "blocked", Ok(RetainedHistorySourceStep::Progress) => "progress", Ok(RetainedHistorySourceStep::Ready) => "ready", Ok(RetainedHistorySourceStep::Fault) => "fault", Ok(RetainedHistorySourceStep::Closed) => "closed", Err(_) => "error" };
        result
    }

    fn step_traced<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, turn: &dyn RetainedHistoryTurn, grant: RetainedCloneGrant, history: &mut Option<HistoryLog>, work: &mut OriginalWorkLoan<'_>) -> Result<RetainedHistorySourceStep, OriginalRetirementFailure> {
        self.last_work=0;
        if self.closed {
            return Ok(RetainedHistorySourceStep::Closed);
        }
        self.largest = widest(self.largest, grant);
        if self.closing || self.fault.is_some() {
            return Ok(RetainedHistorySourceStep::Fault);
        }
        if turn.should_yield() || turn.is_cancelled() || grant.maximum_items == 0 {
            self.last_block = if grant.maximum_items == 0 { "no-items" } else if turn.is_cancelled() { "cancelled" } else { "yield" };
            return Ok(RetainedHistorySourceStep::Blocked);
        }
        let demand = self.demands(grant.maximum_copy_bytes)?;
        if !permits(grant, demand) {
            self.last_block = "permits-false";
            self.last_quote = Some((demand, grant));
            return Ok(RetainedHistorySourceStep::Blocked);
        }
        if self.failure_storage_needed(){return self.refill_failure_storage(turn,grant,work,false).result.map(|_|RetainedHistorySourceStep::Progress)}
        let finish_storage=self.admitted&&self.decoder.is_none()&&!self.recipient.terminal_is_empty();
        let last_work=&mut self.last_work;
        let decoder = &mut self.decoder;
        let admitted = &mut self.admitted;
        let quote = &mut self.demand;
        let block = &mut self.last_block;
        let (range, limits, persisted_document) = (self.range, self.limits, self.persisted_document);
        let (result, issued) = with_control(&mut self.receipt, &mut self.recipient, &mut self.allocation, self.maximum, turn, grant, false, work, &mut self.last_native_work, |control| {
            if control.has_retirement_pending_close()||finish_storage {
                let raw = close_recipient(control,demand,grant,last_work);
                if matches!(raw, Ok(None)) { *block = "close-blocked"; return (Ok(RetainedHistorySourceStep::Blocked), None); }
                let progress = match &raw {
                    Ok(step) => step.as_ref().map_or_else(Default::default, |step| step.progress()),
                    Err(error) => error.retained_progress(),
                };
                return (raw.map(|_| RetainedHistorySourceStep::Progress).map_err(RetainedHistoryOpMetaFault::from), Some((grant, progress)));
            }
            let (mut total, mut received, mut spent_work, mut left, mut next) = (RetainedCloneProgress::default(), false, 0u128, grant, demand);
            let mut outcome: Result<RetainedHistorySourceStep, RetainedHistoryOpMetaFault> = Ok(RetainedHistorySourceStep::Blocked);
            for step in 0..HISTORY_BATCH_STEPS {
                if step > 0 {
                    if turn.should_yield() || turn.is_cancelled() || spent_work >= HISTORY_BATCH_WORK || control.has_retirement_pending_close() { break; }
                    let Some(owner) = decoder.as_ref().filter(|owner| !owner.is_ready() && !owner.terminal_is_empty()) else { break };
                    match owner.demands(source, control, left.maximum_copy_bytes) { Ok(demand) if left.maximum_items > 0 && permits(left, demand) => next = demand, _ => break }
                }
                *last_work = 0;
                let ran = funded(control, next, left, last_work, |control, effect, last_work| {
                    let result = if !*admitted {
                        *last_work=1;
                        match RetainedHistorySourceDecode::admit(source, range, limits, persisted_document, control, effect) {
                            Ok(Some(owner)) => {
                                **decoder = Some(owner);
                                *admitted = true;
                                Ok(RetainedHistorySourceStep::Progress)
                            }
                            Ok(None) => { *block = "admit-none"; Ok(RetainedHistorySourceStep::Blocked) }
                            Err(error) => Err(error),
                        }
                    } else if let Some(owner) = decoder.as_mut() {
                        if owner.terminal_is_empty() {
                            decoder.take();
                            *last_work=1;
                            Ok(RetainedHistorySourceStep::Closed)
                        } else if owner.is_ready() {
                            let ready=owner.take_ready_into(history, effect);
                            *last_work=owner.last_turn_work();
                            ready.map(|ready| if ready { RetainedHistorySourceStep::Ready } else { *block = "take-ready-pending"; RetainedHistorySourceStep::Blocked })
                        } else {
                            let step=owner.step(source, control, effect);
                            *last_work=owner.last_turn_work();
                            if matches!(step, Ok(RetainedHistorySourceStep::Blocked)) { *block = "owner-blocked"; }
                            step
                        }
                    } else {
                        *last_work=1;
                        Ok(RetainedHistorySourceStep::Ready)
                    };
                    (result, supplied(decoder.as_mut().and_then(|owner| owner.take_receipt()), effect, left))
                });
                spent_work = spent_work.saturating_add(*last_work);
                let (result, progress) = match ran {
                    Ok(Some((result, issued))) => { received |= issued.is_some(); (result, issued.map(|(_, progress)| progress).unwrap_or_default()) }
                    Ok(None) => { if step == 0 { *block = "funded-none"; } break }
                    Err(error) => { outcome = Err(error.into()); break }
                };
                total = total.saturating_add(progress);
                left = RetainedCloneGrant { maximum_items: grant.maximum_items.saturating_sub(total.copied_items), maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(total.copied_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(total.released_bytes), ..grant };
                let more = matches!(result, Ok(RetainedHistorySourceStep::Progress)) && progress != RetainedCloneProgress::default();
                outcome = if matches!(result, Ok(RetainedHistorySourceStep::Blocked)) && step > 0 { Ok(RetainedHistorySourceStep::Progress) } else { result };
                if !more { break; }
            }
            *last_work = spent_work;
            if let Some(owner) = decoder.as_ref() {
                if let Ok(demand) = owner.demands(source, control, grant.maximum_copy_bytes) {
                    *quote = demand;
                }
            }
            (outcome, received.then_some((grant, total)))
        })?;
        if self.last_block == "close-blocked" { self.last_quote = Some((demand, grant)); }
        let step = match result {
            Ok(step) => step,
            Err(RetainedHistoryOpMetaFault::Value(primary)) => {
                self.closing = true;
                return Err(receive_failure(issued, grant, primary).into());
            }
            Err(error) => {
                *self.fault = Some(error);
                self.closing = true;
                RetainedHistorySourceStep::Fault
            }
        };
        let progress = receive(issued, grant)?;
        self.issued = issued;
        if self.fault.is_some() {
            return Ok(RetainedHistorySourceStep::Fault);
        }
        if self.admitted && self.decoder.is_none() && self.recipient.terminal_is_empty() {
            self.receipt.take();
            self.closed = true;
            self.issued = Some((grant, progress.checked_add(RetainedCloneProgress { copied_items: 1, ..Default::default() })?));
            return Ok(RetainedHistorySourceStep::Ready);
        }
        Ok(if progress.copied_items > 0 || step == RetainedHistorySourceStep::Closed { RetainedHistorySourceStep::Progress } else { step })
    }

    pub fn close_step<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, turn: &dyn RetainedHistoryTurn, grant: RetainedCloneGrant, work: &mut semio_framework_value_native_owned::native_decoding::OriginalWorkLoan<'_>) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneStep, semio_framework_value::OriginalRetirementFailure> {self.last_work=0;self.last_native_work=0;let result=self.close_step_result(source,turn,grant,work);semio_framework_value::RetainedWorkOutcome{work:self.last_work.max(self.last_native_work),result}}

    fn close_step_result<S: RetainedWireByteSource + ?Sized>(&mut self, source: &S, turn: &dyn RetainedHistoryTurn, grant: RetainedCloneGrant, work: &mut OriginalWorkLoan<'_>) -> Result<RetainedCloneStep, OriginalRetirementFailure> {
        self.last_work=0;
        if self.terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        self.closing = true;
        self.largest = widest(self.largest, grant);
        if turn.should_yield() || grant.maximum_items == 0 {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let demand = self.demands(grant.maximum_copy_bytes)?;
        if !permits(grant, demand) {
            if !permits(self.largest, demand) {
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "original History close can never be funded: its demand exceeds the largest grant supplied").into());
            }
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if self.failure_storage_needed(){return self.refill_failure_storage(turn,grant,work,true).result}
        let last_work=&mut self.last_work;
        if self.active.is_some() || self.fault.is_some() || self.inner_fault.is_some() || self.decoder.is_none() && self.partial.is_some() {
            let active = &mut self.active;
            let fault = &mut self.fault;
            let inner_fault = &mut self.inner_fault;
            let partial = &mut self.partial;
            let raw = with_control(&mut self.receipt, &mut self.recipient, &mut self.allocation, self.maximum, turn, grant, true, work, &mut self.last_native_work, |control| {
                if active.is_some(){return close_box(control,active,demand,grant,last_work)}
                let funded = funded(control, demand, grant, last_work, |control, effect, last_work| {
                    let admitted = if fault.is_some(){admit_owned(fault,active,effect,last_work)}else if inner_fault.is_some(){admit_owned(inner_fault,active,effect,last_work)}else{admit_owned(partial,active,effect,last_work)};
                    admitted.map_err(OriginalRetirementFailure::from)
                });
                match funded {
                    Ok(Some(raw)) => raw,
                    Ok(None) => Ok(RetainedCloneStep::Progress(Default::default())),
                    Err(error) => Err(OriginalRetirementFailure::from_work_refusal(error)),
                }
            })?;
            let progress=raw.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());self.issued=Some((grant,progress));return raw.map_err(Into::into);
        }
        if self.decoder.is_some() {
            let decoder = &mut self.decoder;
            let partial = &mut self.partial;
            let fault = &mut self.inner_fault;
            let quote = &mut self.demand;
            let (result, issued) = with_control(&mut self.receipt, &mut self.recipient, &mut self.allocation, self.maximum, turn, grant, true, work, &mut self.last_native_work, |control| {
                let funded = funded(control, demand, grant, last_work, |control, effect, last_work| {
                    let owner = decoder.as_mut().unwrap();
                    owner.cancel();
                    let result = if owner.terminal_is_empty() {
                        *last_work=1;
                        Ok(RetainedHistorySourceStep::Closed)
                    } else if owner.fault().is_some() {
                        let taken=owner.take_fault_into(fault, effect);
                        *last_work=owner.last_turn_work();
                        taken.map(|_| RetainedHistorySourceStep::Progress)
                    } else if owner.partial_is_receivable() {
                        let taken=owner.take_partial_into(partial, effect);
                        *last_work=owner.last_turn_work();
                        taken.map(|_| RetainedHistorySourceStep::Progress)
                    } else {
                        let step=owner.close_step(source, control, effect);
                        *last_work=owner.last_turn_work();
                        step
                    };
                    let issued = supplied(owner.take_receipt(), effect, grant);
                    if let Ok(next) = owner.demands(source, control, grant.maximum_copy_bytes) {
                        *quote = next;
                    }
                    (result, issued)
                });
                match funded {
                    Ok(Some(pair)) => pair,
                    Ok(None) => (Ok(RetainedHistorySourceStep::Blocked), None),
                    Err(error) => (Err(error.into()), None),
                }
            })?;
            match result {
                Err(RetainedHistoryOpMetaFault::Value(primary)) => return Err(receive_failure(issued, grant, primary).into()),
                Err(error) => { *self.fault = Some(error); },
                Ok(_) => {}
            }
            let progress = receive(issued, grant)?;
            if self.decoder.as_ref().is_some_and(RetainedHistorySourceDecode::terminal_is_empty) {
                self.decoder.take();
                if issued.is_none() {
                    return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
                }
            }
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if !self.recipient.terminal_is_empty() {
            let raw = with_control(&mut self.receipt, &mut self.recipient, &mut self.allocation, self.maximum, turn, grant, true, work, &mut self.last_native_work, |control| close_recipient(control,demand,grant,last_work).map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))))?;
            let progress=raw.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());self.issued=Some((grant,progress));return raw.map_err(Into::into);
        }
        let paid = with_control(&mut self.receipt, &mut self.recipient, &mut self.allocation, self.maximum, turn, grant, true, work, &mut self.last_native_work, |control| funded(control, demand, grant, last_work, |_, _, last_work| { *last_work=1; }))?;
        match paid {
            Ok(Some(())) => {}
            Ok(None) => return Ok(RetainedCloneStep::Progress(Default::default())),
            Err(error) => return Err(OriginalRetirementFailure::from_work_refusal(error)),
        }
        self.receipt.take();
        self.closed = true;
        let progress=RetainedCloneProgress{copied_items:1,..Default::default()};self.issued=Some((grant,progress));Ok(RetainedCloneStep::Complete(progress))
    }

    fn allocation_idle(&self)->bool{self.allocation.as_ref().is_none_or(|authority|!authority.has_pending_transaction()&&authority.inspect_port(|port|port.budget.terminal_is_empty()))}

    pub fn terminal_is_empty(&self) -> bool {
        self.closed && self.allocation_idle() && self.decoder.is_none() && self.partial.is_none() && self.fault.is_none() && self.inner_fault.is_none() && self.active.is_none() && self.recipient.terminal_is_empty() && self.receipt.is_none()
    }
}

impl Drop for RetainedHistoryDecode {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "retained history decoder reached Drop before every native receiving owner was closed");
        if self.terminal_is_empty() {
            if let Some(authority)=self.allocation.take(){if let Err(authority)=authority.into_port(){std::mem::forget(authority)}}
            unsafe {
                ManuallyDrop::drop(&mut self.decoder);
                ManuallyDrop::drop(&mut self.partial);
                ManuallyDrop::drop(&mut self.fault);
                ManuallyDrop::drop(&mut self.inner_fault);
                ManuallyDrop::drop(&mut self.active);
            }
        }
    }
}

async fn flush_dict_delta<S: PackSink>(writer: &mut SprWriter<S>, dict: &DictBuilder, base: &mut u32) -> Result<(), ProtocolError> where ProtocolError: From<S::Error> {
    let len = dict.len();
    if len > *base {
        let entries = dict.entries_since(*base);
        let mut payload = ByteWriter::new();
        payload.write_u8(1);
        payload.write_varint_u64(*base as u64);
        payload.write_varint_u64(entries.len() as u64);
        for entry in entries {
            payload.write_varint_u64(entry.len() as u64);
            payload.write_bytes(entry.as_bytes());
        }
        writer.write_record(protocol::REC_STR_DICT, true, &payload.into_bytes(), CodecId(0)).await?;
        *base = len;
    }
    Ok(())
}

/// 🎞️ `(commit_seq, chain_hash)` out of a `REC_COMMIT` frame's payload — thin wrapper over
/// `protocol::format::parse_commit_payload` (public since that crate's own follow-up review pass)
/// so `VerificationLevel::Full`'s chain recompute doesn't need this crate's own byte-offset copy.
async fn parse_commit_fields(payload: &[u8]) -> Result<(u64, [u8; 32]), ProtocolError> {
    let commit = protocol::format::parse_commit_payload(payload)?;
    Ok((commit.commit_seq, commit.chain_hash))
}

pub async fn encode_history(log: &HistoryLog, options: &EncodeOptions) -> Result<Vec<u8>, ProtocolError> {
    encode_history_sealed(log, None, options).await
}

/// 🚫️ What a person is told when a history is too long to be read back: nothing of it is saved.
pub const SAVED_HISTORY_REFUSAL: &str = "The history is larger than the 128 MiB a saved document can be opened with, so nothing was saved. Export the document or start a new one. | Der Verlauf ist größer als die 128 MiB, mit denen sich ein gespeichertes Dokument öffnen lässt; nichts wurde gespeichert. Das Dokument exportieren oder neu beginnen.";

/// 📇️ [`encode_history`] closed by the head `seal`, when one is given that this log can cover.
pub async fn encode_history_sealed(log: &HistoryLog, seal: Option<HistorySeal<'_>>, options: &EncodeOptions) -> Result<Vec<u8>, ProtocolError> {
    write_history_sealed(log, seal, options, Vec::new()).await
}

/// 📏️ Measures the exact sealed encoding without retaining the resulting history bytes.
pub async fn measure_history_sealed(log: &HistoryLog, seal: Option<HistorySeal<'_>>, options: &EncodeOptions) -> Result<u64, ProtocolError> {
    Ok(write_history_sealed(log, seal, options, HistoryMeasureSink(0)).await?.0)
}

struct HistoryMeasureSink(u64);

impl PackSink for HistoryMeasureSink {
    type Error = ProtocolError;
    async fn write_all(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.0 = self.0.checked_add(bytes.len() as u64).ok_or(ProtocolError::LimitExceeded(SAVED_HISTORY_REFUSAL))?;
        Ok(())
    }
    async fn position(&self) -> u64 { self.0 }
}

async fn write_history_sealed<S: PackSink>(log: &HistoryLog, seal: Option<HistorySeal<'_>>, options: &EncodeOptions, sink: S) -> Result<S, ProtocolError>
where ProtocolError: From<S::Error> {
    if log.edits.len() as u64 > options.limits.max_record_count {
        return Err(ProtocolError::LimitExceeded("edit count exceeds ProtocolLimits::max_record_count"));
    }
    let write_options = WriteOptions { required_flags: protocol::REQUIRED_HASH_CHAIN, optional_flags: if options.canonical { protocol::OPTIONAL_CANONICAL } else { 0 } };
    let mut writer = SprWriter::begin(sink, &write_options).await?;
    let mut dict = DictBuilder::new();
    let mut dict_base = 0u32;

    let doc_payload = encode_doc(&log.doc_id, &log.schema, &mut dict).await;
    flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
    writer.write_record(protocol::REC_DOC, true, &doc_payload, CodecId(0)).await?;
    let mut prefix = seal.filter(|seal| seal.edits == 0).map(|_| writer.pending_chain_hash());
    let (mut sealed_transitions, mut sealed_others) = (Vec::new(), Vec::new());

    let mut ordinals: HashMap<&str, u64> = HashMap::new();
    for (index, edit) in log.edits.iter().enumerate() {
        let payload = if options.write_backwards_section {
            encode_edit(edit, &mut dict, |id| ordinals.get(id).copied()).await?
        } else {
            let stripped = HistoryEdit { inverse: Default::default(), ..edit.clone() };
            encode_edit(&stripped, &mut dict, |id| ordinals.get(id).copied()).await?
        };
        flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
        writer.write_record(protocol::REC_EDIT, true, &payload, CodecId(0)).await?;
        ordinals.insert(edit.id.as_str(), index as u64);
        if seal.is_some_and(|seal| seal.edits == index + 1) {
            prefix = Some(writer.pending_chain_hash());
        }
    }
    for transition in &log.transitions {
        let payload = encode_transition(transition, &mut dict).await?;
        flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
        sealed_transitions.push(Blake3Hasher.hash(&payload));
        writer.write_record(REC_TRANSITION, true, &payload, CodecId(0)).await?;
    }

    if let Some(composition) = &log.composition {
        let composition_payload = encode_composition(composition, &mut dict).await?;
        flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
        sealed_others.push(Blake3Hasher.hash(&composition_payload));
        writer.write_record(REC_COMPOSITION, false, &composition_payload, CodecId(0)).await?;
    }

    if !log.conflicts.is_empty() {
        let conflicts_payload = encode_conflicts(&log.conflicts, &mut dict, |id| ordinals.get(id).copied()).await?;
        flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
        sealed_others.push(Blake3Hasher.hash(&conflicts_payload));
        writer.write_record(REC_CONFLICT, false, &conflicts_payload, CodecId(0)).await?;
    }
    if log.viewer_line.is_some() || log.viewer_checkpoint.is_some() {
        let viewer_payload = encode_viewer(log.viewer_line.as_deref(), log.viewer_checkpoint.as_deref(), &mut dict).await?;
        flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
        sealed_others.push(Blake3Hasher.hash(&viewer_payload));
        writer.write_record(REC_VIEWER, false, &viewer_payload, CodecId(0)).await?;
    }

    if let Some((seal, prefix, covered)) = seal.zip(prefix).and_then(|(seal, prefix)| sealed_transitions.get(..seal.transitions).map(|covered| (seal, prefix, covered))) {
        let payload = encode_head(seal.edits as u64, seal.transitions as u64, &head_binding(&prefix, covered, &sealed_others), seal.state);
        writer.write_record(REC_HEAD, false, &payload, CodecId(0)).await?;
    }

    writer.commit().await?;
    let sink = writer.into_sink().await;
    if sink.position().await > u64::from(HistoryReadLimits::DOCUMENT.file_bytes) {
        return Err(ProtocolError::LimitExceeded(SAVED_HISTORY_REFUSAL));
    }
    Ok(sink)
}

async fn decode_history_from<B>(trusted: &[u8], options: &DecodeOptions, observe: &mut impl FnMut(usize, usize) -> ControlFlow<B>) -> Result<ControlFlow<B, HistoryLog>, ProtocolError> {
    let mut dict = DictReader::new();
    let mut edit_ids: Vec<String> = Vec::new();
    let mut log = HistoryLog::default();
    let mut cursor = FrameCursor::new(trusted, HEADER_SIZE as u64).await;
    let hasher = Blake3Hasher;
    let full = options.verification == VerificationLevel::Full;
    let mut running_chain = if full { hasher.hash(&trusted[..HEADER_SIZE]) } else { [0u8; 32] };
    let mut pending_digests: Vec<[u8; 32]> = Vec::new();
    let mut saw_conflicts = false;

    while let Some(frame) = cursor.next_frame().await? {
        if let ControlFlow::Break(reason) = observe(frame.offset as usize, trusted.len()) {
            return Ok(ControlFlow::Break(reason));
        }
        if full && frame.kind != protocol::REC_COMMIT {
            let frame_bytes = &trusted[frame.offset as usize..(frame.offset + frame.frame_len().await) as usize];
            pending_digests.push(hasher.hash(frame_bytes));
        }
        match frame.kind {
            protocol::REC_STR_DICT => apply_dict_record(&mut dict, frame.payload().await).await?,
            protocol::REC_ACTOR_DICT => {}
            protocol::REC_DOC => {
                let (doc_id, schema) = decode_doc(frame.payload().await, &dict).await?;
                log.doc_id = doc_id;
                log.schema = schema;
            }
            protocol::REC_EDIT => {
                let edit_ids_ref = &edit_ids;
                let edit = decode_edit(frame.payload().await, &dict, |ord| edit_ids_ref.get(ord as usize).map(String::as_str).ok_or(ProtocolError::DictMiss(ord as u32))).await?;
                edit_ids.push(edit.id.clone());
                log.edits.push(edit);
            }
            REC_TRANSITION => log.transitions.push(decode_transition(frame.payload().await, &dict).await?),
            REC_COMPOSITION => log.composition = Some(decode_composition(frame.payload().await, &dict).await?),
            REC_CONFLICT => {
                if saw_conflicts {
                    return Err(ProtocolError::Malformed { what: "history", offset: frame.offset, detail: "duplicate conflict record".to_string() });
                }
                let edit_ids_ref = &edit_ids;
                log.conflicts = decode_conflicts(frame.payload().await, &dict, |ord| edit_ids_ref.get(ord as usize).map(String::as_str).ok_or(ProtocolError::DictMiss(ord as u32))).await?;
                saw_conflicts = true;
            }
            REC_VIEWER => {
                let (viewer_line, viewer_checkpoint) = decode_viewer(frame.payload().await, &dict).await?;
                log.viewer_line = viewer_line;
                log.viewer_checkpoint = viewer_checkpoint;
            }
            protocol::REC_COMMIT if full => {
                let (commit_seq, chain_hash) = parse_commit_fields(frame.payload().await).await?;
                let mut concat = running_chain.to_vec();
                for digest in &pending_digests {
                    concat.extend_from_slice(digest);
                }
                let recomputed = hasher.hash(&concat);
                if recomputed != chain_hash {
                    return Err(ProtocolError::ChainMismatch { commit_seq });
                }
                running_chain = recomputed;
                pending_digests.clear();
            }
            _ => {}
        }
    }
    Ok(ControlFlow::Continue(log))
}

pub async fn decode_history(bytes: &[u8], options: &DecodeOptions) -> Result<HistoryLog, ProtocolError> {
    HistoryReader::open(bytes, options).await?.log().await
}

/// 🔭️ [`decode_history`] that reports the bytes it has passed before every record and stops when `observe` breaks.
pub async fn decode_history_observed<B>(bytes: &[u8], options: &DecodeOptions, observe: &mut impl FnMut(usize, usize) -> ControlFlow<B>) -> Result<ControlFlow<B, HistoryLog>, ProtocolError> {
    let reader = HistoryReader::open(bytes, options).await?;
    decode_history_from(reader.trusted, &reader.options, observe).await
}

fn uninterrupted(decoded: Result<ControlFlow<Infallible, HistoryLog>, ProtocolError>) -> Result<HistoryLog, ProtocolError> {
    decoded.map(|flow| match flow {
        ControlFlow::Continue(log) => log,
        ControlFlow::Break(never) => match never {},
    })
}
//#endregion 🔖️Codec

//#region 📇️Head
/// 📇️ The most edits a saved history head may trail its pair, so that opening replays at most these. The bound is 2 s of
/// replay in the guest; 4 edits stand in until the guest's replay cost per edit is measured. A measured encode cost above
/// the replay cost of these edits may raise it, never past that bound.
pub const HISTORY_HEAD_MAXIMUM_LATER_EDITS: usize = 4;

/// 📇️ A state to seal into a log, covering its first `edits` edits and `transitions` transitions.
#[derive(Clone, Copy, Debug)]
pub struct HistorySeal<'a> {
    pub state: &'a [u8],
    pub edits: usize,
    pub transitions: usize,
}

/// 📇️ What the last head record of a log is worth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryHead {
    Absent,
    /// ⏳️ Made from another history than the records it claims to cover, or a composition, conflict or viewer record follows it.
    Stale,
    /// 🧨️ Its own bytes do not decode.
    Corrupt,
    /// 📇️ It covers the first `edits` edits and `transitions` transitions; the `later` ones are still to be replayed.
    Current { state: Vec<u8>, edits: usize, transitions: usize, later_edits: usize, later_transitions: usize },
}

/// 📇️ What the records of a log bind a head to: the chain hash after each edit, the covered digests and the head bytes.
#[derive(Default)]
struct HeadScan {
    prefixes: Vec<[u8; 32]>,
    transitions: Vec<[u8; 32]>,
    others: Vec<[u8; 32]>,
    others_before_head: usize,
    edits: usize,
    edit_bytes: u64,
    head_bytes: u64,
    last_head: Option<(u64, Vec<u8>)>,
}

impl HeadScan {
    async fn of(bytes: &[u8]) -> Result<Self, ProtocolError> {
        let hasher = Blake3Hasher;
        let mut scan = Self::default();
        if bytes.len() < HEADER_SIZE {
            return Ok(scan);
        }
        let mut chain = hasher.hash(&bytes[..HEADER_SIZE]);
        let mut pending = chain.to_vec();
        let mut cursor = FrameCursor::new(bytes, HEADER_SIZE as u64).await;
        while let Some(frame) = cursor.next_frame().await? {
            if frame.kind == protocol::REC_COMMIT {
                chain = hasher.hash(&pending);
                pending = chain.to_vec();
                continue;
            }
            let length = frame.frame_len().await;
            pending.extend_from_slice(&hasher.hash(&bytes[frame.offset as usize..(frame.offset + length) as usize]));
            match frame.kind {
                protocol::REC_DOC => scan.prefixes = vec![hasher.hash(&pending)],
                protocol::REC_EDIT => {
                    scan.edits += 1;
                    scan.edit_bytes += length;
                    if !scan.prefixes.is_empty() {
                        scan.prefixes.push(hasher.hash(&pending));
                    }
                }
                REC_TRANSITION => scan.transitions.push(hasher.hash(frame.payload().await)),
                REC_COMPOSITION | REC_CONFLICT | REC_VIEWER => scan.others.push(hasher.hash(frame.payload().await)),
                REC_HEAD => {
                    scan.head_bytes += length;
                    scan.others_before_head = scan.others.len();
                    scan.last_head = Some((length, frame.payload().await.to_vec()));
                }
                _ => {}
            }
        }
        Ok(scan)
    }

    fn binding(&self, edits: usize, transitions: usize) -> Option<[u8; 32]> {
        Some(head_binding(self.prefixes.get(edits)?, self.transitions.get(..transitions)?, &self.others))
    }
}

/// 📇️ Reads the head of `bytes` without decoding any event.
pub async fn history_head(bytes: &[u8]) -> Result<HistoryHead, ProtocolError> {
    let scan = HeadScan::of(bytes).await?;
    let Some((_, payload)) = &scan.last_head else { return Ok(HistoryHead::Absent) };
    let Ok(record) = decode_head(payload) else { return Ok(HistoryHead::Corrupt) };
    let (Ok(edits), Ok(transitions)) = (usize::try_from(record.edits), usize::try_from(record.transitions)) else { return Ok(HistoryHead::Corrupt) };
    if scan.others_before_head != scan.others.len() || scan.binding(edits, transitions) != Some(record.binding) {
        return Ok(HistoryHead::Stale);
    }
    Ok(HistoryHead::Current { state: record.state.to_vec(), edits, transitions, later_edits: scan.edits - edits, later_transitions: scan.transitions.len() - transitions })
}

/// 📇️ The bytes to append to `spr` to give it the head of `next`, a pair of the same history: the head record, bound to
/// `spr`, under a commit of its own, written after the events it covers were already saved. `None` when `next` has no
/// current head, the head of `spr` already covers as much, or `spr` does not end with a commit.
pub async fn history_head_tail(spr: &[u8], next: &[u8]) -> Result<Option<Vec<u8>>, ProtocolError> {
    let HistoryHead::Current { state, edits, transitions, .. } = history_head(next).await? else { return Ok(None) };
    if matches!(history_head(spr).await?, HistoryHead::Current { edits: covered, transitions: structural, .. } if covered >= edits && structural >= transitions) {
        return Ok(None);
    }
    history_head_record(spr, &state, edits as u64, transitions as u64).await
}

/// 📇️ The bytes to append to `spr` to give it a head of `state`, which covers `edits` edits and `transitions` transitions.
/// `None` when `spr` holds fewer or does not end with a commit.
pub async fn history_head_record(spr: &[u8], state: &[u8], edits: u64, transitions: u64) -> Result<Option<Vec<u8>>, ProtocolError> {
    let scan = HeadScan::of(spr).await?;
    let (Ok(covered), Ok(structural)) = (usize::try_from(edits), usize::try_from(transitions)) else { return Ok(None) };
    let (Some(binding), Some((chain, sequence, commit_offset))) = (scan.binding(covered, structural), last_commit(spr).await?) else { return Ok(None) };
    let mut writer = SprWriter::resume_after_commit(spr.to_vec(), chain, sequence, commit_offset)?;
    writer.write_record(REC_HEAD, false, &encode_head(edits, transitions, &binding, state), CodecId(0)).await?;
    writer.commit().await?;
    Ok(Some(writer.into_sink().await.split_off(spr.len())))
}

/// 📇️ The counts of edits and transitions `spr` holds when a new head is due for it: it has no current one, a transition
/// follows it or more than [`HISTORY_HEAD_MAXIMUM_LATER_EDITS`] edits do.
pub async fn history_head_due(spr: &[u8]) -> Result<Option<(u64, u64)>, ProtocolError> {
    let current = matches!(history_head(spr).await?, HistoryHead::Current { later_edits, later_transitions: 0, .. } if later_edits <= HISTORY_HEAD_MAXIMUM_LATER_EDITS);
    if current {
        return Ok(None);
    }
    let scan = HeadScan::of(spr).await?;
    Ok(Some((scan.edits as u64, scan.transitions.len() as u64)))
}

/// 🧹️ `spr` rewritten with only its current head, once its heads outweigh its edit records and two of its last head; `None`
/// while the file is within that bound.
pub async fn compacted_history(spr: &[u8]) -> Result<Option<Vec<u8>>, ProtocolError> {
    let scan = HeadScan::of(spr).await?;
    let last = scan.last_head.as_ref().map_or(0, |(length, _)| *length);
    if scan.head_bytes <= scan.edit_bytes + 2 * last {
        return Ok(None);
    }
    let log = decode_history(spr, &DecodeOptions::default()).await?;
    let head = history_head(spr).await?;
    let seal = match &head {
        HistoryHead::Current { state, edits, transitions, .. } => Some(HistorySeal { state, edits: *edits, transitions: *transitions }),
        _ => None,
    };
    encode_history_sealed(&log, seal, &EncodeOptions { write_backwards_section: true, ..Default::default() }).await.map(Some)
}

/// 🔗️ The chain hash, sequence and offset of the commit `spr` ends with.
async fn last_commit(spr: &[u8]) -> Result<Option<([u8; 32], u64, u64)>, ProtocolError> {
    let mut last = None;
    let mut cursor = FrameCursor::new(spr, HEADER_SIZE as u64).await;
    while let Some(frame) = cursor.next_frame().await? {
        last = if frame.kind == protocol::REC_COMMIT {
            let (sequence, chain) = parse_commit_fields(frame.payload().await).await?;
            Some((chain, sequence, frame.offset))
        } else {
            None
        };
    }
    Ok(last)
}
//#endregion 📇️Head

//#region ➕️Tail
/// ➕️ The bytes to append to `spr` so that it decodes to the history of `next`: the new edits and transitions under a
/// commit of their own, whose length does not depend on how long `spr` is. Empty when both already decode alike; `None`
/// when `next` is not an append of `spr` — a recorded edit or transition differs or is gone, or composition, conflicts or
/// viewer differ — or `spr` does not end with a commit. A head of `spr` stays current; the head of `next` is left out.
pub async fn history_tail(spr: &[u8], next: &[u8]) -> Result<Option<Vec<u8>>, ProtocolError> {
    let options = DecodeOptions { verification: VerificationLevel::Full, ..Default::default() };
    let (old, new) = (decode_history(spr, &options).await?, decode_history(next, &options).await?);
    let appends = old.doc_id == new.doc_id
        && old.schema == new.schema
        && old.composition == new.composition
        && old.conflicts == new.conflicts
        && old.viewer_line == new.viewer_line
        && old.viewer_checkpoint == new.viewer_checkpoint
        && old.edits.len() <= new.edits.len()
        && old.edits.iter().zip(new.edits.iter()).all(|(old, new)| old == new)
        && new.transitions.starts_with(&old.transitions);
    if !appends {
        return Ok(None);
    }
    if old.edits.len() == new.edits.len() && old.transitions.len() == new.transitions.len() {
        return Ok(Some(Vec::new()));
    }
    let Some(mut held) = GrowingHistory::from_decoded(spr.to_vec(), &old).await? else { return Ok(None) };
    held.append(new.edits.iter().skip(old.edits.len()), &new.transitions[old.transitions.len()..]).await?;
    Ok(Some(held.bytes.split_off(spr.len())))
}
//#endregion ➕️Tail

//#region 🗞️Growing
/// 🗞️ A saved history held to grow: what appending needs is read from its bytes once, so every later append costs what it
/// adds, not what the history holds.
pub struct GrowingHistory {
    bytes: Vec<u8>,
    dict: DictBuilder,
    dict_base: u32,
    ordinals: HashMap<String, u64>,
    chain: [u8; 32],
    sequence: u64,
    commit_offset: u64,
}

impl GrowingHistory {
    /// `None` when `spr` does not end with a commit.
    pub async fn open(spr: Vec<u8>) -> Result<Option<Self>, ProtocolError> {
        let log = decode_history(&spr, &DecodeOptions { verification: VerificationLevel::Full, ..Default::default() }).await?;
        Self::from_decoded(spr, &log).await
    }

    async fn from_decoded(spr: Vec<u8>, log: &HistoryLog) -> Result<Option<Self>, ProtocolError> {
        let mut entries = DictReader::new();
        let mut cursor = FrameCursor::new(&spr, HEADER_SIZE as u64).await;
        while let Some(frame) = cursor.next_frame().await? {
            if frame.kind == protocol::REC_STR_DICT {
                apply_dict_record(&mut entries, frame.payload().await).await?;
            }
        }
        let Some((chain, sequence, commit_offset)) = last_commit(&spr).await? else { return Ok(None) };
        let mut dict = DictBuilder::new();
        for entry in entries.take_entries() {
            dict.intern(&entry);
        }
        let dict_base = dict.len();
        let ordinals = log.edits.iter().enumerate().map(|(index, edit)| (edit.id.clone(), index as u64)).collect();
        Ok(Some(Self { bytes: spr, dict, dict_base, ordinals, chain, sequence, commit_offset }))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// ➕️ Appends the events under a commit of their own. After an error the held history is spent and has to be dropped.
    pub async fn append<'a>(&mut self, edits: impl Iterator<Item = &'a HistoryEdit>, transitions: &[HistoryTransitionRecord]) -> Result<(), ProtocolError> {
        let mut edits = edits.peekable();
        if edits.peek().is_none() && transitions.is_empty() {
            return Ok(());
        }
        let mut writer = SprWriter::resume_after_commit(std::mem::take(&mut self.bytes), self.chain, self.sequence, self.commit_offset)?;
        for edit in edits {
            let ordinals = &self.ordinals;
            let payload = encode_edit(edit, &mut self.dict, |id| ordinals.get(id).copied()).await?;
            flush_dict_delta(&mut writer, &self.dict, &mut self.dict_base).await?;
            writer.write_record(protocol::REC_EDIT, true, &payload, CodecId(0)).await?;
            self.ordinals.insert(edit.id.clone(), self.ordinals.len() as u64);
        }
        for transition in transitions {
            let payload = encode_transition(transition, &mut self.dict).await?;
            flush_dict_delta(&mut writer, &self.dict, &mut self.dict_base).await?;
            writer.write_record(REC_TRANSITION, true, &payload, CodecId(0)).await?;
        }
        self.commit_offset = writer.commit().await?;
        self.chain = writer.committed_chain_hash();
        self.sequence += 1;
        self.bytes = writer.into_sink().await;
        Ok(())
    }
}
//#endregion 🗞️Growing

//#region 🔖️Append
// Streaming append API over protocol::format::SprWriter — the hot path. One edit -> one REC_EDIT
// frame, O(new edit) allocation.
pub struct HistoryAppender<S: PackSink> {
    writer: SprWriter<S>,
    dict: DictBuilder,
    dict_base: u32,
    edit_ordinals: HashMap<String, u64>,
    next_edit_ordinal: u64,
    edit_prefix: [u8; 32],
    transition_digests: Vec<[u8; 32]>,
    other_digests: Vec<[u8; 32]>,
}

impl<S: PackSink> HistoryAppender<S> where ProtocolError: From<S::Error> {
    pub async fn begin(sink: S, doc_id: &str, schema: &str, options: &WriteOptions) -> Result<Self, ProtocolError> {
        let mut writer = SprWriter::begin(sink, options).await?;
        let mut dict = DictBuilder::new();
        let mut dict_base = 0u32;
        let payload = encode_doc(doc_id, schema, &mut dict).await;
        flush_dict_delta(&mut writer, &dict, &mut dict_base).await?;
        writer.write_record(protocol::REC_DOC, true, &payload, CodecId(0)).await?;
        let edit_prefix = writer.pending_chain_hash();
        Ok(Self { writer, dict, dict_base, edit_ordinals: HashMap::new(), next_edit_ordinal: 0, edit_prefix, transition_digests: Vec::new(), other_digests: Vec::new() })
    }

    pub async fn append_edit(&mut self, edit: &HistoryEdit) -> Result<u64, ProtocolError> {
        let ordinals = &self.edit_ordinals;
        let payload = encode_edit(edit, &mut self.dict, |id| ordinals.get(id).copied()).await?;
        flush_dict_delta(&mut self.writer, &self.dict, &mut self.dict_base).await?;
        let offset = self.writer.write_record(protocol::REC_EDIT, true, &payload, CodecId(0)).await?;
        self.edit_ordinals.insert(edit.id.clone(), self.next_edit_ordinal);
        self.next_edit_ordinal += 1;
        self.edit_prefix = self.writer.pending_chain_hash();
        Ok(offset)
    }

    /// 🔀️ Appends one `REC_TRANSITION` frame (critical); returns its offset.
    pub async fn append_transition(&mut self, transition: &HistoryTransitionRecord) -> Result<u64, ProtocolError> {
        let payload = encode_transition(transition, &mut self.dict).await?;
        flush_dict_delta(&mut self.writer, &self.dict, &mut self.dict_base).await?;
        self.transition_digests.push(Blake3Hasher.hash(&payload));
        Ok(self.writer.write_record(REC_TRANSITION, true, &payload, CodecId(0)).await?)
    }

    /// 🧩️ Appends the composition overlay record (skippable extension); returns its offset.
    pub async fn append_composition(&mut self, composition: &HistoryComposition) -> Result<u64, ProtocolError> {
        let payload = encode_composition(composition, &mut self.dict).await?;
        flush_dict_delta(&mut self.writer, &self.dict, &mut self.dict_base).await?;
        self.other_digests.push(Blake3Hasher.hash(&payload));
        Ok(self.writer.write_record(REC_COMPOSITION, false, &payload, CodecId(0)).await?)
    }

    /// ⚔️ Appends the log's one conflict record, resolving `Degraded` edit references against
    /// the edits appended so far; a file carries at most one such record.
    pub async fn append_conflicts(&mut self, conflicts: &[HistoryConflict]) -> Result<u64, ProtocolError> {
        let ordinals = &self.edit_ordinals;
        let payload = encode_conflicts(conflicts, &mut self.dict, |id| ordinals.get(id).copied()).await?;
        flush_dict_delta(&mut self.writer, &self.dict, &mut self.dict_base).await?;
        self.other_digests.push(Blake3Hasher.hash(&payload));
        Ok(self.writer.write_record(REC_CONFLICT, false, &payload, CodecId(0)).await?)
    }

    /// 👁 Appends this replica's head. Both fields absent means the canonical trunk tip, and the record is omitted.
    pub async fn append_viewer(&mut self, line: Option<&str>, checkpoint: Option<&str>) -> Result<u64, ProtocolError> {
        let payload = encode_viewer(line, checkpoint, &mut self.dict).await?;
        flush_dict_delta(&mut self.writer, &self.dict, &mut self.dict_base).await?;
        self.other_digests.push(Blake3Hasher.hash(&payload));
        Ok(self.writer.write_record(REC_VIEWER, false, &payload, CodecId(0)).await?)
    }

    /// 📇️ Appends the head of everything appended so far; later edits and transitions are replayed on top of it.
    pub async fn append_head(&mut self, state: &[u8]) -> Result<u64, ProtocolError> {
        let binding = head_binding(&self.edit_prefix, &self.transition_digests, &self.other_digests);
        let payload = encode_head(self.next_edit_ordinal, self.transition_digests.len() as u64, &binding, state);
        Ok(self.writer.write_record(REC_HEAD, false, &payload, CodecId(0)).await?)
    }

    pub async fn commit(&mut self) -> Result<u64, ProtocolError> {
        Ok(self.writer.commit().await?)
    }

    pub async fn into_sink(self) -> S {
        self.writer.into_sink().await
    }
}
//#endregion 🔖️Append

//#region 🔖️Scan
// Read-side over a byte buffer, via protocol_format cursors. `open` establishes a trusted byte
// range via `protocol::format::recover` (RecoveryMode::LastCommit) once; every subsequent
// operation stays within that range, so a torn tail can never surface a partially-written record.
pub struct HistoryReader<'a> {
    trusted: &'a [u8],
    options: DecodeOptions,
}

impl<'a> HistoryReader<'a> {
    pub async fn open(bytes: &'a [u8], options: &DecodeOptions) -> Result<Self, ProtocolError> {
        let recovery = protocol::format::recover(&bytes, &options.limits, RecoveryMode::LastCommit).await?;
        let trusted = &bytes[..recovery.bytes_recovered as usize];
        Ok(Self { trusted, options: options.clone() })
    }

    pub async fn log(&self) -> Result<HistoryLog, ProtocolError> {
        uninterrupted(decode_history_from(self.trusted, &self.options, &mut |_, _| ControlFlow::<Infallible>::Continue(())).await)
    }

    pub async fn edits(&self) -> EditIter<'a> {
        EditIter { cursor: FrameCursor::new(self.trusted, HEADER_SIZE as u64).await, dict: DictReader::new(), edit_ids: Vec::new() }
    }

    pub async fn edits_rev(&self, limit: usize) -> RevEditIter<'a> {
        match prescan_full(self.trusted).await {
            Ok((dict, edit_ids)) => RevEditIter { state: Ok(RevEditIterReady { cursor: ReverseFrameCursor::at_end(&self.trusted[HEADER_SIZE..]).await, dict, edit_ids, remaining: limit }) },
            Err(e) => RevEditIter { state: Err(Some(e)) },
        }
    }
}

pub struct EditIter<'a> {
    cursor: FrameCursor<'a>,
    dict: DictReader,
    edit_ids: Vec<String>,
}

impl<'a> Iterator for EditIter<'a> {
    type Item = Result<HistoryEdit, ProtocolError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match ::semio_framework_async::poll::resolve_ready(self.cursor.next_frame()) {
                Ok(Some(frame)) => match frame.kind {
                    protocol::REC_STR_DICT => {
                        let payload = ::semio_framework_async::poll::resolve_ready(frame.payload());
                        if let Err(e) = ::semio_framework_async::poll::resolve_ready(apply_dict_record(&mut self.dict, payload)) {
                            return Some(Err(e));
                        }
                    }
                    protocol::REC_EDIT => {
                        let edit_ids_ref = &self.edit_ids;
                        let dict_ref = &self.dict;
                        let payload = ::semio_framework_async::poll::resolve_ready(frame.payload());
                        let result = ::semio_framework_async::poll::resolve_ready(decode_edit(payload, dict_ref, |ord| edit_ids_ref.get(ord as usize).map(String::as_str).ok_or(ProtocolError::DictMiss(ord as u32))));
                        match result {
                            Ok(edit) => {
                                self.edit_ids.push(edit.id.clone());
                                return Some(Ok(edit));
                            }
                            Err(e) => return Some(Err(e)),
                        }
                    }
                    _ => continue,
                },
                Ok(None) => return None,
                Err(e) => return Some(Err(e)),
            }
        }
    }
}

struct RevEditIterReady<'a> {
    cursor: ReverseFrameCursor<'a>,
    dict: DictReader,
    edit_ids: Vec<String>,
    remaining: usize,
}

/// 🚧️ `edits_rev` cannot return `Result` per the frozen contract signature, so a prescan
/// failure (needed to build the full dict + edit-id table up front — see `prescan_full`) is
/// deferred: the first `next()` call yields it, every call after that yields `None`.
pub struct RevEditIter<'a> {
    state: Result<RevEditIterReady<'a>, Option<ProtocolError>>,
}

impl<'a> Iterator for RevEditIter<'a> {
    type Item = Result<HistoryEdit, ProtocolError>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.state {
            Err(pending) => pending.take().map(Err),
            Ok(ready) => {
                if ready.remaining == 0 {
                    return None;
                }
                loop {
                    match ::semio_framework_async::poll::resolve_ready(ready.cursor.prev_frame()) {
                        Ok(Some(frame)) => {
                            if frame.kind == protocol::REC_EDIT {
                                let edit_ids_ref = &ready.edit_ids;
                                let dict_ref = &ready.dict;
                                let payload = ::semio_framework_async::poll::resolve_ready(frame.payload());
                                let result = ::semio_framework_async::poll::resolve_ready(decode_edit(payload, dict_ref, |ord| edit_ids_ref.get(ord as usize).map(String::as_str).ok_or(ProtocolError::DictMiss(ord as u32))));
                                ready.remaining -= 1;
                                return Some(result);
                            }
                        }
                        Ok(None) => return None,
                        Err(e) => {
                            ready.remaining = 0;
                            return Some(Err(e));
                        }
                    }
                }
            }
        }
    }
}

/// 🔎️ Builds the FULL dictionary and the FULL forward-ordered edit-id table in one forward
/// pass. Safe to reuse for decoding any earlier record: dict indices and edit ordinals are both
/// append-only and stable once assigned, so the final state is a superset valid at every offset.
async fn prescan_full(trusted: &[u8]) -> Result<(DictReader, Vec<String>), ProtocolError> {
    let mut dict = DictReader::new();
    let mut edit_ids = Vec::new();
    let mut cursor = FrameCursor::new(trusted, HEADER_SIZE as u64).await;
    while let Some(frame) = cursor.next_frame().await? {
        match frame.kind {
            protocol::REC_STR_DICT => apply_dict_record(&mut dict, frame.payload().await).await?,
            protocol::REC_EDIT => {
                let edit_ids_ref = &edit_ids;
                let dict_ref = &dict;
                let edit = decode_edit(frame.payload().await, dict_ref, |ord| edit_ids_ref.get(ord as usize).map(String::as_str).ok_or(ProtocolError::DictMiss(ord as u32))).await?;
                edit_ids.push(edit.id);
            }
            _ => {}
        }
    }
    Ok((dict, edit_ids))
}
//#endregion 🔖️Scan

//#region 🔖️Frontier
#[derive(Clone, Debug, PartialEq)]
pub struct AlternativeHead {
    pub alternative_id: String,
    pub checkpoint_id: String,
    pub head_edit_ordinal: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FrontierSummary {
    pub document_id: String,
    pub head_edit_ordinal: u64,
    pub head_edit_id: String,
    pub alternatives: Vec<AlternativeHead>,
    pub last_commit_seq: u64,
    pub chain_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrontierComparison {
    Equal,
    Ahead,
    Behind,
    Diverged { common_edit_count: u64 },
}

/// 🧭️ Compares two frontiers by head edit ordinal, then head edit id/chain hash for the
/// equal-ordinal case. `Diverged::common_edit_count` is a conservative estimate (the shared
/// ordinal itself) — `FrontierSummary` alone carries no shared-ancestry data to verify a true
/// common ancestor; documented "your choice" per the contract.
pub async fn frontier_delta(local: &FrontierSummary, remote: &FrontierSummary) -> FrontierComparison {
    if local.head_edit_ordinal == remote.head_edit_ordinal && local.head_edit_id == remote.head_edit_id && local.chain_hash == remote.chain_hash {
        return FrontierComparison::Equal;
    }
    if local.head_edit_ordinal > remote.head_edit_ordinal {
        return FrontierComparison::Ahead;
    }
    if local.head_edit_ordinal < remote.head_edit_ordinal {
        return FrontierComparison::Behind;
    }
    FrontierComparison::Diverged { common_edit_count: local.head_edit_ordinal }
}
//#endregion 🔖️Frontier

//#region 🔖️Index
// Advisory REC_INDEX payload sections. Rebuildable from scan; never authoritative. Byte layout is
// this crate's own choice (the contract only fixes the section-kind bytes): format u8, then zero
// or more `(section_kind: u8, count: varint, count x entry)` sections back-to-back.
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
use semio_os_history_testing_retirement as test_retirement;

#[cfg(test)]
#[path = "🔏️coverage/🧪️tests/🦀️.rs"]
mod coverage_tests;
