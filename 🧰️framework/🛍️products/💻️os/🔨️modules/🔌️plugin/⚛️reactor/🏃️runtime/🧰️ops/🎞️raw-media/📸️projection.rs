//! 📸️ Drives a decoded capture against the selected app's original mounted owner.

use semio_framework_job::{OriginalCallerSourceLoan, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};
use semio_os_kernel::channel::projection::{ProjectionAction, ProjectionRequest, PROJECTION_PAGE_MAXIMUM};
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;
use semio_plugin_reactor_app::{PluginApp, ProjectionCaptureStatus};
use std::mem::{ManuallyDrop, size_of};

/// 📊️ The caller retains the status and page receivers until its original transport settles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionProgress { Pending, Done, Status, Page { terminal: bool } }

/// 🔐️ The exact original Source loan of one admitted projection capture.
pub struct ProjectionSource {
    loan: ManuallyDrop<Option<OriginalCallerSourceLoan>>,
    binding: Option<OriginalSourceBinding>,
    begin: ProjectionRequest,
    pending: Option<ProjectionRequest>,
    last_sequence: u64,
    admitted: bool,
    interrupting: bool,
    closed: bool,
}

impl ProjectionSource {
    /// 🌱️ Creates an empty Source owner for one exact begin frame.
    pub fn new(begin: ProjectionRequest) -> Option<Self> {
        if !matches!(begin.action, ProjectionAction::Begin { .. }) || begin.encode().is_none() { return None; }
        Some(Self { loan: ManuallyDrop::new(None), binding: None, begin, pending: None, last_sequence: 0, admitted: false, interrupting: false, closed: false })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("projection changed its original Source").into()); }
        if let Some(loan) = self.loan.as_ref().filter(|loan| !loan.terminal_is_empty()) { loan.validate_retirement_context(cx)?; }
        Ok(())
    }

    /// 🎟️ Admits the Source loan before accepting or driving a frame.
    pub fn admit_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.interrupting || self.closed { return Err(ValueError::invariant("projection Source is closing").into()); }
        if self.binding.is_some() && self.loan.is_some() { return Ok(true); }
        let bytes = size_of::<Option<OriginalSourceBinding>>(); let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || cx.fuel_remaining() < 2 { return Ok(false); }
        if !cx.original_source_parent()?.admit_loan(&mut *self.loan, cx)? { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.binding = Some(OriginalSourceBinding::borrow(cx));
        Ok(true)
    }

    /// 📨️ Admits exactly one frame while preserving the original operation and source.
    pub fn receive(&mut self, frame: &[u8], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        let request = ProjectionRequest::decode(frame).ok_or_else(|| ValueError::invariant("invalid projection frame"))?;
        if self.binding.is_none() || self.closed || self.interrupting || self.pending.is_some() || request.sequence <= self.last_sequence || request.instance != self.begin.instance || request.operation != self.begin.operation || (!self.admitted && request != self.begin) || (self.admitted && matches!(request.action, ProjectionAction::Begin { .. })) { return Err(ValueError::invariant("projection frame changed its owner or phase").into()); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<ProjectionRequest>>() + size_of::<u64>(), ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        self.pending = Some(request);
        self.last_sequence = request.sequence;
        Ok(true)
    }

    /// ⏭️ Drives the admitted frame and keeps the Source loan through later poll and close frames.
    pub fn drive<PA: PluginApp>(&mut self, app: &mut PA, status: &mut Option<ProjectionCaptureStatus>, page: &mut Vec<u8>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut StepContext<'_>) -> Result<ProjectionProgress, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.interrupting { return Err(ValueError::invariant("projection begin is closing").into()); }
        let request = self.pending.ok_or_else(|| ValueError::invariant("projection has no admitted frame"))?;
        let reserve = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<ProjectionRequest>>() + 2, ..Default::default() };
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < 2 || !reserve.fits(grant) { return Ok(ProjectionProgress::Pending); }
        let progress = cx.with_retained_loan(semio_framework_value::RetainedCloneGrant {
            maximum_items: grant.maximum_items - reserve.copied_items,
            maximum_copy_bytes: grant.maximum_copy_bytes - reserve.copied_bytes,
            ..grant
        }, |cx| cx.with_original_work_loan(cx.fuel_remaining() - 1, u64::MAX, |cx| drive_projection_request(app, self.begin.instance, request, status, page, identity, cx)))?;
        if progress != ProjectionProgress::Pending {
            cx.consume_retained(reserve)?; cx.consume_fuel(1);
            if matches!(request.action, ProjectionAction::Begin { .. }) { self.admitted = true; }
            if matches!(request.action, ProjectionAction::Acknowledge | ProjectionAction::Cancel) { self.closed = true; }
            self.pending = None;
        }
        Ok(progress)
    }

    /// 🛑️ Interrupts an incomplete begin, retaining the Source until any guest owner closes.
    pub fn interrupt_begin_step<PA: PluginApp>(&mut self, app: &mut PA, identity: &mut EntityIdentityAuthority<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closed { return Ok(true); }
        if self.admitted || self.pending.is_some_and(|request| request != self.begin) { return Err(ValueError::invariant("projection begin is no longer interruptible").into()); }
        let reserve = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<ProjectionRequest>>() + 2, ..Default::default() };
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() < 2 || !reserve.fits(grant) { return Ok(false); }
        if !self.interrupting {
            cx.consume_retained(reserve)?; cx.consume_fuel(1);
            self.interrupting = true;
            return Ok(false);
        }
        let done = if self.pending.is_some() {
            let ProjectionAction::Begin { receipt, .. } = self.begin.action else { return Err(ValueError::invariant("projection lost its begin").into()); };
            cx.with_original_retirement(|cx| cx.with_retained_loan(semio_framework_value::RetainedCloneGrant {
                maximum_items: grant.maximum_items - reserve.copied_items,
                maximum_copy_bytes: grant.maximum_copy_bytes - reserve.copied_bytes,
                ..grant
            }, |cx| cx.with_original_work_loan(cx.fuel_remaining() - 1, u64::MAX, |cx| app.cancel_partial_projection_capture(self.begin.operation, &receipt, identity, cx))))?
        } else { true };
        if !done { return Ok(false); }
        cx.consume_retained(reserve)?; cx.consume_fuel(1);
        self.pending = None; self.closed = true;
        Ok(true)
    }

    /// ♻️ Returns the original Source only after the guest capture has closed.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closed || self.pending.is_some() { return Err(ValueError::invariant("projection Source still owns its capture").into()); }
        let bytes = size_of::<Option<OriginalCallerSourceLoan>>() + size_of::<Option<OriginalSourceBinding>>(); let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || cx.fuel_remaining() < 2 { return Ok(false); }
        if let Some(loan) = self.loan.as_mut() { if !loan.terminal_is_empty() { loan.close_step(cx.original_source_parent()?, cx)?; return Ok(false); } }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.loan.take(); self.binding = None; Ok(true)
    }
}

impl Drop for ProjectionSource {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.loan.is_none() && self.binding.is_none()), "projection Source requires paid closure"); }
}

/// 🎯️ Drives one request only on its authenticated instance and original caller context.
pub fn drive_projection_request<PA: PluginApp>(app: &mut PA, instance: u32, request: ProjectionRequest, status: &mut Option<ProjectionCaptureStatus>, page: &mut Vec<u8>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut StepContext<'_>) -> Result<ProjectionProgress, OriginalTurnFailure> {
    if instance == 0 || request.instance != instance || request.sequence == 0 || request.operation == 0 { return Err(ValueError::invariant("projection request changed its instance or operation").into()); }
    let done = match request.action {
        ProjectionAction::Begin { receipt, maximum } => {
            if request.operation != request.sequence || maximum == 0 { return Err(ValueError::invariant("projection begin authority mismatch").into()); }
            let maximum = usize::try_from(maximum).map_err(|_| ValueError::invariant("projection extent exceeds platform authority"))?;
            app.begin_projection_capture(request.operation, receipt, maximum, cx)?
        }
        ProjectionAction::Poll => {
            if status.is_some() || !page.is_empty() { return Err(ValueError::invariant("projection status receiver is occupied").into()); }
            let complete = app.poll_projection_capture(request.operation, status, cx)?;
            if complete != status.is_some() { return Err(ValueError::invariant("projection status completion mismatch").into()); }
            return Ok(if complete { ProjectionProgress::Status } else { ProjectionProgress::Pending });
        }
        ProjectionAction::Page { offset, maximum } => {
            if !(1..=PROJECTION_PAGE_MAXIMUM).contains(&maximum) || status.is_some() || page.len() > maximum as usize { return Err(ValueError::invariant("projection page authority mismatch").into()); }
            let progress = app.read_projection_capture_page(request.operation, offset, maximum, page, cx)?;
            if page.len() > maximum as usize { return Err(ValueError::invariant("projection page exceeds authority").into()); }
            return Ok(if progress.complete { ProjectionProgress::Page { terminal: progress.terminal } } else { ProjectionProgress::Pending });
        }
        ProjectionAction::Acknowledge => app.acknowledge_projection_capture(request.operation, identity, cx)?,
        ProjectionAction::Cancel => app.cancel_projection_capture(request.operation, identity, cx)?,
    };
    Ok(if done { ProjectionProgress::Done } else { ProjectionProgress::Pending })
}
