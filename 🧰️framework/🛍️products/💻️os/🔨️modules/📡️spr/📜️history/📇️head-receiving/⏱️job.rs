//! ⏱️ Original caller turns drive and retire the saved-head source owners.
use super::*;
use semio_framework_job::{OriginalNativeDecodeSource, OriginalTurnFailure, OriginalTurnPrimary, StepContext};
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::{NativeReceivingFailure, OriginalReceivingPrimary};

/// 🧭️ Public progress of the retained saved-head job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryHeadJobStage { Scan, Layout, Ready, Closing, Closed }

/// 📇️ Inline scanner and layout owners retain the original pages until both have closed.
pub struct RetainedHistoryHeadJob {
    scanner: Option<RetainedHistoryHeadScan>,
    parser: Option<RetainedHistoryHeadStateLayout>,
    head: Option<VerifiedHistoryHead>,
    result: Option<Option<HistoryHeadStateLayout>>,
    version: u32,
    closing: bool,
}

impl RetainedHistoryHeadJob {
    /// 🌱️ Quotes placement or removal of the inline job owner itself.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    pub fn new(version: u32) -> Self { Self { scanner: None, parser: None, head: None, result: None, version, closing: false } }
    pub fn stage(&self) -> HistoryHeadJobStage {
        if self.closing { if self.scanner.is_none() && self.parser.is_none() { HistoryHeadJobStage::Closed } else { HistoryHeadJobStage::Closing } }
        else if self.result.is_some() && self.scanner.is_none() && self.parser.is_none() { HistoryHeadJobStage::Ready }
        else if self.head.is_some() || self.parser.is_some() { HistoryHeadJobStage::Layout } else { HistoryHeadJobStage::Scan }
    }
    pub fn result(&self) -> Option<Option<HistoryHeadStateLayout>> { if self.stage() == HistoryHeadJobStage::Ready { self.result } else { None } }
    /// 📐️ A caller can quote the next bounded action before opening its native Source.
    pub fn demands(&self, body: usize) -> RetirementDemand {
        if self.closing { return self.close_demands(); }
        if self.scanner.as_ref().is_some_and(|owner| owner.phase == Phase::Closing) || self.parser.as_ref().is_some_and(|owner| owner.closing) { return self.close_demands(); }
        if self.scanner.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { return RetirementDemand { copy_bytes: std::mem::size_of_val(&self.scanner), depth: 1, ..Default::default() }; }
        if self.parser.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { return RetirementDemand { copy_bytes: std::mem::size_of_val(&self.parser), depth: 1, ..Default::default() }; }
        if self.scanner.as_ref().is_some_and(|owner| owner.result().is_some()) || self.parser.as_ref().is_some_and(|owner| owner.result().is_some()) { return RetirementDemand { copy_bytes: std::mem::size_of::<Option<Option<HistoryHeadStateLayout>>>() + std::mem::size_of::<Option<VerifiedHistoryHead>>() + std::mem::size_of::<Phase>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() }; }
        if self.result.is_some() && self.scanner.is_none() && self.parser.is_none() { return RetirementDemand::default(); }
        if self.scanner.is_none() && self.head.is_none() && self.result.is_none() { return RetainedHistoryHeadScan::birth_demand(); }
        if self.scanner.is_none() && self.parser.is_none() && self.head.is_some() { return RetainedHistoryHeadStateLayout::birth_demand(); }
        if self.parser.is_some() { RetainedHistoryHeadStateLayout::turn_upper_demand(body) } else { self.scanner.as_ref().expect("active scanner").turn_upper_demand(body) }
    }
    /// 🛑️ A cancelled job keeps its scanner and source pages until original retirement closes them.
    pub fn cancel(&mut self) { self.closing = true; if let Some(owner) = self.scanner.as_mut() { owner.cancel(); } if let Some(owner) = self.parser.as_mut() { owner.cancel(); } }
    pub fn terminal_is_empty(&self) -> bool { self.stage() == HistoryHeadJobStage::Closed }
    pub fn close_demands(&self) -> RetirementDemand {
        if self.scanner.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { RetirementDemand { copy_bytes: std::mem::size_of_val(&self.scanner), depth: 1, ..Default::default() } }
        else if self.parser.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { RetirementDemand { copy_bytes: std::mem::size_of_val(&self.parser), depth: 1, ..Default::default() } }
        else if self.scanner.is_some() || self.parser.is_some() { RetirementDemand { depth: 1, ..Default::default() } }
        else { RetirementDemand::default() }
    }

    fn pay_metadata(cx: &mut StepContext<'_>, demand: RetirementDemand, closing: bool) -> Result<Option<RetainedCloneProgress>, OriginalTurnFailure> {
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if (if closing { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() }) || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(None); }
        cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(Some(progress))
    }

    /// 🚶️ Advances one original native Source turn or one paid ownership transfer.
    pub fn step(&mut self, source: &dyn RetainedWireByteSource, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        if self.closing { return self.close_step(source, cx); }
        if self.scanner.as_ref().is_some_and(|owner| owner.terminal_is_empty()) {
            let Some(progress) = Self::pay_metadata(cx, self.demands(1), false)? else { return Ok(Default::default()); };
            self.scanner = None; return Ok(progress);
        }
        if self.parser.as_ref().is_some_and(|owner| owner.terminal_is_empty()) {
            let Some(progress) = Self::pay_metadata(cx, self.demands(1), false)? else { return Ok(Default::default()); };
            self.parser = None; return Ok(progress);
        }
        if let Some(result) = self.scanner.as_ref().and_then(|owner| owner.result()) {
            let Some(progress) = Self::pay_metadata(cx, self.demands(1), false)? else { return Ok(Default::default()); };
            match result { HistoryHeadResult::Current(head) if head.is_exact_current() => self.head = Some(head), _ => self.result = Some(None) }
            self.scanner.as_mut().unwrap().cancel(); return Ok(progress);
        }
        if let Some(result) = self.parser.as_ref().and_then(|owner| owner.result()) {
            let Some(progress) = Self::pay_metadata(cx, self.demands(1), false)? else { return Ok(Default::default()); };
            self.result = Some(result); self.parser.as_mut().unwrap().cancel(); return Ok(progress);
        }
        if self.scanner.as_ref().is_some_and(|owner| owner.phase == Phase::Closing) || self.parser.as_ref().is_some_and(|owner| owner.closing) { return self.retire_owner(source, cx); }
        if self.stage() == HistoryHeadJobStage::Ready || cx.should_yield() || cx.is_cancelled() { return Ok(Default::default()); }
        let body = cx.retained_grant().maximum_copy_bytes.min(4096);
        let demand = self.demands(body);
        let offered = cx.retained_grant();
        if offered.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(offered, demand) { return Ok(Default::default()); }
        let work = u64::try_from(demand.copy_bytes.max(1)).unwrap_or(u64::MAX);
        if cx.fuel_remaining() < work.saturating_add(semio_framework_value::ORIGINAL_INVOCATION_WORK) { return Ok(Default::default()); }
        let issued = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let mut scope: Option<OriginalNativeDecodeSource> = None;
        let opened = cx.with_native_receiving_exact_value(&mut scope, (issued, work + semio_framework_value::ORIGINAL_INVOCATION_WORK), |native, offered| {
            let poll = native.with_effect(offered, work, |native, effect| {
                let result = match effect.performed(work) {
                    Ok(true) => self.receive(source, native, offered),
                    Ok(false) => Ok(Default::default()),
                    Err(error) => Err(error.into()),
                };
                *effect.actual() = Some(0);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: effect.performed_work(), result: result.map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary) })
            })?.unwrap_or(RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) }));
            Ok(poll.into())
        })?;
        if !opened { return Ok(Default::default()); }
        let scope = scope.ok_or_else(|| invalid("history head lost its native Source outcome"))?;
        let progress = scope.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());
        if scope.is_refused() { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(scope), receipt_refusal: None, context_refusal: None, work_refusal: None }); }
        let poll = scope.call.expect("checked native Source").into_poll();
        match poll {
            RetainedWorkPoll::Pending { .. } => unreachable!("head Source callback always returns a complete local turn"),
            RetainedWorkPoll::Complete(turn) => {
                let receipt = cx.consume_receiving_retained(issued, progress); cx.consume_work(turn.work);
                if let Err(failure) = turn.result { return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoder(failure), receipt_refusal: receipt.err(), context_refusal: None, work_refusal: None }); }
                receipt?; Ok(progress)
            }
        }
    }

    fn receive(&mut self, source: &dyn RetainedWireByteSource, native: &mut NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, OriginalReceivingPrimary> {
        let result = if let Some(scanner) = self.scanner.as_mut() {
            let result = scanner.demands(source, native, grant.maximum_copy_bytes).and_then(|demand| {
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Err(invalid("history head turn exceeded its outer quote")); }
                scanner.step(source, native, grant)
            }); let progress = scanner.take_receipt().map_or_else(Default::default, |(_, progress)| progress); (result, progress)
        } else if let Some(parser) = self.parser.as_mut() {
            let demand = parser.demands(grant.maximum_copy_bytes);
            let result = if semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { parser.step(source, native, grant) } else { Err(invalid("history state turn exceeded its outer quote")) };
            let progress = parser.take_receipt().map_or_else(Default::default, |(_, progress)| progress); (result, progress)
        } else if let Some(head) = self.head {
            match RetainedHistoryHeadStateLayout::admit(head, self.version, source, native, grant) {
                Ok(Some(mut parser)) => { let progress = parser.take_receipt().unwrap().1; self.parser = Some(parser); (Ok(()), progress) },
                Ok(None) => (Ok(()), Default::default()), Err(error) => (Err(error), Default::default()),
            }
        } else {
            match RetainedHistoryHeadScan::admit(source, (0, source.original_source_identity().extent), HistoryReadLimits::DOCUMENT, native, grant) {
                Ok(Some(mut scanner)) => { let progress = scanner.take_receipt().unwrap().1; self.scanner = Some(scanner); (Ok(()), progress) },
                Ok(None) => (Ok(()), Default::default()), Err(error) => (Err(error), Default::default()),
            }
        };
        match result { (Ok(()), progress) => Ok(progress), (Err(error), progress) => { let mut failure = OriginalReceivingPrimary::from(error); failure.progress = progress; Err(failure) } }
    }

    fn retire_owner(&mut self, source: &dyn RetainedWireByteSource, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        let offered = cx.retained_grant();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(offered, self.close_demands()) || offered.maximum_items == 0 { return Ok(Default::default()); }
        let Some((poll, _)) = cx.with_original_effect(grant, |cx, effect| {
            if !effect.performed(1)? { return Ok(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 })); }
            cx.with_native_retirement(|native| {
                let (result, progress) = if let Some(scanner) = self.scanner.as_mut() {
                    let result = scanner.close_step(source, native, grant); let progress = scanner.take_receipt().map_or_else(Default::default, |(_, progress)| progress); (result, progress)
                } else if let Some(parser) = self.parser.as_mut() {
                    let result = parser.close_step(source, native, grant); let progress = parser.take_receipt().map_or_else(Default::default, |(_, progress)| progress); (result, progress)
                } else { (Ok(()), Default::default()) };
                Ok(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map(|()| RetainedCloneStep::Progress(progress)).map_err(OriginalRetirementFailure::from), work: effect.performed_work() }))
            })
        })? else { return Ok(Default::default()); };
        match poll? {
            RetainedWorkPoll::Pending { work } => { cx.consume_work(work); Ok(Default::default()) }
            RetainedWorkPoll::Complete(turn) => semio_framework_job::receive_original_retained_work(cx, turn).map(|step| step.progress()),
        }
    }

    /// ♻️ Returns scanner and layout owners to their original native retirement recipient.
    pub fn close_step(&mut self, source: &dyn RetainedWireByteSource, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        if !self.closing { return Err(invalid("history head job has not been cancelled").into()); }
        if self.scanner.as_ref().is_some_and(|owner| owner.terminal_is_empty()) {
            let Some(progress) = Self::pay_metadata(cx, self.close_demands(), true)? else { return Ok(Default::default()); }; self.scanner = None; return Ok(progress);
        }
        if self.parser.as_ref().is_some_and(|owner| owner.terminal_is_empty()) {
            let Some(progress) = Self::pay_metadata(cx, self.close_demands(), true)? else { return Ok(Default::default()); }; self.parser = None; return Ok(progress);
        }
        if self.scanner.is_some() || self.parser.is_some() { return self.retire_owner(source, cx); }
        Ok(Default::default())
    }
}
