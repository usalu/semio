//! 📚 Streams an ordered original worksheet into row-major array results.

use semio_plugin::retained_command::__job::OriginalSourceBinding;
use super::{Arc, OriginalTurnFailure, OriginalWorksheetRead, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, StepContext, ValueError, XlsxSnapshot, size_of};
use semio_s_artifact_stdio_xlsx_base_calculation::{NumericScalar, numeric_scalar_binary};
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{
    NumericPreview, range_expression::{RangeExpression, RangeExpressionStatus}, range_expression_work::RangeExpressionWork,
};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::worksheet_cells::{
    WorksheetCellCursor, WorksheetCellPosition, WorksheetCellStatus,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode;
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{effect::run_work, reference_literal::{LiteralCellCursor, LiteralStatus}};

/// 🧷 Supplies the original source and the range expression for one retained turn.
pub struct RangeRead<'a> {
    pub read: &'a OriginalWorksheetRead,
    pub generation: u64,
    pub revision: [u8; 32],
    pub owner: &'a Arc<XlsxSnapshot>,
    pub preview: &'a NumericPreview,
    pub range: &'a RangeExpressionWork,
}

impl RangeRead<'_> {
    fn expression(&self, cx: &StepContext<'_>) -> Result<RangeExpression, ValueError> {
        match self.range.status(self.read, self.generation, self.revision, self.owner, self.preview, cx)? {
            RangeExpressionStatus::Complete(expression) => Ok(expression),
            _ => Err(ValueError::invariant("range reader requires a complete expression")),
        }
    }

    fn part(&self, cx: &StepContext<'_>) -> Result<usize, ValueError> {
        self.preview.reference_part(self.read, self.generation, self.revision, self.owner, cx)
    }
}

/// 🚦 Reports the next value or a worksheet that requires general recalculation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RangeReadStep { Pending, Number, Complete, GeneralRequired }

/// 📑 Retains one lookahead cell, the original-source proof and the next output ordinal.
pub struct OrderedRangeReader {
    binding: OriginalSourceBinding,
    lease: (usize, u16, u64),
    expression: RangeExpression,
    part: usize,
    preview: usize,
    ordinal: u64,
    answer: Option<f64>,
    last: Option<(u32, u32)>,
    cell: Option<(WorksheetCellPosition, LiteralCellCursor)>,
    cursor: WorksheetCellCursor,
    complete: bool,
    general: bool,
    settled: bool,
}

impl OrderedRangeReader {
    /// 📏 Quotes the fixed source binding, or one cursor/decoder state transition.
    pub fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🎟 Binds the monotone reader to the authenticated preview and its original worksheet.
    pub fn receive(source: &RangeRead<'_>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let expression = source.expression(cx)?;
        let part = source.part(cx)?;
        let binding = OriginalSourceBinding::borrow(cx);
        let lease = source.read.lease().ok_or_else(|| ValueError::invariant("range reader source missing"))?;
        if output.is_some() || !source.read.matches_turn(cx) {
            return Err(ValueError::invariant("range reader source changed").into());
        }
        let complete = Self::paid(cx, || {
            *output = Some(Self { binding, lease, expression, part, preview: std::ptr::from_ref(source.preview) as usize, ordinal: 0, answer: None, last: None, cell: None,
                cursor: Default::default(), complete: false, general: false, settled: false });
            Ok(())
        })?;
        if complete { output.as_mut().expect("paid range reader").settled = true; }
        Ok(complete)
    }

    fn current(&self, source: &RangeRead<'_>, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || !source.read.matches_turn(cx) || source.read.lease() != Some(self.lease)
            || self.preview != std::ptr::from_ref(source.preview) as usize || source.expression(cx)? != self.expression || source.part(cx)? != self.part {
            return Err(ValueError::invariant("range reader source changed"));
        }
        Ok(())
    }

    /// ⏭ Processes at most 64 admitted worksheet operations, stopping at an answer.
    pub fn advance(&mut self, source: &RangeRead<'_>, ordinal: u64, cx: &mut StepContext<'_>) -> Result<RangeReadStep, OriginalTurnFailure> {
        self.current(source, cx)?;
        if ordinal != self.ordinal && (self.ordinal.checked_add(1) != Some(ordinal) || self.answer.is_none()) {
            return Err(ValueError::invariant("range reader ordinal changed").into());
        }
        if self.general { return Ok(RangeReadStep::GeneralRequired); }
        if ordinal == self.ordinal && self.answer.is_some() { return Ok(RangeReadStep::Number); }
        let root = source.read.snapshot().xml_parts.get(self.part).and_then(|part| part.document.root.as_ref())
            .ok_or_else(|| ValueError::invariant("range reader worksheet missing"))?;
        let demand = Self::demand();
        let completed = run_work(cx, demand, |effect| {
            let result = (|| {
                const MAXIMUM_SCAN_UNITS: u64 = 64;
                let ceiling = effect.remaining_work_units()?.min(MAXIMUM_SCAN_UNITS);
                if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.settled = false;
                if ordinal != self.ordinal {
                    self.ordinal = ordinal;
                    self.answer = None;
                } else {
                    let target = self.expression.coordinate(ordinal);
                    self.step(root, target).map_err(|error| error.with_retained_progress(progress))?;
                    for _ in 1..ceiling {
                        if self.general || self.answer.is_some() || self.complete && target.is_none() || !effect.performed(1)? { break; }
                        self.step(root, target).map_err(|error| error.with_retained_progress(progress))?;
                    }
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        if completed { self.settled = true; }
        Ok(if self.general { RangeReadStep::GeneralRequired } else if self.answer.is_some() { RangeReadStep::Number }
            else if self.complete && self.expression.coordinate(self.ordinal).is_none() { RangeReadStep::Complete }
            else { RangeReadStep::Pending })
    }

    fn step(&mut self, root: &XmlNode, target: Option<(u32, u32)>) -> Result<(), ValueError> {
        if let Some((cell, decoder)) = &mut self.cell {
            let position = (cell.row, cell.col);
            if target.is_some_and(|target| target < position) {
                self.calculate(NumericScalar::Empty);
                return Ok(());
            }
            let selected = target == Some(position);
            if decoder.status() == LiteralStatus::Progress && (selected || !decoder.children_checked()) {
                let namespace = self.cursor.namespace(root).ok_or_else(|| ValueError::invariant("range reader worksheet namespace missing"))?;
                decoder.advance(root, namespace).map_err(ValueError::invariant)?;
                return Ok(());
            }
            let literal = decoder.status();
            self.cell = None;
            if literal == LiteralStatus::Unresolved { self.general = true; }
            else if selected {
                match literal {
                    LiteralStatus::Number(number) => self.calculate(NumericScalar::Number(number)),
                    LiteralStatus::Boolean(value) => self.calculate(NumericScalar::Boolean(value)),
                    LiteralStatus::Empty => self.calculate(NumericScalar::Empty),
                    _ => self.general = true,
                }
            }
        } else if self.complete {
            if target.is_some() { self.calculate(NumericScalar::Empty); }
        } else {
            match self.cursor.advance(root, 1).map_err(ValueError::invariant)?.1 {
                WorksheetCellStatus::Cell(cell) => {
                    let position = (cell.row, cell.col);
                    if self.last.is_some_and(|last| position < last) { self.general = true; }
                    self.last = Some(position);
                    self.cell = Some((cell, LiteralCellCursor::new(cell.path)));
                }
                WorksheetCellStatus::Complete => {
                    self.cursor.sheet_data_index(root).map_err(ValueError::invariant)?;
                    self.complete = true;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn calculate(&mut self, value: NumericScalar) {
        match numeric_scalar_binary(self.expression.operator(), value, NumericScalar::Number(self.expression.scalar())) {
            Ok(number) if number.is_finite() => self.answer = Some(number),
            _ => self.general = true,
        }
    }

    /// 🔢 Reports whether this ordinal's paid arithmetic has completed.
    pub fn has_number(&self, ordinal: u64) -> bool {
        self.settled && !self.general && self.ordinal == ordinal && self.answer.is_some()
    }

    /// ✅ Reports complete validation, including cells after the source rectangle.
    pub fn validated(&self, ordinal: u64) -> bool {
        self.settled && !self.general && self.complete && self.ordinal == ordinal && ordinal == self.expression.cell_count()
    }

    /// 🔐 Reads the calculated number only for the same worksheet, expression, and ordinal.
    pub fn number(&self, source: &RangeRead<'_>, ordinal: u64, cx: &StepContext<'_>) -> Result<f64, ValueError> {
        self.current(source, cx)?;
        self.answer.filter(|_| self.ordinal == ordinal && !self.general)
            .ok_or_else(|| ValueError::invariant("range reader number missing"))
    }

    /// ♻️ Returns the allocation-free reader on the same original retirement source.
    pub fn close(output: &mut Option<Self>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(reader) = output.as_ref() else { return Ok(true); };
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !reader.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(reader.lease) {
            return Err(ValueError::invariant("range reader retirement source changed").into());
        }
        let demand = Self::demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        super::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }

    fn paid(cx: &mut StepContext<'_>, action: impl FnOnce() -> Result<(), ValueError>) -> Result<bool, OriginalTurnFailure> {
        let demand = Self::demand();
        run_work(cx, demand, |effect| {
            let result = (|| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                action().map_err(|error| error.with_retained_progress(progress))?;
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })
    }
}
