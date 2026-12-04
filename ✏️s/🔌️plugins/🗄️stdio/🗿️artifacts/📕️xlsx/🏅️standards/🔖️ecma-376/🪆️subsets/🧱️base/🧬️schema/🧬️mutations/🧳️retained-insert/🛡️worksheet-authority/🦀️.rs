//! 🛡️ Original worksheet authority comparison for a retained scalar insertion.

use super::{xlsx_inferences::cell_address::{XlsxCellVacancyAddress, XlsxWorksheetAddress, XlsxWorksheetAuthority}, xlsx_model::snapshot::XlsxSnapshot};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 🛡️ Retains the exact authority-issued address until comparison and separately funded return.
pub struct ScalarWorksheetAuthority {
    source: (u64, usize, usize, usize),
    mutation_address: (u64, usize, usize, usize),
    original: Option<XlsxWorksheetAddress>,
    part_index: usize,
    field: u8,
    offset: usize,
    complete: bool,
}

impl ScalarWorksheetAuthority {
    /// 📏️ Quotes the fixed transfer from an existing authentic worksheet authority.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<XlsxWorksheetAuthority>>() + size_of::<Option<Self>>() + size_of::<Option<XlsxWorksheetAddress>>(), depth: 1, ..Default::default() } }
    /// 🪪️ Admits an authority issued by the real worksheet cursor for the same retained snapshot.
    pub fn receive(snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, authority: &mut Option<XlsxWorksheetAuthority>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || authority.is_none() { return Err(ValueError::invariant("scalar worksheet authority slot is unavailable")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(8)? { return Err(ValueError::invariant("scalar worksheet authority receive exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if !authority.as_ref().expect("checked authority").matches_snapshot(snapshot.get()) { return Err(ValueError::invariant("worksheet authority has a different snapshot").with_retained_progress(receipt)); }
        let (original, part_index) = authority.take().expect("checked authority").into_parts(snapshot.get()).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        *output = Some(Self { source: snapshot.reference_identity(), mutation_address: address.reference_identity(), original: Some(original), part_index, field: 0, offset: 0, complete: false });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    fn check(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>) -> Result<(), ValueError> {
        if self.source != snapshot.reference_identity() || self.mutation_address != address.reference_identity() || self.original.is_none() { return Err(ValueError::invariant("scalar worksheet authority original source changed")); }
        Ok(())
    }

    /// 📏️ Quotes one bounded comparison of a single original address unit.
    pub fn advance_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<u8>() + size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// ⏭️ Compares path, namespace, local name, revision and node path one unit at a time.
    pub fn advance(&mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(snapshot, address)?;
        if self.complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::advance_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(8)? { return Err(ValueError::invariant("scalar worksheet authority comparison exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let original = self.original.as_ref().expect("checked authority address");
        let expected = &address.get().worksheet;
        let (length, equal) = match self.field {
            0 => bytes(&original.part_path, &expected.part_path, self.offset),
            1 => bytes(&original.namespace_uri, &expected.namespace_uri, self.offset),
            2 => bytes(&original.local_name, &expected.local_name, self.offset),
            3 => bytes(&original.revision, &expected.revision, self.offset),
            4 => (original.node_path.len(), original.node_path.len() == expected.node_path.len() && (self.offset == original.node_path.len() || original.node_path.get(self.offset) == expected.node_path.get(self.offset))),
            _ => return Err(ValueError::invariant("scalar worksheet authority comparison state is invalid").with_retained_progress(receipt)),
        };
        if !equal { return Err(ValueError::invariant("scalar worksheet authority differs from mutation address").with_retained_progress(receipt)); }
        if self.offset == length { self.field += 1; self.offset = 0; if self.field == 5 { self.complete = true; } }
        else { self.offset += 1; }
        Ok(if self.complete { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 📏️ Quotes the root projection from the same authoritative original snapshot.
    pub fn root_demand() -> RetirementDemand { RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>() }
    /// 🌳️ Projects the exact authoritative worksheet root only after every address unit matches.
    pub fn project_root<'a>(&self, snapshot: RetainedCloneRef<'a, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        if let Err(error) = self.check(snapshot, address) { return RetainedWorkOutcome { result: Err(error), work: 0 }; }
        if !self.complete { return RetainedWorkOutcome { result: Err(ValueError::invariant("scalar worksheet authority comparison is incomplete")), work: 0 }; }
        let index = self.part_index;
        snapshot.project_paid(index, 1, maximum_work, grant, move |snapshot| RetainedWorkOutcome { result: snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("authoritative worksheet root is absent")), work: 1 })
    }

    /// 📏️ Quotes returning the exact owned authority address for controlled retirement.
    pub fn return_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<XlsxWorksheetAddress>>(), depth: 1, ..Default::default() } }
    /// 📤️ Transfers the original address even on cancellation, without retiring its allocations.
    pub fn take_address(&mut self, output: &mut Option<XlsxWorksheetAddress>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || self.original.is_none() { return Err(ValueError::invariant("scalar worksheet authority address is not held")); }
        let demand = Self::return_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar worksheet authority return exceeded Work")); }
        *output = self.original.take();
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

impl Drop for ScalarWorksheetAuthority { fn drop(&mut self) { assert!(std::thread::panicking() || self.original.is_none(), "scalar worksheet authority requires paid address return"); } }

fn bytes(left: &str, right: &str, offset: usize) -> (usize, bool) {
    (left.len(), left.len() == right.len() && (offset == left.len() || left.as_bytes().get(offset) == right.as_bytes().get(offset)))
}
