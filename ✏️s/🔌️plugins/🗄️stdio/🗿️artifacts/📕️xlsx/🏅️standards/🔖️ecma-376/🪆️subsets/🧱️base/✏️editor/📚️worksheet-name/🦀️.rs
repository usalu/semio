//! 📚️ Paged, source-bound naming for an authored worksheet insertion.

#[path = "blank-payload.rs"]
pub mod blank_payload;

#[path = "blank-document.rs"]
pub mod blank_document;

#[path = "part-fields.rs"]
pub mod part_fields;

#[path = "sheet-entry.rs"]
pub mod sheet_entry;

#[path = "collector.rs"]
pub mod collector;
#[path = "slot.rs"]
pub mod slot;

use collector::{NameLanguage, NameRead, NameReader, NameSelection, NameSourceBinding, WorksheetNameCollector};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorkbookSheetNameCursor, WorkbookSheetNameStep, worksheet_identity::WorksheetIdentityCursor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::{SML_NS, SML_NS_STRICT}};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::{effect::run_work, OriginalWorksheetRead};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::{mem::size_of, sync::Arc};

/// 📒️ Holds a resumable workbook name cursor without retaining a source borrow.
#[derive(Default)]
pub struct WorkbookNameStream {
    cursor: WorkbookSheetNameCursor,
    last_sheet_child: Option<usize>,
}

/// 🔗️ One original-source turn of the workbook name stream.
pub struct WorkbookNameTurn<'a> {
    stream: &'a mut WorkbookNameStream,
    root: &'a XmlNode,
    sheets: &'a XmlNode,
    namespace: &'a str,
    generation: u64,
    revision: [u8; 32],
}

impl WorkbookNameStream {
    /// 📖️ Borrows the pinned list for one charged original-source turn.
    pub fn turn<'a>(&'a mut self, root: &'a XmlNode, sheets: &'a XmlNode, namespace: &'a str, generation: u64, revision: [u8; 32]) -> WorkbookNameTurn<'a> {
        WorkbookNameTurn { stream: self, root, sheets, namespace, generation, revision }
    }
}

impl NameReader for WorkbookNameTurn<'_> {
    fn binding(&self) -> NameSourceBinding {
        NameSourceBinding { generation: self.generation, revision: self.revision, root: self.root as *const XmlNode as usize, sheets: self.sheets as *const XmlNode as usize, dialect: match self.namespace { SML_NS => 1, SML_NS_STRICT => 2, _ => 0 } }
    }
    fn current(&self) -> Result<Option<(&str, usize)>, &'static str> { Ok(self.stream.cursor.current(self.sheets)) }
    fn advance(&mut self, grant: usize) -> Result<(usize, NameRead), &'static str> {
        let (used, status) = self.stream.cursor.advance(self.root, self.sheets, self.namespace, grant)?;
        Ok((used, match status { WorkbookSheetNameStep::Pending => NameRead::Pending, WorkbookSheetNameStep::Name { .. } => NameRead::Name, WorkbookSheetNameStep::Complete => NameRead::Complete }))
    }
    fn consume(&mut self) -> bool {
        let child = self.stream.cursor.current_child_index();
        if !self.stream.cursor.consume() { return false; }
        self.stream.last_sheet_child = child;
        true
    }
    fn rewind(&mut self) { *self.stream = WorkbookNameStream::default(); }
}

/// 🧮️ One cancellable collector bound to the initiating retained workbook read.
pub struct RetainedWorksheetName {
    collector: WorksheetNameCollector,
    stream: WorkbookNameStream,
    binding: Option<OriginalSourceBinding>,
}

impl RetainedWorksheetName {
    /// 🗣️ Requires the session's captured locale instead of assuming a language.
    pub fn new(locale: Option<semio_ui_locale::Locale>) -> Result<Self, &'static str> {
        let language = name_language(locale)?;
        Ok(Self { collector: WorksheetNameCollector::new(language), stream: WorkbookNameStream::default(), binding: None })
    }

    /// 📏️ Quotes the fixed-state source turn without requesting worksheet-sized allocation.
    pub fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🔤️ Borrows the captured locale's worksheet stem.
    pub fn stem(&self) -> &'static str { self.collector.stem() }

    /// ⏭️ Advances one paid unit against the exact captured workbook and resolved sheet list.
    pub fn advance(&mut self, read: &OriginalWorksheetRead, identity: &WorksheetIdentityCursor, owner: &Arc<XlsxSnapshot>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<Option<NameSelection>, OriginalTurnFailure> {
        if !read.matches_turn(cx) || !read.matches(generation, revision, owner) || self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("worksheet naming requires its original workbook read").into());
        }
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::demand();
        let mut selected = None;
        run_work(cx, demand, |effect| {
            let result = (|| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.binding = Some(binding);
                let (root, sheets, namespace) = identity.workbook_sheets_source(read.snapshot()).map_err(|error| ValueError::invariant(error).with_retained_progress(progress))?;
                let mut turn = self.stream.turn(root, sheets, namespace, generation, revision);
                let (used, status) = self.collector.advance(&mut turn, 1).map_err(|error| ValueError::invariant(error).with_retained_progress(progress))?;
                if used > 1 { return Err(ValueError::invariant("worksheet name exceeded its paid work").with_retained_progress(progress)); }
                selected = Some(status);
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        Ok(selected)
    }

    /// ⛔️ Cancels the fixed-state collector without publishing a worksheet mutation.
    pub fn cancel(&mut self) { self.collector.cancel(); }
}

fn name_language(locale: Option<semio_ui_locale::Locale>) -> Result<NameLanguage, &'static str> {
    match locale {
        Some(semio_ui_locale::Locale::En) => Ok(NameLanguage::English),
        Some(semio_ui_locale::Locale::De) => Ok(NameLanguage::German),
        None => Err("worksheet naming requires a localized view"),
    }
}
