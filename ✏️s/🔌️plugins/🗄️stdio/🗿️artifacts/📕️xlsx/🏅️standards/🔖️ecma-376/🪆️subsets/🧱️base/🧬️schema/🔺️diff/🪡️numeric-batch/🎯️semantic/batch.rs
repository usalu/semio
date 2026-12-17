//! 🧮 Bounded physical-order selection for a sorted original numeric batch.

use crate::effect::{Identity, fixed, paid, progress};
use super::{ NumericCoordinateSource, NumericWorksheetSources, OriginalCoordinateSelection, OriginalWorksheetMatch, SelectedRowView, source_matches};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_cells::{WorksheetCellCursor, WorksheetCellStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::XLSX_NUMERIC_BATCH_MAX_CELLS as MAX_CELLS;
const MATCH_WORK: u64 = 3;

#[derive(Clone, Copy)]
struct Binding {
    issuer: OriginalSourceTurnIssuerIdentity,
    mutation: Identity,
    snapshot: Identity,
    root: Identity,
    part: usize,
}

impl Binding {
    fn verify<M>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, root: RetainedCloneRef<'_, XmlNode>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || mutation.reference_identity() != self.mutation
            || snapshot.reference_identity() != self.snapshot
            || root.reference_identity() != self.root
            || !source_matches(snapshot, root, self.part)
        {
            return Err(ValueError::invariant("numeric batch coordinate source changed"));
        }
        Ok(())
    }
}

/// 🚦 The paid worksheet selection state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchCoordinateStatus { Validating, Scanning, Complete, Missing, Refused }

impl BatchCoordinateStatus {
    /// 🛑 Reports whether all selection work has settled.
    pub fn is_terminal(self) -> bool { matches!(self, Self::Complete | Self::Missing | Self::Refused) }
}

/// 🧭 Visits the original worksheet once and yields each selected cell's first physical position.
pub struct OriginalBatchCoordinateSelection {
    binding: Binding,
    phase: BatchCoordinateStatus,
    count: usize,
    checked: usize,
    previous: Option<(u32, u32)>,
    remaining: usize,
    seen: [u64; MAX_CELLS / u64::BITS as usize],
    selected_row: bool,
    cursor: WorksheetCellCursor,
}

/// 🪪 One physical cell from the exact selected worksheet and immutable numeric mutation.
#[derive(Clone, Copy)]
pub struct OriginalBatchCoordinateMatch {
    binding: Binding,
    index: usize,
    coordinate: (u32, u32),
    path: [usize; 3],
}

impl OriginalBatchCoordinateSelection {
    /// 📏 Quotes fixed batch-selection state, including the bounded duplicate bitmap.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🌱 Begins validation under the exact authenticated worksheet authority.
    pub fn receive<M: NumericCoordinateSource>(sources: &NumericWorksheetSources<'_, M>, matched: &OriginalWorksheetMatch, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::receive_demand(), 3, |effect| {
            if output.is_some() { return Err(ValueError::invariant("numeric coordinate batch output occupied")); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric coordinate batch requires original Source"))?.issuer();
            let part = sources.authenticated_part(matched, issuer)?;
            let count = sources.mutation.get().coordinate_count();
            if !(1..=MAX_CELLS).contains(&count) { return Err(ValueError::invariant("numeric coordinate batch count invalid")); }
            let binding = Binding {
                issuer, part, mutation: sources.mutation.reference_identity(),
                snapshot: sources.snapshot.reference_identity(), root: sources.root.reference_identity(),
            };
            *output = Some(Self {
                binding, phase: BatchCoordinateStatus::Validating, count, checked: 0, previous: None,
                remaining: count, seen: [0; MAX_CELLS / u64::BITS as usize], selected_row: false,
                cursor: WorksheetCellCursor::default(),
            });
            Ok(())
        })
    }

    /// 🔍 Exposes completion, absent target or refusal without publishing any edit.
    pub fn status(&self) -> BatchCoordinateStatus { self.phase }

    pub(crate) fn completed_coordinate_count<M>(&self, sources: &NumericWorksheetSources<'_, M>, effect: &RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
        self.binding.verify(sources.mutation, sources.snapshot, sources.root, effect)?;
        if self.phase != BatchCoordinateStatus::Complete {
            return Err(ValueError::invariant("numeric worksheet coordinate scan is incomplete"));
        }
        Ok(self.count)
    }

    /// 🧾 Quotes one next paid validation or worksheet cut and a possible candidate proof.
    pub fn advance_demand() -> RetirementDemand {
        fixed(size_of::<WorksheetCellCursor>() + size_of::<Option<(u32, u32)>>()
            + 2 * size_of::<usize>() + size_of::<u64>() + size_of::<bool>()
            + size_of::<BatchCoordinateStatus>() + size_of::<Option<OriginalBatchCoordinateMatch>>())
    }

    /// ⏱ Quotes fixed binding work and the bounded lookup or coordinate validation.
    pub fn advance_work(&self, body: usize) -> u64 {
        match self.phase {
            BatchCoordinateStatus::Validating => 5,
            BatchCoordinateStatus::Scanning => (body as u64).saturating_add(5 + u64::from(MAX_CELLS.ilog2()) + 2),
            _ => 0,
        }
    }

    /// ⏭ Validates one original coordinate or visits a bounded worksheet cut.
    pub fn advance<M: NumericCoordinateSource>(&mut self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, root: RetainedCloneRef<'_, XmlNode>, body: usize, output: &mut Option<OriginalBatchCoordinateMatch>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        if self.phase.is_terminal() { return RetainedWorkOutcome { result: Ok(Some(Default::default())), work: 0 }; }
        paid(effect, Self::advance_demand(), self.advance_work(body), |effect| {
            if output.is_some() || !(1..=4096).contains(&body) {
                return Err(ValueError::invariant("numeric batch coordinate work or output invalid"));
            }
            self.binding.verify(mutation, snapshot, root, effect)?;
            let source = mutation.get();
            let result = if self.phase == BatchCoordinateStatus::Validating {
                self.validate_coordinate(source)
            } else {
                self.scan(source, root.get(), body, output)
            };
            if result.is_err() { self.phase = BatchCoordinateStatus::Refused; }
            result.map_err(|error| error.with_retained_progress(progress(Self::advance_demand())))
        })
    }

    fn validate_coordinate<M: NumericCoordinateSource>(&mut self, source: &M) -> Result<(), ValueError> {
        let coordinate = coordinate(source, self.checked)?;
        if !OriginalCoordinateSelection::valid_coordinate(coordinate) || self.previous.is_some_and(|previous| previous >= coordinate) {
            return Err(ValueError::invariant("numeric batch coordinates must be valid, sorted and unique"));
        }
        self.previous = Some(coordinate);
        self.checked += 1;
        if self.checked == self.count { self.phase = BatchCoordinateStatus::Scanning; }
        Ok(())
    }

    fn scan<M: NumericCoordinateSource>(&mut self, source: &M, root: &XmlNode, body: usize, output: &mut Option<OriginalBatchCoordinateMatch>) -> Result<(), ValueError> {
        let view = SelectedRowView { root, selected: self.selected_row };
        let (_, status) = self.cursor.advance_in(&view, body).map_err(ValueError::invariant)?;
        match status {
            WorksheetCellStatus::Row { row, .. } => {
                let index = lower_bound(source, self.count, (row, 0))?;
                self.selected_row = index < self.count && coordinate(source, index)?.0 == row;
            }
            WorksheetCellStatus::Cell(cell) => {
                let key = (cell.row, cell.col);
                let index = lower_bound(source, self.count, key)?;
                if index == self.count || coordinate(source, index)? != key { return Ok(()); }
                let bits = u64::BITS as usize;
                let word = &mut self.seen[index / bits];
                let bit = 1u64 << (index % bits);
                if *word & bit == 0 {
                    *word |= bit;
                    self.remaining -= 1;
                    *output = Some(OriginalBatchCoordinateMatch { binding: self.binding, index, coordinate: key, path: cell.path });
                }
            }
            WorksheetCellStatus::Complete => {
                self.cursor.sheet_data_index(root).map_err(ValueError::invariant)?;
                self.phase = if self.remaining == 0 { BatchCoordinateStatus::Complete } else { BatchCoordinateStatus::Missing };
            }
            _ => {}
        }
        Ok(())
    }
}

impl OriginalBatchCoordinateMatch {
    pub(crate) fn checked_position<M: NumericCoordinateSource>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, root: RetainedCloneRef<'_, XmlNode>, effect: &RetainedAllocationEffect<'_>) -> Result<(usize, [usize; 3]), ValueError> {
        self.binding.verify(mutation, snapshot, root, effect)?;
        if coordinate(mutation.get(), self.index)? != self.coordinate {
            return Err(ValueError::invariant("numeric batch coordinate result unavailable"));
        }
        Ok((self.index, self.path))
    }

    /// 📐 Quotes transfer of one authenticated mutation index and physical path.
    pub fn check_demand() -> RetirementDemand { fixed(size_of::<Option<(usize, [usize; 3])>>()) }

    /// 📍 Resolves the match in the same original Source before preparing its value.
    pub fn check<M: NumericCoordinateSource>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, root: RetainedCloneRef<'_, XmlNode>, output: &mut Option<(usize, [usize; 3])>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::check_demand(), MATCH_WORK, |effect| {
            if output.is_some() { return Err(ValueError::invariant("numeric batch coordinate result unavailable")); }
            *output = Some(self.checked_position(mutation, snapshot, root, effect)?);
            Ok(())
        })
    }
}

fn coordinate<M: NumericCoordinateSource>(source: &M, index: usize) -> Result<(u32, u32), ValueError> {
    source.numeric_coordinate(index).ok_or_else(|| ValueError::invariant("numeric batch authored coordinate missing"))
}

fn lower_bound<M: NumericCoordinateSource>(source: &M, count: usize, key: (u32, u32)) -> Result<usize, ValueError> {
    let (mut low, mut high) = (0, count);
    while low < high {
        let mid = low + (high - low) / 2;
        if coordinate(source, mid)? < key { low = mid + 1; } else { high = mid; }
    }
    Ok(low)
}
