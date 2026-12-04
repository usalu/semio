//! 📦 Pays for a stable, initially empty XML anchor cell slot.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,native_decoding::NativeOwnedStorage,retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode;
use std::mem::size_of;

type Storage = NativeOwnedStorage<Option<XmlNode>>;

/// 🎟 Holds the actual allocation across the reserve, seed and box transfer receipts.
pub struct AnchorSlotBacking {
    storage: Storage,
    transferred: Option<usize>,
}

impl Default for AnchorSlotBacking {
    fn default() -> Self { Self { storage: Storage::empty(), transferred: None } }
}

impl Drop for AnchorSlotBacking {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.transferred.is_none(), "transferred anchor slot requires paid release");
    }
}

impl AnchorSlotBacking {
    /// 📍 Identifies the physical slot before its transfer to the revision worker.
    pub fn address(&self) -> Option<usize> { self.storage.address().or(self.transferred) }

    /// 🧷 Reports a transferred boxed slot that still requires its exact paid release.
    pub fn box_is_transferred(&self) -> bool { self.transferred.is_some() }

    /// 📏 Quotes the next single backing birth action.
    pub fn birth_demand(&self) -> RetirementDemand {
        if self.storage.initialized() {
            let mut demand = Storage::box_demand();
            demand.copy_bytes += size_of::<Option<usize>>();
            demand
        }
        else if self.storage.reserved() { Storage::seed_demand() }
        else { Storage::reserve_demand() }
    }

    /// 🌱 Reserves, seeds, or transfers the paid empty slot in one original work turn.
    pub fn birth(&mut self, output: &mut Option<Box<Option<XmlNode>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        if output.is_some() || self.transferred.is_some() {
            return RetainedWorkOutcome { result: Err(ValueError::invariant("anchor slot output is occupied")), work: 0 };
        }
        if self.storage.initialized() {
            if !retained_clone_grant_admits(effect.grant(), self.birth_demand()) {
                return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 };
            }
            let address = self.storage.address();
            let mut turn = outcome(self.storage.take_box_into(output, effect));
            if let Ok(RetainedCloneStep::Complete(progress)) = &mut turn.result {
                self.transferred = address;
                progress.copied_bytes += size_of::<Option<usize>>();
            }
            return turn;
        }
        let mut turn = outcome(if self.storage.reserved() { self.storage.initialize_seed(effect, || Ok(None)) } else { self.storage.reserve_empty(effect) });
        turn.result = turn.result.map(|step| RetainedCloneStep::Progress(step.progress()));
        turn
    }

    /// 📉 Quotes discarding the empty seed or releasing its uninitialized backing.
    pub fn close_demand(&self) -> Option<RetirementDemand> {
        if self.storage.initialized() { Some(Storage::move_demand()) }
        else { self.storage.reserved().then(|| self.storage.release_demand()) }
    }

    /// ♻ Retires one unfinished backing action without dropping a live XML node.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        if self.transferred.is_some() {
            return RetainedWorkOutcome { result: Err(ValueError::invariant("original anchor slot is still outstanding")), work: 0 };
        }
        if !self.storage.initialized() { return self.storage.release(effect); }
        let mut empty = None;
        let mut turn = self.storage.take_into(&mut empty, effect);
        turn.result = turn.result.map(|step| RetainedCloneStep::Progress(step.progress()));
        turn
    }

    /// 📐 Quotes releasing the physical box once the cursor has reclaimed its node.
    pub fn release_box_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Box<Option<XmlNode>>>>() + size_of::<Option<usize>>(), release_bytes: size_of::<Option<XmlNode>>(), depth: 1, ..Default::default() }
    }

    /// 🧹 Releases only an empty slot, leaving any outstanding node in its original owner.
    pub fn release_box(&mut self, slot: &mut Option<Box<Option<XmlNode>>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| -> Result<RetainedCloneStep, ValueError> {
            let Some(node) = slot.as_ref() else {
                if self.transferred.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
                return Err(ValueError::invariant("original anchor slot is still outstanding"));
            };
            if self.transferred != Some(node.as_ref() as *const _ as usize) {
                return Err(ValueError::invariant("anchor slot backing changed"));
            }
            if node.is_some() { return Err(ValueError::invariant("anchor slot still retains a completed node")); }
            let demand = Self::release_box_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            drop(slot.take());
            self.transferred = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
}

fn outcome(poll: RetainedWorkPoll) -> RetainedWorkOutcome {
    match poll {
        RetainedWorkPoll::Complete(turn) => turn,
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
    }
}
