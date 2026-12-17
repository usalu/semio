//! 🗺️ Collects one exact typed archive's canonical first-seen blob roots.
use super::archive_root_index::{Root, RootIndex};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_framework_job::OriginalSourceTurnIdentity;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Eq, PartialEq, semio_framework_value::RetireOwned)]
pub struct ArchiveRootFrontier {
    pub operation: u64,
    pub parent_generation: u64,
    pub child_generation: u64,
}

pub enum ArchiveRootObservation {
    Pending,
    Root(Root),
    Complete,
    Unsupported,
}

pub struct ArchiveRootVisit {
    frontier: ArchiveRootFrontier,
    source: OriginalSourceTurnIdentity,
    positions: [usize; 5],
    roots: Option<RootIndex>,
    exhausted: bool,
}

impl ArchiveRootVisit {
    /// 🎟️ Starts only while the original caller owns a valid archive observation.
    pub fn new(frontier: ArchiveRootFrontier, source: OriginalSourceTurnIdentity) -> Result<Self, ValueError> {
        if frontier.operation == 0 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "archive export requires one operation"));
        }
        Ok(Self { frontier, source, positions: [0; 5], roots: Some(RootIndex::default()), exhausted: false })
    }

    /// 🪪️ Returns only a complete roster for the same parent and member generations.
    pub fn sealed_roots(&self, current: ArchiveRootFrontier) -> Result<Option<&RootIndex>, ValueError> {
        self.check_frontier(current)?;
        Ok(self.roots.as_ref().filter(|roots| roots.is_sealed()))
    }

    fn check_frontier(&self, current: ArchiveRootFrontier) -> Result<(), ValueError> {
        if self.frontier != current {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "archive blob roster source changed"));
        }
        Ok(())
    }

    fn check_source(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().is_none_or(|source| source.issuer() != self.source.issuer()) {
            return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "archive blob roster original Source changed"));
        }
        Ok(())
    }

    /// ♻️ Returns the owned roster for paid retirement, including an incomplete visit after cancellation.
    pub fn return_roots(&mut self, output: &mut Option<RootIndex>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.check_source(effect)?;
        if self.roots.is_none() || output.is_some() {
            return Err(ValueError::invariant("archive blob roster retirement destination is unavailable"));
        }
        let bytes = 2 * size_of::<Option<RootIndex>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        *output = self.roots.take();
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
    }

    /// 🗺️ Observes or indexes one typed item under the same retained Source and archive identity.
    pub fn step(&mut self, current: ArchiveRootFrontier, observation_work: u64,
        effect: &mut RetainedAllocationEffect<'_>,
        observe: impl FnOnce(&mut [usize; 5]) -> Result<ArchiveRootObservation, ValueError>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.check_frontier(current)?;
        self.check_source(effect)?;
        let roots = self.roots.as_mut().ok_or_else(|| ValueError::invariant("archive blob roster was returned"))?;
        if roots.is_pending() {
            return roots.step(effect).map(|(progress,_)| progress);
        }
        if self.exhausted {
            return roots.seal(effect);
        }
        let bytes = 2 * size_of::<[usize; 5]>() + size_of::<ArchiveRootObservation>();
        let staging = size_of::<Option<Root>>() + size_of::<usize>();
        let grant = effect.grant();
        let available = effect.remaining_work_units()?;
        if observation_work == 0 || available <= observation_work || grant.maximum_items == 0 ||
            grant.maximum_copy_bytes < bytes + staging || grant.maximum_depth == 0 {
            return Ok(RetainedCloneProgress::default());
        }
        if !effect.performed(observation_work)? {
            return Err(ValueError::invariant("archive blob roster observation work refused"));
        }
        let mut next = self.positions;
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        match observe(&mut next).map_err(|error| error.with_retained_progress(progress))? {
            ArchiveRootObservation::Pending => {}
            ArchiveRootObservation::Complete => self.exhausted = true,
            ArchiveRootObservation::Unsupported => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,
                "archive blob roster contains an untyped owner").with_retained_progress(progress)),
            ArchiveRootObservation::Root(root) => {
                let staged = roots.begin(root, &mut effect.nested(semio_framework_value::RetainedCloneGrant {
                    maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant
                })).map_err(|error| error.with_retained_progress(progress))?;
                if !roots.is_pending() {
                    return Err(ValueError::invariant("funded archive root staging failed").with_retained_progress(progress));
                }
                progress.copied_bytes += staged.copied_bytes;
            }
        }
        self.positions = next;
        Ok(progress)
    }
}

impl semio_framework_value::RetireOwned for ArchiveRootVisit {
    type RetirementCursor = <Option<RootIndex> as semio_framework_value::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.roots.retirement_seed() }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.roots.retirement_birth_bytes() }
    fn controlled_retirement_supported() -> bool { true }
}
