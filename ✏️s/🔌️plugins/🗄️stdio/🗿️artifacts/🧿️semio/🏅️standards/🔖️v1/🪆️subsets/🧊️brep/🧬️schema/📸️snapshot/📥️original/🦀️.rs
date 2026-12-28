//! 🪢️ Preserves the original Pack receiver's exact pending Source action.

use crate::schema::snapshot::SemioBrepSnapshot;
use semio_framework_dsl_record::receiving::owned::OwnedAdvanceSelection;
use semio_framework_job::{
    InteractiveJobCloseStep, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalNativeDecodeSource,
    OriginalSourceBinding, OriginalTurnFailure, OriginalTurnPrimary, StepContext,
    admit_original_construction_settled, close_original_effect_step,
};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
use store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;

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
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| self.receiver.close_poll(body, effect))
    }

    /// 🧹️ Whether the receiver has returned all owned state and its caller may retire the Pack.
    pub fn terminal_is_empty(&self) -> bool {
        self.pending.is_none() && self.receiver.terminal_is_empty()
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
        let pending = match self.pending {
            Some(pending) => pending,
            None => {
                let body = grant.maximum_copy_bytes;
                let demand = self.receiver.demands(source, body)?;
                let action = self.receiver.select_advance(source, body, available)?;
                let (work, items) = match action { OwnedAdvanceSelection::Local { work } => (work, 1), OwnedAdvanceSelection::Nested { work, items } => (work, items) };
                Pending { grant: RetainedCloneGrant { maximum_items: items.max(1), maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }, body, work, demand, action, confirmed: false }
            }
        };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, pending.demand)
            || grant.maximum_items < pending.grant.maximum_items
            || available < pending.work
        {
            return Ok(Default::default());
        }
        let mut scope: Option<OriginalNativeDecodeSource> = None;
        let completed = cx.with_native_receiving_exact_value(&mut scope, (pending.grant, pending.work + semio_framework_value::ORIGINAL_INVOCATION_WORK), |native, offered| {
            let poll = match pending.action {
                OwnedAdvanceSelection::Nested { .. } => self.receiver.step_nested(source, native, pending.body, pending.work, offered),
                OwnedAdvanceSelection::Local { .. } => native.with_effect(offered, pending.work, |native, effect| self.receiver.step_local_poll(source, native, pending.body, effect))?.unwrap_or(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(Default::default()), work: 0 })),
            };
            Ok(poll.map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into())
        })?;
        if !completed { return Ok(Default::default()); }
        let scope = scope.ok_or_else(|| ValueError::invariant("BRep receiving lost its original Source outcome"))?;
        let progress = scope.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());
        if scope.retained_output().is_some_and(|poll| poll.is_pending()) { self.pending = Some(Pending { confirmed: !scope.is_refused(), ..pending }); }
        if scope.is_refused() { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(scope), receipt_refusal: None, context_refusal: None, work_refusal: None }); }
        match scope.call.expect("checked original Source outcome").into_poll() {
            RetainedWorkPoll::Pending { work } => { cx.consume_work(work); Ok(Default::default()) }
            RetainedWorkPoll::Complete(turn) => {
                self.pending = None;
                let receipt = cx.consume_receiving_retained(pending.grant, progress);
                cx.consume_work(turn.work);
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
        if !cx.with_native_retirement_receiving_value(&mut scope, (pending.grant, pending.work), |native, _, _| Ok(self.receiver.recover_pending(native).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))? { return Ok(Default::default()); }
        let scope = scope.ok_or_else(|| ValueError::invariant("BRep recovery lost its original Source outcome"))?;
        let progress = scope.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());
        if scope.is_refused() { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(scope), receipt_refusal: None, context_refusal: None, work_refusal: None }); }
        match scope.call.expect("checked original recovery outcome").into_poll() {
            RetainedWorkPoll::Pending { work } => { cx.consume_work(work); Ok(Default::default()) }
            RetainedWorkPoll::Complete(turn) => {
                cx.consume_work(turn.work);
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
