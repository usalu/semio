//! 📜️ One retained request owns verification, cancellation and the committed-input handoff.
//! Framing proves no semantic identity, typed snapshot, decompression or member publication.

#[path = "🗂️dictionary/🦀️.rs"]
pub mod dictionary;



use super::{ErasedSnapshotRetirement, MemberOpenAdmissionError, MemberOpenDiagnostic, MemberOpenInputStep, MemberOpenPhase, MemberOpenProgress, MemberOpenRequest};
use semio_framework_value::{ValueError, RetirementDemand};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_os_spr::format::retained::{RetainedSprDiagnostic, RetainedSprLimits, RetainedSprVerification, VerifiedSprSpan};
use semio_framework_job::StepContext;
use std::mem::ManuallyDrop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberHistoryInputStep {
    Pending(MemberOpenProgress),
    Ready,
    Rejected(MemberOpenDiagnostic),
}

/// 🧵️ Copy and verification have separate fuel charges; one pending byte survives a yield.
pub struct MemberHistoryVerification {
    pub request: ManuallyDrop<Option<MemberOpenRequest>>,
    pub scanner: Option<RetainedSprVerification>,
    pub span: Option<VerifiedSprSpan>,
    pub limits: RetainedSprLimits,
    pub total: usize,
    pub copied: usize,
    pub pending: Option<u8>,
    pub diagnostic: Option<MemberOpenDiagnostic>,
    recover_tail: bool,
}

impl MemberHistoryVerification {
    pub fn new(request: MemberOpenRequest, limits: RetainedSprLimits) -> Result<Self, MemberOpenAdmissionError> {
        Self::with_recovery(request, limits, true)
    }

    /// 🔒️ Requires the complete member history when it is used as evidence.
    pub fn strict(request: MemberOpenRequest, limits: RetainedSprLimits) -> Result<Self, MemberOpenAdmissionError> {
        Self::with_recovery(request, limits, false)
    }

    fn with_recovery(request: MemberOpenRequest, limits: RetainedSprLimits, recover_tail: bool) -> Result<Self, MemberOpenAdmissionError> {
        if let Err(diagnostic) = request.admitted_expected() {
            return Err(MemberOpenAdmissionError { diagnostic, request });
        }
        Ok(Self { request: ManuallyDrop::new(Some(request)), scanner: None, span: None, limits, total: 0, copied: 0, pending: None, diagnostic: None, recover_tail })
    }

    pub fn retained_input_bytes(&self) -> usize {
        self.request.as_ref().map_or(0, MemberOpenRequest::retained_input_bytes)
    }

    pub fn reject(&mut self, diagnostic: MemberOpenDiagnostic) -> MemberOpenDiagnostic {
        *self.diagnostic.get_or_insert(diagnostic)
    }

    pub fn check(&mut self, cx: &StepContext<'_>) -> Result<(), MemberOpenDiagnostic> {
        if let Some(diagnostic) = self.diagnostic {
            return Err(diagnostic);
        }
        let result = self.request.as_ref().ok_or(MemberOpenDiagnostic::Stale).and_then(|request| request.check_step_authority(cx));
        result.map_err(|diagnostic| self.reject(diagnostic))
    }

    pub fn progress(&self) -> MemberHistoryInputStep {
        MemberHistoryInputStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Header, completed: self.scanner.as_ref().map_or(0, RetainedSprVerification::consumed), total: self.total as u64 })
    }

    pub fn step(&mut self, cx: &mut StepContext<'_>) -> MemberHistoryInputStep {
        if let Err(diagnostic) = self.check(cx) {
            return MemberHistoryInputStep::Rejected(diagnostic);
        }
        if self.span.is_some() {
            return MemberHistoryInputStep::Ready;
        }
        if self.scanner.is_none() {
            match self.request.as_mut().expect("checked retained request").step_input(cx) {
                MemberOpenInputStep::Pending(progress) => return MemberHistoryInputStep::Pending(progress),
                MemberOpenInputStep::Rejected(diagnostic) => return MemberHistoryInputStep::Rejected(self.reject(diagnostic)),
                MemberOpenInputStep::Framed(frame) => {
                    self.total = frame.history_range().1;
                    match RetainedSprVerification::new(self.total as u64, self.limits) {
                        Ok(scanner) => self.scanner = Some(scanner),
                        Err(error) => return MemberHistoryInputStep::Rejected(self.reject(diagnostic(error))),
                    }
                }
            }
        }
        cx.set_stage("member-open.history.verify");
        while !cx.should_yield() {
            if let Err(diagnostic) = self.check(cx) {
                return MemberHistoryInputStep::Rejected(diagnostic);
            }
            if self.scanner.as_ref().expect("retained scanner").consumed() == self.total as u64 {
                match self.scanner.as_mut().expect("retained scanner").finish() {
                    Ok(span) if span.sequence() > 0 && (self.recover_tail || span.tail() == 0) => self.span = Some(span),
                    Ok(_) => return MemberHistoryInputStep::Rejected(self.reject(MemberOpenDiagnostic::Malformed)),
                    Err(error) => return MemberHistoryInputStep::Rejected(self.reject(diagnostic(error))),
                }
                if let Err(diagnostic) = self.check(cx) {
                    return MemberHistoryInputStep::Rejected(diagnostic);
                }
                return MemberHistoryInputStep::Ready;
            }
            if let Some(byte) = self.pending {
                let mut fuel = 1;
                let result = self.scanner.as_mut().expect("retained scanner").push(&[byte], &mut fuel);
                cx.consume_fuel(1);
                self.pending = None;
                if let Err(error) = result {
                    return MemberHistoryInputStep::Rejected(self.reject(diagnostic(error)));
                }
            } else {
                let mut byte = [0; 1];
                match self.request.as_ref().expect("checked retained request").copy_history_chunk(self.copied, &mut byte, cx) {
                    Ok(0) => return self.progress(),
                    Ok(1) => {
                        self.pending = Some(byte[0]);
                        self.copied += 1;
                    }
                    Ok(_) => unreachable!("one-byte destination bounds copy"),
                    Err(diagnostic) => return MemberHistoryInputStep::Rejected(self.reject(diagnostic)),
                }
            }
            if let Err(diagnostic) = self.check(cx) {
                return MemberHistoryInputStep::Rejected(diagnostic);
            }
        }
        self.progress()
    }

    pub fn take_ready(&mut self, cx: &mut StepContext<'_>) -> Result<Option<VerifiedMemberHistoryInput>, MemberOpenDiagnostic> {
        self.check(cx)?;
        if self.span.is_none() || cx.should_yield() {
            return Ok(None);
        }
        cx.consume_fuel(1);
        self.check(cx)?;
        if cx.deadline_exceeded() {
            return Ok(None);
        }
        let request = self.request.take().expect("checked retained request");
        let span = self.span.take().expect("verified span");
        self.scanner = None;
        self.pending = None;
        Ok(Some(VerifiedMemberHistoryInput { request: ManuallyDrop::new(Some(request)), span: Some(span), diagnostic: None }))
    }
}

/// 🔒️ Private-field, non-clone input owner; only the committed range is readable under authority.
pub struct VerifiedMemberHistoryInput {
    pub request: ManuallyDrop<Option<MemberOpenRequest>>,
    pub span: Option<VerifiedSprSpan>,
    pub diagnostic: Option<MemberOpenDiagnostic>,
}

impl VerifiedMemberHistoryInput {
    pub fn original_history_close_source(&self,cx:&StepContext<'_>)->Result<super::OriginalMemberHistorySource<'_>,MemberOpenDiagnostic>{
        let source=self.request.as_ref().ok_or(MemberOpenDiagnostic::Stale)?.original_history_close_source(cx)?;let span=self.span.as_ref().ok_or(MemberOpenDiagnostic::Stale)?;
        if span.end()>source.identity.extent as u64{return Err(MemberOpenDiagnostic::Malformed)}
        Ok(source)
    }
    pub fn original_history_source(&self,cx:&StepContext<'_>)->Result<super::OriginalMemberHistorySource<'_>,MemberOpenDiagnostic>{
        if let Some(diagnostic)=self.diagnostic{return Err(diagnostic)}let source=self.request.as_ref().ok_or(MemberOpenDiagnostic::Stale)?.original_history_source(cx)?;let span=self.span.as_ref().ok_or(MemberOpenDiagnostic::Stale)?;
        if span.end()>source.identity.extent as u64{return Err(MemberOpenDiagnostic::Malformed)}Ok(source)
    }
    pub fn verified_end(&self) -> u64 {
        self.span.as_ref().map_or(0, VerifiedSprSpan::end)
    }
    pub fn tail_bytes(&self) -> u64 {
        self.span.as_ref().map_or(0, VerifiedSprSpan::tail)
    }
    pub fn retained_input_bytes(&self) -> usize {
        self.request.as_ref().map_or(0, MemberOpenRequest::retained_input_bytes)
    }

    pub fn copy_verified_history_chunk(&mut self, offset: usize, output: &mut [u8], cx: &mut StepContext<'_>) -> Result<usize, MemberOpenDiagnostic> {
        if let Some(diagnostic) = self.diagnostic {
            return Err(diagnostic);
        }
        let result = self.copy(offset, output, cx);
        if let Err(diagnostic) = result {
            self.diagnostic = Some(diagnostic);
        }
        result
    }

    pub fn copy(&self, offset: usize, output: &mut [u8], cx: &mut StepContext<'_>) -> Result<usize, MemberOpenDiagnostic> {
        let request = self.request.as_ref().ok_or(MemberOpenDiagnostic::Stale)?;
        request.check_step_authority(cx)?;
        let end = usize::try_from(self.span.as_ref().ok_or(MemberOpenDiagnostic::Stale)?.end()).map_err(|_| MemberOpenDiagnostic::Capacity)?;
        let remaining = end.checked_sub(offset).ok_or(MemberOpenDiagnostic::Malformed)?;
        let maximum = output.len().min(remaining);
        let copied = request.copy_history_chunk(offset, &mut output[..maximum], cx)?;
        request.check_step_authority(cx)?;
        Ok(copied)
    }
}

fn diagnostic(error: RetainedSprDiagnostic) -> MemberOpenDiagnostic {
    match error {
        RetainedSprDiagnostic::Capacity => MemberOpenDiagnostic::Capacity,
        RetainedSprDiagnostic::Cancelled => MemberOpenDiagnostic::Cancelled,
        RetainedSprDiagnostic::State => MemberOpenDiagnostic::Stale,
        _ => MemberOpenDiagnostic::Malformed,
    }
}

fn close_request(request: &mut ManuallyDrop<Option<MemberOpenRequest>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(request, effect))
}

impl ErasedSnapshotRetirement for MemberHistoryVerification {
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.demands(body) }
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let grant = effect.grant(); let result = (|| -> Result<RetainedCloneStep, ValueError> {
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        if grant.maximum_depth < self.next_depth_demand()? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "history verification retirement exceeds admitted depth")); }
        self.reject(MemberOpenDiagnostic::Cancelled);
        if self.scanner.is_some() || self.span.is_some() || self.pending.is_some() {
            self.scanner = None;
            self.span = None;
            self.pending = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..empty }));
        }
        close_request(&mut self.request, effect)
    })(); let work = effect.performed_work().max(u128::from(result.as_ref().is_ok_and(|step| step.progress() != Default::default()))); semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: result.map_err(Into::into), work }) }
    fn terminal_is_empty(&self) -> bool { self.request.is_none() && self.scanner.is_none() && self.span.is_none() && self.pending.is_none() }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.demands(body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.depth) }
}
impl MemberHistoryVerification {
    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.scanner.is_some() || self.span.is_some() || self.pending.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        semio_os_store_read::retirement_owner_demands(&self.request, body)
    }
}

impl ErasedSnapshotRetirement for VerifiedMemberHistoryInput {
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.demands(body) }
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let grant = effect.grant(); let result = (|| -> Result<RetainedCloneStep, ValueError> {
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        if grant.maximum_depth < self.next_depth_demand()? { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "verified history retirement exceeds admitted depth")); }
        self.diagnostic.get_or_insert(MemberOpenDiagnostic::Cancelled);
        if self.span.take().is_some() { return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..empty })); }
        close_request(&mut self.request, effect)
    })(); let work = effect.performed_work().max(u128::from(result.as_ref().is_ok_and(|step| step.progress() != Default::default()))); semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: result.map_err(Into::into), work }) }
    fn terminal_is_empty(&self) -> bool { self.request.is_none() && self.span.is_none() }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.demands(body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.depth) }
}
impl VerifiedMemberHistoryInput {
    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.span.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        semio_os_store_read::retirement_owner_demands(&self.request, body)
    }
}

impl Drop for MemberHistoryVerification {
    fn drop(&mut self) {
        assert!(std::thread::panicking()||(self.terminal_is_empty()), "history verification input requires transfer or bounded retirement");
    }
}

impl Drop for VerifiedMemberHistoryInput {
    fn drop(&mut self) {
        assert!(std::thread::panicking()||(self.terminal_is_empty()), "verified history input requires adoption or bounded retirement");
    }
}


