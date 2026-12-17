//! 🧭 Matches original numeric mutation addresses to an authenticated worksheet.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{
    XlsxWorksheetAddress, XlsxWorksheetAuthority,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🚦 Reports whether the original address matches the authenticated worksheet.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WorksheetMatchStatus { Pending, Matched, Refused }

/// 🔐 Borrows the two original retained sources and the worksheet authority they must match.
pub struct WorksheetMatchSources<'a> {
    pub authored: RetainedCloneRef<'a, XlsxWorksheetAddress>,
    pub snapshot: RetainedCloneRef<'a, XlsxSnapshot>,
    pub authority: &'a XlsxWorksheetAuthority,
}

impl WorksheetMatchSources<'_> {
    fn issued(&self) -> Result<(&XlsxWorksheetAddress, usize), ValueError> {
        self.authority.bound_parts(self.snapshot.get()).map_err(ValueError::invariant)
    }
}

/// 📍 Retains fixed comparison state until all address fields have been authenticated.
pub struct OriginalWorksheetMatch {
    issuer: OriginalSourceTurnIssuerIdentity,
    authored: Identity,
    snapshot: Identity,
    authority: usize,
    part: usize,
    field: usize,
    index: usize,
    status: WorksheetMatchStatus,
}

impl OriginalWorksheetMatch {
    /// 📏 Quotes fixed source binding, one address comparison or the qualified result.
    pub fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🎟 Binds the exact immutable mutation address, snapshot and issued authority.
    pub fn receive(sources: &WorksheetMatchSources<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::paid(effect, |issuer| {
            if output.is_some() { return Err(ValueError::invariant("worksheet match output occupied")); }
            let (_, part) = sources.issued()?;
            *output = Some(Self {
                issuer, authored: sources.authored.reference_identity(), snapshot: sources.snapshot.reference_identity(),
                authority: std::ptr::from_ref(sources.authority) as usize, part, field: 0, index: 0,
                status: WorksheetMatchStatus::Pending,
            });
            Ok(())
        })
    }

    fn authenticate<'a>(&self, sources: &'a WorksheetMatchSources<'_>, issuer: OriginalSourceTurnIssuerIdentity) -> Result<&'a XlsxWorksheetAddress, ValueError> {
        let (address, part) = sources.issued()?;
        if self.issuer != issuer || self.authored != sources.authored.reference_identity() || self.snapshot != sources.snapshot.reference_identity()
            || self.authority != std::ptr::from_ref(sources.authority) as usize || self.part != part {
            return Err(ValueError::invariant("worksheet match source changed"));
        }
        Ok(address)
    }

    /// ⏭ Compares one address byte, one physical path segment, or a field boundary.
    pub fn advance(&mut self, sources: &WorksheetMatchSources<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::paid(effect, |issuer| {
            let issued = self.authenticate(sources, issuer)?;
            if self.status != WorksheetMatchStatus::Pending {
                return Err(ValueError::invariant("worksheet match already settled"));
            }
            let authored = sources.authored.get();
            let (equal, ended) = if self.field == 4 {
                let left = authored.node_path.get(self.index);
                let right = issued.node_path.get(self.index);
                (left == right, left.is_none())
            } else {
                let a = [&authored.part_path, &authored.namespace_uri, &authored.local_name, &authored.revision];
                let b = [&issued.part_path, &issued.namespace_uri, &issued.local_name, &issued.revision];
                let left = a[self.field].as_bytes().get(self.index);
                let right = b[self.field].as_bytes().get(self.index);
                (left == right, left.is_none())
            };
            if !equal { self.status = WorksheetMatchStatus::Refused; }
            else if !ended { self.index += 1; }
            else if self.field == 4 { self.status = WorksheetMatchStatus::Matched; }
            else { self.field += 1; self.index = 0; }
            Ok(())
        })
    }

    /// ✅ Reports completion without revealing a worksheet part.
    pub fn status(&self) -> WorksheetMatchStatus { self.status }

    pub(super) fn matched_part(&self, sources: &WorksheetMatchSources<'_>, issuer: OriginalSourceTurnIssuerIdentity) -> Result<usize, ValueError> {
        self.authenticate(sources, issuer)?;
        if self.status != WorksheetMatchStatus::Matched { return Err(ValueError::invariant("worksheet match result unavailable")); }
        Ok(self.part)
    }

    /// 🪪 Qualifies the physical part only under the matching original Source turn.
    pub fn qualify(&self, sources: &WorksheetMatchSources<'_>, output: &mut Option<usize>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::paid(effect, |issuer| {
            if output.is_some() { return Err(ValueError::invariant("worksheet match output occupied")); }
            *output = Some(self.matched_part(sources, issuer)?);
            Ok(())
        })
    }

    fn paid(effect: &mut RetainedAllocationEffect<'_>, action: impl FnOnce(OriginalSourceTurnIssuerIdentity) -> Result<(), ValueError>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("worksheet match requires original Source"))?.issuer();
            action(issuer)?;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
