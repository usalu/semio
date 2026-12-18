//! 🧵️ Original-Source assembly of a complete authored footprint identity directory.
use super::ring::{IdentityRing, IdentityRingDirectory, SourceOwned};
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, ValueError};
use semio_framework_value::retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneStep};

/// 🧳️ Holds the resident directory, current ring and any ring awaiting insertion.
pub struct IdentityAggregate {
    issuer: OriginalSourceTurnIssuerIdentity,
    count: usize,
    completed: usize,
    directory: Option<IdentityRingDirectory>,
    ring: Option<IdentityRing>,
    pending_ring: Option<SourceOwned<Vec<String>>>,
    admitted: bool,
    closing: bool,
}

impl IdentityAggregate {
    /// 🌱️ Binds the exact Source and authored ring count without allocating.
    pub fn new(issuer: OriginalSourceTurnIssuerIdentity, count: usize) -> Result<Self, ValueError> {
        if count == 0 { return Err(ValueError::invariant("footprint requires its outline ring")); }
        Ok(Self { issuer, count, completed: 0, directory: None, ring: None, pending_ring: None, admitted: false, closing: false })
    }

    /// 🌱️ Admits the outer directory with its actual original backing.
    pub fn admit_directory(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.admitted || self.closing { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint directory admission is closed")), work: 0 }; }
        let turn = IdentityRingDirectory::admit_into(self.count, self.issuer, &mut self.directory, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.admitted = true; }
        turn
    }

    /// 💍️ Admits the next outline or opening without touching prior rings.
    pub fn admit_ring(&mut self, width: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.closing || self.directory.is_none() || self.ring.is_some() || self.pending_ring.is_some() || self.completed >= self.count || width < 3 && (self.completed == 0 || width != 0) {
            return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint ring admission differs")), work: 0 };
        }
        IdentityRing::admit_into(width, self.issuer, &mut self.ring, effect)
    }

    /// 📥️ Transfers one Source-owned identity into the current ring.
    pub fn push_identity(&mut self, value: &mut Option<SourceOwned<String>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        match self.ring.as_mut() {
            Some(ring) if !self.closing && self.pending_ring.is_none() => ring.push_owned(value, effect),
            _ => RetainedWorkOutcome { result: Err(ValueError::invariant("footprint has no accepting ring")), work: 0 },
        }
    }

    /// 📤️ Seals one completed ring or transfers the previously sealed ring into the directory.
    pub fn seal_ring(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.closing { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint aggregate is closing")), work: 0 }; }
        if self.pending_ring.is_none() {
            return match self.ring.as_mut() {
                Some(ring) => ring.return_owned(&mut self.pending_ring, effect),
                None => RetainedWorkOutcome { result: Err(ValueError::invariant("footprint has no ring to seal")), work: 0 },
            };
        }
        let Some(directory) = self.directory.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint directory is absent")), work: 0 }; };
        let turn = directory.push_owned(&mut self.pending_ring, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.ring = None; self.completed += 1; }
        turn
    }

    /// 📬️ Returns the full directory with Source provenance once every ring has been inserted.
    pub fn finish(&mut self, output: &mut Option<SourceOwned<Vec<Vec<String>>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if self.closing || self.completed != self.count || self.ring.is_some() || self.pending_ring.is_some() { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint directory is incomplete")), work: 0 }; }
        let Some(directory) = self.directory.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint directory is absent")), work: 0 }; };
        let turn = directory.return_owned(output, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.directory = None; }
        turn
    }

    /// ♻️ Stops new births before returning each actual retained owner.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// ♻️ Returns a sealed but not yet inserted ring for controlled original retirement.
    pub fn cancel_pending_ring(&mut self, output: &mut Option<Vec<String>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if !self.closing { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint aggregate is not closing")), work: 0 }; }
        let Some(pending) = self.pending_ring.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint pending ring is absent")), work: 0 }; };
        let turn = pending.return_into(output, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.pending_ring = None; self.ring = None; }
        turn
    }

    /// ♻️ Returns the current partial ring for controlled original retirement.
    pub fn cancel_ring(&mut self, output: &mut Option<Vec<String>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if !self.closing || self.pending_ring.is_some() { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint pending ring must return first")), work: 0 }; }
        let Some(ring) = self.ring.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint ring is absent")), work: 0 }; };
        let turn = ring.return_into(false, output, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.ring = None; }
        turn
    }

    /// ♻️ Returns the actual partial directory after its current ring has been returned.
    pub fn cancel_directory(&mut self, output: &mut Option<Vec<Vec<String>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        if !self.closing || self.ring.is_some() || self.pending_ring.is_some() { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint ring must return first")), work: 0 }; }
        let Some(directory) = self.directory.as_mut() else { return RetainedWorkOutcome { result: Err(ValueError::invariant("footprint directory is absent")), work: 0 }; };
        let turn = directory.return_into(false, output, effect);
        if matches!(&turn.result, Ok(RetainedCloneStep::Complete(_))) { self.directory = None; }
        turn
    }

    /// 🪫️ Reports whether every backing has been transferred or returned.
    pub fn terminal_is_empty(&self) -> bool { self.directory.is_none() && self.ring.is_none() && self.pending_ring.is_none() }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkPoll, RetirementDemand};
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value_testing_allocator::observe_retirement_allocations;
    use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

    pub(crate) fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 512, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 } }
    pub(crate) fn turn(bank: &mut EffectBank, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError>) -> RetainedCloneStep {
        let grant = bank.wallet().within(stock());
        let ((poll, _), heap) = observe_retirement_allocations(|| bank.run(grant, 1, |effect| RetainedWorkPoll::Complete(operation(effect))));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous original effect stayed pending"); };
        let step = turn.result.unwrap();
        let admitted = bank.take_admitted();
        if turn.work != 0 { assert_eq!(admitted, Some(true)); } else { assert_eq!(admitted, None); }
        bank.post(step.progress(), grant, heap);
        step
    }
    pub(crate) fn close<T: semio_framework_value::retirement::RetireOwned>(bank: &mut EffectBank, value: T) {
        let mut owner = ControlledRetirement::retain(value);
        for _ in 0..1024 {
            if owner.terminal_is_empty() { return; }
            assert!(!owner.requires_original_birth());
            let demand = owner.next_demand(4096).unwrap();
            let units = ErasedSnapshotRetirement::next_computational_work(&owner, 4096).unwrap();
            let grant = bank.wallet().within(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth });
            let ((poll, _), heap) = observe_retirement_allocations(|| bank.run(grant, units, |effect| owner.step(4096, effect)));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("original retirement remained pending"); };
            let step = turn.result.unwrap(); let admitted = bank.take_admitted();
            if turn.work != 0 { assert_eq!(admitted, Some(true)); } else { assert_eq!(admitted, None); }
            bank.post(step.progress(), grant, heap);
        }
        panic!("footprint directory retirement did not finish");
    }

    #[test]
    fn identity_aggregate_preserves_source_and_retires_nested_directory() {
        let mut bank = EffectBank::new(Wallet::new(stock(), 4096));
        let issuer = bank.source_witness().identity().issuer();
        let mut owner = IdentityAggregate::new(issuer, 1).unwrap();
        assert!(matches!(turn(&mut bank, |effect| owner.admit_directory(effect)), RetainedCloneStep::Complete(_)));
        assert!(matches!(turn(&mut bank, |effect| owner.admit_ring(3, effect)), RetainedCloneStep::Complete(_)));
        for id in include_str!("aggregate-law.txt").lines() {
            let mut item = None;
            turn(&mut bank, |effect| {
                let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<SourceOwned<String>>>(), capacity_bytes: id.len(), depth: 1, ..Default::default() };
                if !effect.funds(demand, 1).unwrap() { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }; }
                assert!(effect.performed(1).unwrap()); *effect.actual() = Some(0);
                let mut bytes = semio_framework_value_control_contract::allocation::backing::allocate_exact_vector::<u8>(id.len()).unwrap();
                bytes.extend_from_slice(id.as_bytes()); *effect.actual() = Some(bytes.capacity());
                item = Some(SourceOwned::new(issuer, String::from_utf8(bytes).unwrap()));
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: id.len(), ..Default::default() })), work: 1 }
            });
            assert!(matches!(turn(&mut bank, |effect| owner.push_identity(&mut item, effect)), RetainedCloneStep::Complete(_)));
            assert!(item.is_none());
        }
        turn(&mut bank, |effect| owner.seal_ring(effect));
        turn(&mut bank, |effect| owner.seal_ring(effect));
        let mut directory = None;
        turn(&mut bank, |effect| owner.finish(&mut directory, effect));
        assert!(owner.terminal_is_empty());
        let mut output = None;
        turn(&mut bank, |effect| directory.as_mut().unwrap().return_into(&mut output, effect));
        drop(directory);
        assert_eq!(output.as_ref().unwrap()[0].iter().map(String::as_str).collect::<Vec<_>>(), include_str!("aggregate-law.txt").lines().collect::<Vec<_>>());
        close(&mut bank, output.take().unwrap());
    }

    #[test]
    fn identity_aggregate_cancellation_returns_real_partial_backings() {
        let mut bank = EffectBank::new(Wallet::new(stock(), 4096));
        let issuer = bank.source_witness().identity().issuer();
        let mut owner = IdentityAggregate::new(issuer, 1).unwrap();
        turn(&mut bank, |effect| owner.admit_directory(effect));
        turn(&mut bank, |effect| owner.admit_ring(3, effect));
        owner.begin_close();
        let mut ring = None;
        turn(&mut bank, |effect| owner.cancel_ring(&mut ring, effect));
        close(&mut bank, ring.take().unwrap());
        let mut directory = None;
        turn(&mut bank, |effect| owner.cancel_directory(&mut directory, effect));
        close(&mut bank, directory.take().unwrap());
        assert!(owner.terminal_is_empty());
    }
}
