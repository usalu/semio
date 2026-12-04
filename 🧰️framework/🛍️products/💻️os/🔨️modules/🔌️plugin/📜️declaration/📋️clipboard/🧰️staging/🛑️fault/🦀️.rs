//! 🛑️ Source-funded assembly and retirement of clipboard refusals.
use std::mem::size_of;
use semio_framework::{Fault, FaultCode, FaultOrigin, FaultScope, Severity};
use semio_framework_job::{admit_original_construction_resumable_step, close_original_effect_step, InteractiveJobCloseStep, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionStatus, OriginalTurnFailure, StepContext};
use semio_framework_value::{retained_clone::RetainedCloneClose, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use super::metadata::ClipboardMetadataText;

#[derive(Default, semio_framework_value::RetireOwned)]
struct FaultParts {
    code: Option<String>,
    message: Option<String>,
    scope: Option<Box<FaultScope>>,
}

/// 🧯️ Owns each refusal allocation until its funded move or paid close.
pub struct ClipboardFaultStage {
    origin: FaultOrigin,
    code: ClipboardMetadataText,
    message: ClipboardMetadataText,
    parts: Option<FaultParts>,
    scope_admission: OriginalConstructionAdmission,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl ClipboardFaultStage {
    /// 🌱️ Binds a refusal without allocating its payload.
    pub fn new(origin: FaultOrigin, code: &'static str, message: &'static str) -> Self {
        Self { origin, code: ClipboardMetadataText::new(code), message: ClipboardMetadataText::new(message), parts: Some(FaultParts::default()), scope_admission: Default::default(), retirement: Default::default(), closing: false }
    }

    fn advance_scope(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let parts = self.parts.as_mut().ok_or_else(|| ValueError::invariant("clipboard fault parts are absent"))?;
        let capacity = size_of::<FaultScope>();
        let bytes = size_of::<Box<FaultScope>>();
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: capacity, release_bytes: 0, depth: 1 };
        let step = admit_original_construction_resumable_step(cx, &mut parts.scope, &mut self.scope_admission, demand, 1, |_, actual| {
            let scope = Box::<FaultScope>::default();
            *actual = Some(capacity);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: capacity, ..Default::default() };
            RetainedWorkOutcome { result: Ok((scope, progress)), work: 1 }
        })?;
        match step {
            OriginalConstructionStatus::Ready => Ok(true),
            OriginalConstructionStatus::Pending => Ok(false),
            OriginalConstructionStatus::Failed => Err(ValueError::invariant("clipboard fault scope construction failed; causes remain retained").into()),
        }
    }

    /// 📤️ Moves a settled refusal into the caller’s empty fault slot.
    pub fn take_step(&mut self, output: &mut Option<Fault>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || output.is_some() { return Err(ValueError::invariant("clipboard fault handoff is unavailable").into()); }
        let parts = self.parts.as_mut().ok_or_else(|| ValueError::invariant("clipboard fault already moved"))?;
        if parts.code.is_none() && !self.code.take_step(&mut parts.code, cx)? { return Ok(false); }
        if parts.message.is_none() && !self.message.take_step(&mut parts.message, cx)? { return Ok(false); }
        if !self.advance_scope(cx)? { return Ok(false); }
        let bytes = size_of::<Option<Fault>>() + size_of::<Option<FaultParts>>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let parts = self.parts.take().expect("funded fault parts remain present");
        *output = Some(Fault {
            origin: self.origin, code: FaultCode::new(parts.code.expect("funded fault code")), message: parts.message.expect("funded fault message"),
            severity: Severity::Error, scope: parts.scope.expect("funded fault scope"), retained_progress: Default::default(),
            span: None, source: None, domain: None, causes: Vec::new(), params: None, retryable: false,
        });
        Ok(true)
    }

    /// ♻️ Requests paid release of all untransferred allocations and admission receipts.
    pub fn begin_close(&mut self) {
        self.closing = true;
        self.code.begin_close();
        self.message.begin_close();
    }

    /// 📏️ Quotes the next retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.code.terminal_is_empty() { return self.code.close_demand(body); }
        if !self.message.terminal_is_empty() { return self.message.close_demand(body); }
        if !self.scope_admission.terminal_is_empty() { return Ok(self.scope_admission.close_demand()); }
        self.retirement.next_owner_demands::<FaultParts>(self.parts.is_some(), &None, body)
    }

    /// 🧹️ Retires one frontier or resumes settlement of an interrupted scope construction.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let step = if !self.code.terminal_is_empty() {
            self.code.close_step(cx)?
        } else if !self.message.terminal_is_empty() {
            self.message.close_step(cx)?
        } else if self.scope_admission.pending_recovery().is_some() {
            let before = cx.retained_progress();
            self.advance_scope(cx)?;
            let after = cx.retained_progress();
            InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress {
                copied_items: after.copied_items - before.copied_items,
                copied_bytes: after.copied_bytes - before.copied_bytes,
                retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
                released_bytes: after.released_bytes - before.released_bytes,
            } }
        } else if !self.scope_admission.terminal_is_empty() {
            self.scope_admission.retire_step(cx)?
        } else {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.close_demand(body)?;
            close_original_effect_step(cx, demand, |effect| {
                if self.retirement.is_empty() {
                    let turn = self.retirement.begin_granted(&mut self.parts, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                } else { self.retirement.step_granted(body, effect) }
            })?
        };
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step } })
    }

    /// ✅️ The scope and text owners have transferred or completed paid retirement.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.code.terminal_is_empty() && self.message.terminal_is_empty() && self.parts.is_none() && self.scope_admission.terminal_is_empty() && self.retirement.is_empty()
    }
}

impl Drop for ClipboardFaultStage {
    fn drop(&mut self) {
        let empty = self.parts.as_ref().is_none_or(|parts| parts.code.is_none() && parts.message.is_none() && parts.scope.is_none());
        assert!(std::thread::panicking() || empty && self.scope_admission.terminal_is_empty() && self.retirement.is_empty(), "clipboard fault requires original funded closure");
    }
}
