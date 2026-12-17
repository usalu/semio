//! 📤️ Encodes one complete typed roster without collecting a second root list.
use super::archive_root_visit::{ArchiveRootFrontier, ArchiveRootVisit};
use semio_framework_job::OriginalSourceTurnIdentity;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError, ValueRefusalKind};
use std::mem::size_of;

const MAGIC: [u8; 4] = *b"SBR1";
const HEADER_BYTES: usize = 6;
const ROOT_BYTES: usize = 38;
const MAXIMUM_ROOTS: usize = 1024;

/// 🧾️ Retains only the one bounded wire body and its ranked positions.
pub struct ArchiveExportRosterWriter {
    source: OriginalSourceTurnIdentity,
    frontier: ArchiveRootFrontier,
    body: Option<Vec<u8>>,
    count: usize,
    rank: usize,
}

impl ArchiveExportRosterWriter {
    /// 🎟️ Binds the writer to the already complete roster of one archive operation.
    pub fn new(visit: &ArchiveRootVisit, frontier: ArchiveRootFrontier, source: OriginalSourceTurnIdentity) -> Result<Self, ValueError> {
        let count = visit.sealed_roots(frontier)?.ok_or_else(|| ValueError::invariant("archive export roster is not complete"))?.len();
        if count > MAXIMUM_ROOTS {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "archive export roster exceeds its root limit"));
        }
        Ok(Self { source, frontier, body: Some(Vec::new()), count, rank: 0 })
    }

    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().is_none_or(|source| source.issuer() != self.source.issuer()) {
            return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "archive export roster original Source changed"));
        }
        Ok(())
    }

    /// 📦️ Allocates at most one bounded wire body and appends one ranked receipt per paid step.
    pub fn advance(&mut self, visit: &ArchiveRootVisit, current: ArchiveRootFrontier,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.check(effect)?;
        if self.frontier != current {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "archive export roster generation changed"));
        }
        let roots = visit.sealed_roots(current)?.filter(|roots| roots.len() == self.count)
            .ok_or_else(|| ValueError::invariant("archive export roster source changed"))?;
        let body = self.body.as_mut().ok_or_else(|| ValueError::invariant("archive export roster body was returned"))?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(Default::default()); }
        if body.capacity() == 0 {
            let extent = HEADER_BYTES + self.count * ROOT_BYTES;
            if grant.maximum_capacity_bytes < extent || grant.maximum_copy_bytes < HEADER_BYTES || effect.actual().is_some() ||
                effect.remaining_work_units()? < HEADER_BYTES as u64 || !effect.performed(HEADER_BYTES as u64)? {
                return Ok(Default::default());
            }
            *effect.actual() = Some(0);
            let result = body.try_reserve_exact(extent);
            *effect.actual() = Some(body.capacity());
            if result.is_err() || body.capacity() > grant.maximum_capacity_bytes {
                return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "archive export roster backing refused")
                    .with_retained_progress(RetainedCloneProgress { retained_capacity_bytes: body.capacity(), ..Default::default() }));
            }
            body.extend_from_slice(&MAGIC);
            body.extend_from_slice(&(self.count as u16).to_be_bytes());
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: HEADER_BYTES, retained_capacity_bytes: body.capacity(), ..Default::default() });
        }
        if self.rank == self.count { return Ok(Default::default()); }
        let copy = ROOT_BYTES + size_of::<usize>();
        if grant.maximum_copy_bytes < copy || effect.remaining_work_units()? <= copy as u64 ||
            !effect.performed(copy as u64)? {
            return Ok(Default::default());
        }
        let Some((root, mut progress)) = roots.read(self.rank,
            &mut effect.nested(semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes-copy, ..grant }))? else {
            return Ok(Default::default());
        };
        body.extend_from_slice(&root.digest);
        body.extend_from_slice(&(root.size as u32).to_be_bytes());
        body.extend_from_slice(&(root.pages as u16).to_be_bytes());
        self.rank += 1;
        progress.copied_bytes += copy;
        Ok(progress)
    }

    pub fn is_ready(&self) -> bool {
        self.rank == self.count && self.body.as_ref().is_some_and(|body| body.len() == HEADER_BYTES + self.count*ROOT_BYTES)
    }

    /// 📤️ Moves a complete wire roster, or returns partial backing for original cancellation.
    pub fn take(&mut self, output: &mut Option<Vec<u8>>, current: ArchiveRootFrontier, aborting: bool,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.check(effect)?;
        if output.is_some() || self.body.is_none() {
            return Err(ValueError::invariant("archive export roster destination is unavailable"));
        }
        if !aborting && (self.frontier != current || self.rank != self.count ||
            self.body.as_ref().is_none_or(|bytes| bytes.len() != HEADER_BYTES + self.count * ROOT_BYTES)) {
            return Err(ValueError::invariant("archive export roster is incomplete"));
        }
        let bytes = 2*size_of::<Option<Vec<u8>>>();
        let grant = effect.grant();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<bytes || grant.maximum_depth==0 || !effect.performed(1)? {
            return Ok(Default::default());
        }
        *output=self.body.take();
        Ok(RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() })
    }
}

impl semio_framework_value::RetireOwned for ArchiveExportRosterWriter {
    type RetirementCursor = <Option<Vec<u8>> as semio_framework_value::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.body.retirement_seed() }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.body.retirement_birth_bytes() }
    fn controlled_retirement_supported() -> bool { true }
}
