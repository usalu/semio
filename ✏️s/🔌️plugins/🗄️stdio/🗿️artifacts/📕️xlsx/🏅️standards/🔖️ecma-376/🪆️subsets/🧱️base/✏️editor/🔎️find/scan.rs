//! 📖 Paid original-source scanning of one worksheet's authored cell text.

use super::{Matcher, Pattern};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::WorksheetMergeAnchorCursor;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::OriginalWorksheetRead;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{worksheet_cell_text::{WorksheetCellTextCursor, WorksheetCellTextStatus}, worksheet_cells::{WorksheetCellCursor, WorksheetCellPosition, WorksheetCellStatus}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 🚦 The next paid search state or required shared-string path capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanStep { Waiting, Progress, NeedPathBytes(usize), Complete }

struct ScanState {
    cells: WorksheetCellCursor,
    text: WorksheetCellTextCursor,
    matcher: Matcher,
    cell: Option<WorksheetCellPosition>,
    coverage: Option<WorksheetMergeAnchorCursor>,
    no_merges: bool,
    start: Option<(u32, u32)>,
    after: Option<WorksheetCellPosition>,
    wrapped: Option<WorksheetCellPosition>,
    need_path: usize,
    visited: u64,
    complete: bool,
}

impl ScanState {
    fn new(pattern: &Pattern, start: Option<(u32, u32)>) -> Self {
        Self { cells: WorksheetCellCursor::default(), text: WorksheetCellTextCursor::default(), matcher: Matcher::new(pattern), cell: None, coverage: start.map(|(row, column)| WorksheetMergeAnchorCursor::new(row, column)), no_merges: false, start, after: None, wrapped: None, need_path: 0, visited: 0, complete: false }
    }

    fn unit(&mut self, snapshot: &XlsxSnapshot, workbook: &[u8], root: &XmlNode, path: &mut [u8]) -> Result<(), &'static str> {
        if self.complete { return Ok(()); }
        if self.need_path > path.len() { return Ok(()); }
        self.need_path = 0;
        if let Some(coverage) = &mut self.coverage {
            coverage.advance(root, 1)?;
            if let Some((anchor, has_merges)) = coverage.result() {
                self.no_merges = !has_merges;
                self.coverage = None;
                if let Some(cell) = self.cell.take() {
                    if anchor.is_none() { self.record(cell); }
                } else {
                    self.start = anchor.or(self.start);
                }
            }
            return Ok(());
        }
        if self.matcher.has_pending() { self.matcher.advance_pending(1)?; return Ok(()); }
        if let Some(cell) = self.cell {
            match self.text.advance(snapshot, workbook, root, cell, path, 1)?.1 {
                WorksheetCellTextStatus::Progress => {},
                WorksheetCellTextStatus::Character(character) => self.matcher.push_char(character)?,
                WorksheetCellTextStatus::NeedPathBytes(bytes) => self.need_path = bytes,
                WorksheetCellTextStatus::Complete => {
                    let matched = self.matcher.finish();
                    self.matcher.next_cell()?;
                    self.text.reset_cell();
                    if matched && self.improves_result(cell) {
                        if self.no_merges {
                            self.record(cell);
                        } else {
                            self.coverage = Some(WorksheetMergeAnchorCursor::new(cell.row, cell.col));
                            return Ok(());
                        }
                    }
                    self.cell = None;
                },
            }
        } else {
            match self.cells.advance(root, 1)?.1 {
                WorksheetCellStatus::Cell(cell) => { self.cell = Some(cell); self.visited = self.visited.saturating_add(1); },
                WorksheetCellStatus::Complete => { self.cells.sheet_data_index(root)?; self.complete = true; },
                _ => {},
            }
        }
        Ok(())
    }

    fn wraps(&self, coordinate: (u32, u32)) -> bool {
        self.start.is_some_and(|start| coordinate <= start)
    }

    fn improves_result(&self, cell: WorksheetCellPosition) -> bool {
        let coordinate = (cell.row, cell.col);
        let target = if self.wraps(coordinate) { self.wrapped } else { self.after };
        target.is_none_or(|held| coordinate < (held.row, held.col))
    }

    fn record(&mut self, cell: WorksheetCellPosition) {
        let coordinate = (cell.row, cell.col);
        let target = if self.wraps(coordinate) { &mut self.wrapped } else { &mut self.after };
        if target.is_none_or(|held| coordinate < (held.row, held.col)) { *target = Some(cell); }
    }
}

/// 🔐 Retains a scan bound to the exact original Store read and worksheet.
pub struct FindScan { binding: OriginalSourceBinding, lease: (usize, u16, u64), part: usize, workbook: (usize, usize), state: ScanState, settled: bool }

impl FindScan {
    /// 📏 Quotes fixed-state admission and scanner transitions.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    pub fn step_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<WorksheetCellCursor>() + size_of::<WorksheetCellTextCursor>() + size_of::<Option<WorksheetCellPosition>>() * 3 + size_of::<Option<WorksheetMergeAnchorCursor>>() + size_of::<bool>() + size_of::<usize>() * 8 + size_of::<u64>() + 32, depth: 1, ..Default::default() }
    }

    /// 🎟 Binds the scanner to its original read and stable workbook-path storage.
    pub fn receive(read: &OriginalWorksheetRead, part: usize, workbook: &[u8], pattern: &Pattern, start: Option<(u32, u32)>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() || !read.matches_turn(cx) || !read.current() || read.snapshot().xml_parts.get(part).and_then(|part| part.document.root.as_ref()).is_none() {
            return Err(ValueError::invariant("find requires its current worksheet source").into());
        }
        let lease = read.lease().ok_or_else(|| ValueError::invariant("find requires a Store lease"))?;
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = Some(Self { binding, lease, part, workbook: (workbook.as_ptr() as usize, workbook.len()), state: ScanState::new(pattern, start), settled: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(scan) = output.as_mut() { scan.settled = true; }
        Ok(output.is_some())
    }

    fn current(&self, read: &OriginalWorksheetRead, workbook: &[u8], cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || !read.current() || read.lease() != Some(self.lease) || self.workbook != (workbook.as_ptr() as usize, workbook.len()) {
            return Err(ValueError::invariant("find source changed"));
        }
        Ok(())
    }

    /// ⏭ Performs at most 64 admitted traversal or matching units before yielding.
    pub fn advance(&mut self, read: &OriginalWorksheetRead, workbook: &[u8], path: &mut [u8], cx: &mut StepContext<'_>) -> Result<ScanStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.current(read, workbook, cx)?;
        if self.state.complete { return Ok(ScanStep::Complete); }
        if self.state.need_path > path.len() { return Ok(ScanStep::NeedPathBytes(self.state.need_path)); }
        let root = read.snapshot().xml_parts.get(self.part).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("find worksheet disappeared"))?;
        let demand = Self::step_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(ScanStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            let ceiling = effect.remaining_work_units()?.min(64);
            if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            self.settled = false;
            self.state.unit(read.snapshot(), workbook, root, path).map_err(|error| ValueError::invariant(error).with_retained_progress(progress))?;
            for _ in 1..ceiling {
                if self.state.complete || self.state.need_path > path.len() || !effect.performed(1)? { break; }
                self.state.unit(read.snapshot(), workbook, root, path).map_err(|error| ValueError::invariant(error).with_retained_progress(progress))?;
            }
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(ScanStep::Waiting) };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(if self.state.complete { ScanStep::Complete } else if self.state.need_path > path.len() { ScanStep::NeedPathBytes(self.state.need_path) } else { ScanStep::Progress })
    }

    /// 📍 Returns the next row-major hit, wrapping once after the starting cell.
    pub fn result(&self, read: &OriginalWorksheetRead, workbook: &[u8], cx: &StepContext<'_>) -> Result<Option<WorksheetCellPosition>, ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.current(read, workbook, cx)?;
        if !self.state.complete { return Err(ValueError::invariant("find is not complete")); }
        Ok(self.state.after.or(self.state.wrapped))
    }

    /// 💾 Reports the path capacity requested by the current cell.
    pub fn path_needed(&self) -> usize { self.state.need_path }

    /// 🔢 Reports visited source cells for operation progress.
    pub fn visited(&self) -> u64 { self.state.visited }

    /// ♻️ Returns the fixed scanner under its original retirement source.
    pub fn close(output: &mut Option<Self>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(scan) = output.as_ref() else { return Ok(true) };
        if !cx.original_retirement_active() || !scan.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(scan.lease) { return Err(ValueError::invariant("find retirement source changed").into()); }
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_finds_and_wraps_in_row_major_order() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/sheet-find.json")).unwrap();
        let snapshot = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../👁️viewer/🧪️tests/🧫️fixtures/picture.xlsx")).unwrap();
        let workbook = snapshot.workbook_part_path().unwrap();
        let root = snapshot.xml_part("xl/worksheets/sheet1.xml").unwrap().document.root.as_ref().unwrap();
        for case in cases.as_array().unwrap() {
            let start = case["start"].as_array().map(|position| (position[0].as_u64().unwrap() as u32, position[1].as_u64().unwrap() as u32));
            let pattern = Pattern::new(case["query"].as_str().unwrap(), false, false).unwrap();
            let mut scan = ScanState::new(&pattern, start);
            let mut path = [0u8; 1024];
            for _ in 0..1_000_000 {
                if scan.complete { break; }
                scan.unit(&snapshot, workbook.as_bytes(), root, &mut path).unwrap();
                assert!(scan.need_path <= path.len());
            }
            assert!(scan.complete, "{case}");
            let hit = scan.after.or(scan.wrapped).map(|cell| (cell.row as u64, cell.col as u64));
            assert_eq!(hit, case["row"].as_u64().zip(case["column"].as_u64()), "{case}");
        }
    }

    #[test]
    fn merged_cell_find_uses_visible_values_and_starts_at_the_anchor() {
        use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/merged-navigation.json")).unwrap();
        let mut snapshot = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../👁️viewer/🧪️tests/🧫️fixtures/picture.xlsx")).unwrap();
        let workbook = snapshot.workbook_part_path().unwrap();
        let worksheet = snapshot.worksheet_part_paths()[0].clone();
        let range = fixture["range"].as_str().unwrap();
        let mut rows = std::collections::BTreeMap::<u64, String>::new();
        for cell in fixture["cells"].as_array().unwrap() {
            let row = cell["position"][0].as_u64().unwrap();
            let reference = cell["ref"].as_str().unwrap();
            let text = cell["text"].as_str().unwrap();
            rows.entry(row).or_default().push_str(&format!(r#"<c r="{reference}" t="inlineStr"><is><t>{text}</t></is></c>"#));
        }
        let rows = rows.into_iter().map(|(row, cells)| format!(r#"<row r="{row}">{cells}</row>"#)).collect::<String>();
        let xml = format!(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData><mergeCells><mergeCell ref="{range}"/></mergeCells></worksheet>"#);
        snapshot.xml_part_mut(&worksheet).unwrap().document = xml_document_from_text(&xml).unwrap();
        let root = snapshot.xml_part(&worksheet).unwrap().document.root.as_ref().unwrap();
        for case in fixture["find"].as_array().unwrap() {
            let start = serde_json::from_value(case["start"].clone()).unwrap();
            let pattern = Pattern::new(case["query"].as_str().unwrap(), false, false).unwrap();
            let mut scan = ScanState::new(&pattern, start);
            for _ in 0..4096 {
                if scan.complete { break; }
                scan.unit(&snapshot, workbook.as_bytes(), root, &mut [0u8; 1024]).unwrap();
            }
            assert!(scan.complete, "{case}");
            let actual = scan.after.or(scan.wrapped).map(|cell| (cell.row, cell.col));
            assert_eq!(actual, serde_json::from_value::<Option<(u32, u32)>>(case["hit"].clone()).unwrap(), "{case}");
        }
        for case in fixture["goto"].as_array().unwrap() {
            let position: (u32, u32) = serde_json::from_value(case["position"].clone()).unwrap();
            let mut lookup = WorksheetMergeAnchorCursor::new(position.0, position.1);
            for _ in 0..1024 {
                if lookup.advance(root, 1).unwrap().1 { break; }
            }
            let (anchor, has_merges) = lookup.result().unwrap();
            assert!(has_merges);
            assert_eq!(anchor.unwrap_or(position), serde_json::from_value::<(u32, u32)>(case["anchor"].clone()).unwrap(), "{case}");
        }
    }
}
