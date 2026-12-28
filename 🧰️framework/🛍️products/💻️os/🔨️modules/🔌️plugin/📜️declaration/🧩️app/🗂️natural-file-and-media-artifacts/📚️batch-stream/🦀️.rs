//! 📚️ Several picked, dropped or pasted files as one natural-file operation: the source is their bytes joined in the order the argument `files` lists them, and everything they add is one edit.
//! A file that fails is left out and named; the others go on. See [`super::NaturalFileStream`].

use super::{NaturalFileNotice, NaturalFileStream, NATURAL_FILE_PORT};
use semio_framework::{MediaError, Severity};
use semio_framework_job::StepContext;
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetirementDemand, ValueError};
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_decl_emission::{InteractionWrite, PublicationDependency};

/// 🧩️ Most bytes of one piece a consumer is handed.
pub const BATCH_PIECE_BYTES: usize = 65_536;
/// 🔤️ Most characters of a file name a notice says.
pub const BATCH_NAME_CHARACTERS: usize = 40;
const ARGUMENT_NAME_BYTES: usize = 1_024;
const EMPTY_FILE: &str = "file-import.batch.file-empty";
const LARGE_FILE: &str = "file-import.batch.file-size";

/// 📏️ What one operation takes at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchLimits {
    pub count: usize,
    pub file_bytes: u64,
    pub total_bytes: u64,
}

/// 🧾️ One row of the action argument `files`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchFileEntry {
    pub name: String,
    pub media_type: String,
    pub byte_length: u64,
}

/// 📍️ The place of one file: `index` in the list, `accepted` among the accepted files, without gaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchFilePlace<'a> {
    pub index: usize,
    pub count: usize,
    pub accepted: usize,
    pub name: &'a str,
    pub media_type: &'a str,
    pub byte_length: u64,
}

/// 🍰️ At most [`BATCH_PIECE_BYTES`] of one file; its last piece has `last`.
#[derive(Clone, Copy, Debug)]
pub struct BatchFilePiece<'a> {
    pub index: usize,
    pub bytes: &'a [u8],
    pub last: bool,
}

/// 🚫️ Why one file is left out: a notice code of the framework or of the app, without placeholders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchFileFailure(pub String);

impl BatchFileFailure {
    pub fn new(code: &str) -> Self { Self(code.to_string()) }
}

/// 📤️ What one accepted file adds and which of it is to be selected.
#[derive(Clone, Debug, PartialEq)]
pub struct BatchFileOutput<M> {
    pub mutations: Vec<M>,
    pub select: Vec<String>,
}

/// 📄️ The consumer of one file, dropped before the next one is created.
pub trait BatchFile<M, B>: Send {
    fn push(&mut self, piece: BatchFilePiece<'_>, budget: &mut B) -> Result<(), BatchFileFailure>;
    /// ⏭️ Called after the last piece, one bounded step per call, until it hands out the output.
    fn finish(&mut self, budget: &mut B, context: &mut StepContext<'_>) -> Result<Option<BatchFileOutput<M>>, BatchFileFailure>;
    /// 🧮️ Called when this file is left out, with the budget as it was before the file: records what the notice still has to say about it.
    fn left_out(&mut self, _budget: &mut B) {}
    /// 🧹️ Cancel: what a consumer holds that must not be dropped as it is retires through these, turn by turn. A consumer that fails releases it itself before it says so.
    fn begin_close(&mut self) {}
    fn close_step(&mut self, _effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }
    fn close_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand::default())
    }
    fn is_closed(&self) -> bool {
        true
    }
}

/// 📊️ How far the list is: `done` files are decided, `accepted` of them add something, `failed` names the others with their codes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BatchReport {
    pub files: usize,
    pub done: usize,
    pub accepted: usize,
    pub failed: Vec<(String, String)>,
}

/// 🛑️ Why a whole list is refused before any byte of it is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchRefusal {
    List,
    Count,
    Total,
    Length,
}

impl BatchRefusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::List => "file-import.batch.list",
            Self::Count => "file-import.batch.count",
            Self::Total => "file-import.batch.total",
            Self::Length => "file-import.batch.length",
        }
    }
}

impl From<BatchRefusal> for MediaError {
    fn from(refusal: BatchRefusal) -> Self { MediaError::Payload(NATURAL_FILE_PORT.into(), refusal.code().into()) }
}

/// 🧾️ The `files` argument, checked against the limits and the length of the source.
pub fn batch_file_entries(args: Option<&DslValue>, source_bytes: u64, limits: BatchLimits) -> Result<Vec<BatchFileEntry>, BatchRefusal> {
    let rows = args.and_then(|args| args.get("files")).and_then(DslValue::as_array).filter(|rows| !rows.is_empty()).ok_or(BatchRefusal::List)?;
    if rows.len() > limits.count {
        return Err(BatchRefusal::Count);
    }
    let mut entries = Vec::with_capacity(rows.len());
    let mut total = 0u64;
    for row in rows {
        let text = |key: &str| row.get(key).and_then(DslValue::as_str).filter(|text| text.len() <= ARGUMENT_NAME_BYTES).ok_or(BatchRefusal::List);
        let byte_length = row.get("byteLength").and_then(DslValue::as_u64).ok_or(BatchRefusal::List)?;
        total = total.checked_add(byte_length).ok_or(BatchRefusal::Total)?;
        entries.push(BatchFileEntry { name: text("name")?.to_string(), media_type: text("mediaType")?.to_string(), byte_length });
    }
    if total > limits.total_bytes {
        return Err(BatchRefusal::Total);
    }
    if total != source_bytes {
        return Err(BatchRefusal::Length);
    }
    Ok(entries)
}

/// ✂️ A name of at most [`BATCH_NAME_CHARACTERS`] characters that keeps a short extension.
pub fn batch_file_name(name: &str) -> String {
    if name.chars().count() <= BATCH_NAME_CHARACTERS {
        return name.to_string();
    }
    let extension = name.rfind('.').map(|at| &name[at..]).filter(|extension| extension.chars().count() <= 8).unwrap_or("");
    let head: String = name.chars().take(BATCH_NAME_CHARACTERS - 1 - extension.chars().count()).collect();
    format!("{head}…{extension}")
}

/// 📣️ The one notice about the files left out; its texts are the framework notices `file-import.batch.*`.
pub fn batch_file_notice(report: &BatchReport) -> Option<NaturalFileNotice> {
    let failed = report.failed.len();
    if failed == 0 {
        return None;
    }
    let (kind, severity) = if report.accepted == 0 { ("none", Severity::Error) } else { ("skipped", Severity::Warning) };
    let size = if failed > 3 { "more".to_string() } else { failed.to_string() };
    let mut notice = NaturalFileNotice::new(&format!("file-import.batch.{kind}-{size}"), severity);
    for (at, (name, code)) in report.failed.iter().take(3).enumerate() {
        notice = notice.with(&format!("name{}", at + 1), &batch_file_name(name)).with(&format!("reason{}Notice", at + 1), code);
    }
    if failed > 3 {
        notice = notice.with("count", &failed.to_string()).with("more", &(failed - 3).to_string());
    }
    Some(notice)
}

type Factory<M, B> = Box<dyn FnMut(&BatchFilePlace<'_>, &mut B) -> Result<Box<dyn BatchFile<M, B>>, BatchFileFailure> + Send>;

enum File<M, B> {
    Waiting,
    Open { consumer: Box<dyn BatchFile<M, B>>, before: B },
    Skipped,
}

/// 📚️ Splits the joined source at the file boundaries and runs one [`BatchFile`] after another. It takes no byte of a file before the file before it is finished, so it holds none itself.
pub struct BatchNaturalFileStream<M, B = ()> {
    entries: Vec<BatchFileEntry>,
    limits: BatchLimits,
    budget: B,
    factory: Factory<M, B>,
    file: File<M, B>,
    received: u64,
    mutations: Vec<M>,
    select: Vec<String>,
    selection: Option<(String, String)>,
    remarks: Option<fn(&B, &BatchReport) -> Vec<NaturalFileNotice>>,
    notice: Option<NaturalFileNotice>,
    report: BatchReport,
}

impl<M: Send, B: Clone + Send> BatchNaturalFileStream<M, B> {
    pub fn new(args: Option<&DslValue>, source_bytes: u64, limits: BatchLimits, budget: B, file: impl FnMut(&BatchFilePlace<'_>, &mut B) -> Result<Box<dyn BatchFile<M, B>>, BatchFileFailure> + Send + 'static) -> Result<Self, BatchRefusal> {
        let entries = batch_file_entries(args, source_bytes, limits)?;
        let report = BatchReport { files: entries.len(), ..Default::default() };
        Ok(Self { entries, limits, budget, factory: Box::new(file), file: File::Waiting, received: 0, mutations: Vec::new(), select: Vec::new(), selection: None, remarks: None, notice: None, report })
    }

    /// 🎯️ Publishes what the files ask to select as one replacement of `domain`'s selection.
    pub fn selecting(mut self, domain: &str, granularity: &str) -> Self {
        self.selection = Some((domain.to_string(), granularity.to_string()));
        self
    }

    /// 🧾️ What the app has to say about the finished list, in this order and after the files left out; all of it becomes one notice.
    pub fn with_remarks(mut self, remarks: fn(&B, &BatchReport) -> Vec<NaturalFileNotice>) -> Self {
        self.remarks = Some(remarks);
        self
    }

    pub fn report(&self) -> &BatchReport { &self.report }
    /// ⚖️ The shared budget as the accepted files left it.
    pub fn budget(&self) -> &B { &self.budget }

    /// 📏️ Bytes of the file in turn that have not arrived; none once the list is through.
    fn left(&self) -> Option<u64> {
        self.entries.get(self.report.done).map(|entry| entry.byte_length - self.received)
    }

    fn close(&mut self) {
        self.file = File::Waiting;
        self.received = 0;
        self.report.done += 1;
    }

    fn fail(&mut self, failure: BatchFileFailure) {
        if let File::Open { mut consumer, before } = std::mem::replace(&mut self.file, File::Skipped) {
            self.budget = before;
            consumer.left_out(&mut self.budget);
        }
        self.report.failed.push((self.entries[self.report.done].name.clone(), failure.0));
    }

    fn start(&mut self) {
        let entry = &self.entries[self.report.done];
        if entry.byte_length == 0 {
            return self.fail(BatchFileFailure::new(EMPTY_FILE));
        }
        if entry.byte_length > self.limits.file_bytes {
            return self.fail(BatchFileFailure::new(LARGE_FILE));
        }
        let place = BatchFilePlace { index: self.report.done, count: self.entries.len(), accepted: self.report.accepted, name: &entry.name, media_type: &entry.media_type, byte_length: entry.byte_length };
        let before = self.budget.clone();
        match (self.factory)(&place, &mut self.budget) {
            Ok(consumer) => self.file = File::Open { consumer, before },
            Err(failure) => {
                self.budget = before;
                self.fail(failure);
            }
        }
    }

    /// ⏭️ One step between two inputs: finishes the file whose bytes have all arrived.
    fn advance(&mut self, context: &mut StepContext<'_>) {
        match &mut self.file {
            File::Waiting => {
                self.start();
                if self.left() == Some(0) && matches!(self.file, File::Skipped) {
                    self.close();
                }
            }
            File::Skipped => self.close(),
            File::Open { consumer, .. } => match consumer.finish(&mut self.budget, context) {
                Ok(None) => {}
                Ok(Some(output)) => {
                    self.mutations.extend(output.mutations);
                    self.select.extend(output.select);
                    self.report.accepted += 1;
                    self.close();
                }
                Err(failure) => {
                    self.fail(failure);
                    self.close();
                }
            },
        }
    }
}

impl<M: Send, B: Clone + Send> NaturalFileStream<Vec<M>> for BatchNaturalFileStream<M, B> {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        if self.left().is_none_or(|left| (chunk.len() as u64) > left) {
            return Err(BatchRefusal::Length.into());
        }
        if matches!(self.file, File::Waiting) {
            self.start();
        }
        for piece in chunk.chunks(BATCH_PIECE_BYTES) {
            self.received += piece.len() as u64;
            let (index, last) = (self.report.done, self.left() == Some(0));
            if let File::Open { consumer, .. } = &mut self.file {
                if let Err(failure) = consumer.push(BatchFilePiece { index, bytes: piece, last }, &mut self.budget) {
                    self.fail(failure);
                }
            }
        }
        if self.left() == Some(0) && matches!(self.file, File::Skipped) {
            self.close();
        }
        Ok(())
    }

    fn input_room(&self) -> usize {
        self.left().map_or(usize::MAX, |left| usize::try_from(left).unwrap_or(usize::MAX))
    }

    fn work(&mut self, context: &mut StepContext<'_>) -> Result<(), MediaError> {
        if self.left().is_some() {
            self.advance(context);
        }
        Ok(())
    }

    fn finish(&mut self, context: &mut StepContext<'_>) -> Result<Option<Vec<M>>, MediaError> {
        if self.left().is_some() {
            self.advance(context);
            return Ok(None);
        }
        let remarks = self.remarks.map(|remarks| remarks(&self.budget, &self.report)).unwrap_or_default();
        self.notice = batch_file_notice(&self.report).into_iter().chain(remarks).reduce(NaturalFileNotice::then);
        Ok(Some(std::mem::take(&mut self.mutations)))
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }

    fn begin_close(&mut self) {
        if let File::Open { consumer, .. } = &mut self.file {
            consumer.begin_close();
        }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        match &mut self.file {
            File::Open { consumer, .. } if !consumer.is_closed() => consumer.close_step(effect),
            _ => Ok(PluginLifecycleStep::Complete(Default::default())),
        }
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match &self.file {
            File::Open { consumer, .. } => consumer.close_demands(body),
            _ => Ok(RetirementDemand::default()),
        }
    }

    fn is_closed(&self) -> bool {
        !matches!(&self.file, File::Open { consumer, .. } if !consumer.is_closed())
    }

    fn dependency(&self) -> PublicationDependency {
        PublicationDependency::Additions
    }

    fn take_selection(&mut self) -> Vec<InteractionWrite> {
        let select = std::mem::take(&mut self.select);
        match self.selection.as_ref() {
            Some((domain, granularity)) if !select.is_empty() => vec![InteractionWrite::replace(domain.clone(), granularity, select)],
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
