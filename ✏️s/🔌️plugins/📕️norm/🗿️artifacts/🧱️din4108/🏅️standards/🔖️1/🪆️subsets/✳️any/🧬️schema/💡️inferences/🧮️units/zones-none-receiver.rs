//! 🧵️ Persistent original-effect receiver for the selected DIN empty-zone verdict.
use super::zones_none::{self, Admission, DecoderRecovery, PaidZoneResult, SnapshotSource, ZoneResult, ZoneVerdict};
use semio_framework_value::{NativeDecodeControl, OriginalRetirementControl, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneClose, NativeAllocationIdentity};
use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
use semio_framework_value_native_owned::{OriginalSourceTurnIdentity, native_decoding::{NativeReceivingEffect, NativeReceivingEffectPoll, NativeReceivingEffectPhase, NativeDecodeAllocationPhase, NativeReceivingFailure, OriginalReceivingPrimary}};
use std::mem::{ManuallyDrop, size_of};
type SourceId = (u64, usize, usize, usize);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bind, Admit, Advance, Take, Prepare, Ready, Gap }
#[derive(Clone, Copy)]
enum Action { Bind, Admit, Take, Prepare }
#[derive(Clone, Copy)]
struct Active { action: Action, demand: RetirementDemand, work: u64, ran: bool, origin: Origin }
#[derive(Clone, Copy, PartialEq, Eq)]
struct Origin { source: SourceId, generation: u64, revision: [u8; 32], turn: OriginalSourceTurnIdentity }
#[derive(Clone, Copy)]
struct Binding { origin: Origin, ledger: NativeAllocationIdentity, recipient: Option<u64> }
/// 🚦️ Observable state without transferring any native owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiverStatus { Working, Ready, PendingNdpGaps }
/// 🛟️ Outcome of recovering only the receiver's outer synchronous effect frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OuterFrameRecovery { Idle, Pending, Settled(RetainedCloneProgress), DecoderPending, Unsupported }
/// 🧳️ Holds the original effect frame and every partial or completed DIN owner.
pub struct ZoneReceiver {
    binding: Option<Binding>,
    phase: Phase, active: Option<Active>, frame: NativeReceivingEffect<ValueError>,
    verdict: ManuallyDrop<Option<ZoneVerdict>>, result: ManuallyDrop<Option<ZoneResult>>, paid: ManuallyDrop<Option<PaidZoneResult>>,
    retirement: RetainedCloneClose, closing: bool, child_closing: bool, closed: bool,
}
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "din4108 native receiver changed original source or custody") }
fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn progress(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
fn current(source: &SnapshotSource, generation: u64, revision: [u8; 32]) -> bool { source.original_authority().is_some_and(|read| read.commit_authority_matches(generation, revision)) }
impl ZoneReceiver {
    /// 📐️ Quotes the inline receiver and its vacant original effect frame.
    pub fn constructor_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }
    /// 🌱️ Creates vacant state for placement inside an already admitted Work.
    pub fn vacant() -> Self {
        Self { binding: None, phase: Phase::Bind, active: None, frame: NativeReceivingEffect::default(), verdict: ManuallyDrop::new(None), result: ManuallyDrop::new(None), paid: ManuallyDrop::new(None), retirement: Default::default(), closing: false, child_closing: false, closed: false }
    }
    fn same(&self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &NativeDecodeControl<'_>) -> Result<(), ValueError> {
        let origin = self.active.map(|active| active.origin).or_else(|| self.binding.map(|binding| binding.origin)).ok_or_else(invalid)?;
        if source.try_borrow()?.reference_identity() != origin.source || generation != origin.generation || revision != origin.revision || !control.source_witness()?.matches(origin.turn) { return Err(invalid()); }
        if let Some(binding) = self.binding { if control.ledger_identity() != binding.ledger || control.retirement_recipient_identity() != binding.recipient { return Err(invalid()); } }
        Ok(())
    }
    /// 👀️ Reports whether a paid result or explicit NDP refusal is retained.
    pub fn status(&self) -> ReceiverStatus { if self.active.is_some() || self.frame.has_pending_recovery() { return ReceiverStatus::Working; } match self.phase { Phase::Ready => ReceiverStatus::Ready, Phase::Gap => ReceiverStatus::PendingNdpGaps, _ => ReceiverStatus::Working } }
    /// 🎟️ Whether the next non-decoder action needs paid arming.
    pub fn needs_arm(&self) -> bool { !self.closing && self.active.is_none() && matches!(self.phase, Phase::Bind | Phase::Admit | Phase::Take | Phase::Prepare) }
    /// 🧾️ Whether a completed effect needs its paid metadata release.
    pub fn needs_finish(&self) -> bool { self.active.is_some_and(|active| active.ran || self.closing) && !self.frame.has_pending_recovery() }
    /// 🛟️ Whether an action or decoder turn must settle before controlled close.
    pub fn requires_recovery(&self) -> bool { self.active.is_some() || self.frame.has_pending_recovery() || self.verdict.as_ref().is_some_and(ZoneVerdict::advance_pending) }
    /// 📏️ The exact original body, work ceiling and grant required by a pending decoder turn.
    pub fn decoder_recovery_request(&self) -> Option<(usize, u64, RetainedCloneGrant)> { self.verdict.as_ref().and_then(ZoneVerdict::advance_recovery_request) }
    /// 🎟️ Whether the decoder needs its one paid frozen request.
    pub fn needs_arm_advance(&self) -> bool { !self.closing && self.active.is_none() && self.phase == Phase::Advance && self.verdict.as_ref().is_some_and(|verdict| !verdict.ready() && !verdict.advance_pending()) }
    /// 📐️ Quotes the frozen decoder request header.
    pub fn advance_request_demand() -> RetirementDemand { ZoneVerdict::advance_request_demand() }
    /// 🎟️ Admits one fixed decoder slice for the entire native receive.
    pub fn arm_advance(&mut self, source: &SnapshotSource, body: usize, work: u64, grant: RetainedCloneGrant, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::advance_request_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        if !self.needs_arm_advance() { return Err(invalid()); }
        let binding = self.binding.ok_or_else(invalid)?;
        self.verdict.as_mut().ok_or_else(invalid)?.arm_advance(source, binding.origin.generation, binding.origin.revision, body, work, grant, effect)
    }
    /// 🎟️ Reports a live local parser or source action awaiting its paid admission.
    pub fn needs_local_request(&self) -> bool { !self.closing && self.active.is_none() && self.phase == Phase::Advance && self.verdict.as_ref().is_some_and(ZoneVerdict::needs_local_request) }
    /// 📐️ Quotes the original local request and its Work binding.
    pub fn local_request_demand() -> RetirementDemand { ZoneVerdict::local_request_demand() }
    /// 🎟️ Admits a local request under the exact frozen decoder slice.
    pub fn arm_local_request<'reply>(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        body: usize, work: u64, grant: RetainedCloneGrant, effect: &mut RetainedAllocationEffect<'_>,
        reply: semio_framework_value::native_decoding::OriginalEffectReply<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::OriginalEffectReplyComplete<'reply, RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        if let Err(error) = self.same(source, generation, revision, control) { return Ok(reply.complete(Err(error.into()))); }
        if !self.needs_local_request() || self.frame.has_pending_recovery() { return Ok(reply.complete(Err(invalid().into()))); }
        self.verdict.as_mut().ok_or_else(invalid)?.arm_local_request(source, generation, revision, control, body, work, grant, effect, reply)
    }
    /// ⏯️ Advances only the local request whose original admission Post is accepted.
    pub fn advance_local_armed(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32],
        proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>, control: &mut NativeDecodeControl<'_>,
        body: usize, work: u64, grant: RetainedCloneGrant,
    ) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if let Err(error) = self.same(source, generation, revision, control) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }); }
        if self.closing || self.active.is_some() || self.frame.has_pending_recovery() || self.phase != Phase::Advance { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        match self.verdict.as_mut() { Some(verdict) => verdict.advance_armed(source, generation, revision, proof, control, body, work, grant), None => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }) }
    }
    /// 🧾️ Returns the original local poll without flattening its observation or refusal.
    pub fn advance_local_armed_observed(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32],
        permit: semio_framework_value_native_owned::owned::NativeReceivingInvocation,
        proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>, control: &mut NativeDecodeControl<'_>,
        body: usize, work: u64, grant: RetainedCloneGrant,
    ) -> Result<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll, ValueError> {
        self.same(source, generation, revision, control)?;
        if self.closing || self.active.is_some() || self.frame.has_pending_recovery() || self.phase != Phase::Advance { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.advance_armed_observed(source, generation, revision, permit, proof, control, body, work, grant)
    }
    /// 🎯️ Whether the ready decoder has a request header to release.
    pub fn needs_release_advance(&self) -> bool { !self.closing && self.active.is_none() && self.phase == Phase::Advance && self.verdict.as_ref().is_some_and(|verdict| verdict.ready() && verdict.advance_pending()) }
    /// 🧾️ Releases the ready decoder request under its original effect.
    pub fn release_advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.needs_release_advance() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.finish_decoder_recovery(effect)
    }
    /// 🎯️ Whether the decoder is ready for its paid phase transition.
    pub fn needs_finish_advance(&self) -> bool { !self.closing && self.active.is_none() && self.phase == Phase::Advance && self.verdict.as_ref().is_some_and(|verdict| verdict.ready() && !verdict.advance_pending()) }
    /// 🧾️ Moves a completed decoder to its take phase under the original effect.
    pub fn finish_advance(&mut self, source: &SnapshotSource, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = fixed(size_of::<Phase>());
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        let binding = self.binding.ok_or_else(invalid)?;
        if !self.needs_finish_advance() || effect.work_source_turn() != Some(binding.origin.turn) || source.try_borrow()?.reference_identity() != binding.origin.source || !current(source, binding.origin.generation, binding.origin.revision) { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        self.phase = Phase::Take; Ok(Some(progress(demand.copy_bytes)))
    }
    /// 📐️ Quotes admission or release of the receiver action metadata.
    pub fn action_metadata_demand() -> RetirementDemand { fixed(size_of::<Option<Active>>()) }
    /// 📐️ Quotes the frozen effect, decoder frontier or next metadata action.
    pub fn demands(&self, body: usize, work: u64) -> Result<RetirementDemand, ValueError> {
        if let Some(active) = self.active { return if active.ran && !self.frame.has_pending_recovery() { Ok(Self::action_metadata_demand()) } else { Ok(active.demand) }; }
        if self.phase == Phase::Advance { if self.needs_arm_advance() || self.needs_release_advance() { return Ok(Self::advance_request_demand()); } if self.needs_finish_advance() { return Ok(fixed(size_of::<Phase>())); } return self.verdict.as_ref().ok_or_else(invalid)?.demands(body, work); }
        Ok(Self::action_metadata_demand())
    }
    /// 🎟️ Admits the exact next action and freezes its effect and work quotes.
    pub fn arm(&mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], body: usize, maximum_work: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let metadata = Self::action_metadata_demand();
        if !retained_clone_grant_admits(effect.grant(), metadata) || effect.maximum_work_units() == 0 { return Ok(None); }
        if self.closing || self.active.is_some() || !current(source, generation, revision) { return Err(invalid()); }
        let origin = Origin { source: source.try_borrow()?.reference_identity(), generation, revision, turn: effect.work_source_turn().ok_or_else(invalid)? };
        if self.binding.is_some_and(|binding| binding.origin != origin) { return Err(invalid()); }
        let action = match self.phase { Phase::Bind => Action::Bind, Phase::Admit => Action::Admit, Phase::Take => Action::Take, Phase::Prepare => Action::Prepare, _ => return Err(invalid()) };
        let mut demand = match action { Action::Bind => fixed(size_of::<Option<Binding>>()), Action::Admit => zones_none::admission_demand(), Action::Take => self.verdict.as_ref().ok_or_else(invalid)?.demands(body, maximum_work)?, Action::Prepare => ZoneResult::handoff_demand() };
        let slot = match action { Action::Admit => size_of::<Option<ZoneVerdict>>().max(size_of::<Option<PaidZoneResult>>()), _ => 0 };
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<bool>()).and_then(|bytes| bytes.checked_add(size_of::<Phase>())).and_then(|bytes| bytes.checked_add(slot)).ok_or_else(invalid)?;
        let child = match action { Action::Take => self.verdict.as_ref().ok_or_else(invalid)?.take_work_demand()?.max(1), _ => 1 };
        let work = child.checked_add(1).ok_or_else(invalid)?;
        if !effect.performed(1)? { return Ok(None); }
        self.active = Some(Active { action, demand, work, ran: false, origin });
        Ok(Some(progress(metadata.copy_bytes)))
    }
    /// 🧾️ Releases settled action metadata under its original effect.
    pub fn finish_action(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::action_metadata_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        if self.active.is_none_or(|active| effect.work_source_turn() != Some(active.origin.turn)) || self.frame.has_pending_recovery() { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        self.active = None; Ok(Some(progress(demand.copy_bytes)))
    }
    /// ⏯️ Advances one original action and recovers a pending frame before new work.
    pub fn step(&mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, body: usize, maximum_work: u64, grant: RetainedCloneGrant) -> Result<RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure>, ValueError> {
        self.same(source, generation, revision, control)?; if self.closed { return Err(invalid()); }
        if self.closing && (self.active.is_none() || !self.frame.has_pending_recovery()) { return Ok(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 })); }
        if self.active.is_none() && self.phase == Phase::Advance {
            if self.needs_arm_advance() || self.needs_release_advance() || self.needs_finish_advance() { return Err(invalid()); }
            let verdict = self.verdict.as_mut().ok_or_else(invalid)?;
            let poll = verdict.advance(source, generation, revision, control, body, maximum_work, grant);
            return Ok(poll);
        }
        let active = self.active.ok_or_else(invalid)?;
        if active.ran && !self.frame.has_pending_recovery() { return Err(invalid()); }
        let action = active.action; let demand = active.demand; let work = active.work;
        if maximum_work < work || !retained_clone_grant_admits(grant, demand) { return Ok(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 })); }
        let phase = &mut self.phase; let verdict = &mut self.verdict; let result = &mut self.result; let paid = &mut self.paid; let active = &mut self.active; let binding = &mut self.binding;
        let poll = control.receive_effect(demand, work, &mut self.frame, |control, effect| {
            let before = effect.performed_work();
            match effect.performed(1) { Ok(true) => {}, Ok(false) => return RetainedWorkOutcome { result: Err(invalid()), work: 0 }, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } }
            if let Some(active) = active.as_mut() { active.ran = true; }
            let child = match action {
                Action::Bind => {
                    let validated = control.checkpoint().and_then(|_| if current(source, generation, revision) { Ok(()) } else { Err(invalid()) });
                    RetainedWorkOutcome { result: validated.map(|()| { let origin = active.as_ref().expect("armed binding").origin; *binding = Some(Binding { origin, ledger: control.ledger_identity(), recipient: control.retirement_recipient_identity() }); *phase = Phase::Admit; RetainedCloneStep::Complete(progress(size_of::<Option<Binding>>() + size_of::<Phase>())) }), work: 0 }
                },
                Action::Admit => {
                    let value = zones_none::admit(source, generation, revision, control, effect);
                    RetainedWorkOutcome { result: value.map(|selected| match selected {
                        None => RetainedCloneStep::Progress(Default::default()),
                        Some((Admission::NoRows(owner), mut receipt)) => { **paid = Some(owner); *phase = Phase::Ready; receipt.copied_bytes += size_of::<Option<PaidZoneResult>>() + size_of::<Phase>(); RetainedCloneStep::Complete(receipt) },
                        Some((Admission::PendingNdpGaps, mut receipt)) => { *phase = Phase::Gap; receipt.copied_bytes += size_of::<Phase>(); RetainedCloneStep::Complete(receipt) },
                        Some((Admission::Decode(owner), mut receipt)) => { **verdict = Some(owner); *phase = Phase::Advance; receipt.copied_bytes += size_of::<Option<ZoneVerdict>>() + size_of::<Phase>(); RetainedCloneStep::Complete(receipt) },
                    }), work: 0 }
                },
                Action::Take => match verdict.as_mut() {
                    Some(owner) => { let mut turn = owner.take(source, generation, revision, control, result, effect); if result.is_some() { *phase = Phase::Prepare; turn.result = turn.result.map(|step| { let mut receipt = step.progress(); receipt.copied_bytes += size_of::<Phase>(); match step { RetainedCloneStep::Progress(_) => RetainedCloneStep::Progress(receipt), RetainedCloneStep::Complete(_) => RetainedCloneStep::Complete(receipt) } }); } turn },
                    None => RetainedWorkOutcome { result: Err(invalid()), work: 0 },
                },
                Action::Prepare => {
                    let value = match result.as_mut() { Some(owner) => owner.prepare_handoff(source, paid, effect), None => Err(invalid()) };
                    RetainedWorkOutcome { result: value.map(|receipt| match receipt { Some(mut receipt) => { *phase = Phase::Ready; receipt.copied_bytes += size_of::<Phase>(); RetainedCloneStep::Complete(receipt) }, None => RetainedCloneStep::Progress(Default::default()) }), work: 0 }
                },
            };
            let result = child.result.map(|step| {
                let mut receipt = step.progress(); receipt.copied_bytes += size_of::<bool>();
                match step { RetainedCloneStep::Progress(_) => RetainedCloneStep::Progress(receipt), RetainedCloneStep::Complete(_) => RetainedCloneStep::Complete(receipt) }
            }).map_err(|error| { let mut receipt = error.retained_progress(); receipt.copied_bytes += size_of::<bool>(); error.with_retained_progress(receipt) });
            RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
        })?;
        Ok(match poll { NativeReceivingEffectPoll::Pending { work } => RetainedWorkPoll::Pending { work }, NativeReceivingEffectPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work }) })
    }

    /// 🛟️ Recovers one outer effect callback without starting any new semantic action.
    pub fn recover_outer_frame(&mut self, control: &mut NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkOutcome<OuterFrameRecovery, OriginalReceivingPrimary> {
        let before = control.actual_work();
        let mut reported = None;
        let result = (|| -> Result<OuterFrameRecovery, OriginalReceivingPrimary> {
            if !self.closing { return Err(invalid().into()); }
            let origin = self.active.map(|active| active.origin).or_else(|| self.binding.map(|binding| binding.origin));
            if let Some(origin) = origin { if !control.source_witness()?.matches(origin.turn) { return Err(invalid().into()); } }
            if let Some(binding) = self.binding { if control.ledger_identity() != binding.ledger || control.retirement_recipient_identity() != binding.recipient { return Err(invalid().into()); } }
            if !self.frame.has_pending_recovery() {
                return Ok(if self.verdict.as_ref().is_some_and(ZoneVerdict::advance_pending) { OuterFrameRecovery::DecoderPending } else { OuterFrameRecovery::Idle });
            }
            if control.work_quote_pending() { control.recover_work_quote()?; return Ok(OuterFrameRecovery::Pending); }
            match self.frame.phase() {
                NativeReceivingEffectPhase::Empty => { control.cancel_fresh_receiving(&mut self.frame)?; Ok(OuterFrameRecovery::Pending) },
                NativeReceivingEffectPhase::GrantStarted => { control.recover_receiving_grant(&mut self.frame)?; Ok(OuterFrameRecovery::Pending) },
                NativeReceivingEffectPhase::Granted => { control.cancel_unstarted_receiving(&mut self.frame)?; Ok(OuterFrameRecovery::Pending) },
                NativeReceivingEffectPhase::EffectStarted => {
                    if self.frame.allocation_progress().is_some_and(|allocation| matches!(allocation.phase(), NativeDecodeAllocationPhase::QuoteStarted | NativeDecodeAllocationPhase::QuoteRefused | NativeDecodeAllocationPhase::SettlementStarted)) {
                        control.recover_receiving_allocation_callback(&mut self.frame)?;
                        return Ok(OuterFrameRecovery::Pending);
                    }
                    if self.frame.child_work().is_none() {
                        return Ok(match control.cancel_unstarted_recovery(&mut self.frame)? {
                            Some(_) => OuterFrameRecovery::Pending,
                            None => OuterFrameRecovery::Unsupported,
                        });
                    }
                    let turn = control.finish_receiving(&mut self.frame); reported = Some(turn.work); turn.result.map(OuterFrameRecovery::Settled)
                },
                NativeReceivingEffectPhase::EffectFinished | NativeReceivingEffectPhase::Settled => { let turn = control.finish_receiving(&mut self.frame); reported = Some(turn.work); turn.result.map(OuterFrameRecovery::Settled) },
                NativeReceivingEffectPhase::ReceiptStarted => { control.recover_receiving_receipt(&mut self.frame)?; Ok(OuterFrameRecovery::Pending) },
            }
        })();
        RetainedWorkOutcome { result, work: reported.unwrap_or_else(|| control.actual_work().saturating_sub(before)) }
    }
    /// 📐️ Quotes the paid transition into decoder recovery.
    pub fn decoder_begin_demand() -> RetirementDemand { fixed(3 * size_of::<bool>()) }
    /// 🎯️ Whether a pending decoder must be moved into cleanup.
    pub fn needs_begin_decoder_recovery(&self) -> bool { self.closing && self.active.is_none() && !self.frame.has_pending_recovery() && !self.child_closing && self.verdict.as_ref().is_some_and(ZoneVerdict::advance_pending) }
    /// 🛑️ Enters decoder cleanup without beginning a new parser action.
    pub fn begin_decoder_recovery(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::decoder_begin_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        let binding = self.binding.ok_or_else(invalid)?;
        if !self.needs_begin_decoder_recovery() || effect.work_source_turn() != Some(binding.origin.turn) { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        self.verdict.as_mut().ok_or_else(invalid)?.begin_close()?; self.child_closing = true; Ok(Some(progress(demand.copy_bytes)))
    }
    /// 🔎️ Reports exact local, receiver-owner or unsupported nested decoder custody.
    pub fn decoder_recovery(&self) -> DecoderRecovery { self.verdict.as_ref().map_or(DecoderRecovery::None, ZoneVerdict::decoder_recovery) }
    /// 🛟️ Recovers one existing decoder-local or receiver-owner action.
    pub fn recover_decoder(&mut self, control: &mut NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        match self.verdict.as_mut() { Some(verdict) => verdict.recover_decoder(control), None => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }) }
    }
    /// 🔎️ Observes the retained JSON local handback frontier.
    pub fn local_recovery_state(&self) -> Option<semio_framework_pack_json_native_input::JsonLocalRecoveryState> { self.verdict.as_ref().map(ZoneVerdict::local_recovery_state) }
    /// 🎯️ Whether a completed live local action is ready for paid handback.
    pub fn needs_live_local_admission(&self) -> bool { !self.closing && self.local_recovery_state() == Some(semio_framework_pack_json_native_input::JsonLocalRecoveryState::Admit) }
    /// 🎯️ Whether the original local outcome is ready for its paid admission.
    pub fn needs_local_recovery_admission(&self) -> bool { self.closing && self.child_closing && self.local_recovery_state() == Some(semio_framework_pack_json_native_input::JsonLocalRecoveryState::Admit) }
    /// 📐️ Quotes the original local outcome admission.
    pub fn local_recovery_admission_demand() -> RetirementDemand { ZoneVerdict::local_recovery_admission_demand() }
    /// 🧾️ Drives the actual decoder admission using its caller-owned retained Post frame.
    pub fn drive_local_recovery_admission(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_recovery_admission(control, frame, authority)
    }
    /// 🧾️ Verifies the accepted original local admission Post.
    pub fn local_admission_accepted(&self, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>) -> bool { self.verdict.as_ref().is_some_and(|verdict| verdict.local_admission_accepted(proof)) }
    /// 🧾️ Verifies the accepted original local take Post.
    pub fn local_take_accepted(&self, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>) -> bool { self.verdict.as_ref().is_some_and(|verdict| verdict.local_take_accepted(proof)) }
    /// 🧾️ Verifies the accepted original local transfer Post.
    pub fn local_transfer_accepted(&self, proof: &semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>) -> bool { self.verdict.as_ref().is_some_and(|verdict| verdict.local_transfer_accepted(proof)) }
    /// 📐️ Quotes transfer of the exact admitted local outcome.
    pub fn local_recovery_transfer_demand(&self) -> Result<RetirementDemand, ValueError> { self.verdict.as_ref().ok_or_else(invalid)?.local_recovery_transfer_demand() }
    /// 📐️ Quotes the original local outcome take.
    pub fn local_recovery_take_demand() -> Result<RetirementDemand, ValueError> { ZoneVerdict::local_recovery_take_demand() }
    /// 🎟️ Admits a completed live local action under the original decoder.
    pub fn drive_local_admission_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        self.same(source, generation, revision, control)?;if self.closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_admission_live(source, generation, revision, control, frame, authority)
    }
    /// 📥️ Transfers a completed live action under its accepted admission Post.
    pub fn drive_local_transfer_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        self.same(source, generation, revision, control)?;if self.closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_transfer_live(source, generation, revision, control, preceding, frame, authority)
    }
    /// 🧾️ Observes the actual started local action under the original decoder.
    pub fn local_started_witness(&self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>) -> Result<Option<semio_framework_value::native_decoding::NativeReceivingPendingWitness>, ValueError> {
        self.same(source, generation, revision, control)?;
        self.verdict.as_ref().ok_or_else(invalid)?.local_started_witness(source, generation, revision, control)
    }
    /// 📐️ Quotes taking the complete source-bound local outcome.
    pub fn local_owned_take_demand() -> Result<RetirementDemand, ValueError> { ZoneVerdict::local_owned_take_demand() }
    /// 📦️ Drives the original live owned take without draining its typed outcome.
    pub fn drive_local_owned_take_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        output: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        self.same(source, generation, revision, control)?;
        if self.closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_take_live(source, generation, revision, control, preceding, frame, authority, output)
    }
    /// 📦️ Drives the owned take during original decoder retirement.
    pub fn drive_local_owned_take_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        output: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_take_retirement(control, preceding, frame, authority, output)
    }
    /// 📐️ Quotes reset of the exact owned handback and its successor link.
    pub fn local_owned_reset_demand() -> Result<RetirementDemand, ValueError> { ZoneVerdict::local_owned_reset_demand() }
    /// 🪢️ Resets a live owned handback under its accepted consumer Post.
    pub fn drive_local_owned_reset_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        self.same(source, generation, revision, control)?;if self.closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_reset_live(source, generation, revision, control, take, consumer, frame, authority, owner, consumer_ack, reset_ack)
    }
    /// 🪢️ Resets a cancelled owned handback under its accepted consumer Post.
    pub fn drive_local_owned_reset_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_reset_retirement(control, take, consumer, frame, authority, owner, consumer_ack, reset_ack)
    }
    /// 🎯️ Reports an original fresh local request that can be cancelled without starting it.
    pub fn needs_cancel_fresh_request(&self) -> bool { self.closing && self.child_closing && self.verdict.as_ref().is_some_and(ZoneVerdict::needs_cancel_fresh_request) }
    /// 📐️ Quotes cancellation of the exact accepted fresh arm.
    pub fn cancel_fresh_request_demand() -> Result<RetirementDemand, ValueError> { ZoneVerdict::cancel_fresh_request_demand() }
    /// 🛑️ Cancels the unstarted request and retains its exact successor Post.
    pub fn drive_cancel_fresh_request(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        arm: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_cancel_fresh_request(control, arm, frame, authority, ack)
    }
    /// 📐️ Quotes reset of an owned result and both original links.
    pub fn local_owned_reset_armed_demand() -> Result<RetirementDemand, ValueError> { ZoneVerdict::local_owned_reset_armed_demand() }
    /// 🪢️ Resets a live owned handback under its exact arm and consumer Posts.
    pub fn drive_local_owned_reset_armed_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        arm: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
        arm_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        self.same(source, generation, revision, control)?;if self.closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_reset_armed_live(source, generation, revision, control, take, consumer, arm, frame, authority, owner, consumer_ack, reset_ack, arm_ack)
    }
    /// 🪢️ Resets a cancelled owned handback under its exact arm and consumer Posts.
    pub fn drive_local_owned_reset_armed_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        consumer: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        arm: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,
        consumer_ack: &semio_framework_value_native_owned::owned::NativeReceivingResetAck,
        reset_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
        arm_ack: &mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_reset_armed_retirement(control, take, consumer, arm, frame, authority, owner, consumer_ack, reset_ack, arm_ack)
    }
    /// 📐️ Quotes transferring the owned local outcome and its successor link.
    pub fn local_owned_consumer_demand() -> Result<RetirementDemand, ValueError> { ZoneVerdict::local_owned_consumer_demand() }
    /// 📤️ Transfers a live owned outcome under its accepted original take.
    pub fn drive_local_owned_consumer_live(
        &mut self, source: &SnapshotSource, generation: u64, revision: [u8; 32], control: &mut NativeDecodeControl<'_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut zones_none::ZoneLocalHandoff, output: &mut Option<zones_none::ZoneLocalOutcome>, ack: &mut Option<zones_none::ZoneResetLink>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        self.same(source, generation, revision, control)?;if self.closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_consumer_live(source, generation, revision, control, take, frame, authority, owner, output, ack)
    }
    /// 📤️ Transfers an owned outcome during original decoder retirement.
    pub fn drive_local_owned_consumer_retirement(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        owner: &mut zones_none::ZoneLocalHandoff, output: &mut Option<zones_none::ZoneLocalOutcome>, ack: &mut Option<zones_none::ZoneResetLink>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_owned_consumer_retirement(control, take, frame, authority, owner, output, ack)
    }
    /// 🧾️ Resets under the original take Post and retains the linked reset acknowledgement.
    pub fn drive_local_reset(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
        link: &mut Option<zones_none::ZoneResetLink>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_reset(control, preceding, frame, authority, link)
    }
    /// 🧾️ Advances one original local handback Post through caller-owned frames.
    pub fn drive_local_recovery_post(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>, stage: zones_none::ZoneLocalPostStage,
        preceding: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        frame: &mut semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
        authority: &mut semio_framework_value_native_owned::owned::NativeLocalAuthority<semio_framework_value::OriginalRetirementFailure>,
    ) -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.drive_local_recovery_post(control, stage, preceding, frame, authority)
    }
    /// 📐️ Quotes the private local outcome retirement frontier.
    pub fn local_outcome_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.verdict.as_ref().ok_or_else(invalid)?.local_outcome_close_demand(body) }
    /// 🎯️ Whether the private local outcome remains to be retired.
    pub fn needs_local_outcome_retirement(&self) -> bool { self.local_recovery_state() == Some(semio_framework_pack_json_native_input::JsonLocalRecoveryState::Retire) }
    /// 🎯️ Whether private outcome retirement has reached reset.
    pub fn needs_local_outcome_reset(&self) -> bool { self.local_recovery_state() == Some(semio_framework_pack_json_native_input::JsonLocalRecoveryState::Reset) }
    /// 👶️ Whether the local outcome requires its original Birth loan.
    pub fn local_outcome_requires_original_birth(&self) -> bool { self.verdict.as_ref().is_some_and(ZoneVerdict::local_outcome_requires_original_birth) }
    /// 👶️ Settles the private outcome Birth under the accepted original take Post.
    pub fn local_outcome_original_birth(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>, grant: RetainedCloneGrant,
    ) -> Result<OriginalRetirementPoll, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.local_outcome_original_birth(control, take, grant)
    }
    /// ♻️ Retires the private local outcome under its accepted original take Post.
    pub fn retire_local_recovery_outcome(
        &mut self, control: &mut NativeRetirementDecodeControl<'_, '_>,
        take: &semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>, body: usize,
    ) -> Result<Option<(OriginalRetirementPoll, u128)>, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || !self.child_closing { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.retire_local_recovery_outcome(control, take, body)
    }
    /// 📐️ Quotes release of settled decoder recovery metadata.
    pub fn decoder_recovery_release_demand() -> RetirementDemand { ZoneVerdict::decoder_recovery_release_demand() }
    /// 🧾️ Releases settled decoder recovery metadata under the original effect.
    pub fn finish_decoder_recovery(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.closing || !self.child_closing || self.active.is_some() || self.frame.has_pending_recovery() { return Err(invalid()); }
        self.verdict.as_mut().ok_or_else(invalid)?.finish_decoder_recovery(effect)
    }
    /// 📐️ Quotes transfer of the exact paid owner to the Work.
    pub fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<PaidZoneResult>>()) }
    /// 🫴️ Moves the paid owner only while the original snapshot issuer is current.
    pub fn take(&mut self, source: &SnapshotSource, output: &mut Option<PaidZoneResult>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::take_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        let binding = self.binding.ok_or_else(invalid)?;
        if effect.work_source_turn() != Some(binding.origin.turn) || self.closing || self.phase != Phase::Ready || self.active.is_some() || output.is_some() || self.paid.is_none() || source.try_borrow()?.reference_identity() != binding.origin.source || !current(source, binding.origin.generation, binding.origin.revision) { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        *output = self.paid.take(); Ok(Some(progress(demand.copy_bytes)))
    }
    /// 📐️ Quotes entering the original receiver close after its result was handed off.
    pub fn paid_close_demand() -> RetirementDemand { fixed(size_of::<bool>()) }
    /// 🔎️ Reports whether original receiver closure has started.
    pub fn is_closing(&self) -> bool { self.closing }
    /// 🛑️ Starts normal-result closure under the original Source Work.
    pub fn begin_paid_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = Self::paid_close_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(None); }
        let binding = self.binding.ok_or_else(invalid)?;
        if self.closing || self.phase != Phase::Ready || self.paid.is_some() || self.requires_recovery() || effect.work_source_turn() != Some(binding.origin.turn) { return Err(invalid()); }
        if !effect.performed(1)? { return Ok(None); }
        self.closing = true; Ok(Some(progress(demand.copy_bytes)))
    }
    /// 🛑️ Requests closure; in-flight receiving must first be recovered with step.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📐️ Quotes one close action after pending original receiving has settled.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing || self.active.is_some() || self.frame.has_pending_recovery() || self.verdict.as_ref().is_some_and(ZoneVerdict::advance_pending) { return Err(invalid()); }
        if let Some(verdict) = self.verdict.as_ref() {
            if !self.child_closing { return Ok(fixed(3 * size_of::<bool>())); }
            if verdict.terminal_is_empty() { return Ok(fixed(size_of::<Option<ZoneVerdict>>())); }
            return verdict.close_demands(body);
        }
        if !self.retirement.is_empty() { return self.retirement.next_owner_demands::<ZoneResult>(false, &None, body); }
        if self.result.is_some() { return self.retirement.next_owner_demands::<ZoneResult>(true, &None, body); }
        if self.paid.is_some() { return self.retirement.next_owner_demands::<PaidZoneResult>(true, &None, body); }
        Ok(if self.closed { Default::default() } else if self.binding.is_some() { fixed(size_of::<Option<Binding>>()) } else { fixed(size_of::<bool>()) })
    }
    /// 🧮️ Quotes the work of the next retained close frontier.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        self.close_demands(body)?;
        if let Some(verdict) = self.verdict.as_ref() {
            if !self.child_closing || verdict.terminal_is_empty() { return Ok(1); }
            return verdict.close_work_demand(body);
        }
        if !self.retirement.is_empty() { return self.retirement.next_owner_work::<ZoneResult>(false, &None, body); }
        if self.result.is_some() { return self.retirement.next_owner_work::<ZoneResult>(true, &None, body); }
        if self.paid.is_some() { return self.retirement.next_owner_work::<PaidZoneResult>(true, &None, body); }
        Ok(u64::from(!self.closed))
    }
    /// ♻️ Closes one retained original owner without publishing a result.
    pub fn close_step(&mut self, control: &mut dyn OriginalRetirementControl, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        use RetirementPollExit as Exit;
        let body = effect.grant().maximum_copy_bytes;
        let result = (|| -> Result<RetainedCloneStep, Exit> {
            if let Some(binding) = self.binding { if control.ledger_identity() != binding.ledger || control.retirement_recipient_identity() != binding.recipient || effect.work_source_turn() != Some(binding.origin.turn) { return Err(invalid().into()); } }
            let demand = self.close_demands(body)?;
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if self.closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if let Some(verdict) = self.verdict.as_mut() {
                if !self.child_closing { Exit::pay(effect, 1)?; verdict.begin_close()?; self.child_closing = true; return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes))); }
                if verdict.terminal_is_empty() { Exit::pay(effect, 1)?; self.verdict.take(); return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes))); }
                return Exit::resume(verdict.close_step(control, effect));
            }
            if !self.retirement.is_empty() { return Exit::resume(self.retirement.step_controlled(body, effect, control)); }
            if self.result.is_some() { let turn = self.retirement.begin_granted(&mut self.result, effect); return Ok(turn.result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))); }
            if self.paid.is_some() { let turn = self.retirement.begin_granted(&mut self.paid, effect); return Ok(turn.result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))); }
            if self.binding.is_some() { Exit::pay(effect, 1)?; self.binding = None; return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes))); }
            Exit::pay(effect, 1)?; self.closed = true; Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
        })();
        Exit::settle(effect, result)
    }
    /// 🏁️ Confirms every original frame and owner is empty.
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.binding.is_none() && self.active.is_none() && !self.frame.has_pending_recovery() && self.verdict.is_none() && self.result.is_none() && self.paid.is_none() && self.retirement.is_empty() }
}
impl Drop for ZoneReceiver {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "DIN receiver requires controlled closure");
        unsafe { ManuallyDrop::drop(&mut self.verdict); ManuallyDrop::drop(&mut self.result); ManuallyDrop::drop(&mut self.paid); }
    }
}
