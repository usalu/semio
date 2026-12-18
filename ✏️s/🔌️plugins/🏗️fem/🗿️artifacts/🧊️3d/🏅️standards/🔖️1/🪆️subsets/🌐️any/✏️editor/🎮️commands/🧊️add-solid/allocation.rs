//! 🪙️ Original Source allocation state for one minted footprint identity.
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value::native_encoding::{NativeEncodeAllocationOutcome, NativeEncodeAllocationProgress, NativeEncodeControl};

/// 🧳️ Retains the physical string and both original allocation callback owners.
pub struct IdentityAllocation {
    bytes: [u8; 18],
    value: Option<String>,
    actual: Option<usize>,
    progress: Option<NativeEncodeAllocationProgress>,
    outcome: Option<NativeEncodeAllocationOutcome>,
    issuer: Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity>,
    reported: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_allocation_preserves_exact_minted_bytes() {
        let mut owner = IdentityAllocation::new(*b"v-fe0d6eac65b0099c").unwrap();
        let mut observer = |_| true;
        let mut control = NativeEncodeControl::new(1024, &mut observer);
        assert!(owner.advance(&mut control, &mut Default::default()).is_err());
        assert_eq!(owner.successful_value(), None);
        assert!(IdentityAllocation::new(*b"v-FE0D6EAC65B0099C").is_err());
    }
}

impl IdentityAllocation {
    /// 🌱️ Binds fixed canonical bytes before the original Source allocation begins.
    pub fn new(bytes: [u8; 18]) -> Result<Self, ValueError> {
        if bytes[..2] != *b"v-" || !bytes[2..].iter().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid footprint identity bytes"));
        }
        Ok(Self { bytes, value: None, actual: None, progress: None, outcome: None, issuer: None, reported: false })
    }

    /// ⏭️ Advances the original quote or allocation once, retaining every callback outcome.
    pub fn advance(&mut self, control: &mut NativeEncodeControl<'_>, physical: &mut semio_framework_value::retained_clone::RetainedCloneProgress) -> Result<bool, ValueError> {
        self.bind_source(control)?;
        if self.outcome.is_some() { return Ok(true); }
        if self.progress.as_ref().is_some_and(NativeEncodeAllocationProgress::operation_started) {
            if !control.settle_allocation_progress(self.progress.as_mut().expect("pending allocation"), self.actual)? { return Ok(false); }
            match self.progress.take().expect("settled allocation").into_outcome() {
                Ok(outcome) => self.outcome = Some(outcome),
                Err(progress) => { self.progress = Some(progress); return Err(ValueError::invariant("allocation settlement remains pending")); }
            }
            return Ok(true);
        }
        if !control.prepare_work(1)? { return Ok(false); }
        let mut performed = false;
        let bytes = self.bytes;
        let value = &mut self.value;
        macro_rules! allocate { () => { &mut |actual: &mut Option<usize>, _| {
            performed = true;
            let mut backing = semio_framework_value_control_contract::allocation::backing::allocate_exact_vector::<u8>(bytes.len())?;
            backing.extend_from_slice(&bytes);
            *actual = Some(backing.capacity());
            *value = Some(String::from_utf8(backing).expect("canonical identity is ASCII"));
            Ok(true)
        } }; }
        let result = if self.progress.is_some() {
            control.continue_allocation_effect(&mut self.actual, &mut self.progress, allocate!())
        } else {
            control.allocate_effect(bytes.len(), &mut self.actual, &mut self.progress, allocate!())
        };
        if !self.reported { if let Some(actual) = self.actual { physical.retained_capacity_bytes = actual; self.reported = true; } }
        match result {
            Ok(outcome) => self.outcome = outcome,
            Err(error) => { if performed { control.commit_work(1)?; } else { control.cancel_work()?; } return Err(error); }
        }
        if performed { control.commit_work(1)?; } else { control.cancel_work()?; }
        Ok(self.outcome.is_some())
    }

    /// 📬️ Exposes the exact settled result without dropping its refusal owner.
    pub fn settled(&self) -> Option<&NativeEncodeAllocationOutcome> { self.outcome.as_ref() }

    /// ♻️ Settles the original allocation callbacks without starting an unborn allocation.
    pub fn cancel_pending(&mut self, control: &mut NativeEncodeControl<'_>) -> Result<bool, ValueError> {
        self.bind_source(control)?;
        let Some(progress) = self.progress.as_mut() else { return Ok(true); };
        if !control.recover_allocation_quotes(progress)? || !control.settle_allocation_progress(progress, self.actual)? { return Ok(false); }
        match self.progress.take().expect("settled allocation").into_outcome() {
            Ok(outcome) => self.outcome = Some(outcome),
            Err(progress) => { self.progress = Some(progress); return Err(ValueError::invariant("allocation cancellation remains pending")); }
        }
        Ok(true)
    }

    /// 📬️ Borrows the successful value while its original allocation remains owned here.
    pub fn successful_value(&self) -> Option<&str> {
        let outcome = self.outcome.as_ref()?;
        if !outcome.admitted || outcome.primary.is_some() || outcome.forwarded_quote.is_some() || outcome.scoped_quote.is_some() || outcome.extent_refusal.is_some() || outcome.forwarded_refusal.is_some() || outcome.scoped_refusal.is_some() { return None; }
        self.value.as_deref()
    }

    /// 📏️ Quotes the two actual string slots required for an owned transfer.
    pub fn transfer_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.successful_value().is_none() { return Err(ValueError::invariant("footprint identity allocation is not settled")); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<String>>(), depth: 1, ..Default::default() })
    }

    /// 📤️ Moves the original string only under the caller's funded effect.
    pub fn transfer_into(&mut self, output: &mut Option<String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneStep, ValueError> {
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            if effect.work_source_turn().map(|turn| turn.issuer()) != self.issuer || self.issuer.is_none() { return Err(ValueError::invariant("footprint identity transfer Source differs")); }
            if output.is_some() { return Err(ValueError::invariant("footprint identity destination is occupied")); }
            let demand = self.transfer_demand()?;
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint identity transfer exceeded its Work")); }
            *output = self.value.take();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run();
        semio_framework_value::RetainedWorkOutcome { result, work }
    }

    /// 📤️ Returns settled physical and callback owners for original-effect retirement.
    pub fn return_owners_into(&mut self, value: &mut Option<String>, outcome: &mut Option<NativeEncodeAllocationOutcome>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneStep, ValueError> {
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            if self.progress.is_some() || value.is_some() || outcome.is_some() || self.value.is_none() && self.outcome.is_none() { return Err(ValueError::invariant("footprint identity return requires settled owners and empty slots")); }
            if effect.work_source_turn().map(|turn| turn.issuer()) != self.issuer || self.issuer.is_none() { return Err(ValueError::invariant("footprint identity return Source differs")); }
            let demand = semio_framework_value::RetirementDemand { copy_bytes: 2 * (std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<NativeEncodeAllocationOutcome>>()), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint identity return exceeded its Work")); }
            *value = self.value.take(); *outcome = self.outcome.take();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run();
        semio_framework_value::RetainedWorkOutcome { result, work }
    }

    fn bind_source(&mut self, control: &NativeEncodeControl<'_>) -> Result<(), ValueError> {
        let issuer = control.source_witness().ok_or_else(|| ValueError::invariant("footprint identity requires its original Source"))?.identity().issuer();
        if self.issuer.is_some_and(|prior| prior != issuer) { return Err(ValueError::invariant("footprint identity Source differs")); }
        self.issuer = Some(issuer);
        Ok(())
    }
}
