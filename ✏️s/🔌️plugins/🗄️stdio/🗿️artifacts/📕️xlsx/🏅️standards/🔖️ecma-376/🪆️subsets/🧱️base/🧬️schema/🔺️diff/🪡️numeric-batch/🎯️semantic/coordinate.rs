//! 📍️ Original-bound, resumable first-physical worksheet coordinate selection.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use super::effect::{Identity, fixed};
use super::worksheet_address::{OriginalWorksheetMatch, WorksheetMatchSources};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{
    XlsxWorksheetAddress, XlsxWorksheetAuthority, worksheet_cells::{WorksheetCellCursor, WorksheetCellStatus},
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::revision::XmlRevisionView};
use semio_s_artifact_stdio_xlsx_base_worksheet_foundation::sparse_swap::WorksheetChildrenStorage;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 📍️ Lends the authored worksheet and logical coordinates of the original mutation.
///
/// # Safety
/// Both projections must belong to this immutable original, with constant Work to select either.
pub unsafe trait NumericCoordinateSource {
    fn worksheet_address(&self) -> &XlsxWorksheetAddress;
    fn coordinate_count(&self) -> usize;
    fn numeric_coordinate(&self, index: usize) -> Option<(u32, u32)>;
}

/// 🧷 Lends all original sources needed to start a coordinate selection.
pub struct NumericWorksheetSources<'a, M> {
    pub mutation: RetainedCloneRef<'a, M>,
    pub snapshot: RetainedCloneRef<'a, XlsxSnapshot>,
    pub root: RetainedCloneRef<'a, XmlNode>,
    pub authority: &'a XlsxWorksheetAuthority,
}

impl<M: NumericCoordinateSource> NumericWorksheetSources<'_, M> {
    fn authenticated_part(&self, worksheet: &OriginalWorksheetMatch, issuer: OriginalSourceTurnIssuerIdentity) -> Result<usize, ValueError> {
        let address = WorksheetMatchSources { authored: self.mutation.project(0, M::worksheet_address), snapshot: self.snapshot, authority: self.authority };
        let part = worksheet.matched_part(&address, issuer)?;
        if !source_matches(self.snapshot, self.root, part) { return Err(ValueError::invariant("numeric coordinate worksheet root changed")); }
        Ok(part)
    }
}

/// 🚦️ Reports a first-physical match or its absence after the complete traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordinateOutcome { Found([usize; 3]), Missing }



/// 🧭️ Retains only fixed cursor state and immutable original identities.
pub struct OriginalCoordinateSelection {
    issuer: OriginalSourceTurnIssuerIdentity,
    mutation: Identity,
    original: Identity,
    root: Identity,
    part: usize,
    index: usize,
    coordinate: (u32, u32),
    cursor: WorksheetCellCursor,
    first: Option<[usize; 3]>,
    selected_row: bool,
    complete: bool,
    failed: bool,
}

/// 🪪️ A completed first-physical result tied to its exact original sources.
pub struct OriginalCoordinateProof {
    issuer: OriginalSourceTurnIssuerIdentity,
    mutation: Identity,
    original: Identity,
    root: Identity,
    part: usize,
    index: usize,
    coordinate: (u32, u32),
    result: CoordinateOutcome,
}

fn source_matches<S: WorksheetChildrenStorage>(original: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>, part: usize) -> bool {
    original.source_identity() == root.source_identity() && original.get().worksheet_root(part).is_some_and(|node| std::ptr::eq(node, root.get()))
}

struct SelectedRowView<'a> { root: &'a XmlNode, selected: bool }

impl<'a> XmlRevisionView for SelectedRowView<'a> {
    type Node = (&'a XmlNode, u8);
    fn root(&self) -> Self::Node { (self.root, 0) }
    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        (node.0, match node.0 { XmlNode::Element { children, .. } => Some(children.len()), _ => None })
    }
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        if node.1 == 2 && !self.selected { return None; }
        let XmlNode::Element { children, .. } = node.0 else { return None };
        children.get(index).map(|child| (child, node.1 + 1))
    }
}

impl OriginalCoordinateSelection {
    fn valid_coordinate((row, column): (u32, u32)) -> bool { (1..=1_048_576).contains(&row) && column <= 16_383 }

    /// 📏️ Quotes the fixed source identities and traversal cursor.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥️ Binds the root selected by the paid match of the original mutation's worksheet address.
    pub fn receive<M: NumericCoordinateSource>(sources: &NumericWorksheetSources<'_, M>, worksheet: &OriginalWorksheetMatch, index: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric coordinate output occupied")); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric coordinate requires original Source"))?.issuer();
            let demand = Self::receive_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 { return Ok(None); }
            if !effect.performed(3)? { return Ok(None); }
            let part = sources.authenticated_part(worksheet, issuer)?;
            let NumericWorksheetSources { mutation, snapshot, root, .. } = *sources;
            let coordinate = mutation.get().numeric_coordinate(index).ok_or_else(|| ValueError::invariant("numeric mutation coordinate missing"))?;
            if !Self::valid_coordinate(coordinate) { return Err(ValueError::invariant("numeric coordinate source changed")); }
            *output = Some(Self { issuer, mutation: mutation.reference_identity(), original: snapshot.reference_identity(), root: root.reference_identity(), part, index, coordinate, cursor: WorksheetCellCursor::default(), first: None, selected_row: false, complete: false, failed: false });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes one fixed cursor-state update.
    pub fn advance_demand() -> RetirementDemand { fixed(size_of::<WorksheetCellCursor>() + size_of::<Option<[usize; 3]>>() + 3 * size_of::<bool>()) }

    /// ⏭️ Visits at most `body` worksheet work units against the same original sources.
    pub fn advance<M: NumericCoordinateSource, S: WorksheetChildrenStorage>(&mut self, mutation: RetainedCloneRef<'_, M>, original: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if self.failed || body == 0 || body > 4096 { return Err(ValueError::invariant("numeric coordinate Work bound invalid")); }
            let demand = Self::advance_demand();
            let work = 5 + body as u64;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
            if !effect.performed(work)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric coordinate requires original Source"))?.issuer();
            if issuer != self.issuer || mutation.reference_identity() != self.mutation || original.reference_identity() != self.original || root.reference_identity() != self.root || !source_matches(original, root, self.part) || mutation.get().numeric_coordinate(self.index) != Some(self.coordinate) { return Err(ValueError::invariant("numeric coordinate source changed")); }
            if self.complete { return Ok(Some(Default::default())); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let view = SelectedRowView { root: root.get(), selected: self.selected_row };
            let (_, status) = match self.cursor.advance_in(&view, body) {
                Ok(status) => status,
                Err(error) => { self.failed = true; return Err(ValueError::invariant(error).with_retained_progress(progress)); }
            };
            match status {
                WorksheetCellStatus::Row { row, .. } => self.selected_row = row == self.coordinate.0,
                WorksheetCellStatus::Cell(cell) if self.first.is_none() && (cell.row, cell.col) == self.coordinate => self.first = Some(cell.path),
                WorksheetCellStatus::Complete => {
                    if let Err(error) = self.cursor.sheet_data_index(root.get()) { self.failed = true; return Err(ValueError::invariant(error).with_retained_progress(progress)); }
                    self.complete = true;
                },
                _ => {}
            }
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅️ Reports whether a complete physical selection is ready.
    pub fn is_complete(&self) -> bool { self.complete }

    /// 📏️ Quotes transfer of one original-bound coordinate proof.
    pub fn proof_demand() -> RetirementDemand { fixed(size_of::<Option<OriginalCoordinateProof>>()) }

    /// 📤️ Transfers a proof only for the same retained mutation, snapshot and worksheet root.
    pub fn transfer<M: NumericCoordinateSource, S: WorksheetChildrenStorage>(&self, mutation: RetainedCloneRef<'_, M>, original: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>, output: &mut Option<OriginalCoordinateProof>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric coordinate proof output occupied")); }
            if !self.complete { return Ok(None); }
            let demand = Self::proof_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 { return Ok(None); }
            if !effect.performed(3)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric coordinate requires original Source"))?.issuer();
            if issuer != self.issuer || mutation.reference_identity() != self.mutation || original.reference_identity() != self.original || root.reference_identity() != self.root || !source_matches(original, root, self.part) || mutation.get().numeric_coordinate(self.index) != Some(self.coordinate) { return Err(ValueError::invariant("numeric coordinate source changed")); }
            let result = self.first.map_or(CoordinateOutcome::Missing, CoordinateOutcome::Found);
            *output = Some(OriginalCoordinateProof { issuer, mutation: self.mutation, original: self.original, root: self.root, part: self.part, index: self.index, coordinate: self.coordinate, result });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

impl OriginalCoordinateProof {
    /// 📏️ Quotes one original-bound proof check.
    pub fn check_demand() -> RetirementDemand { fixed(size_of::<Option<CoordinateOutcome>>()) }

    /// ✅️ Transfers the physical result only for the exact original selection.
    pub fn check<M: NumericCoordinateSource, S: WorksheetChildrenStorage>(&self, mutation: RetainedCloneRef<'_, M>, index: usize, original: RetainedCloneRef<'_, S>, root: RetainedCloneRef<'_, XmlNode>, part: usize, output: &mut Option<CoordinateOutcome>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric coordinate result occupied")); }
            let demand = Self::check_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 { return Ok(None); }
            if !effect.performed(3)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric coordinate requires original Source"))?.issuer();
            if issuer != self.issuer || mutation.reference_identity() != self.mutation || original.reference_identity() != self.original || root.reference_identity() != self.root || index != self.index || part != self.part || !source_matches(original, root, part) || mutation.get().numeric_coordinate(index) != Some(self.coordinate) { return Err(ValueError::invariant("numeric coordinate proof source changed")); }
            *output = Some(self.result);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

#[path = "batch.rs"]
pub mod batch;
