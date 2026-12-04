//! 📦 Funds the native slot used by the private worksheet insertion candidate.
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{OriginalSourceTurnIssuerIdentity, retained_clone_grant_admits},
};
use semio_framework_value_native_storage::NativeOwnedStorage;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::{ManuallyDrop, size_of};

type Children = Option<Vec<XmlNode>>;

/// 🪪 Carries the still-vacant box and its original Store issuer to the insertion owner.
pub struct WorksheetCandidateAllocation {
    slot: ManuallyDrop<Option<Box<Children>>>,
    issuer: OriginalSourceTurnIssuerIdentity,
}

impl WorksheetCandidateAllocation {
    /// 📏 Quotes movement of the allocated box out of an abandoned admission.
    pub fn handback_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<Self>>() + size_of::<Option<Box<Children>>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 📤 Returns the vacant box to its original Store caller for physical release.
    pub fn handback(
        owner: &mut Option<Self>, output: &mut Option<Box<Children>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_ref() else { return Ok(None); };
            let demand = Self::handback_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            let issuer = effect.work_source_turn().ok_or_else(source_changed)?.issuer();
            if !current.vacant_for(issuer) || output.is_some() { return Err(source_changed()); }
            if !effect.performed(1)? { return Ok(None); }
            *output = Some(owner.take().expect("checked candidate allocation").into_box());
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    pub(super) fn vacant_for(&self, issuer: OriginalSourceTurnIssuerIdentity) -> bool {
        self.issuer == issuer && self.slot.as_deref().is_some_and(Option::is_none)
    }

    pub(super) fn children_mut(&mut self) -> &mut Children {
        self.slot.as_deref_mut().expect("original candidate slot")
    }

    pub(super) fn into_box(mut self) -> Box<Children> { self.slot.take().expect("original candidate allocation") }
}

impl Drop for WorksheetCandidateAllocation {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.slot.is_none(), "worksheet candidate allocation requires paid handback");
    }
}

/// 🪴 Owns the Store-funded slot while it is reserved, initialized and transferred.
pub struct WorksheetCandidateSlot {
    backing: NativeOwnedStorage<Children>,
    issuer: Option<OriginalSourceTurnIssuerIdentity>,
}

impl WorksheetCandidateSlot {
    pub const fn new() -> Self { Self { backing: NativeOwnedStorage::empty(), issuer: None } }

    /// 📏 Quotes the next native slot allocation, seed, or transfer.
    pub fn birth_demand(&self) -> RetirementDemand {
        if self.issuer.is_none() { return issuer_demand(); }
        if !self.backing.reserved() { return NativeOwnedStorage::<Children>::reserve_demand(); }
        if !self.backing.initialized() { return NativeOwnedStorage::<Children>::seed_demand(); }
        let mut demand = NativeOwnedStorage::<Children>::box_demand();
        demand.copy_bytes += transfer_metadata_bytes();
        demand
    }

    pub fn birth_work_demand(&self) -> u64 { if self.issuer.is_some() { 2 } else { 1 } }

    /// 📥 Funds one slot birth action under the same Store source.
    pub fn advance(&mut self, output: &mut Option<WorksheetCandidateAllocation>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < self.birth_work_demand() || !effect.performed(1)?
            {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let issuer = self.check_source(effect)?;
            if output.is_some() { return Err(ValueError::invariant("worksheet candidate slot output already occupied")); }
            if self.issuer.is_none() {
                self.issuer = Some(issuer);
                return Ok(RetainedCloneStep::Progress(issuer_progress()));
            }
            if !self.backing.reserved() { return synchronous(self.backing.reserve_empty(effect)); }
            if !self.backing.initialized() {
                return Ok(RetainedCloneStep::Progress(synchronous(self.backing.initialize_seed(effect, || Ok(None)))?.progress()));
            }
            let mut allocation = None;
            let mut progress = synchronous(self.backing.take_box_into(&mut allocation, effect))?.progress();
            let Some(allocation) = allocation else { return Ok(RetainedCloneStep::Progress(progress)); };
            *output = Some(WorksheetCandidateAllocation { slot: ManuallyDrop::new(Some(allocation)), issuer });
            self.issuer = None;
            progress.copied_bytes += transfer_metadata_bytes();
            Ok(RetainedCloneStep::Complete(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes release of the unpublished seed, backing, or issuer.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.backing.initialized() { return NativeOwnedStorage::<Children>::move_demand(); }
        if self.backing.reserved() { return self.backing.release_demand(); }
        if self.issuer.is_some() { return issuer_demand(); }
        RetirementDemand::default()
    }

    pub fn close_work_demand(&self) -> u64 {
        if self.backing.reserved() { 2 } else { u64::from(self.issuer.is_some()) }
    }

    /// ♻️ Returns any untransferred native allocation without initializing missing stages.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| {
            if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !retained_clone_grant_admits(effect.grant(), self.close_demand())
                || effect.remaining_work_units()? < self.close_work_demand() || !effect.performed(1)?
            {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            self.check_source(effect)?;
            if self.backing.initialized() {
                let mut seed = None;
                return Ok(RetainedCloneStep::Progress(self.backing.take_into(&mut seed, effect).result?.progress()));
            }
            if self.backing.reserved() {
                return Ok(RetainedCloneStep::Progress(self.backing.release(effect).result?.progress()));
            }
            self.issuer = None;
            Ok(RetainedCloneStep::Complete(issuer_progress()))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    pub fn terminal_is_empty(&self) -> bool { self.issuer.is_none() && self.backing.terminal_is_empty() }

    fn check_source(&self, effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
        let issued = effect.work_source_turn().ok_or_else(source_changed)?.issuer();
        if self.issuer.is_some_and(|issuer| issuer != issued) { return Err(source_changed()); }
        Ok(issued)
    }
}

impl Default for WorksheetCandidateSlot {
    fn default() -> Self { Self::new() }
}

fn transfer_metadata_bytes() -> usize {
    size_of::<Option<WorksheetCandidateAllocation>>() + issuer_demand().copy_bytes
}

fn issuer_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<OriginalSourceTurnIssuerIdentity>>(), depth: 1, ..Default::default() }
}

fn issuer_progress() -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: issuer_demand().copy_bytes, ..Default::default() }
}

fn synchronous(turn: RetainedWorkPoll) -> Result<RetainedCloneStep, ValueError> {
    match turn {
        RetainedWorkPoll::Complete(turn) => turn.result,
        RetainedWorkPoll::Pending { .. } => Err(ValueError::invariant("worksheet candidate native storage suspended")),
    }
}

fn source_changed() -> ValueError { ValueError::invariant("worksheet candidate slot requires its original Store source") }
