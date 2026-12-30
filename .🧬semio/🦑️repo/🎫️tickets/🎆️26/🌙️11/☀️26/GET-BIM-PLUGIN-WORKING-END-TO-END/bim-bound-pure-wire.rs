//! 🧷️ Donates the actual decoded PureCommand buffer into its original exchange owner.
use super::{AppCommand, DecodedAppCommandOwner, OriginalPureWireLease};
use semio_framework_job::{OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionFailure, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::NativeAllocationIdentity;
use std::mem::size_of;

#[derive(Clone, Copy)]
struct BoundIdentity { source: OriginalSourceBinding, decoder: (NativeAllocationIdentity, u64), owner: u64 }
semio_framework_value::artifact_retire_leaf!(BoundIdentity);

/// 🪪️ A shared immutable wire bound to its actual decoded owner and receiving recipient.
#[derive(semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct BoundOriginalPureWire { lease: OriginalPureWireLease, identity: BoundIdentity }
impl BoundOriginalPureWire {
    pub fn bytes(&self) -> &[u8] { self.lease.bytes() }
    fn validate(&self, owner: &DecodedAppCommandOwner, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.identity.source.matches(cx) || cx.native_receiving_identity() != Some(self.identity.decoder) || owner.pure_wire_identity != Some(self.identity.owner) || !matches!(owner.command.as_ref(), Some(AppCommand::PureCommand { .. })) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "pure wire changed its original owner, source or recipient").into());
        }
        Ok(())
    }
}

/// 🪪️ The original owner preclaim also owns the only construction and recovery frame.
pub struct OriginalPureWirePreclaim {
    source: OriginalSourceBinding,
    owner: u64,
    admission: OriginalConstructionAdmission,
    failure: Option<OriginalConstructionFailure>,
    closing: bool,
    released: bool,
}
type PureWirePreclaimFields = (OriginalSourceBinding, (u64, (OriginalConstructionAdmission, (Option<OriginalConstructionFailure>, (bool, bool)))));
impl semio_framework_value::retirement::RetireOwned for OriginalPureWirePreclaim {
    type RetirementCursor = <PureWirePreclaimFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { self.released && self.admission.terminal_is_empty() && semio_framework_value::retirement::RetireOwned::retirement_ready(&self.failure) }
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::RetireOwned::retirement_seed((self.source, (self.owner, (self.admission, (self.failure, (self.closing, self.released))))))
    }
    fn controlled_retirement_supported() -> bool { <PureWirePreclaimFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}
impl OriginalPureWirePreclaim {
    fn validate_source(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(ValueError::invariant("pure wire changed its original source").into()); }
        Ok(())
    }
    fn validate_owner(&self, owner: &DecodedAppCommandOwner, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate_source(cx)?;
        if owner.pure_wire_identity != Some(self.owner) || !matches!(owner.command.as_ref(), Some(AppCommand::PureCommand { .. })) {
            return Err(ValueError::invariant("pure wire changed its decoded owner").into());
        }
        Ok(())
    }
    pub fn validate_retirement(&self, owner: &DecodedAppCommandOwner, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.validate_source(cx)?;
        if !self.released { self.validate_owner(owner, cx)?; }
        Ok(())
    }
    /// ♻️ Returns the exact native continuation and then releases its decoded-owner lock.
    pub fn retire_step(&mut self, owner: &mut DecodedAppCommandOwner, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate_source(cx)?;
        if self.released { return Ok(true); }
        self.validate_owner(owner, cx)?;
        if !self.closing {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); self.closing = true; return Ok(false)
        }
        if self.admission.failure_untaken() { self.admission.take_failure_into_step(&mut self.failure, cx)?; return Ok(false); }
        if !self.admission.terminal_is_empty() { self.admission.retire_interrupted_step(cx)?; return Ok(false); }
        let progress = RetainedCloneProgress { copied_items: 2, copied_bytes: size_of::<Option<u64>>() + size_of::<bool>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() < 2 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(2); owner.pure_wire_identity = None; self.released = true;
        Ok(true)
    }
}

impl DecodedAppCommandOwner {
    /// 🎟️ Reserves this exact owner and caller before the construction can span turns.
    pub fn reserve_original_pure_wire(&mut self, output: &mut Option<OriginalPureWirePreclaim>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(claim) = output.as_ref() { claim.validate_owner(self, cx)?; return Ok(true); }
        if self.pure_wire_identity.is_some() || !matches!(self.command.as_ref(), Some(AppCommand::PureCommand { .. })) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "decoded owner cannot issue this pure wire").into());
        }
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let bytes = size_of::<Option<u64>>() + size_of::<Option<OriginalPureWirePreclaim>>();
        let work = u64::try_from(bytes).ok().and_then(|value| value.checked_add(2)).ok_or_else(|| ValueError::invariant("pure wire preclaim work overflow"))?;
        let progress = RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let owner = NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |value| value.checked_add(1)).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "pure wire owner identities exhausted"))?;
        let source = OriginalSourceBinding::borrow(cx);
        cx.consume_retained(progress)?; cx.consume_fuel(work);
        self.pure_wire_identity = Some(owner);
        *output = Some(OriginalPureWirePreclaim { source, owner, admission: Default::default(), failure: None, closing: false, released: false });
        Ok(true)
    }

    /// 📥️ Moves this exact preclaimed PureCommand Vec into an exchange slot through native construction.
    pub fn admit_original_pure_wire(&mut self, claim: &mut OriginalPureWirePreclaim, output: &mut Option<BoundOriginalPureWire>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if claim.closing || claim.released { return Err(ValueError::invariant("pure wire admission is closing").into()); }
        claim.validate_owner(self, cx)?;
        if let Some(wire) = output.as_ref() { wire.validate(self, cx)?; }
        let source = claim.source; let owner = claim.owner;
        let quote = OriginalPureWireLease::admission_demand()?;
        let copy = quote.copy_bytes.checked_add(2 * size_of::<Vec<u8>>()).ok_or_else(|| ValueError::invariant("pure wire admission quote overflow"))?;
        let demand = OriginalConstructionDemand { items: 2, copy_bytes: copy, capacity_bytes: quote.capacity_bytes, release_bytes: quote.release_bytes, depth: quote.depth };
        let work = OriginalPureWireLease::admission_work_demand().checked_add(1).ok_or_else(|| ValueError::invariant("pure wire admission work overflow"))?;
        semio_framework_job::admit_original_construction_settled(cx, &mut claim.admission, output, demand, work, |scope, actual| {
            let Some(recipient) = scope.retirement_recipient_identity() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("pure wire requires the native recipient")), work: 0 }; };
            let decoder = (scope.ledger_identity(), recipient);
            let Some(AppCommand::PureCommand { command, .. }) = self.command.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::InvalidValue, "decoded owner is not a PureCommand")), work: 0 }; };
            let original = std::mem::take(command);
            let turn = OriginalPureWireLease::admit(original, false, scope.retained_grant(), actual);
            match turn.result {
                Ok((lease, progress)) => {
                    let progress = RetainedCloneProgress { copied_items: progress.copied_items + 1, copied_bytes: progress.copied_bytes + size_of::<Vec<u8>>(), ..progress };
                    RetainedWorkOutcome { result: Ok((BoundOriginalPureWire { lease, identity: BoundIdentity { source, decoder, owner } }, progress)), work: turn.work + 1 }
                }
                Err((error, original)) => {
                    *command = original;
                    let progress = RetainedCloneProgress { copied_items: 2, copied_bytes: 2 * size_of::<Vec<u8>>(), ..Default::default() };
                    RetainedWorkOutcome { result: Err(error.with_retained_progress(progress)), work: turn.work + 2 }
                }
            }
        })
    }
}
