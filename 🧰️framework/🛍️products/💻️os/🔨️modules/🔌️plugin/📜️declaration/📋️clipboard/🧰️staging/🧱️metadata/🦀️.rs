//! 🧱️ Funded construction and cancellation of one clipboard metadata string.
use semio_framework_job::{InteractiveJobCloseStep,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionStatus,OriginalTurnFailure,StepContext,admit_original_construction_resumable_step,close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};

enum ClipboardMetadataSource {
    Literal(&'static str),
    Count { digits: [u8; usize::BITS as usize], start: usize, suffix: &'static str },
}

impl ClipboardMetadataSource {
    fn parts(&self) -> (&str, &str) {
        match self {
            Self::Literal(text) => (text, ""),
            Self::Count { digits, start, suffix } => (std::str::from_utf8(&digits[*start..]).expect("decimal digits are ASCII"), suffix),
        }
    }
}

/// 🏷️ Retains the exact metadata backing through publication or paid cancellation.
pub struct ClipboardMetadataText { source: ClipboardMetadataSource, value: Option<String>, admission: OriginalConstructionAdmission, retirement: RetainedCloneClose, closing: bool, taken: bool }
impl ClipboardMetadataText {
    /// 🌱️ Binds a fixed metadata value without allocating it.
    pub fn new(source: &'static str) -> Self { Self::from_source(ClipboardMetadataSource::Literal(source)) }

    /// 🔢️ Binds decimal count text and a static suffix without allocating a string.
    pub fn new_count(mut count: usize, suffix: &'static str) -> Self {
        let mut digits = [0; usize::BITS as usize];
        let mut start = digits.len();
        loop {
            start -= 1;
            digits[start] = b'0' + (count % 10) as u8;
            count /= 10;
            if count == 0 { break; }
        }
        Self::from_source(ClipboardMetadataSource::Count { digits, start, suffix })
    }

    fn from_source(source: ClipboardMetadataSource) -> Self {
        Self { source, value: None, admission: Default::default(), retirement: Default::default(), closing: false, taken: false }
    }

    /// 📏️ Quotes the string backing and copied bytes.
    pub fn construction_demand(&self) -> Result<OriginalConstructionDemand, ValueError> {
        let (prefix, suffix) = self.source.parts();
        let extent = prefix.len().checked_add(suffix.len()).and_then(|length| length.checked_add(std::mem::size_of::<String>())).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard metadata extent overflow"))?;
        Ok(OriginalConstructionDemand { items: 1, copy_bytes: extent, capacity_bytes: extent - std::mem::size_of::<String>(), release_bytes: 0, depth: 1 })
    }
    /// 🎟️ Advances original construction and exposes readiness only after settlement.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.taken { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "clipboard metadata is closing").into()); }
        self.drive(cx)
    }
    fn drive(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = self.construction_demand()?;
        let capacity = demand.capacity_bytes;
        let copy_bytes = demand.copy_bytes;
        let work = u64::try_from(capacity).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard metadata work overflow"))?.saturating_add(1);
        let (prefix, suffix) = self.source.parts();
        let status = admit_original_construction_resumable_step(cx, &mut self.value, &mut self.admission, demand, work, |_, actual| {
            let mut value = String::new();
            let result = value.try_reserve_exact(capacity).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "clipboard metadata backing refused")).map(|()| {
                *actual = Some(value.capacity());
                value.push_str(prefix);
                value.push_str(suffix);
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: value.capacity(), ..Default::default() };
                (value, progress)
            });
            RetainedWorkOutcome { result, work: u128::from(work) }
        })?;
        match status { OriginalConstructionStatus::Ready => Ok(true), OriginalConstructionStatus::Pending => Ok(false), OriginalConstructionStatus::Failed => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "clipboard metadata construction failed; causes remain retained").into()) }
    }
    /// 📤️ Moves the settled allocation once the destination header is funded.
    pub fn take_step(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "clipboard metadata destination is occupied").into()); }
        if !self.advance(cx)? { return Ok(false); }
        let bytes = std::mem::size_of::<Option<String>>() + std::mem::size_of::<bool>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        *output = self.value.take();
        self.taken = true;
        Ok(true)
    }
    /// ♻️ Requests paid retirement of the candidate and original receipt.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📏️ Quotes the next owned retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        self.retirement.next_owner_demands::<String>(self.value.is_some(), &None, body)
    }
    /// 🧹️ Retires one frontier without dropping a retained backing.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.admission.pending_recovery().is_some() {
            let before = cx.retained_progress();
            self.drive(cx)?;
            let after = cx.retained_progress();
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
        }
        if !self.admission.terminal_is_empty() { let step = self.admission.retire_step(cx)?; return Ok(if self.terminal_is_empty() { step } else { InteractiveJobCloseStep::Pending { progress: step.progress() } }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.value, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step } })
    }
    /// ✅️ The metadata owner no longer retains its candidate or receipt.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.value.is_none() && self.admission.terminal_is_empty() && self.retirement.is_empty() }
}

impl Drop for ClipboardMetadataText {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.value.is_none() && self.admission.terminal_is_empty() && self.retirement.is_empty(), "clipboard metadata requires original funded closure"); }
}
