//! 📖 Parses one borrowed Canvas record with the first-party strict grammar owner.

use std::mem::{ManuallyDrop, size_of};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_pack_json::{JsonError, JsonGrammarCursor, JsonMemberPolicy};
use semio_framework_value::{DslValue, RetainedAllocationEffect, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use crate::canvas_record_cursor::CanvasRecordSpan;

pub enum CanvasRecordGrammarStep {
    Pending,
    Value,
    ChangedSource,
    Finished,
    Fault,
}

/// 🧮 Holds a parser until its actual partial or completed owner is moved to controlled retirement.
pub struct CanvasBorrowedRecordGrammar {
    span: CanvasRecordSpan,
    parser: ManuallyDrop<JsonGrammarCursor<DslValue>>,
    value: ManuallyDrop<Option<DslValue>>,
    error: ManuallyDrop<Option<JsonError>>,
    terminal: bool,
    transferred: bool,
}

impl CanvasBorrowedRecordGrammar {
    pub fn parser_position(&self) -> Option<usize> { if self.transferred { None } else { Some(self.parser.position()) } }
    pub fn begin(span: CanvasRecordSpan, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let bytes = size_of::<Self>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self { span, parser: ManuallyDrop::new(JsonGrammarCursor::new(JsonMemberPolicy::Reject)), value: ManuallyDrop::new(None), error: ManuallyDrop::new(None), terminal: false, transferred: false }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    pub fn step(&mut self, source_epoch: u64, source: &[u8], maximum_units: usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(CanvasRecordGrammarStep, RetainedCloneProgress), ValueError> {
        if self.terminal || self.transferred { return Ok((CanvasRecordGrammarStep::Finished, Default::default())); }
        let Some(record) = self.span.from_source(source_epoch, source) else { return Ok((CanvasRecordGrammarStep::ChangedSource, Default::default())); };
        let grant = effect.grant();
        let reserved = size_of::<DslValue>().max(size_of::<JsonError>());
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < reserved || effect.remaining_work_units()? < 2 || !effect.performed(1)? { return Ok((CanvasRecordGrammarStep::Pending, Default::default())); }
        let child = semio_framework_job::RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserved, ..grant };
        self.parser.bound_copy_bytes(child.maximum_copy_bytes);
        let result = self.parser.step_owned_source(record, maximum_units, control, &mut effect.nested(child));
        let mut progress = self.parser.normal_step_progress();
        let result = match result {
            Ok(None) => CanvasRecordGrammarStep::Pending,
            Ok(Some(value)) => { self.value = ManuallyDrop::new(Some(value)); self.terminal = true; progress.copied_items += 1; progress.copied_bytes += size_of::<DslValue>(); CanvasRecordGrammarStep::Value },
            Err(error) => { self.error = ManuallyDrop::new(Some(error)); self.terminal = true; progress.copied_items += 1; progress.copied_bytes += size_of::<JsonError>(); CanvasRecordGrammarStep::Fault },
        };
        Ok((result, progress))
    }

    pub fn take_value(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ControlledRetirement<DslValue>, RetainedCloneProgress)>, ValueError> {
        let bytes = size_of::<ControlledRetirement<DslValue>>(); let grant = effect.grant();
        if self.value.is_none() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        Ok(self.value.take().map(|value| (ControlledRetirement::retain(value), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    pub fn take_error(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ControlledRetirement<JsonError>, RetainedCloneProgress)>, ValueError> {
        let bytes = size_of::<ControlledRetirement<JsonError>>(); let grant = effect.grant();
        if self.error.is_none() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        Ok(self.error.take().map(|error| (ControlledRetirement::retain(error), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    pub fn take_parser(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ControlledRetirement<JsonGrammarCursor<DslValue>>, RetainedCloneProgress)>, ValueError> {
        let bytes = size_of::<ControlledRetirement<JsonGrammarCursor<DslValue>>>();
        let grant = effect.grant();
        if self.transferred || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        self.transferred = true;
        self.terminal = true;
        let parser = unsafe { ManuallyDrop::take(&mut self.parser) };
        Ok(Some((ControlledRetirement::retain(parser), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
}

impl Drop for CanvasBorrowedRecordGrammar {
    fn drop(&mut self) { assert!(self.transferred && self.value.is_none() && self.error.is_none() || std::thread::panicking(), "Canvas record grammar owner must transfer all retained owners for controlled retirement"); }
}
