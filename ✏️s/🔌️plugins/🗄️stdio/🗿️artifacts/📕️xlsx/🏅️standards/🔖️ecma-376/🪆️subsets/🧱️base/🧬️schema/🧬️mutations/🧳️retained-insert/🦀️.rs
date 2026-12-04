//! 🧳️ Bounded physical placement discovery for an authored scalar insertion.

use super::xlsx_inferences::{cell_address::{worksheet_cells::{WorksheetCellCursor, WorksheetCellStatus}, XLSX_MAX_COLUMN, XLSX_MAX_ROW}, cell_placement::WorksheetInsertionProbe};
use super::xlsx_model::vocabulary::{WorksheetAxis, revision::WorksheetChildInsertion};
use semio_framework_value::retained_clone::RetainedCloneRef;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 📍️ Physical inputs needed for a sparse insertion and its eventual inverse address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScalarInsertionSite {
    pub insertion: WorksheetChildInsertion,
    pub previous: Option<u32>,
    pub keep_row: bool,
}

/// 🚦️ Reports a bounded placement scan without asserting mutation admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarInsertionProgress { Progress, Complete(ScalarInsertionSite) }

/// 🧭️ Scans the exact issued worksheet source and retains only fixed-size placement state.
pub struct ScalarInsertionScan {
    source: (u64, usize, usize, usize),
    row: u32,
    column: u32,
    cells: WorksheetCellCursor,
    rows: WorksheetInsertionProbe,
    columns: WorksheetInsertionProbe,
    matching_row: Option<usize>,
    occupied: bool,
    complete: Option<ScalarInsertionSite>,
}

impl ScalarInsertionScan {
    /// 🪪️ Binds the scan to an issued original worksheet root and a valid target coordinate.
    pub fn new(source: RetainedCloneRef<'_, XmlNode>, row: u32, column: u32) -> Result<Self, &'static str> {
        if row == 0 || row > XLSX_MAX_ROW || column > XLSX_MAX_COLUMN { return Err("invalid scalar insertion coordinate"); }
        Ok(Self { source: source.reference_identity(), row, column, cells: Default::default(), rows: Default::default(), columns: Default::default(), matching_row: None, occupied: false, complete: None })
    }

    /// ⏭️ Scans at most the granted work; the caller admits the fixed state writes separately.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, XmlNode>, grant: usize) -> Result<(usize, ScalarInsertionProgress), &'static str> {
        if self.source != source.reference_identity() { return Err("scalar insertion source changed"); }
        if let Some(site) = self.complete { return Ok((0, ScalarInsertionProgress::Complete(site))); }
        if grant < 2 { return Ok((0, ScalarInsertionProgress::Progress)); }
        let root = source.get();
        let (work, status) = self.cells.advance(root, grant - 1)?;
        match status {
            WorksheetCellStatus::Row { index, row, explicit } => {
                self.rows.record(index, row, explicit, self.row);
                if row == self.row && self.matching_row.is_none() { self.matching_row = Some(index); }
            }
            WorksheetCellStatus::Cell(cell) => {
                self.occupied |= cell.row == self.row && cell.col == self.column;
                if self.matching_row == Some(cell.path[1]) { self.columns.record(cell.path[2], cell.col, cell.explicit, self.column); }
            }
            WorksheetCellStatus::Complete => {
                if self.occupied { return Err("scalar insertion target is occupied"); }
                let sheet_data = self.cells.sheet_data_index(root)?;
                let (insertion, previous, keep_row) = match self.matching_row {
                    Some(row) => { let (cell, previous) = self.columns.resolve(WorksheetAxis::Columns(self.row), self.column)?; (WorksheetChildInsertion::Cell { sheet_data, row, cell }, previous, true) }
                    None => { let (row, previous) = self.rows.resolve(WorksheetAxis::Rows, self.row)?; (WorksheetChildInsertion::Row { sheet_data, row }, previous, false) }
                };
                let site = ScalarInsertionSite { insertion, previous, keep_row };
                self.complete = Some(site);
                return Ok((work + 1, ScalarInsertionProgress::Complete(site)));
            }
            _ => {}
        }
        Ok((work + 1, ScalarInsertionProgress::Progress))
    }
}

/// 🚦️ Reports a complete physical and array-ownership proof, or a separately funded storage need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarVacancyProgress {
    Progress,
    NeedStorage(super::cell_address::array_groups::OverlapStorage),
    Complete(ScalarInsertionSite),
}

/// 🛡️ Combines exact physical vacancy with the cold scalar insertion's array-membership rule.
pub struct ScalarVacancyProof {
    source: (u64, usize, usize, usize),
    placement: ScalarInsertionScan,
    membership: super::cell_address::array_groups::ArrayCreationVacancyCursor,
    site: Option<ScalarInsertionSite>,
    complete: bool,
}

impl ScalarVacancyProof {
    /// 🪪️ Binds both scans to one original root and target coordinate.
    pub fn new(source: RetainedCloneRef<'_, XmlNode>, row: u32, column: u32) -> Result<Self, &'static str> {
        Ok(Self { source: source.reference_identity(), placement: ScalarInsertionScan::new(source, row, column)?, membership: super::cell_address::array_groups::ArrayCreationVacancyCursor::new((row, column, row, column)), site: None, complete: false })
    }

    /// ⏭️ Advances the proof by granted work; backing growth and fixed state writes are admitted by the caller.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, XmlNode>, grant: usize) -> Result<(usize, ScalarVacancyProgress), &'static str> {
        use super::cell_address::array_groups::ArrayGroupStatus;
        if self.source != source.reference_identity() { return Err("scalar vacancy source changed"); }
        if self.membership.is_retiring() { return Err("scalar vacancy is retiring"); }
        if self.complete { return Ok((0, ScalarVacancyProgress::Complete(self.site.expect("completed scalar placement")))); }
        if grant < 3 { return Ok((0, ScalarVacancyProgress::Progress)); }
        if self.site.is_none() {
            let (work, status) = self.placement.advance(source, grant - 1)?;
            if let ScalarInsertionProgress::Complete(site) = status { self.site = Some(site); }
            return Ok((work + 1, ScalarVacancyProgress::Progress));
        }
        let (work, status) = self.membership.advance_membership(source.get(), grant - 1)?;
        match status {
            ArrayGroupStatus::NeedStorage(demand) => Ok((work + 1, ScalarVacancyProgress::NeedStorage(demand))),
            ArrayGroupStatus::Complete => {
                if self.membership.membership().ok_or("array membership result missing")? { return Err("a multi-cell array formula must be edited as a whole range"); }
                self.complete = true;
                Ok((work + 1, ScalarVacancyProgress::Complete(self.site.expect("completed scalar placement"))))
            }
            _ => Ok((work + 1, ScalarVacancyProgress::Progress)),
        }
    }

    /// 📐️ Reports the physical coordinate selected by this original proof.
    pub fn target(&self) -> (u32, u32) { (self.placement.row, self.placement.column) }

    /// 📍️ Borrows the completed source-bound placement before retirement.
    pub fn verified_site(&self, source: RetainedCloneRef<'_, XmlNode>) -> Result<ScalarInsertionSite, &'static str> {
        if self.source != source.reference_identity() || !self.complete || self.membership.is_retiring() { return Err("scalar vacancy is not verified for this source"); }
        self.site.ok_or("scalar vacancy placement missing")
    }

    /// 💾️ Selects caller-owned, separately retired backing growth for the scanner.
    pub fn select_growth(&self, demand: super::cell_address::array_groups::OverlapStorage) -> Result<super::xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth, semio_framework_value::ValueError> { self.membership.select_growth(demand) }
    /// 📏️ Quotes the next caller-owned backing growth turn.
    pub fn growth_demand(&self, growth: &super::xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.membership.growth_demand(growth) }
    /// ⏭️ Performs one paid backing growth turn.
    pub fn advance_growth(&mut self, growth: &mut super::xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> { self.membership.advance_growth(growth, effect) }
    /// 🛑️ Reports whether the original proof has entered retirement.
    pub fn is_retiring(&self) -> bool { self.membership.is_retiring() }
    /// 🛑️ Seals the proof before independently retiring its internal storage.
    pub fn begin_retirement(&mut self) { self.membership.begin_retirement(); }
    /// 📨️ Transfers any scanner diagnostic for separately admitted retirement.
    pub fn take_retirement_diagnostic(&mut self) -> Option<&'static str> { self.membership.take_retirement_diagnostic() }
    /// 📏️ Quotes the next scratch release and its fixed metadata write.
    pub fn next_release(&self) -> (usize, usize) { (self.membership.next_release_bytes(), self.membership.next_release_copy_bytes()) }
    /// ♻️ Releases at most one granted scratch allocation.
    pub fn release_storage(&mut self, granted: usize) -> usize { self.membership.release_storage(granted) }
    /// ✅️ Reports completion only after all scanner-owned storage and diagnostics have retired.
    pub fn retirement_ready(&self) -> bool { self.membership.retirement_ready() }
}
