//! 🌱️ Binds a locally encoded typed genesis to the exact sealed member request.

use semio_framework_job::{OriginalCallerSourceLoan, OriginalCallerSourceParent, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_os_store_member_open::{MemberGenesisEnvelopeEncoder, MemberGenesisEnvelopeSource, MemberOpenDiagnostic, MemberOpenRequest, MemberOpenSourceAdmission, member_admission_diagnostic, receive_member_close_performed};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, close_factory_ticket, factory_ticket_demands};
use semio_framework_value::retirement::{RetireOwned, admit_owned_retirement, owned_retirement_birth_bytes};
use semio_os_store_text_io::OriginalEncodedArtifactGenesis;
use semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
use std::mem::ManuallyDrop;

const COMPARE_BYTES: usize = 4096;

fn stale() -> ValueError { member_admission_diagnostic(MemberOpenDiagnostic::Stale) }
fn mismatch() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "local member request differs from its canonical typed genesis envelope") }

/// 🌿️ Retains both original owners until the full canonical request matches and its live Source loan is admitted.
pub struct MemberGenesisSourceAdmission<P: RetireOwned + Sync> {
    admission: MemberOpenSourceAdmission,
    genesis: ManuallyDrop<Option<OriginalEncodedArtifactGenesis<P>>>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    encoder: MemberGenesisEnvelopeEncoder,
    schema: &'static str,
    compared: usize,
    verified: bool,
}

impl<P: RetireOwned + Sync> MemberGenesisSourceAdmission<P> {
    pub fn new(request: MemberOpenRequest, schema: &'static str, genesis: OriginalEncodedArtifactGenesis<P>) -> Self {
        Self { admission: MemberOpenSourceAdmission::new(request), genesis: ManuallyDrop::new(Some(genesis)), retirement: None, encoder: MemberGenesisEnvelopeEncoder::new(), schema, compared: 0, verified: false }
    }

    pub fn request(&self) -> Option<&MemberOpenRequest> { self.admission.request() }

    pub fn schema(&self) -> &'static str { self.schema }

    /// 🌼️ Reports whether canonical verification and Source admission are complete.
    pub fn ready_for_open(&self) -> bool {
        self.verified && self.encoder.terminal_is_empty() && self.admission.source_loan.is_some()
    }

    /// 📏️ Quotes the next comparison, encoder return, or Source loan frame.
    pub fn advance_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        if self.verified {
            if !self.encoder.terminal_is_empty() { return Ok(RetirementDemand { release_bytes: self.encoder.next_close_byte_demand(), depth: 1, ..Default::default() }); }
            return Ok(if self.ready_for_open() { RetirementDemand::default() } else { OriginalCallerSourceParent::loan_frame_admission_demand() });
        }
        let genesis = self.genesis.as_ref().ok_or_else(stale)?;
        let request = self.admission.request().ok_or_else(stale)?;
        let source = MemberGenesisEnvelopeSource { schema: self.schema, expected: request.expected(), owner: request.owner().ok_or_else(mismatch)?, initial_pack: genesis.genesis().pack() };
        let capacity_bytes = self.encoder.next_capacity_byte_demand(source).ok_or_else(mismatch)?;
        let copy_bytes = if capacity_bytes == 0 { self.encoder.next_copy_byte_demand(source)? } else { 0 };
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() })
    }

    fn verify_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let genesis = self.genesis.as_ref().filter(|value| value.matches_source(cx)).ok_or_else(stale)?;
        let request = self.admission.request().ok_or_else(stale)?;
        request.check_step_authority(cx).map_err(member_admission_diagnostic)?;
        if cx.should_yield() { return Ok(()); }
        let pages = request.pages.as_ref().ok_or_else(stale)?;
        let source = MemberGenesisEnvelopeSource { schema: self.schema, expected: request.expected(), owner: request.owner().ok_or_else(mismatch)?, initial_pack: genesis.genesis().pack() };
        let capacity = self.encoder.next_capacity_byte_demand(source).ok_or_else(mismatch)?;
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_capacity_bytes: capacity,
            maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes.min(COMPARE_BYTES).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX)),
            maximum_release_bytes: 0,
            maximum_depth: 1,
        };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), RetirementDemand { capacity_bytes: capacity, depth: 1, ..Default::default() }) { return Ok(()); }
        let mut bytes = [0; COMPARE_BYTES];
        let mut compared = self.compared;
        let mut verified = false;
        let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
            let progress = self.encoder.encode_step(source, &mut bytes, grant)?;
            let receipt = RetainedCloneProgress {
                copied_items: usize::from(progress.processed_bytes != 0 || progress.retained_capacity_bytes != 0),
                copied_bytes: progress.processed_bytes,
                retained_capacity_bytes: progress.retained_capacity_bytes,
                ..Default::default()
            };
            if receipt.copied_items == 0 { return Ok(RetainedCloneStep::Progress(receipt)); }
            let work = progress.processed_bytes.max(1) as u64;
            if !effect.performed(work)? { return Err(mismatch().with_retained_progress(receipt)); }
            for byte in &bytes[..progress.written_bytes] {
                if pages.byte_at(compared) != Some(*byte) { return Err(mismatch().with_retained_progress(receipt)); }
                compared += 1;
            }
            if progress.complete && compared != pages.byte_count() { return Err(mismatch().with_retained_progress(receipt)); }
            verified = progress.complete;
            Ok(RetainedCloneStep::Progress(receipt))
        })? else { return Ok(()); };
        receive_member_close_performed(cx, result, performed)?;
        self.compared = compared;
        self.verified = verified;
        Ok(())
    }

    pub fn admit_source(&mut self, parent: &OriginalCallerSourceParent, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.verified {
            self.verify_step(cx)?;
            return Ok(false);
        }
        if !self.encoder.terminal_is_empty() {
            self.close_encoder(cx)?;
            return Ok(false);
        }
        self.admission.admit_source(parent, cx)
    }

    fn validate_transfer(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.verified || !self.encoder.terminal_is_empty() || self.admission.request().is_none() || self.genesis.as_ref().is_none_or(|value| !value.matches_source(cx)) { return Err(stale().into()); }
        Ok(self.admission.source_loan.as_ref().ok_or_else(stale)?.validate_context(cx)?)
    }

    pub fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate_transfer(cx)?;
        self.admission.request().expect("validated original member request").check_step_authority(cx).map_err(|error| member_admission_diagnostic(error).into())
    }

    pub fn take_rejected_request(&mut self, cx: &StepContext<'_>) -> Result<(MemberOpenRequest, OriginalCallerSourceLoan), OriginalTurnFailure> {
        self.validate_transfer(cx)?;
        Ok((self.admission.request.take().expect("validated original member request"), self.admission.source_loan.take().expect("validated original member Source loan")))
    }

    pub fn take(&mut self, cx: &StepContext<'_>) -> Result<(MemberOpenRequest, OriginalCallerSourceLoan, AdmittedArtifactGenesis<P>), OriginalTurnFailure> {
        let (request, source_loan) = self.take_rejected_request(cx)?;
        let genesis = self.genesis.take().expect("validated original typed genesis").into_admitted();
        Ok((request, source_loan, genesis))
    }

    fn close_encoder(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let demand = RetirementDemand { release_bytes: self.encoder.next_close_byte_demand(), depth: 1, ..Default::default() };
        close_original_effect_step(cx, demand, |effect| {
            let result = self.encoder.close_granted(effect.grant()).map_err(Into::into);
            RetirementPollExit::settle(effect, result)
        })?;
        Ok(())
    }

    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.encoder.terminal_is_empty() { return Ok(RetirementDemand { release_bytes: self.encoder.next_close_byte_demand(), depth: 1, ..Default::default() }); }
        if !self.admission.terminal_is_empty() { return self.admission.retirement_demands(body); }
        if let Some(ticket) = self.retirement.as_ref() { return factory_ticket_demands(ticket, body); }
        Ok(if self.genesis.is_some() { RetirementDemand { capacity_bytes: owned_retirement_birth_bytes::<OriginalEncodedArtifactGenesis<P>>(), depth: 1, ..Default::default() } } else { RetirementDemand::default() })
    }

    pub fn close_step(&mut self, parent: &OriginalCallerSourceParent, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.genesis.as_ref().is_some_and(|value| !value.matches_source(cx)) { return Err(stale().into()); }
        if !self.encoder.terminal_is_empty() { return self.close_encoder(cx); }
        if !self.admission.terminal_is_empty() { self.admission.close_step(parent, cx)?; return Ok(()); }
        if self.terminal_is_empty() { return Ok(()); }
        let demand = self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
        close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_some() { return close_factory_ticket(&mut self.retirement, effect.grant().maximum_copy_bytes, effect); }
            let outcome = admit_owned_retirement(&mut self.genesis, effect);
            let result = outcome.result.map(|installed| {
                RetainedCloneStep::Progress(installed.map_or_else(RetainedCloneProgress::default, |(ticket, receipt)| {
                    self.retirement = Some(ticket);
                    receipt
                }))
            }).map_err(Into::into);
            RetirementPollExit::settle(effect, result)
        })?;
        Ok(())
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.encoder.terminal_is_empty() && self.admission.terminal_is_empty() && self.genesis.is_none() && self.retirement.is_none()
    }
}

impl<P: RetireOwned + Sync> Drop for MemberGenesisSourceAdmission<P> {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(), "local member admission retains its exact original owners until paid close");
    }
}
