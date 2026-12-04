//! 🪪 Paid projections of the original SetCell mutation and its two XML input modes.

use super::ReplacementDraftSources;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// ✍️ Supplies the existing SetCell address, typed value and optional verbatim XML.
pub trait SetCellReplacementSource {
    fn replacement_fields(&self) -> Option<ReplacementMutationFields<'_>>;
}

/// 🪢 Borrowed fields of a typed SetCell, before Store projects their original identities.
pub struct ReplacementMutationFields<'a> {
    pub address: &'a XlsxCellAddress,
    pub value: &'a XlsxCellValue,
    pub node: &'a Option<XmlNode>,
}

/// 📦 Original SetCell inputs for either computed or verbatim XML.
#[derive(Clone, Copy)]
pub struct SetCellReplacementSources<'a> {
    pub(super) address: RetainedCloneRef<'a, XlsxCellAddress>,
    pub(super) part_path: RetainedCloneRef<'a, String>,
    pub(super) value: RetainedCloneRef<'a, XlsxCellValue>,
    pub(super) node: RetainedCloneRef<'a, Option<XmlNode>>,
}

impl<'a> SetCellReplacementSources<'a> {
    /// 📍 Returns the address emitted by the original SetCell mutation.
    pub fn address(&self) -> RetainedCloneRef<'a, XlsxCellAddress> { self.address }

    /// 📂 Returns the exact part path issued from the original address.
    pub fn part_path(&self) -> RetainedCloneRef<'a, String> { self.part_path }

    /// 🔢 Returns the original typed SetCell value without reconstructing the cell.
    pub fn value(&self) -> RetainedCloneRef<'a, XlsxCellValue> { self.value }

    pub(super) fn identities(&self) -> [(u64, usize, usize, usize); 4] {
        [self.address.reference_identity(), self.part_path.reference_identity(), self.value.reference_identity(), self.node.reference_identity()]
    }

    /// 🧱 Returns whether the issued mutation requires reconstruction from its typed value.
    pub fn requires_reconstruction(&self) -> bool { self.node.get().is_none() }

    /// 📏 Quotes reissuing the exact original authored node.
    pub fn authored_quote() -> Result<(RetirementDemand, u64), ValueError> {
        quote::<Option<XmlNode>, XmlNode>(1)
    }

    /// 📤 Projects the verbatim XML from the original slot, preserving its Store lease.
    pub fn authored(
        self, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(ReplacementDraftSources<'a>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            let (demand, work) = Self::authored_quote()?;
            if !funded(effect, demand, work)? { return Ok(None); }
            let mut receipt = RetainedCloneProgress::default();
            let node = project(self.node, 0, 1, Option::as_ref, effect, &mut receipt)?;
            Ok(Some((ReplacementDraftSources { address: self.address, part_path: self.part_path, node }, receipt)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}

/// 📐 Quotes the original address, typed value, optional node and the address's exact part path.
pub fn set_cell_replacement_source_quote<M>() -> Result<(RetirementDemand, u64), ValueError> {
    combine([
        quote::<M, XlsxCellAddress>(2)?, quote::<XlsxCellAddress, String>(1)?,
        quote::<M, XlsxCellValue>(2)?, quote::<M, Option<XmlNode>>(2)?,
    ])
}

/// 📥 Projects the original SetCell fields for either Store reconstruction branch.
pub fn project_set_cell_replacement_sources<'a, M: SetCellReplacementSource>(
    mutation: RetainedCloneRef<'a, M>, effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<(SetCellReplacementSources<'a>, RetainedCloneProgress)>> {
    let before = effect.performed_work();
    let mut progress = RetainedCloneProgress::default();
    let result = (|| {
        let (demand, work) = set_cell_replacement_source_quote::<M>()?;
        if !funded(effect, demand, work)? { return Ok(None); }
        let address = project(mutation, 0, 2, |source| Some(source.replacement_fields()?.address), effect, &mut progress)?;
        let part_path = project(address, 0, 1, |address| Some(&address.part_path), effect, &mut progress)?;
        let value = project(mutation, 1, 2, |source| Some(source.replacement_fields()?.value), effect, &mut progress)?;
        let node = project(mutation, 2, 2, |source| Some(source.replacement_fields()?.node), effect, &mut progress)?;
        Ok(Some((SetCellReplacementSources { address, part_path, value, node }, progress)))
    })().map_err(|error: ValueError| { let retained = progress.saturating_add(error.retained_progress()); error.with_retained_progress(retained) });
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

/// 📐 Quotes selection of a SetCell and the exact authored replacement XML.
pub fn replacement_source_quote<M>() -> Result<(RetirementDemand, u64), ValueError> {
    combine([set_cell_replacement_source_quote::<M>()?, SetCellReplacementSources::authored_quote()?])
}

/// 📥 Selects an exact authored replacement from the original typed SetCell mutation.
pub fn project_replacement_sources<'a, M: SetCellReplacementSource>(
    mutation: RetainedCloneRef<'a, M>, effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<(ReplacementDraftSources<'a>, RetainedCloneProgress)>> {
    let before = effect.performed_work();
    let result = (|| {
        let (demand, work) = replacement_source_quote::<M>()?;
        if !funded(effect, demand, work)? { return Ok(None); }
        let (sources, issued) = project_set_cell_replacement_sources(mutation, effect).result?.ok_or_else(fault)?;
        let (authored, projected) = sources.authored(effect).result.map_err(|error| {
            { let retained = issued.saturating_add(error.retained_progress()); error.with_retained_progress(retained) }
        })?.ok_or_else(fault)?;
        Ok(Some((authored, issued.checked_add(projected)?)))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

fn quote<T, U>(accessor: u64) -> Result<(RetirementDemand, u64), ValueError> {
    Ok((RetainedCloneRef::<T>::projection_demand::<U>(), RetainedCloneRef::<T>::projection_work_demand(accessor)?))
}

pub(super) fn combine<const N: usize>(quotes: [(RetirementDemand, u64); N]) -> Result<(RetirementDemand, u64), ValueError> {
    let mut demand = RetirementDemand::default();
    let mut work = 0u64;
    for (field, units) in quotes {
        demand.copy_bytes = demand.copy_bytes.checked_add(field.copy_bytes).ok_or_else(fault)?;
        demand.depth = demand.depth.max(field.depth);
        work = work.checked_add(units).ok_or_else(fault)?;
    }
    Ok((demand, work))
}

fn project<'a, T, U>(
    source: RetainedCloneRef<'a, T>, slot: usize, accessor: u64, read: impl FnOnce(&'a T) -> Option<&'a U>,
    effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress,
) -> Result<RetainedCloneRef<'a, U>, ValueError> {
    let (_, work) = quote::<T, U>(accessor)?;
    if !effect.performed(work)? { return Err(fault()); }
    let turn = source.project_paid(slot, accessor, work, effect.grant(), |value| RetainedWorkOutcome {
        result: read(value).ok_or_else(fault), work: u128::from(accessor),
    });
    if turn.work != u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); }
    let (field, mark) = turn.result?.ok_or_else(fault)?;
    *progress = progress.checked_add(mark)?;
    Ok(field)
}

pub(super) fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}

pub(super) fn fault() -> ValueError { ValueError::invariant("Store SetCell replacement source or projection changed") }

