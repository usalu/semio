//! 🪢️ Preserves the original Pack receiver's exact pending Source action.

use crate::schema::snapshot::SemioBrepSnapshot;
use semio_framework_dsl_record::receiving::owned::OwnedAdvanceSelection;
use semio_framework_job::{
    InteractiveJobCloseStep, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalNativeDecodeSource,
    OriginalSourceBinding, OriginalTurnFailure, OriginalTurnPrimary, StepContext,
    admit_original_construction_settled, close_original_effect_step,
};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value_native_owned::{
    native_decoding::{NativeReceivingFailure, OriginalReceivingPrimary},
    owned::NativeReceivingBatch,
};

fn record_outcome(turn: RetainedWorkOutcome<RetainedCloneStep, OriginalReceivingPrimary>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalReceivingPrimary> {
    RetainedWorkOutcome { result: turn.result.map(|step| step.progress()), work: turn.work }
}

fn binding_outcome(turn: RetainedWorkOutcome<RetainedCloneStep, OriginalReceivingPrimary>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
    RetainedWorkPoll::Complete(record_outcome(turn))
}
fn record_deadline_progress(failure: &mut OriginalReceivingPrimary, before_action: bool, interruption: Option<semio_framework_job::NativeReadinessInterruption>) -> Option<RetainedCloneProgress> {
    if !before_action || interruption != Some(semio_framework_job::NativeReadinessInterruption::Deadline)
        || !failure.primary.as_ref().is_some_and(|error| error.kind == semio_framework_value::ValueRefusalKind::Canceled)
    { return None; }
    let primary = failure.primary.take();
    let progress = std::mem::take(&mut failure.progress);
    if failure.is_empty() { Some(progress) } else { failure.primary = primary; failure.progress = progress; None }
}
use store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;

const BINDING_SCOPE_ITEMS: usize = 2048;
const BINDING_SCOPE_BYTES: usize = 384 * 1024;

#[derive(Clone, Copy)]
struct Pending {
    grant: RetainedCloneGrant,
    body: usize,
    work: u64,
    demand: RetirementDemand,
    action: OwnedAdvanceSelection,
    confirmed: bool,
}

/// 🫴️ Keeps one admitted native receiver and its original action until settlement or recovery.
pub struct OriginalBrepReceiving {
    receiver: OriginalSnapshotRecordReceiving<SemioBrepSnapshot>,
    binding: OriginalSourceBinding,
    pending: Option<Pending>,
    delivered: bool,
}

impl OriginalBrepReceiving {
    /// 🌱️ Admits the native receiver on the original Source while the caller owns the exact Pack.
    pub fn admit(
        source: &[u8],
        limits: pack::PackLimits,
        admission: &mut OriginalConstructionAdmission,
        output: &mut Option<Self>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(receiver) = output.as_ref() { receiver.authenticate(cx)?; receiver.validate_pack(source)?; }
        let binding = OriginalSourceBinding::borrow(cx);
        let copy_bytes = std::mem::size_of::<Self>();
        let demand = OriginalConstructionDemand {
            items: 1, copy_bytes, capacity_bytes: 0, release_bytes: 0, depth: 1,
        };
        admit_original_construction_settled(cx, admission, output, demand, 1, |scope, _| {
            let result = OriginalSnapshotRecordReceiving::admit_constructed(
                source, <SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(), limits, scope,
            ).and_then(|born| {
                let (receiver, mut progress) = born.ok_or_else(|| ValueError::literal(
                    semio_framework_value::ValueRefusalKind::WorkLimit, "BRep Pack receiver admission grant was denied",
                ))?;
                progress.copied_bytes = copy_bytes;
                Ok((Self { receiver, binding, pending: None, delivered: false }, progress))
            });
            RetainedWorkOutcome { result, work: 1 }
        })
    }

    fn authenticate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) {
            return Err(ValueError::invariant("BRep Pack receiver changed its original Source").into());
        }
        Ok(())
    }

    /// 🔗️ Rechecks the exact Pack backing before its typed receipt can be used.
    pub fn validate_pack(&self, source: &[u8]) -> Result<(), ValueError> {
        self.receiver.validate_source(source)
    }

    /// ✅️ Whether the typed snapshot is ready and no Source action is outstanding.
    pub fn is_ready(&self) -> bool { self.pending.is_none() && self.receiver.is_ready() }

    /// 📤️ Transfers the complete typed snapshot to a funded destination on the same Source.
    pub fn take(
        &mut self,
        output: &mut Option<SemioBrepSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.authenticate(cx)?;
        if self.delivered { return Err(ValueError::invariant("BRep Pack snapshot was already delivered").into()); }
        if output.is_some() || !self.is_ready() || cx.should_yield() || cx.is_cancelled() {
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let mut demand = self.receiver.take_demand()?;
        let delivered_bytes = std::mem::size_of::<bool>();
        demand.copy_bytes += delivered_bytes;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand)
            || !cx.charge_work_unit()
        {
            return Ok(false);
        }
        let mut progress = self.receiver.take_into(output, grant)?;
        if output.is_some() {
            self.delivered = true;
            progress.copied_bytes += delivered_bytes;
        }
        cx.consume_retained(progress)?;
        Ok(self.delivered)
    }

    /// 📏️ Quotes the next action needed before releasing the admitted Pack.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.pending {
            Some(pending) if pending.confirmed && matches!(pending.action, OwnedAdvanceSelection::Local { .. }) =>
                Ok(RetirementDemand { copy_bytes: std::mem::size_of_val(&self.pending), depth: 1, ..Default::default() }),
            Some(pending) => Ok(pending.demand),
            None => self.receiver.close_demands(body),
        }
    }

    /// ♻️ Returns a pending action and retires the receiver on the caller's original retirement turn.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.authenticate(cx)?;
        if self.pending.is_some() {
            let progress = self.recover_pending(cx)?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        cx.narrow_original_scope()?;
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| self.receiver.close_poll(body, effect))
    }

    /// 🧹️ Whether the receiver has returned all owned state and its caller may retire the Pack.
    pub fn terminal_is_empty(&self) -> bool {
        self.pending.is_none() && self.receiver.terminal_is_empty()
    }

    fn receive_record(
        &mut self,
        source: &[u8],
        native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
        body: usize,
        grant: RetainedCloneGrant,
        maximum_work: u64,
        boundary: &mut dyn FnMut(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<bool, ValueError>,
        witness: &semio_framework_job::NativeReadinessWitness,
    ) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalReceivingPrimary> {
        let start = native.actual_work();
        let (limit, _) = OriginalSnapshotRecordReceiving::<SemioBrepSnapshot>::record_batch_limits();
        let mut batch = NativeReceivingBatch::new(grant);
        for index in 0..limit {
            if !self.receiver.assembling_record() { break; }
            if index > 0 { match boundary(native) { Ok(true) => {}, Ok(false) => break, Err(error) => return record_outcome(batch.refuse(error)) } }
            let work = maximum_work.saturating_sub(u64::try_from(native.actual_work().saturating_sub(start)).unwrap_or(u64::MAX));
            let grant = batch.grant();
            let body = body.min(grant.maximum_copy_bytes);
            let demand = match self.receiver.demands(source, body) {
                Ok(demand) => demand,
                Err(error) => return record_outcome(batch.refuse(error)),
            };
            if work == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                break;
            }
            let mut turn = self.receiver.step_scoped_record(source, native, body, work);
            let mut yielded = false;
            if let Err(failure) = &mut turn.result {
                if let Some(progress) = record_deadline_progress(failure, self.receiver.record_checkpoint_refused_before_action(), witness.interruption()) {
                    turn.result = Ok(progress);
                    yielded = true;
                }
            }
            let result = turn.result.and_then(|progress| {
                if progress.fits(grant) { return Ok(RetainedCloneStep::Progress(progress)); }
                let mut error = OriginalReceivingPrimary::from(ValueError::invariant("record construction exceeds its remaining scope"));
                error.progress = progress;
                Err(error)
            });
            let turn = RetainedWorkOutcome { result, work: turn.work };
            batch = match batch.record(turn, true, false) {
                Ok(batch) => batch,
                Err(outcome) => return record_outcome(outcome),
            };
            if yielded { break; }
        }
        record_outcome(batch.finish())
    }

    fn receive_binding(
        &mut self,
        source: &[u8],
        native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
        first: Pending,
        offered: RetainedCloneGrant,
        boundary: &mut dyn FnMut(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<bool, ValueError>,
    ) -> (RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary>, Option<Pending>) {
        let (steps, _) = OriginalSnapshotRecordReceiving::<SemioBrepSnapshot>::record_batch_limits();
        let invocation = u128::from(semio_framework_value::ORIGINAL_INVOCATION_WORK);
        let limit = u128::from(first.work) + invocation;
        let mut batch = NativeReceivingBatch::new(offered);
        let mut work_used = 0u128;
        for index in 0..steps {
            let grant = batch.grant();
            let next = if index == 0 {
                Pending { grant, ..first }
            } else {
                if self.receiver.is_ready() { break; }
                let work = limit.saturating_sub(work_used).saturating_sub(invocation) as u64;
                let body = first.body.min(grant.maximum_copy_bytes);
                let demand = match self.receiver.demands(source, body) {
                    Ok(demand) => demand,
                    Err(error) => return (binding_outcome(batch.refuse(error)), None),
                };
                if work == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                    break;
                }
                let action = match self.receiver.select_advance(source, body, work) {
                    Ok(OwnedAdvanceSelection::Local { work: needed }) if needed <= work => OwnedAdvanceSelection::Local { work: needed },
                    Ok(OwnedAdvanceSelection::Nested { work: needed, items }) if needed <= work && items <= grant.maximum_items => OwnedAdvanceSelection::Nested { work: needed, items },
                    Ok(_) => break,
                    Err(error) => return (binding_outcome(batch.refuse(error)), None),
                };
                match boundary(native) { Ok(true) => {}, Ok(false) => break, Err(error) => return (binding_outcome(batch.refuse(error)), None) }
                Pending { grant, body, work, demand, action, confirmed: false }
            };
            let start = native.actual_work();
            let (poll, held) = match next.action {
                OwnedAdvanceSelection::Local { .. } => {
                    let (poll, held) = self.receiver.step_scoped_local_batch_until(source, native, next.body, next.grant, next.work, boundary);
                    let held = held.map(|(grant, body, work, demand)| Pending {
                        grant, body, work, demand, action: OwnedAdvanceSelection::Local { work }, confirmed: false,
                    });
                    (poll, held)
                }
                OwnedAdvanceSelection::Nested { work, .. } => {
                    (self.receiver.step_nested(source, native, next.body, work, next.grant), None)
                }
            };
            let observed = native.actual_work().saturating_sub(start);
            let mut turn = match poll {
                RetainedWorkPoll::Complete(turn) => turn,
                RetainedWorkPoll::Pending { work } => {
                    let next = match next.action {
                        OwnedAdvanceSelection::Nested { work, .. } => Pending { work, ..next },
                        OwnedAdvanceSelection::Local { .. } => next,
                    };
                    let spent = work.max(observed);
                    if index == 0 { return (RetainedWorkPoll::Pending { work: spent }, Some(next)); }
                    let mut prefix = batch.finish();
                    prefix.work = prefix.work.saturating_add(spent);
                    return (binding_outcome(prefix), Some(next));
                }
            };
            turn.work = turn.work.max(observed);
            work_used = work_used.saturating_add(turn.work);
            let result = turn.result.and_then(|progress| {
                if progress.fits(grant) { return Ok(RetainedCloneStep::Progress(progress)); }
                let mut error = OriginalReceivingPrimary::from(ValueError::invariant("snapshot binding exceeds its remaining scope"));
                error.progress = progress;
                Err(error)
            });
            let turn = RetainedWorkOutcome { result, work: turn.work };
            batch = match batch.record(turn, true, false) {
                Ok(batch) if held.is_none() => batch,
                Ok(batch) => return (binding_outcome(batch.finish()), held),
                Err(outcome) => return (binding_outcome(outcome), held),
            };
        }
        (binding_outcome(batch.finish()), None)
    }

    fn quote_resident(&self, source: &[u8], grant: RetainedCloneGrant, available: u64) -> Result<Option<Pending>, ValueError> {

        if available == 0 || grant.maximum_items == 0 { return Ok(None); }
        let body = grant.maximum_copy_bytes.min(if self.receiver.assembling_record() { 65_536 } else { BINDING_SCOPE_BYTES });
        let demand = self.receiver.demands(source, body)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return Ok(None);
        }
        let (item_limit, work_limit) = OriginalSnapshotRecordReceiving::<SemioBrepSnapshot>::record_batch_limits();
        let item_limit = if self.receiver.assembling_record() { item_limit } else { BINDING_SCOPE_ITEMS };
        let items = grant.maximum_items.min(item_limit);
        let action = self.receiver.select_advance(source, body, available)?;
        let needed = match action {
            OwnedAdvanceSelection::Local { work } => work,
            OwnedAdvanceSelection::Nested { work, items: needed_items } if needed_items <= items => work,
            OwnedAdvanceSelection::Nested { .. } => return Ok(None),
        };
        if needed > available { return Ok(None); }
        let work = available.min(work_limit).max(needed);
        Ok(Some(Pending {
            grant: RetainedCloneGrant {
                maximum_items: items,
                maximum_copy_bytes: body.max(demand.copy_bytes),
                maximum_capacity_bytes: grant.maximum_capacity_bytes.min(body).max(demand.capacity_bytes),
                maximum_release_bytes: grant.maximum_release_bytes.min(body).max(demand.release_bytes),
                maximum_depth: grant.maximum_depth,
            },
            body, work, demand, action, confirmed: false,
        }))
    }

    /// ⏯️ Selects at most the available work after paying the original invocation unit.
    pub fn advance(&mut self, source: &[u8], cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        self.authenticate(cx)?;
        self.validate_pack(source)?;
        if self.delivered { return Err(ValueError::invariant("BRep Pack snapshot was already delivered").into()); }
        if self.is_ready() || cx.should_yield() || cx.is_cancelled() { return Ok(Default::default()); }
        let available = cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
        if available == 0 { return Ok(Default::default()); }
        let grant = cx.retained_grant();
        let resuming = self.pending.is_some();
        let resident = if resuming {
            None
        } else if let Some((held, work)) = cx.native_receiving_resident_allowance()? {
            let usable = if self.receiver.assembling_record() {
                RetainedCloneGrant {
                    maximum_items: held.maximum_items.min(grant.maximum_items),
                    maximum_copy_bytes: held.maximum_copy_bytes.min(grant.maximum_copy_bytes),
                    maximum_depth: held.maximum_depth.min(grant.maximum_depth),
                    ..held
                }
            } else {
                held.restricted_by(grant)
            };
            self.quote_resident(source, usable, available.min(work.saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK)))?
        } else {
            None
        };
        let pending = match self.pending.or(resident) {
            Some(pending) => pending,
            None => {
                let body = grant.maximum_copy_bytes;
                let demand = self.receiver.demands(source, body)?;
                let action = self.receiver.select_advance(source, body, available)?;
                let (work, items, copy) = match action {
                    OwnedAdvanceSelection::Local { work } => {
                        let (item_limit, work_limit) = OriginalSnapshotRecordReceiving::<SemioBrepSnapshot>::record_batch_limits();
                        let item_limit = if self.receiver.assembling_record() { item_limit } else { BINDING_SCOPE_ITEMS };
                        let (item_control, copy_control, work_control) = semio_framework_job::original_receiving_scope_headroom();
                        let items = grant.maximum_items.saturating_sub(item_control).min(item_limit).max(1);
                        let copy = grant.maximum_copy_bytes.saturating_sub(copy_control).min(if self.receiver.assembling_record() { 65_536 } else { BINDING_SCOPE_BYTES }).max(demand.copy_bytes).min(grant.maximum_copy_bytes);
                        (available.saturating_sub(work_control).min(work_limit).max(work), items, copy)
                    }
                    OwnedAdvanceSelection::Nested { work, items } => (work, items, demand.copy_bytes),
                };
                let capacity = if self.receiver.assembling_record() { demand.capacity_bytes } else { grant.maximum_capacity_bytes.min(BINDING_SCOPE_BYTES).max(demand.capacity_bytes).min(grant.maximum_capacity_bytes) };
                Pending { grant: RetainedCloneGrant { maximum_items: items.max(1), maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }, body, work, demand, action, confirmed: false }
            }
        };
        let scoped_record = self.receiver.assembling_record() && matches!(pending.action, OwnedAdvanceSelection::Local { .. });
        if grant.maximum_copy_bytes < pending.grant.maximum_copy_bytes
            || grant.maximum_depth < pending.demand.depth
            || grant.maximum_items < pending.grant.maximum_items
            || available < pending.work
            || (!scoped_record && (grant.maximum_capacity_bytes < pending.demand.capacity_bytes || grant.maximum_release_bytes < pending.demand.release_bytes))
        {
            return Ok(Default::default());
        }
        let mut scope: Option<OriginalNativeDecodeSource> = None;
        let quote = (pending.grant, pending.work + semio_framework_value::ORIGINAL_INVOCATION_WORK);
        let mut next_action = None;
        let operation = |native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, offered, witness: &semio_framework_job::NativeReadinessWitness| {
            let mut boundary = |native: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>| {
                match native.checkpoint() {
                    Ok(()) => Ok(true),
                    Err(_error) if matches!(witness.interruption(), Some(semio_framework_job::NativeReadinessInterruption::Deadline)) => Ok(false),
                    Err(error) => Err(error),
                }
            };
            let poll = match pending.action {
                OwnedAdvanceSelection::Nested { .. } if resuming => self.receiver.step_nested(source, native, pending.body, pending.work, offered),
                OwnedAdvanceSelection::Local { .. } if scoped_record => RetainedWorkPoll::Complete(self.receive_record(source, native, pending.body, offered, pending.work, &mut boundary, witness)),
                OwnedAdvanceSelection::Local { .. } if resuming => native.with_effect(offered, pending.work, |native, effect| {
                    self.receiver.step_local_poll(source, native, pending.body, effect)
                })?.unwrap_or(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(Default::default()), work: 0 })),
                _ => {
                    let (poll, held) = self.receive_binding(source, native, pending, offered, &mut boundary);
                    next_action = held;
                    poll
                },
            };
            Ok(poll.map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into())
        };
        let work_before = cx.native_receiving_work_units();
        let (completed, _) = cx.with_native_receiving_exact_value_interruption(&mut scope, quote, scoped_record, operation)?;
        if !completed { return Ok(Default::default()); }
        let paid_work = u128::from(cx.native_receiving_work_units().saturating_sub(work_before));
        let scope = scope.ok_or_else(|| ValueError::invariant("BRep receiving lost its original Source outcome"))?;
        let output = scope.retained_output();
        let progress = output.map_or_else(Default::default, |poll| poll.retained_progress());
        let confirmed = !scope.is_refused() && output.is_some_and(|poll| poll.failure().is_none());
        let continuation = next_action.map(|action| Pending { confirmed, ..action });
        if let Some(next) = continuation {
            self.pending = Some(next);
        } else if scope.retained_output().is_some_and(|poll| poll.is_pending()) {
            self.pending = Some(Pending { confirmed: !scope.is_refused(), ..pending });
        }
        if scope.is_refused() { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(scope), receipt_refusal: None, context_refusal: None, work_refusal: None }); }
        match scope.call.expect("checked original Source outcome").into_poll() {
            RetainedWorkPoll::Pending { work } => { cx.consume_work(work.saturating_sub(paid_work)); Ok(Default::default()) }
            RetainedWorkPoll::Complete(turn) => {
                self.pending = continuation;
                let receipt = if scoped_record { Ok(()) } else { cx.consume_receiving_retained(pending.grant, progress) };
                cx.consume_work(turn.work.saturating_sub(paid_work));
                if let Err(failure) = turn.result { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoder(failure), receipt_refusal: receipt.err(), context_refusal: None, work_refusal: None }); }
                receipt?;
                Ok(progress)
            }
        }
    }

    /// 🚑️ Recovers an interrupted Source action before the receiver may close.
    pub fn recover_pending(&mut self, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        self.authenticate(cx)?;
        let Some(pending) = self.pending else { return Ok(Default::default()); };
        if pending.confirmed && matches!(pending.action, OwnedAdvanceSelection::Local { .. }) {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(Default::default()); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            self.pending = None;
            return Ok(progress);
        }
        if !self.receiver.recovery_pending() { return Err(ValueError::invariant("BRep receiving action requires its original Source").into()); }
        let mut scope: Option<OriginalNativeDecodeSource> = None;
        let work_before = cx.native_receiving_work_units();
        if !cx.with_native_retirement_receiving_value(&mut scope, (pending.grant, pending.work), |native, _, _| Ok(self.receiver.recover_pending(native).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))? { return Ok(Default::default()); }
        let paid_work = u128::from(cx.native_receiving_work_units().saturating_sub(work_before));
        let scope = scope.ok_or_else(|| ValueError::invariant("BRep recovery lost its original Source outcome"))?;
        let progress = scope.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());
        if scope.is_refused() { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(scope), receipt_refusal: None, context_refusal: None, work_refusal: None }); }
        match scope.call.expect("checked original recovery outcome").into_poll() {
            RetainedWorkPoll::Pending { work } => { cx.consume_work(work.saturating_sub(paid_work)); Ok(Default::default()) }
            RetainedWorkPoll::Complete(turn) => {
                cx.consume_work(turn.work.saturating_sub(paid_work));
                let receipt = cx.consume_receiving_retained(pending.grant, progress);
                if let Err(failure) = turn.result { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoder(failure), receipt_refusal: receipt.err(), context_refusal: None, work_refusal: None }); }
                receipt?;
                self.pending = None;
                Ok(progress)
            }
        }
    }
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
