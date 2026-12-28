//! 🧮️ Resumable worksheet array ownership discovery and overlap validation.

use super::{XmlRevisionView, MaterializedRevisionView, WorksheetAttributeCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XmlNode};
use super::worksheet_cells::{WorksheetCellCursor, WorksheetCellPosition, WorksheetCellStatus};
use crate::standards::v_ecma_376::subsets::base::schema::inferences::inventory::rectangle_scan::{rectangle_intersects, Rectangle};
use crate::standards::v_ecma_376::subsets::base::schema::inferences::cell_placement::WorksheetInsertionProbe;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::array_formula::{ArrayFormulaGroup, ArrayRangeCursor};

#[path = "🔗️merges/🦀️.rs"]
mod merges;
pub use merges::{WorksheetMergeAnchorCursor, covered_merge_anchor, worksheet_merge_ranges};
#[path = "🕳️vacancy/🦀️.rs"]
mod vacancy;
pub use vacancy::{validate_array_creation_bounds, validate_array_vacancy, ArrayCreationVacancyCursor};

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::{ArrayOverlapSweep, OverlapRecordStatus, OverlapStatus};
pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::{OverlapStorage, OverlapStorageEffect};

const OVERLAP: &str = "overlapping array formula ranges";

/// 🚦️ Reports whether the worksheet scan and overlap sweep have finished.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArrayGroupStatus { Progress, NeedBudget(usize), NeedStorage(OverlapStorage), Complete }

/// 📚️ Discovers array groups in document order without retaining references to the snapshot.
#[derive(Default)]
pub struct ArrayGroupCursor {
    cells: WorksheetCellCursor,
    current: Option<WorksheetCellPosition>,
    formulas: FormulaChildCursor,
    overlap: ArrayOverlapSweep,
    candidate: Option<[u32; 4]>,
    streaming: bool, ready: Option<(WorksheetCellPosition,[u32;4])>,
    groups: Vec<ArrayFormulaGroup>,
    vacancy: Option<ArrayVacancy>,
    failure: Option<&'static str>,
    cells_complete: bool,
    dispatch_paid: bool,
    complete: bool,
}

#[derive(Default)]
struct ArrayVacancy {
    target: Rectangle,
    occupied: bool,
    existing_array: bool,
    matching_row: Option<usize>,
    row_insertion: WorksheetInsertionProbe,
    cell_insertion: WorksheetInsertionProbe,
}

impl ArrayGroupCursor {
    /// ⏭️ Advances the scan by at most the granted work while retaining physical worksheet positions.
    pub fn advance(&mut self, root: &XmlNode, maximum_work: usize) -> Result<(usize, ArrayGroupStatus), &'static str> { self.advance_in(&MaterializedRevisionView::new(root), maximum_work) }

    /// 🌳 Discovers groups in the same effective child order as canonical revisions.
    pub fn advance_in<V: XmlRevisionView>(&mut self, view: &V, maximum_work: usize) -> Result<(usize, ArrayGroupStatus), &'static str> {
        let root = view.header(view.root()).0;
        use ArrayGroupStatus as S;
        if self.complete { return Ok((0, S::Complete)); }
        if self.ready.is_some() { return Ok((0, S::Progress)); }
        if maximum_work == 0 { return Ok((0, S::NeedBudget(1))); }
        if let (false, Some(bounds @ [first_row, first_col, last_row, last_col])) = (self.cells_complete, self.candidate) {
            let (work, status) = self.overlap.record_step(bounds, maximum_work);
            let recorded = match status {
                OverlapRecordStatus::Progress => return Ok((work, S::Progress)),
                OverlapRecordStatus::NeedStorage(demand) => return Ok((work, S::NeedStorage(demand))),
                OverlapRecordStatus::Mismatch => return Err("array overlap record state changed"),
                OverlapRecordStatus::Duplicate => false,
                OverlapRecordStatus::Inserted => true,
            };
            self.candidate = None;
            if !recorded {
                self.failure = Some(OVERLAP);
                self.current = None;
            } else if self.streaming {
                self.ready = Some((*self.current.as_ref().expect("array candidate cell"), bounds));
            } else if let Some(vacancy) = &mut self.vacancy {
                vacancy.existing_array |= rectangle_intersects(vacancy.target, (first_row, first_col, last_row, last_col));
            } else {
                let position = self.current.as_ref().expect("array candidate cell");
                self.groups.push(ArrayFormulaGroup { anchor_path: position.path.to_vec(), first_row, first_col, last_row, last_col });
            }
            return Ok((work, S::Progress));
        }
        let dispatch = if self.dispatch_paid { self.dispatch_paid = false; 0 } else { 1 };
        if maximum_work == dispatch { self.dispatch_paid = true; return Ok((dispatch, S::Progress)); }
        let grant = maximum_work - dispatch;
        if self.cells_complete {
            let (work, status) = self.overlap.advance(grant);
            return match status {
                OverlapStatus::Pending => Ok((work + dispatch, S::Progress)),
                OverlapStatus::Overlapping => Err(OVERLAP),
                OverlapStatus::Clear => {
                    if let Some(error) = &self.failure { return Err(*error); }
                    self.complete = true;
                    Ok((work + dispatch, S::Complete))
                }
            };
        }
        if let Some(position) = &self.current {
            let (ancestors, cell) = cell_ancestors_in(view, position.path)?;
            let namespace = self.cells.namespace(root).ok_or("worksheet namespace missing")?;
            let result = self.formulas.advance_in(view, cell, ancestors, namespace, grant);
            let work = match result {
                Ok((work, FormulaStatus::Progress)) => work,
                Ok((work, FormulaStatus::Complete)) => { self.current = None; work }
                Ok((work, FormulaStatus::Candidate((first_row, first_col, last_row, last_col)))) => {
                    if (first_row, first_col) != (position.row, position.col) {
                        self.failure = Some("invalid array formula anchor or range");
                        self.current = None;
                    } else {
                        self.candidate = Some([first_row, first_col, last_row, last_col]);
                    }
                    work
                }
                Err(error) => {
                    self.failure = Some(error);
                    self.current = None;
                    grant
                }
            };
            return Ok((work + dispatch, S::Progress));
        }
        let (work, status) = self.cells.advance_in(view, grant)?;
        match status {
            WorksheetCellStatus::Progress => {},
            WorksheetCellStatus::Row { index, row, explicit } => {
                if let Some(vacancy) = &mut self.vacancy {
                    vacancy.row_insertion.record(index, row, explicit, vacancy.target.0);
                    if row == vacancy.target.0 && vacancy.matching_row.is_none() { vacancy.matching_row = Some(index); }
                }
            },
            WorksheetCellStatus::Cell(position) if self.failure.is_none() => {
                if let Some(vacancy) = &mut self.vacancy {
                    vacancy.occupied |= rectangle_intersects(vacancy.target, (position.row, position.col, position.row, position.col));
                    if vacancy.matching_row == Some(position.path[1]) { vacancy.cell_insertion.record(position.path[2], position.col, position.explicit, vacancy.target.1); }
                }
                self.current = Some(position);
                self.formulas = FormulaChildCursor::default();
            }
            WorksheetCellStatus::Cell(_) => {},
            WorksheetCellStatus::Complete => self.cells_complete = true,
        }
        Ok((work + dispatch, S::Progress))
    }

    fn sheet_data_index(&self, root: &XmlNode) -> Result<usize, &'static str> {
        if !self.complete { return Err("array group scan is incomplete"); }
        self.cells.sheet_data_index(root)
    }

    /// 💾️ Admits a pending overlap allocation before candidate discovery can continue.
    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> { self.overlap.reserve(demand) }

    /// 📦️ Transfers the validated groups after the complete worksheet and sweep have passed.
    pub fn finish(self) -> Option<Vec<ArrayFormulaGroup>> { self.complete.then_some(self.groups) }
}

/// 🔎️ Collects valid array groups in XML order through the same retained cursor.
pub fn array_formula_groups(root: &XmlNode) -> Result<Vec<ArrayFormulaGroup>, String> {
    let mut cursor = ArrayGroupCursor::default();
    loop {
        match cursor.advance(root, usize::MAX)?.1 {
            ArrayGroupStatus::Complete => break,
            ArrayGroupStatus::NeedStorage(demand) => { cursor.reserve(demand)?; }
            _ => {}
        }
    }
    cursor.finish().ok_or_else(|| "array group scan incomplete".into())
}

fn cell_ancestors_in<V: XmlRevisionView>(view: &V, path: [usize; 3]) -> Result<([&XmlNode; 4], V::Node), &'static str> {
    let root = view.root(); let mut handles = [root; 4];
    for (depth, index) in path.into_iter().enumerate() {
        handles[depth + 1] = view.child(handles[depth], index).ok_or("worksheet cell path changed")?;
    }
    Ok((handles.map(|node| view.header(node).0), handles[3]))
}

enum FormulaStatus { Progress, Complete, Candidate((u32, u32, u32, u32)) }

#[derive(Default)]
struct FormulaChildCursor {
    index: usize,
    phase: u8,
    compared: usize,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    attribute: WorksheetAttributeCursor,
    range: ArrayRangeCursor,
}

impl FormulaChildCursor {
    fn next(&mut self) {
        *self = Self { index: self.index + 1, ..Self::default() };
    }

    fn advance_in<V: XmlRevisionView>(&mut self, view: &V, cell: V::Node, cells: [&XmlNode; 4], expected: &str, grant: usize) -> Result<(usize, FormulaStatus), &'static str> {
        use FormulaStatus as S;
        if !matches!(cells[3], XmlNode::Element { .. }) { return Err("worksheet cell changed"); }
        let Some(child) = view.child(cell, self.index) else { return Ok((0, S::Complete)) }; let node = view.header(child).0;
        let XmlNode::Element { name, .. } = node else {
            self.next();
            return Ok((1, S::Progress));
        };
        let ancestors = [cells[0], cells[1], cells[2], cells[3], node];
        match self.phase {
            0 => {
                let (work, done) = self.name.advance(name, grant);
                if done { self.phase = 1; }
                Ok((work, S::Progress))
            }
            1 => {
                let (prefix, local) = self.name.parts(name).ok_or("array formula name changed")?;
                let (work, done) = self.namespace.advance(&ancestors, prefix, grant);
                if done {
                    let ns = self.namespace.namespace(&ancestors).or_else(|| prefix.is_empty().then_some(""))
                        .ok_or("unbound XML namespace prefix in formula element")?;
                    if local == "f" && ns.len() == expected.len() { self.phase = 2; } else { self.next(); }
                }
                Ok((work, S::Progress))
            }
            2 => {
                let ns = self.namespace.namespace(&ancestors).unwrap_or("");
                let start = self.compared;
                let end = start + grant.min(ns.len() - start);
                if ns.as_bytes()[start..end] != expected.as_bytes()[start..end] {
                    self.next();
                } else {
                    self.compared = end;
                    if end == ns.len() { self.phase = 3; }
                }
                Ok((end - start, S::Progress))
            }
            3 | 4 => {
                let attribute = if self.phase == 3 { "t" } else { "ref" };
                let (work, done) = self.attribute.advance_for(&ancestors, attribute, &[""], grant)
?;
                if !done { return Ok((work, S::Progress)); }
                if self.phase == 3 {
                    if self.attribute.value(node) == Some("array") {
                        self.attribute = WorksheetAttributeCursor::default();
                        self.phase = 4;
                    } else { self.next(); }
                } else {
                    if self.attribute.value(node).is_none() { return Err("array formula has no range"); }
                    self.phase = 5;
                }
                Ok((work, S::Progress))
            }
            5 => {
                let reference = self.attribute.value(node).ok_or("array formula has no range")?;
                let (work, done) = self.range.advance(reference, grant);
                if !done { return Ok((work, S::Progress)); }
                let bounds = self.range.bounds().ok_or("invalid array formula range")?;
                self.next();
                Ok((work, S::Candidate(bounds)))
            }
            _ => Err("invalid array formula candidate cursor"),
        }
    }
}
