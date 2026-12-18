//! 💍️ Funded custody of one authored footprint identity ring.
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneProgress, RetainedCloneStep};
use std::mem::{ManuallyDrop, size_of};

/// 🧳️ Holds an exact-capacity sequence until an original-effect transfer.
pub struct IdentitySequence<T> { issuer: OriginalSourceTurnIssuerIdentity, values: ManuallyDrop<Option<Vec<T>>>, target: usize }

/// 💍️ Owns one ring of authored IDs.
pub type IdentityRing = IdentitySequence<String>;
/// 🗂️ Owns the outline and opening rings in authored order.
pub type IdentityRingDirectory = IdentitySequence<Vec<String>>;

/// 🪪️ Carries an owned value together with the Source that funded it.
pub struct SourceOwned<T> { issuer: OriginalSourceTurnIssuerIdentity, value: ManuallyDrop<Option<T>> }
impl<T> SourceOwned<T> {
    pub(super) fn new(issuer: OriginalSourceTurnIssuerIdentity, value: T) -> Self { Self { issuer, value: ManuallyDrop::new(Some(value)) } }

    /// 📥️ Moves an existing original value into its Source-bound owner under a paid effect.
    pub(super) fn receive_into(source: &mut T, replacement: &mut Option<T>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("footprint input has no original Source"))?.issuer();
            if replacement.is_none() || output.is_some() { return Err(ValueError::invariant("footprint input transfer slots differ")); }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<T>() + size_of::<Option<Self>>() + size_of::<Option<T>>(), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint input transfer exceeded its Work")); }
            let original = std::mem::replace(source, replacement.take().expect("funded replacement"));
            *output = Some(Self::new(issuer, original));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run(); RetainedWorkOutcome { result, work }
    }

    /// 👁️ Borrows the retained original without moving its backing.
    pub fn get(&self) -> Option<&T> { self.value.as_ref() }

    /// 📤️ Returns the actual value to its original Source for controlled retirement.
    pub fn return_into(&mut self, output: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            if self.value.is_none() || output.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(ValueError::invariant("footprint value return Source or destination differs")); }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<T>>(), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint value return exceeded its Work")); }
            *output = self.value.take();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run(); RetainedWorkOutcome { result, work }
    }
}
impl<T> Drop for SourceOwned<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.value.is_none(), "Source-owned identity requires funded transfer"); }
}

impl<T> Drop for IdentitySequence<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.values.is_none(), "footprint ring requires original-effect return"); }
}

impl<T> IdentitySequence<T> {
    /// 🌱️ Allocates the ring directory only after its original Source funds the exact backing.
    pub fn admit_into(target: usize, issuer: OriginalSourceTurnIssuerIdentity, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            if output.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(issuer) { return Err(ValueError::invariant("footprint ring admission Source or destination differs")); }
            let bytes = semio_framework_value_control_contract::allocation::backing::exact_vector_bytes::<T>(target)?;
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Self>>(), capacity_bytes: bytes, depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint ring admission exceeded its Work")); }
            if effect.actual().is_some() { return Err(ValueError::invariant("footprint ring allocation marker is occupied")); }
            *effect.actual() = Some(0);
            let values = semio_framework_value_control_contract::allocation::backing::allocate_exact_vector::<T>(target)?;
            *effect.actual() = Some(bytes);
            *output = Some(Self { issuer, values: ManuallyDrop::new(Some(values)), target });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: bytes, ..Default::default() }))
        };
        let result = run(); RetainedWorkOutcome { result, work }
    }

    /// 📥️ Moves an item only when its originating Source matches the directory and effect.
    pub fn push_owned(&mut self, input: &mut Option<SourceOwned<T>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            let values = self.values.as_mut().ok_or_else(|| ValueError::invariant("footprint sequence was returned"))?;
            let source = input.as_ref().ok_or_else(|| ValueError::invariant("footprint source item is absent"))?;
            if source.issuer != self.issuer || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || source.value.is_none() || values.len() >= self.target { return Err(ValueError::invariant("footprint source item differs")); }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<SourceOwned<T>>>() + size_of::<T>() + size_of::<usize>(), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint sequence insertion exceeded its Work")); }
            let mut source = input.take().expect("funded source item");
            values.push(source.value.take().expect("funded source value"));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run(); RetainedWorkOutcome { result, work }
    }

    /// 📤️ Returns a complete sequence with its original Source identity attached.
    pub fn return_owned(&mut self, output: &mut Option<SourceOwned<Vec<T>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            let values = self.values.as_ref().ok_or_else(|| ValueError::invariant("footprint sequence was returned"))?;
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || output.is_some() || values.len() != self.target { return Err(ValueError::invariant("footprint sequence is not complete")); }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Vec<T>>>() + size_of::<Option<SourceOwned<Vec<T>>>>(), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint sequence return exceeded its Work")); }
            *output = Some(SourceOwned::new(self.issuer, self.values.take().expect("funded sequence")));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run(); RetainedWorkOutcome { result, work }
    }

    /// 📤️ Returns the actual ring for publication or controlled cancellation retirement.
    pub fn return_into(&mut self, complete: bool, output: &mut Option<Vec<T>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let mut work = 0;
        let mut run = || -> Result<_, ValueError> {
            let values = self.values.as_ref().ok_or_else(|| ValueError::invariant("footprint ring was returned"))?;
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || output.is_some() || complete && values.len() != self.target { return Err(ValueError::invariant("footprint ring return differs")); }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<Vec<T>>>(), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let admitted = effect.performed(1)?; work = 1;
            if !admitted { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "footprint ring return exceeded its Work")); }
            *output = self.values.take();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        };
        let result = run(); RetainedWorkOutcome { result, work }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

    #[test]
    fn identity_ring_requires_its_funded_original_source() {
        let stock = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
        let mut bank = EffectBank::new(Wallet::new(stock, 64));
        let mut foreign = EffectBank::new(Wallet::new(stock, 64));
        let issuer = bank.source_witness().identity().issuer();
        let mut ring = None;
        let mut denied = stock; denied.maximum_copy_bytes = 0;
        let step = bank.run_outcome(denied, 1, |effect| IdentityRing::admit_into(0, issuer, &mut ring, effect));
        assert_eq!(step.result.unwrap().progress(), Default::default());
        assert!(ring.is_none());
        assert_eq!(bank.take_admitted(), None);
        let wrong = foreign.run_outcome(stock, 1, |effect| IdentityRing::admit_into(0, issuer, &mut ring, effect));
        assert!(wrong.result.is_err());
        assert_eq!(foreign.take_admitted(), None);
        let grant = bank.wallet().within(stock);
        let born = bank.run_outcome(grant, 1, |effect| IdentityRing::admit_into(0, issuer, &mut ring, effect));
        let progress = born.result.unwrap().progress();
        assert_eq!(bank.take_admitted(), Some(true));
        bank.post(progress, grant, (0, 0));
        let mut returned = None;
        let grant = bank.wallet().within(stock);
        let done = bank.run_outcome(grant, 1, |effect| ring.as_mut().unwrap().return_into(true, &mut returned, effect));
        let progress = done.result.unwrap().progress();
        assert_eq!(bank.take_admitted(), Some(true));
        bank.post(progress, grant, (0, 0));
        assert!(returned.unwrap().is_empty());
        drop(ring);
        let mut directory = None;
        let grant = bank.wallet().within(stock);
        let born = bank.run_outcome(grant, 1, |effect| IdentityRingDirectory::admit_into(0, issuer, &mut directory, effect));
        let progress = born.result.unwrap().progress();
        assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, (0, 0));
        let mut returned = None;
        let grant = bank.wallet().within(stock);
        let done = bank.run_outcome(grant, 1, |effect| directory.as_mut().unwrap().return_into(true, &mut returned, effect));
        let progress = done.result.unwrap().progress();
        assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, (0, 0));
        assert!(returned.unwrap().is_empty());
        drop(directory);
        let mut item = SourceOwned::new(issuer, String::new());
        let mut returned = None;
        let wrong = foreign.run_outcome(stock, 1, |effect| item.return_into(&mut returned, effect));
        assert!(wrong.result.is_err()); assert_eq!(foreign.take_admitted(), None); assert!(returned.is_none());
        let grant = bank.wallet().within(stock);
        let done = bank.run_outcome(grant, 1, |effect| item.return_into(&mut returned, effect));
        let progress = done.result.unwrap().progress();
        assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, (0, 0));
        assert!(returned.unwrap().is_empty());
    }

    #[test]
    fn original_payload_receipt_preserves_input_until_funded() {
        let stock = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 8 };
        let mut bank = EffectBank::new(Wallet::new(stock, 32));
        let mut source = 41usize; let mut replacement = Some(0usize); let mut owned = None;
        let mut denied = stock; denied.maximum_copy_bytes = 0;
        let turn = bank.run_outcome(denied, 1, |effect| SourceOwned::receive_into(&mut source, &mut replacement, &mut owned, effect));
        assert_eq!(turn.result.unwrap().progress(), Default::default());
        assert_eq!((source, replacement), (41, Some(0))); assert!(owned.is_none()); assert_eq!(bank.take_admitted(), None);
        let grant = bank.wallet().within(stock);
        let turn = bank.run_outcome(grant, 1, |effect| SourceOwned::receive_into(&mut source, &mut replacement, &mut owned, effect));
        let progress = turn.result.unwrap().progress(); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, (0, 0));
        assert_eq!(source, 0); assert_eq!(replacement, None); assert_eq!(owned.as_ref().and_then(SourceOwned::get), Some(&41));
        let mut returned = None; let grant = bank.wallet().within(stock);
        let turn = bank.run_outcome(grant, 1, |effect| owned.as_mut().unwrap().return_into(&mut returned, effect));
        let progress = turn.result.unwrap().progress(); assert_eq!(bank.take_admitted(), Some(true)); bank.post(progress, grant, (0, 0));
        assert_eq!(returned, Some(41)); drop(owned);
    }
}
