//! 🧭️ Source-bound native reception of one validated published Curve result.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, OriginalTurnPrimary, StepContext, receive_original_receiving_work, receive_original_retained_work, run_nested_native_receiving};
use semio_framework_value::{DslValue, OriginalRetirementCloseLoan, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::native_decoding::{NativeReceivingFailure, owned::tree::NativeReceiveSlot};
use semio_framework_value::retained_clone::{OriginalEffectAction, OriginalEffectAuthority, OriginalEffectCallbackMode, OriginalEffectReply, OriginalEffectReplyComplete, OriginalProjectionProducer, OriginalSourceMode, OriginalSourceOwner, retained_clone_grant_admits};
use semio_plugin::JsonMemberProjection;
use crate::inferences::linear::Nest2dLinearResult;

static NEXT_RECEIVER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
type Source = OriginalSourceOwner<DslValue, JsonMemberProjection>;
type ProjectionAuthority = OriginalEffectAuthority<OriginalProjectionProducer<DslValue, JsonMemberProjection>>;
type ProjectionAction = OriginalEffectAction<RetainedCloneStep, ValueError>;
type Slot = NativeReceiveSlot<DslValue, Nest2dLinearResult>;
fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn close_recovery(mode: Option<OriginalEffectCallbackMode>) -> Result<bool, ValueError> {
    match mode {
        Some(OriginalEffectCallbackMode::Recorded) => Err(invalid("Curve receiver close reply is already recorded")),
        Some(OriginalEffectCallbackMode::Recover) => Ok(true),
        _ => Ok(false),
    }
}

/// 🧳️ Retains the exact parsed owner and native receiver until both return on their original Source.
pub struct CurveLinearReceiver {
    source: Source,
    identity: u64,
    source_turn: semio_framework_value::native_decoding::OriginalSourceTurnIdentity,
    binding: OriginalSourceBinding,
    action: Option<ProjectionAction>,
    reply: Option<Result<RetainedCloneStep, ValueError>>,
    receiver: Slot,
    closing: bool,
}
impl CurveLinearReceiver {
    /// 📏️ Quotes the inline source and native receiver shell before construction.
    pub fn constructor_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    /// ⏱️ Quotes bounded initialization work for the complete inline owner.
    pub fn constructor_work() -> Result<u64, ValueError> { u64::try_from(std::mem::size_of::<Self>()).ok().and_then(|n| n.checked_add(1)).ok_or_else(|| invalid("Curve receiver birth work overflow")) }
    /// 🎟️ Constructs the source-bound owner only after its full shell and work are funded.
    pub fn admit(binding: OriginalSourceBinding, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::constructor_demand(); let work = Self::constructor_work()?;
            let source_turn = effect.work_source_turn().ok_or_else(|| invalid("Curve receiver birth requires original Source"))?;
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            if !effect.performed(work)? { return Err(invalid("Curve receiver birth exceeded work")); }
            let identity = NEXT_RECEIVER.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |id| id.checked_add(1)).map_err(|_| invalid("Curve receiver identity exhausted"))?;
            let owner = Self { source: Source::vacant(), identity, source_turn, binding, action: None, reply: None, receiver: Slot::default(), closing: false };
            Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
    /// 🪪️ Checks the original command Source before a close driver enters native retirement.
    pub fn matches_source(&self, cx: &StepContext<'_>, binding: OriginalSourceBinding) -> bool { self.bound(cx, binding) }
    /// 🪪️ Returns this receiver’s non-reusable native ownership identity.
    pub fn identity(&self) -> u64 { self.identity }
    pub(crate) fn source_turn(&self) -> semio_framework_value::native_decoding::OriginalSourceTurnIdentity { self.source_turn }
    fn bound(&self, cx: &StepContext<'_>, binding: OriginalSourceBinding) -> bool { self.binding == binding && binding.matches(cx) }
    /// 📏️ Quotes the move of the already scanned and validated projection owner.
    pub fn capture_demand() -> RetirementDemand { Source::capture_demand() }
    /// 📥️ Captures the exact original on the caller's funded Source turn.
    pub fn capture(&mut self, cx: &mut StepContext<'_>, binding: OriginalSourceBinding, input: &mut Option<JsonMemberProjection>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.bound(cx, binding) { return Err(invalid("Curve source capture changed its original turn").into()); }
        let issued = cx.retained_grant();
        if cx.should_yield() || !retained_clone_grant_admits(issued, Self::capture_demand()) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(issued, |_, effect| {
            let mut answer = None; let reply = OriginalEffectReply::borrow(&mut answer)?;
            drop(self.source.capture_into(input, effect, reply)?);
            answer.ok_or_else(|| invalid("Curve source capture reply absent"))?
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(input.is_none())
    }
    fn drive_projection(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let frame = self.source.projection_frame(effect)?; let mut context = frame.context()?; let authority = frame.authority()?;
        if !authority.drive(&mut context, effect, &mut self.action)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let Some(paid) = authority.transfer_reply_into(&context, &mut self.action, &mut self.reply, effect).result? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        if !effect.performed(1)? { return Err(invalid("Curve projection reply release exceeded work")); }
        let copy = paid.copied_bytes + ProjectionAuthority::reply_release_demand()?.copy_bytes;
        match self.reply.take().ok_or_else(|| invalid("Curve projection reply absent"))? {
            Ok(step) => { let mut p = step.progress(); p.copied_bytes += copy; Ok(RetainedCloneStep::Progress(p)) }
            Err(error) => { let mut p = error.retained_progress(); p.copied_bytes += copy; Err(error.with_retained_progress(p)) }
        }
    }
    /// 🌱️ Advances one original source admission frontier without copying the parsed tree.
    pub fn prepare(&mut self, cx: &mut StepContext<'_>, binding: OriginalSourceBinding, body: usize) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.bound(cx, binding) { return Err(invalid("Curve source admission changed its original turn").into()); }
        let mode = OriginalSourceMode::Original;
        let Some(mut demand) = self.source.demand(mode, body)? else { return Ok(true); };
        let drive = self.source.projection_drive_required_for(mode)?;
        let mut work = self.source.work_demand(mode, body)?;
        if drive { let extra = ProjectionAuthority::reply_handoff_demand()?; demand.copy_bytes = demand.copy_bytes.checked_add(extra.copy_bytes).ok_or_else(|| invalid("Curve projection quote overflow"))?; demand.depth = demand.depth.max(extra.depth); work = work.checked_add(2).ok_or_else(|| invalid("Curve projection work overflow"))?; }
        let issued = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(issued, demand) { return Ok(false); }
        let Some((result, spent)) = cx.with_original_source_effect(issued, |_, effect| {
            if effect.remaining_work_units().map_err(OriginalTurnPrimary::Value)? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if drive { return self.drive_projection(effect).map_err(OriginalTurnPrimary::Value); }
            let mut answer = None; let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
            drop(self.source.prepare_into(mode, body, effect, reply).map_err(OriginalTurnPrimary::Value)?);
            answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("Curve source admission reply absent")))?.map_err(OriginalTurnPrimary::Retirement)
        })? else { return Ok(false); };
        receive_original_receiving_work(cx, RetainedWorkOutcome { result, work: spent })?;
        Ok(false)
    }
    /// 🛬️ Advances one typed native decoding turn against the same source.
    pub fn advance(&mut self, cx: &mut StepContext<'_>, binding: OriginalSourceBinding, body: usize) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.bound(cx, binding) { return Err(invalid("Curve receiver changed its original turn").into()); }
        if self.receiver.ready() { return Ok(true); }
        let source = self.source.original()?;
        let work = self.receiver.advance_work_demand(source, body)?;
        let demand = self.receiver.demands(source, body, work)?;
        let available = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(available, demand) { return Ok(false); }
        let (issued, _) = cx.native_receiving_exact_quote(demand, work);
        let receiver = &mut self.receiver;
        run_nested_native_receiving(cx, issued, work, |control, offered| {
            let witness = match control.source_witness() { Ok(witness) => witness, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(NativeReceivingFailure::from(error)), work: 0 }) };
            receiver.advance(source, control, witness, body, work, offered)
        })?;
        Ok(self.receiver.ready())
    }
    /// 🎁️ Transfers the finished native result under the same retained Source effect.
    pub fn take(&mut self, cx: &mut StepContext<'_>, binding: OriginalSourceBinding, output: &mut Option<Nest2dLinearResult>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.bound(cx, binding) || output.is_some() { return Err(invalid("Curve result handoff changed its original turn").into()); }
        let demand = self.receiver.take_demand()?; let work = self.receiver.take_work_demand()?; let issued = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(issued, demand) { return Ok(false); }
        let Some((turn, spent)) = cx.with_original_source_effect(issued, |_, effect| { self.source.authenticate_turn(effect)?; Ok::<_, ValueError>(self.receiver.take(output, effect)) })? else { return Ok(false); };
        let turn = match turn? { RetainedWorkPoll::Complete(turn) => turn, RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work } };
        debug_assert!(turn.work <= spent);
        receive_original_receiving_work(cx, RetainedWorkOutcome { result: turn.result.map_err(NativeReceivingFailure::from), work: spent })?; Ok(output.is_some())
    }
    /// 🛑️ Starts cancellation; unresolved native actions must be recovered before receiver close.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🚑️ Whether native receiving must recover its exact pending action before close.
    pub fn recovery_pending(&self) -> bool { self.receiver.advance_pending() }
    /// 🚑️ Recovers that action against its original source and retirement decoder.
    pub fn recover(&mut self, control: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        if !self.closing || !self.receiver.advance_pending() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("Curve receiver has no pending recovery").into()), work: 0 }); }
        match self.source.original() { Ok(source) => self.receiver.recover_pending_advance(source, control), Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) }
    }
    /// 📏️ Quotes receiver teardown after pending action recovery.
    pub fn receiver_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.receiver.close_demands(body) }
    /// ⏱️ Quotes receiver teardown work.
    pub fn receiver_close_work(&self, body: usize) -> Result<u64, ValueError> { self.receiver.close_work_demand(body) }
    /// 🌱️ Reports whether teardown first needs original retirement birth.
    pub fn receiver_requires_birth(&self) -> bool { self.closing && self.receiver.requires_original_birth() }
    /// 🪙️ Reports whether teardown needs the original retirement loan.
    pub fn receiver_requires_control(&self) -> bool { self.closing && self.receiver.requires_original_control() }
    /// 🌱️ Drives the receiver's required original retirement birth.
    pub fn receiver_birth(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, issued: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.closing || self.receiver.advance_pending() || !self.receiver.requires_original_birth() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("Curve receiver has no original birth selected").into()), work: 0 }); }
        self.receiver.close_original_birth_step(loan, issued)
    }
    /// ♻️ Drives one receiver close action on its exact original effect.
    pub fn receiver_close<'r>(&mut self, loan: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if !self.closing || self.receiver.advance_pending() { return Err(invalid("Curve receiver close requires pending recovery")); }
        if !self.source.terminal_is_empty() { self.source.authenticate_turn(effect)?; }
        let recover = close_recovery(effect.invocation().map(|invocation| invocation.mode()))?;
        match (self.receiver.is_closing(), loan, recover) {
            (false, _, false) => self.receiver.begin_close_into(effect, reply),
            (false, _, true) => self.receiver.recover_begin_close_into(effect, reply),
            (true, Some(loan), false) => self.receiver.close_original_into(loan, body, effect, reply),
            (true, Some(loan), true) => self.receiver.recover_close_original_into(loan, body, effect, reply),
            (true, None, false) => self.receiver.close_into(body, effect, reply),
            (true, None, true) => self.receiver.recover_close_into(body, effect, reply),
        }
    }
    /// ✅️ Whether the receiver has retired all native and output custody.
    pub fn receiver_closed(&self) -> bool { self.receiver.terminal_is_empty() }
}

/// 🧭️ The next source-return action and its required native authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveSourceReturn {
    Pending,
    OriginalBirth { demand: RetirementDemand, work: u64 },
    NativeEffect { demand: RetirementDemand, work: u64 },
    Returned,
}
impl CurveLinearReceiver {
    /// 📐️ Quotes the next selected source handback before entering its original turn.
    pub fn source_return_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let mode = OriginalSourceMode::Unique;
        let drive = self.source.projection_drive_required_for(mode)?;
        let failure = self.source.failure().is_some();
        let mut demand = if failure { Some(self.source.failure_demand()) } else { self.source.demand(mode, body)? };
        let work = if drive {
            let extra = ProjectionAuthority::reply_handoff_demand()?;
            let quote = demand.as_mut().ok_or_else(|| invalid("Curve source return lost its quote"))?;
            quote.copy_bytes = quote.copy_bytes.checked_add(extra.copy_bytes).ok_or_else(|| invalid("Curve return copy quote overflow"))?;
            quote.depth = quote.depth.max(extra.depth);
            self.source.work_demand(mode, body)?.checked_add(2).ok_or_else(|| invalid("Curve return work quote overflow"))?
        } else if failure || demand.is_none() { 1 } else { self.source.work_demand(mode, body)? };
        Ok((demand.unwrap_or_else(|| self.source.return_demand()), work))
    }
    /// 📤️ Returns the exact parsed owner only after the native receiver is fully closed.
    pub fn return_source(&mut self, cx: &mut StepContext<'_>, binding: OriginalSourceBinding, body: usize, output: &mut Option<JsonMemberProjection>) -> Result<CurveSourceReturn, OriginalTurnFailure> {
        if !self.closing || !self.bound(cx, binding) || !self.receiver.terminal_is_empty() { return Err(invalid("Curve source return retains a reader or changed its turn").into()); }
        if self.source.terminal_is_empty() { return Ok(CurveSourceReturn::Returned); }
        if output.is_some() { return Err(invalid("Curve source return output is occupied").into()); }
        let mode = OriginalSourceMode::Unique;
        let drive = self.source.projection_drive_required_for(mode)?;
        let failure = self.source.failure().is_some();
        let demand = if failure { Some(self.source.failure_demand()) } else { self.source.demand(mode, body)? };
        let (frontier, work) = self.source_return_quote(body)?;
        if demand.is_some() {
            if self.source.requires_original_birth() { return Ok(CurveSourceReturn::OriginalBirth { demand: frontier, work }); }
            if self.source.requires_original_control() { return Ok(CurveSourceReturn::NativeEffect { demand: frontier, work }); }
        }
        let issued = cx.retained_grant();
        if cx.retirement_should_yield() { return Ok(CurveSourceReturn::Pending); }
        if !retained_clone_grant_admits(issued, frontier) {
            if !retained_clone_grant_admits(cx.original_source_total_grant(), frontier) { return Err(ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, format!("Curve source return exceeds remaining Source grant: demand {frontier:?}; Source grant {:?}; issued {:?}", cx.original_source_total_grant(), issued)).into()); }
            return Ok(CurveSourceReturn::Pending);
        }
        if cx.fuel_remaining() < work { return Ok(CurveSourceReturn::Pending); }
        let Some((result, spent)) = cx.with_original_source_effect(issued, |_, effect| {
            if effect.remaining_work_units().map_err(OriginalTurnPrimary::Value)? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if drive { return self.drive_projection(effect).map_err(OriginalTurnPrimary::Value); }
            if failure {
                let mut stored = None; let mut answer = None;
                let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
                drop(self.source.take_failure_into(&mut stored, effect, reply).map_err(OriginalTurnPrimary::Value)?);
                let step = answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("Curve source failure reply absent")))?.map_err(OriginalTurnPrimary::Value)?;
                if let Some(error) = stored { return Err(OriginalTurnPrimary::Value(error.with_retained_progress(step.progress()))); }
                return Ok(step);
            }
            if demand.is_none() {
                let mut answer = None; let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
                drop(self.source.return_into(output, effect, reply).map_err(OriginalTurnPrimary::Value)?);
                answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("Curve source return reply absent")))?.map_err(OriginalTurnPrimary::Value)
            } else {
                let mut answer = None; let reply = OriginalEffectReply::borrow(&mut answer).map_err(OriginalTurnPrimary::Value)?;
                drop(self.source.prepare_into(mode, body, effect, reply).map_err(OriginalTurnPrimary::Value)?);
                answer.ok_or_else(|| OriginalTurnPrimary::Value(invalid("Curve source return needs its original recovery")))?.map_err(OriginalTurnPrimary::Retirement)
            }
        })? else { return Ok(CurveSourceReturn::Pending); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work: spent })?;
        Ok(if self.source.terminal_is_empty() { CurveSourceReturn::Returned } else { CurveSourceReturn::Pending })
    }
    /// 🌱️ Births original retirement state for the selected source handback.
    pub fn source_birth(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, issued: RetainedCloneGrant) -> Result<OriginalRetirementPoll, ValueError> {
        if !self.closing || !self.receiver.terminal_is_empty() || !self.source.requires_original_birth() { return Err(invalid("Curve source has no original birth selected")); }
        Ok(self.source.original_birth_step(loan, issued))
    }
    /// 🪙️ Advances the selected original source handback, including recovery.
    pub fn source_close<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if !self.closing || !self.receiver.terminal_is_empty() || !self.source.requires_original_control() { return Err(invalid("Curve source has no original close selected")); }
        match effect.invocation().ok_or_else(|| invalid("Curve source close has no original invocation"))?.mode() {
            OriginalEffectCallbackMode::Receive => self.source.prepare_original_into(OriginalSourceMode::Unique, body, loan, effect, reply),
            OriginalEffectCallbackMode::Recover => self.source.recover_prepare_original_into(OriginalSourceMode::Unique, body, loan, effect, reply),
            OriginalEffectCallbackMode::Recorded => Err(invalid("Curve source close reply is already recorded")),
        }
    }
    /// ✅️ Whether native receiver and original Source are both empty.
    pub fn terminal_is_empty(&self) -> bool { self.receiver.terminal_is_empty() && self.source.terminal_is_empty() && self.action.is_none() && self.reply.is_none() }
}
