//! 🧷️ Attaches a cold-pair witness to one exact resident archive load.
use super::cold_authority::ColdPairLoadingLease;
use super::requests::ActivationLease;
use semio_framework::kernel::ActorInstanceLifetime;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};

/// 🧊️ Keeps the paid witness until original-source retirement.
pub struct ColdArchiveAttachment { lease: Option<ColdPairLoadingLease>, issuer: Option<ActivationLease>, lifetime: Option<ActorInstanceLifetime> }

impl ColdArchiveAttachment {
    pub const fn empty() -> Self { Self { lease: None, issuer: None, lifetime: None } }
    pub fn is_empty(&self) -> bool { self.lease.is_none() && self.issuer.is_none() && self.lifetime.is_none() }

    /// 📥️ Transfers a matching witness only after validating the exact resident owner and source.
    pub fn attach(&mut self, input: &mut Option<ColdPairLoadingLease>, operation: u64, lifetime: ActorInstanceLifetime, live: Option<ActorInstanceLifetime>, resident: &ActivationLease, issuer: &ActivationLease, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.lease.is_some() || !resident.matches(issuer) || input.as_ref().and_then(|lease| lease.operation(lifetime, live, cx)) != Some(operation) {
            return Err(ValueError::invariant("cold pair witness does not match the resident archive load").into());
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<ColdPairLoadingLease>>() + std::mem::size_of::<Option<ActivationLease>>() + std::mem::size_of::<Option<ActorInstanceLifetime>>(), ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        self.issuer = Some(issuer.clone());
        self.lifetime = Some(lifetime);
        self.lease = input.take();
        Ok(true)
    }

    /// 🔒️ Revalidates the live activation, pair and original Source before each plan step.
    pub fn operation(&self, instance: u32, resident: &ActivationLease, cx: &StepContext<'_>) -> Option<u64> {
        if !self.issuer.as_ref().is_some_and(|issuer| resident.matches(issuer)) { return None; }
        let lifetime = self.lifetime?;
        if lifetime.instance_id != instance { return None; }
        self.lease.as_ref()?.operation(lifetime, Some(lifetime), cx)
    }

    /// ♻️ Returns the witness to its original Source before the archive owner closes.
    pub fn close(&mut self, resident: &ActivationLease, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(lease) = self.lease.as_mut() else { return Ok(self.is_empty()); };
        if !self.issuer.as_ref().is_some_and(|issuer| issuer.same_owner(resident)) {
            return Err(ValueError::invariant("cold archive activation owner must outlive attachment retirement").into());
        }
        if !lease.release_source(cx)? { return Ok(false); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<ColdPairLoadingLease>>() + std::mem::size_of::<Option<ActivationLease>>() + std::mem::size_of::<Option<ActorInstanceLifetime>>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        self.lease = None;
        self.issuer = None;
        self.lifetime = None;
        Ok(true)
    }
}
impl Drop for ColdArchiveAttachment {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.is_empty(), "cold archive attachment requires original retirement"); }
}
