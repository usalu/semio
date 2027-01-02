//! 🗂️ Natural file and media artifacts: the natural file codec, decode steps and cursors, the mounted natural file actions, the media artifact descriptor, errors and operation failures, the document load fault codes and the media fault helpers. See [`super`].

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use pack::snapshot::ArtifactPack;
use semio_framework::kernel::{Effect, UiDirtyScope};
use semio_framework::{ActionArgDef, AppDefinition, CommandDefinition, ArgPresentation, Severity, Fault, FaultCode, FaultOrigin, Media, MediaError, MediaPayload, MediaType, MediaWireFormat};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::{DslValue, RetirementDemand, ValueError};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin_decl_emission::Emit;
use semio_plugin_decl_media::media_intrinsic::media_projection_error;
use semio_plugin_decl_media::media_operation_refusal;
use semio_plugin_decl_media::original_media::natural_source::{NaturalFileNoticeSlot, NaturalFilePagedSource, NaturalFileReason};
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_ui_locale::LocalizedLabel;
use std::mem::size_of;

#[path = "work-demand.rs"]
mod work_demand;

#[path = "♻️retirement/🦀️.rs"]
pub mod natural_file_retirement;

/// 📄️ One editor-owned natural-file codec, matched exactly to its declared representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NaturalFileCodec {
    pub format_kind: &'static str,
    pub extension: &'static str,
    pub media_type: &'static str,
    pub binary: bool,
}

/// 🧭️ Monotonic counters reported by one format-owned natural-file decoder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NaturalFileDecodeProgress {
    pub consumed_input_bytes: usize,
    pub decoded_items: usize,
    pub owned_output_bytes: usize,
    pub completed_work_units: u64,
}

/// 🧩️ One bounded turn of a format-owned natural-file decoder.
pub enum NaturalFileDecodeStep<T> {
    Yield,
    Progress(NaturalFileDecodeProgress),
    Complete { snapshot: T, progress: NaturalFileDecodeProgress },
}

/// 🛑️ A format refusal or the original Job failure with its Source, Work, and retained receipts.
#[derive(Debug)]
pub enum NaturalFileDecodeFailure {
    Format(MediaError),
    Original(semio_framework_job::OriginalTurnFailure),
}

impl From<MediaError> for NaturalFileDecodeFailure {
    fn from(error: MediaError) -> Self { Self::Format(error) }
}

impl From<semio_framework_job::OriginalTurnFailure> for NaturalFileDecodeFailure {
    fn from(error: semio_framework_job::OriginalTurnFailure) -> Self { Self::Original(error) }
}

impl std::fmt::Display for NaturalFileDecodeFailure {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(error) => std::fmt::Display::fmt(error, out),
            Self::Original(failure) => out.write_str(failure.primary.message()),
        }
    }
}

impl std::error::Error for NaturalFileDecodeFailure {}

/// 📂️ Format-owned incremental decode authority used by the reserved Open route.
pub trait NaturalFileDecodeCursor<T>: Send {
    fn advance(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<NaturalFileDecodeStep<T>, NaturalFileDecodeFailure>;

    /// 📏️ Quotes the next indivisible retained operation, if this decoder needs one.
    fn next_work_demand(&self) -> Result<Option<RetirementDemand>, ValueError> { Ok(None) }

    /// 🚦️ Checks the original source and untouched-turn funding before entering a quoted operation.
    fn advance_funded(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<NaturalFileDecodeStep<T>, NaturalFileDecodeFailure> {
        work_demand::advance_demanded(self, context)
    }

    fn begin_close(&mut self);
    fn close_step(&mut self, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError>;
    fn retirement_demands(&self, body:usize) -> Result<RetirementDemand,ValueError>;
    fn terminal_is_empty(&self) -> bool;

    /// 🧾️ The notice of the finished or refused decode, handed out once.
    fn take_notice(&mut self) -> Option<NaturalFileNotice> { None }

    /// 🧾️ Quotes resident decode control that must retire on its original Source before physical cleanup.
    fn original_close_demand(&self) -> Option<RetirementDemand> { None }

    /// ♻️ Advances the previously quoted original control with its Source, Work, and receiving authorities.
    fn close_original_step(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        Err(ValueError::invariant("natural-file decoder did not provide its quoted original close").into())
    }

    /// 🧹️ Chains quoted close actions inside one funded effect: every action runs against what the turn's retirement grant still owns, so a turn retires as much as its grant, fuel and work admit instead of one action. The chain ends at the first action that allocated, since one effect owns one allocation attempt and a second paged-list reservation inside it is refused as occupied.
    fn close_chained(&mut self, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneGrant, RetainedCloneProgress};
        let grant = effect.grant();
        let left = |total: RetainedCloneProgress| RetainedCloneGrant {
            maximum_items: grant.maximum_items.saturating_sub(total.copied_items),
            maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),
            maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),
            maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(total.released_bytes),
            maximum_depth: grant.maximum_depth,
        };
        let mut total = RetainedCloneProgress::default();
        for _ in 0..NATURAL_CLOSE_CHAIN_ACTIONS {
            let work_before = effect.performed_work();
            let quoted = self.retirement_demands(left(total).maximum_copy_bytes)?;
            let step = { let mut nested = effect.nested(left(total)); self.close_step(&mut nested)? };
            let complete = matches!(step, PluginLifecycleStep::Complete(_));
            let progress = match &step { PluginLifecycleStep::Progress(progress) | PluginLifecycleStep::Complete(progress) => *progress, _ => RetainedCloneProgress::default() };
            let requoted = self.retirement_demands(left(total).maximum_copy_bytes)?;
            let moved = progress != RetainedCloneProgress::default() || effect.performed_work() != work_before || requoted != quoted;
            total = RetainedCloneProgress {
                copied_items: total.copied_items + progress.copied_items, copied_bytes: total.copied_bytes + progress.copied_bytes,
                retained_capacity_bytes: total.retained_capacity_bytes + progress.retained_capacity_bytes, released_bytes: total.released_bytes + progress.released_bytes,
            };
            if complete { return Ok(PluginLifecycleStep::Complete(total)); }
            if effect.actual().is_some() { break; }
            if !moved || self.terminal_is_empty() || effect.remaining_work_units()? < 2 { break; }
            let next = left(total);
            if next.maximum_items == 0 || !retained_clone_grant_admits(next, self.retirement_demands(next.maximum_copy_bytes)?) { break; }
        }
        Ok(PluginLifecycleStep::Progress(total))
    }
}

/// 🧹️ Upper bound of chained close actions one decoder takes inside a single turn.
const NATURAL_CLOSE_CHAIN_ACTIONS: usize = 1 << 14;

/// 📦️ Exact owner chosen by an editor for natural-file decoding.
pub enum NaturalFileDecodeOwner<T> {
    Controlled(Box<dyn NaturalFileDecodeCursor<T>>),
    Synchronous(Vec<u8>),
}

/// 🧺️ Controlled decoder of a format whose parser needs its whole input: it charges the input as bounded work slices, then runs the format's one-shot decode on the last slice.
/// @see [`admit_buffered_natural_decode`]
enum BufferedNaturalDecoder<T> {
    Plain(fn(&[u8]) -> Result<T, MediaError>),
    Controlled(fn(&[u8], &mut dyn FnMut() -> bool) -> Result<T, MediaError>),
}
struct BufferedNaturalDecodeCursor<T> {
    bytes: Option<Vec<u8>>,
    decode: BufferedNaturalDecoder<T>,
    retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    maximum_work_units_per_step: usize,
    offset: usize,
    complete: bool,
    closing: bool,
}

impl<T> BufferedNaturalDecodeCursor<T> {
    fn progress(&self, length: usize) -> NaturalFileDecodeProgress {
        NaturalFileDecodeProgress { consumed_input_bytes: self.offset, decoded_items: usize::from(self.complete), owned_output_bytes: if self.complete { length } else { 0 }, completed_work_units: self.offset as u64 }
    }
}

impl<T: Send + 'static> NaturalFileDecodeCursor<T> for BufferedNaturalDecodeCursor<T> {
    fn advance(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<NaturalFileDecodeStep<T>, NaturalFileDecodeFailure> {
        let refusal = |reason: &str| MediaError::Payload(NATURAL_FILE_PORT.into(), reason.into());
        if self.closing || self.complete { return Err(refusal("buffered natural decoder is no longer advanceable").into()); }
        let length = self.bytes.as_ref().ok_or_else(|| refusal("buffered natural decoder lost its source"))?.len();
        let units = (length - self.offset).min(self.maximum_work_units_per_step).min(usize::try_from(context.fuel_remaining()).unwrap_or(usize::MAX));
        if units == 0 && self.offset < length { return Ok(NaturalFileDecodeStep::Yield); }
        context.consume_fuel(units as u64);
        self.offset += units;
        if self.offset < length { return Ok(NaturalFileDecodeStep::Progress(self.progress(length))); }
        let bytes = self.bytes.as_deref().ok_or_else(|| refusal("buffered natural decoder lost its source"))?;
        let result = match &self.decode {
            BufferedNaturalDecoder::Plain(decode) => decode(bytes),
            BufferedNaturalDecoder::Controlled(decode) => decode(bytes, &mut || !context.is_cancelled()),
        };
        let snapshot = match result {
            Ok(snapshot) => snapshot,
            Err(_) if context.is_cancelled() => return Ok(NaturalFileDecodeStep::Yield),
            Err(error) => return Err(error.into()),
        };
        self.complete = true;
        Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress(length) })
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        if self.retirement.is_some() {
            let body = effect.grant().maximum_copy_bytes;
            let step = store::os_store::snapshot_read::settle_close_poll(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement, body, effect))?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.bytes.is_some() {
            let progress = match semio_framework_value::retirement::admit_owned_retirement(&mut self.bytes, effect).result? {
                Some((owner, progress)) => { self.retirement = Some(owner); progress }
                None => Default::default(),
            };
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = self.retirement.as_ref() { return store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body); }
        let held = self.bytes.is_some();
        Ok(RetirementDemand { capacity_bytes: if held { semio_framework_value::retirement::owned_retirement_birth_bytes::<Vec<u8>>() } else { 0 }, depth: usize::from(held), ..Default::default() })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.bytes.is_none() && self.retirement.is_none()
    }
}

/// 🧺️ Builds the buffered controlled owner for explicit cold tool construction.
pub fn build_buffered_natural_decode<T: Send + 'static>(bytes: Vec<u8>, contract: semio_framework::ToolExecutionContract, decode: fn(&[u8]) -> Result<T, MediaError>) -> NaturalFileDecodeOwner<T> {

    NaturalFileDecodeOwner::Controlled(Box::new(BufferedNaturalDecodeCursor { bytes: Some(bytes), decode: BufferedNaturalDecoder::Plain(decode), retirement: None, maximum_work_units_per_step: contract.max_work_units_per_step as usize, offset: 0, complete: false, closing: false }))
}

/// 🛑️ Builds a buffered owner whose parser observes the original cancellation token.
pub fn build_cancellable_buffered_natural_decode<T: Send + 'static>(bytes: Vec<u8>, contract: semio_framework::ToolExecutionContract, decode: fn(&[u8], &mut dyn FnMut() -> bool) -> Result<T, MediaError>) -> NaturalFileDecodeOwner<T> {
    NaturalFileDecodeOwner::Controlled(Box::new(BufferedNaturalDecodeCursor { bytes: Some(bytes), decode: BufferedNaturalDecoder::Controlled(decode), retirement: None, maximum_work_units_per_step: contract.max_work_units_per_step as usize, offset: 0, complete: false, closing: false }))
}

/// 🛑️ Admits the original source for a cancellation-observing buffered parser.
pub fn admit_cancellable_buffered_natural_decode<T: Send + 'static>(
    bytes: &mut Option<Vec<u8>>, contract: semio_framework::ToolExecutionContract, decode: fn(&[u8], &mut dyn FnMut() -> bool) -> Result<T, MediaError>,
    receiving: &mut Option<NaturalFileDecodeOwner<T>>, context: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::ValueRefusalKind;
    if receiving.is_some() {
        if bytes.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "natural-file source and decoder both occupied").into()); }
        return Ok(true);
    }
    if bytes.is_none() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "missing original natural-file bytes").into()); }
    let capacity = size_of::<BufferedNaturalDecodeCursor<T>>();
    let copy = capacity + size_of::<NaturalFileDecodeOwner<T>>();
    let grant = context.retained_grant();
    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes { return Ok(false); }
    let original = bytes.take().expect("original natural-file source is present");
    *receiving = Some(build_cancellable_buffered_natural_decode(original, contract, decode));
    context.consume_fuel(1);
    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;
    Ok(true)
}

/// 🧺️ Moves the original bytes into a buffered controlled decoder once the scheduler funds its frame.
pub fn admit_buffered_natural_decode<T: Send + 'static>(
    bytes: &mut Option<Vec<u8>>, contract: semio_framework::ToolExecutionContract, decode: fn(&[u8]) -> Result<T, MediaError>,
    receiving: &mut Option<NaturalFileDecodeOwner<T>>, context: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::ValueRefusalKind;
    if receiving.is_some() {
        if bytes.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "natural-file source and decoder both occupied").into()); }
        return Ok(true);
    }
    if bytes.is_none() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "missing original natural-file bytes").into()); }
    let capacity = size_of::<BufferedNaturalDecodeCursor<T>>();
    let copy = capacity + size_of::<NaturalFileDecodeOwner<T>>();
    let grant = context.retained_grant();
    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes {
        return Ok(false);
    }
    let original = bytes.take().expect("original natural-file source is present");
    *receiving = Some(build_buffered_natural_decode(original, contract, decode));
    context.consume_fuel(1);
    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;
    Ok(true)
}

/// 📎️ An import action that reads a picked file through the paged natural source instead of its arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileActionSpec {
    pub action: &'static str,
    pub accept: &'static str,
    pub media_type: &'static str,
    pub maximum_bytes: u32,
}

impl FileActionSpec {
    /// 🪪️ The accepted extension a host declaration names when it is for this action.
    pub fn declares(&self, action: &str, extension: &str, media_type: &str) -> Option<&'static str> {
        let accept: &'static str = self.accept;
        accept.split(',').map(str::trim).find(|accepted| *accepted == extension).filter(|_| action == self.action && media_type == self.media_type)
    }
}

/// 🧾️ One bounded notice about a picked file: a fault-notice code, its severity and the values of the notice's `{name}` placeholders. The shell words it from the framework's notices and the app's `fault_notices`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NaturalFileNotice {
    pub code: String,
    pub severity: Severity,
    pub params: Vec<(String, String)>,
}

impl NaturalFileNotice {
    pub const MAXIMUM_CODE_BYTES: usize = 96;
    pub const MAXIMUM_PARAMS: usize = 8;
    pub const MAXIMUM_NAME_BYTES: usize = 32;
    pub const MAXIMUM_VALUE_BYTES: usize = 256;

    pub fn new(code: &str, severity: Severity) -> Self {
        Self { code: bounded(code, Self::MAXIMUM_CODE_BYTES), severity, params: Vec::new() }
    }

    /// ➕️ Fills one placeholder; values beyond the bounds are cut at a character.
    pub fn with(mut self, name: &str, value: &str) -> Self {
        if self.params.len() < Self::MAXIMUM_PARAMS {
            self.params.push((bounded(name, Self::MAXIMUM_NAME_BYTES), bounded(value, Self::MAXIMUM_VALUE_BYTES)));
        }
        self
    }

    /// 🚫️ The refusal of `detail`: a detail that is a notice code itself passes through unchanged, any other one is quoted.
    pub fn of(detail: &str) -> Self {
        let code = detail.len() <= Self::MAXIMUM_CODE_BYTES
            && detail.starts_with(|first: char| first.is_ascii_lowercase())
            && detail.contains(['.', '-'])
            && detail.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
        if code { Self::new(detail, Severity::Error) } else { Self::new("file-import.refused", Severity::Error).with("detail", detail) }
    }

    /// 🚫️ The refusal a decoder's or a reader's error states.
    pub fn refusal(error: &MediaError) -> Self {
        match error {
            MediaError::Payload(_, message) => Self::of(message),
            error => Self::of(&error.to_string()),
        }
    }

    pub fn is_refusal(&self) -> bool {
        self.severity >= Severity::Error
    }

    /// 📦️ The wire form: a packed `{ code, severity, params }` object.
    pub fn encode(&self) -> Vec<u8> {
        let params = self.params.iter().map(|(name, value)| (name.clone(), DslValue::String(value.clone()))).collect::<Vec<_>>();
        store::pack_rt::encode_wire_value(&DslValue::object([
            ("code".to_string(), DslValue::String(self.code.clone())),
            ("severity".to_string(), semio_framework_value::ToValue::to_value(&self.severity)),
            ("params".to_string(), DslValue::object(params)),
        ]))
    }

    /// 📮️ States this notice as the one of its operation.
    pub fn state(&self, slot: &NaturalFileNoticeSlot) {
        if let Some(mut held) = slot.held() {
            *held = Some(NaturalFileReason { refusal: self.is_refusal(), bytes: self.encode() });
        }
    }
}

fn bounded(text: &str, maximum: usize) -> String {
    let mut length = text.len().min(maximum);
    while !text.is_char_boundary(length) {
        length -= 1;
    }
    text[..length].to_string()
}

/// ⚖️ Keeps the receipt truthful: an operation that published nothing states a refusal, so a success notice or none becomes the general one.
pub fn settle_natural_file_notice(slot: &NaturalFileNoticeSlot, published: bool) {
    if !published && slot.held().is_some_and(|held| !held.as_ref().is_some_and(|reason| reason.refusal)) {
        NaturalFileNotice::new("file-import.failed", Severity::Error).state(slot);
    }
}

/// 📐️ What the document archive takes, in bytes: the model the document began with, its history and the owned members with the framing; `maximum` is the largest archive that can be saved and opened again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocumentExtent {
    pub model: usize,
    pub history: usize,
    pub members: usize,
    pub maximum: usize,
}

impl DocumentExtent {
    /// 🧮️ The bytes in use.
    pub fn taken(&self) -> usize {
        self.model.saturating_add(self.history).saturating_add(self.members)
    }
}

/// 🌊️ A format parser that takes its file in chunks of any size and keeps only what it has parsed. After the last chunk `finish` is called, one bounded step per call, until it hands out the result.
pub trait NaturalFileStream<T>: Send {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError>;
    fn finish(&mut self) -> Result<Option<T>, MediaError>;
    /// 📐️ Hears the extent of the document before the first chunk of a file action. It holds until the mutations are recorded: they are refused when the document changed in between.
    fn measured(&mut self, _extent: DocumentExtent) {}
    /// 🧾️ The one notice of this file, asked once: of its result after the last `finish`, or of its refusal after an error. A refusal without one is told from the error.
    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        None
    }
}

/// 🚰️ Controlled decoder that feeds a [`NaturalFileStream`] one work slice of its source after another for as long as the step's time and fuel last, checking for cancellation before every slice and every finishing step. A slice and a step cost one unit of fuel each.
struct StreamedNaturalDecodeCursor<T> {
    bytes: Option<Vec<u8>>,
    paged: Option<NaturalFilePagedSource>,
    stream: Option<Box<dyn NaturalFileStream<T>>>,
    retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    notice: Option<NaturalFileNotice>,
    length: usize,
    offset: usize,
    steps: u64,
    maximum_work_units_per_step: usize,
    closing: bool,
}

impl<T> StreamedNaturalDecodeCursor<T> {
    fn new(bytes: Option<Vec<u8>>, paged: Option<NaturalFilePagedSource>, length: usize, contract: semio_framework::ToolExecutionContract, stream: Box<dyn NaturalFileStream<T>>) -> Self {
        Self { bytes, paged, stream: Some(stream), retirement: None, notice: None, length, offset: 0, steps: 0, maximum_work_units_per_step: contract.max_work_units_per_step as usize, closing: false }
    }

    fn progress(&self) -> NaturalFileDecodeProgress {
        NaturalFileDecodeProgress { consumed_input_bytes: self.offset, decoded_items: usize::from(self.stream.is_none()), owned_output_bytes: 0, completed_work_units: self.offset as u64 + self.steps }
    }
}

impl<T: Send + 'static> NaturalFileDecodeCursor<T> for StreamedNaturalDecodeCursor<T> {
    fn advance(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<NaturalFileDecodeStep<T>, NaturalFileDecodeFailure> {
        let refusal = |reason: &str| MediaError::Payload(NATURAL_FILE_PORT.into(), reason.into());
        if self.closing || self.stream.is_none() { return Err(refusal("streamed natural decoder is no longer advanceable").into()); }
        if context.should_yield() || context.is_cancelled() { return Ok(NaturalFileDecodeStep::Yield); }
        let stream = self.stream.as_mut().ok_or_else(|| refusal("streamed natural decoder lost its parser"))?;
        while self.offset < self.length && !context.should_yield() && !context.is_cancelled() {
            let end = self.offset + (self.length - self.offset).min(self.maximum_work_units_per_step);
            while self.offset < end {
                let slice = match (self.bytes.as_deref(), self.paged.as_ref().and_then(|source| source.original())) {
                    (Some(bytes), _) => bytes.get(self.offset..end),
                    (None, Some(pages)) => pages.contiguous_at(self.offset).map(|page| &page[..page.len().min(end - self.offset)]),
                    (None, None) => None,
                };
                let slice = slice.filter(|slice| !slice.is_empty()).ok_or_else(|| refusal("streamed natural decoder lost its source"))?;
                if let Err(error) = stream.push(slice) {
                    self.notice = stream.take_notice();
                    return Err(error.into());
                }
                self.offset += slice.len();
            }
            context.consume_fuel(1);
        }
        while self.offset == self.length && !context.should_yield() && !context.is_cancelled() {
            context.consume_fuel(1);
            self.steps += 1;
            let finished = stream.finish();
            if !matches!(finished, Ok(None)) {
                self.notice = stream.take_notice();
            }
            if let Some(snapshot) = finished? {
                self.stream = None;
                return Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress() });
            }
        }
        Ok(NaturalFileDecodeStep::Progress(self.progress()))
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        if self.retirement.is_some() {
            let body = effect.grant().maximum_copy_bytes;
            let step = store::os_store::snapshot_read::settle_close_poll(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement, body, effect))?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        self.stream = None;
        if let Some(source) = self.paged.as_mut() {
            let step = store::os_store::snapshot_read::settle_close_poll(source.step(effect.grant().maximum_copy_bytes, effect))?;
            if source.terminal_is_empty() { self.paged = None; }
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.bytes.is_some() {
            let progress = match semio_framework_value::retirement::admit_owned_retirement(&mut self.bytes, effect).result? {
                Some((owner, progress)) => { self.retirement = Some(owner); progress }
                None => Default::default(),
            };
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = self.retirement.as_ref() { return store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }
        let held = self.bytes.is_some();
        Ok(RetirementDemand { capacity_bytes: if held { semio_framework_value::retirement::owned_retirement_birth_bytes::<Vec<u8>>() } else { 0 }, depth: usize::from(held), ..Default::default() })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.stream.is_none() && self.bytes.is_none() && self.paged.is_none() && self.retirement.is_none()
    }
}

/// 🚰️ Builds the streamed decoder over a contiguous source for explicit cold tool construction.
pub fn build_streamed_natural_decode<T: Send + 'static>(bytes: Vec<u8>, contract: semio_framework::ToolExecutionContract, stream: Box<dyn NaturalFileStream<T>>) -> NaturalFileDecodeOwner<T> {
    let length = bytes.len();
    NaturalFileDecodeOwner::Controlled(Box::new(StreamedNaturalDecodeCursor::new(Some(bytes), None, length, contract, stream)))
}

/// 🚰️ Moves the contiguous or the paged original source into a streamed decoder once the scheduler funds its frame.
pub fn admit_streamed_natural_decode<T: Send + 'static>(
    bytes: &mut Option<Vec<u8>>, paged: &mut Option<NaturalFilePagedSource>, contract: semio_framework::ToolExecutionContract,
    stream: impl FnOnce() -> Box<dyn NaturalFileStream<T>>, receiving: &mut Option<NaturalFileDecodeOwner<T>>, context: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    match try_admit_streamed_natural_decode(bytes, paged, contract, || Ok::<_, std::convert::Infallible>(stream()), receiving, context)? {
        StreamedNaturalAdmission::Pending => Ok(false),
        StreamedNaturalAdmission::Admitted => Ok(true),
        StreamedNaturalAdmission::Refused(never) => match never {},
    }
}

/// 🚦 The result of attempting to build a streamed decoder within a funded turn.
pub enum StreamedNaturalAdmission<E> {
    Pending,
    Admitted,
    Refused(E),
}

/// 🏗️ Builds a fallible stream only after its original input and frame admission have been checked.
pub fn try_admit_streamed_natural_decode<T: Send + 'static, E>(
    bytes: &mut Option<Vec<u8>>, paged: &mut Option<NaturalFilePagedSource>, contract: semio_framework::ToolExecutionContract,
    stream: impl FnOnce() -> Result<Box<dyn NaturalFileStream<T>>, E>, receiving: &mut Option<NaturalFileDecodeOwner<T>>,
    context: &mut semio_framework_job::StepContext<'_>,
) -> Result<StreamedNaturalAdmission<E>, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::ValueRefusalKind;
    if receiving.is_some() {
        if bytes.is_some() || paged.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "natural-file source and decoder both occupied").into());
        }
        return Ok(StreamedNaturalAdmission::Admitted);
    }
    let missing = || ValueError::literal(ValueRefusalKind::InvalidValue, "missing original natural-file source");
    let length = match (bytes.as_ref(), paged.as_ref()) {
        (Some(bytes), None) => bytes.len(),
        (None, Some(pages)) => pages.original().ok_or_else(missing)?.len(),
        (Some(_), Some(_)) => return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "two original natural-file sources").into()),
        (None, None) => return Err(missing().into()),
    };
    let capacity = size_of::<StreamedNaturalDecodeCursor<T>>();
    let copy = capacity + size_of::<NaturalFileDecodeOwner<T>>();
    let grant = context.retained_grant();
    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes {
        return Ok(StreamedNaturalAdmission::Pending);
    }
    context.consume_fuel(1);
    let stream = match stream() {
        Ok(stream) => stream,
        Err(error) => return Ok(StreamedNaturalAdmission::Refused(error)),
    };
    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;
    *receiving = Some(NaturalFileDecodeOwner::Controlled(Box::new(StreamedNaturalDecodeCursor::new(bytes.take(), paged.take(), length, contract, stream))));
    Ok(StreamedNaturalAdmission::Admitted)
}

/// 📄️ The ABI port reserved for an editor's mounted natural-file codec.
pub const NATURAL_FILE_PORT: &str = semio_framework::NATURAL_FILE_PORT_ID;

pub fn natural_file_input_media(codec: NaturalFileCodec, media_type: MediaType, data: Vec<u8>) -> Media {
    Media { media_type, payload: MediaPayload::Intrinsic { schema: codec.format_kind.to_string(), value: DslValue::Bytes(data) } }
}

/// 🌱️ The load/genesis emission of one decoded whole document — what a natural-file import and the default `document:in`
/// importer publish: `Effect::LoadDocument` carrying the document's pack over a fresh empty history, exactly like a catalogue
/// example load. It is not a mutation and writes no history row; the runtime stamps the live store's identity on it.
pub fn document_load_emit<S: ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState, Mutation, ConfigMutation, DraftMutation>(snapshot: &S, schema: &str) -> Emit<Mutation, ConfigMutation, DraftMutation> {
    let pack = snapshot.encode_pack();
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("", schema));
    Emit { effects: vec![Effect::LoadDocument { pack, spr }], ui_scope: UiDirtyScope::Full, ..Emit::default() }
}

/// 🎞️ Reference imports require an explicitly declared typed snapshot codec.
pub fn document_reference_load_emit<S: store::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState,Mutation,ConfigMutation,DraftMutation>(snapshot:&S,schema:&str)->Result<Emit<Mutation,ConfigMutation,DraftMutation>,MediaError>{
 let codec=S::reference_snapshot_codec().ok_or(MediaError::NotImplemented)?;
 let pack=(codec.encode)(snapshot).map_err(|error|MediaError::Payload("artifact:in".into(),error.to_string()))?;
 let spr=::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("",schema));
 Ok(Emit{effects:vec![Effect::LoadDocument{pack,spr}],ui_scope:UiDirtyScope::Full,..Emit::default()})
}

pub fn natural_file_input_bytes<'a>(port: &str, codec: NaturalFileCodec, media: &'a Media) -> Result<&'a [u8], MediaError> {
    let MediaPayload::Intrinsic { schema, value: DslValue::Bytes(bytes) } = &media.payload else {
        return Err(MediaError::Payload(port.to_string(), "natural file importer requires intrinsic owned bytes".into()));
    };
    if schema != codec.format_kind {
        return Err(MediaError::Payload(port.to_string(), format!("natural file schema mismatch: expected {}, found {schema}", codec.format_kind)));
    }
    Ok(bytes)
}

fn natural_file_action_arg(id: &str, label_en: &str, label_de: &str, value: &impl semio_framework_value::ToValue) -> ActionArgDef {
    let mut argument = ActionArgDef::text(id, LocalizedLabel::native(label_en, label_de)).default_value(value);
    argument.presentation = Some(ArgPresentation::Hidden);
    argument
}

pub fn natural_file_command_definitions(codec: NaturalFileCodec) -> [CommandDefinition; 2] {
    semio_framework::natural_file_command_definitions(vec![
        natural_file_action_arg("formatKind", "Format kind", "Formatart", &codec.format_kind),
        natural_file_action_arg("extension", "File extension", "Dateiendung", &codec.extension),
        natural_file_action_arg("mediaType", "Media type", "Medientyp", &codec.media_type),
        natural_file_action_arg("binary", "Binary", "Binär", &codec.binary),
    ])
}

/// 🗃️ `open` with the further file extensions its file dialog offers beside the codec's own, as the hidden argument `openExtensions`; unchanged without any.
pub fn with_natural_open_extensions(mut open: CommandDefinition, extensions: &[&str]) -> CommandDefinition {
    if !extensions.is_empty() {
        open.args.push(natural_file_action_arg("openExtensions", "Further file extensions", "Weitere Dateiendungen", &extensions.join(",")));
    }
    open
}

/// 🗃️ Mounts the natural file commands of an editor whose decoder also reads files of `extensions`; the later mount of its registration keeps these commands.
pub fn declare_natural_open_extensions(definition: &mut AppDefinition, codec: NaturalFileCodec, extensions: &[&str]) {
    mount_natural_file_commands(definition, codec);
    for command in &mut definition.commands {
        if command.id == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID && command.args.iter().all(|argument| argument.id != "openExtensions") {
            *command = with_natural_open_extensions(command.clone(), extensions);
        }
    }
}

pub fn mount_natural_file_commands(definition: &mut AppDefinition, codec: NaturalFileCodec) {
    if !definition.io.export_formats.iter().any(|format| format == codec.format_kind) {
        definition.io.export_formats.push(codec.format_kind.to_string());
    }
    if !definition.io.import_formats.iter().any(|format| format == codec.format_kind) {
        definition.io.import_formats.push(codec.format_kind.to_string());
    }
    for command in natural_file_command_definitions(codec) {
        if !definition.commands.iter().any(|entry| entry.id == command.id) {
            definition.commands.push(command);
        }
    }
}

/// 🎞️ Rust mirror of WIT's `media-artifact.descriptor-json` JSON shape. `edge_id`/`port_id`/`kind_id`
/// are dataflow-driver bookkeeping the SDK default below leaves untouched (opaque pass-through for the
/// caller); `media_type` is the declared `MediaType` the wire claims to satisfy; `wire` is the actual
/// encoding; `blob_hash` is set instead of inline `data` when the payload already lives in the host's
/// blob store.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[value(rename_all = "camelCase")]
pub struct MediaArtifactDescriptor {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub edge_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub port_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<MediaType>,
    pub wire: MediaWireFormat,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub blob_hash: Option<String>,
}

/// 🚧️ Failure producing/consuming a `MediaArtifact` through `PluginApp::{produce_media, consume_media}`.
#[derive(Debug, semio_framework_value::RetireOwned)]
pub enum MediaArtifactError {
    Payload(String),
    Value(ValueError),
    Export(MediaError),
    Import(Fault),
    SchemaMismatch { expected: String, found: String },
    NoImporter(String),
}

impl semio_framework_job::OriginalDomainFailure for MediaArtifactError{
 fn domain_code(&self)->&str{match self{Self::Payload(_)=>"media.artifact.payload",Self::Value(_)=>"media.artifact.value",Self::Export(_)=>"media.artifact.export",Self::Import(_)=>"media.artifact.import",Self::SchemaMismatch{..}=>"media.artifact.schema-mismatch",Self::NoImporter(_)=>"media.artifact.no-importer"}}
 fn domain_message(&self)->&str{match self{Self::Payload(message)|Self::NoImporter(message)=>message,Self::Value(error)=>&error.message,Self::Import(error)=>&error.message,Self::SchemaMismatch{expected,..}=>expected,Self::Export(error)=>match error{MediaError::UnknownPort(port)|MediaError::Incompatible{port,..}=>port,MediaError::Payload(_,message)=>message,MediaError::NotImplemented=>"media ports are not implemented for this app"}}}
 fn domain_retained_progress(&self)->RetainedCloneProgress{match self{Self::Value(error)=>error.retained_progress(),Self::Import(error)=>error.retained_progress(),_=>Default::default()}}
}

impl semio_framework_job::OriginalDomainProjection for MediaArtifactError{
 fn projection_identity(&self)->usize{self as*const Self as usize}
 fn projection_view(&self,path:&[usize])->Result<semio_framework_job::OriginalDomainView<'_>,ValueError>{use semio_framework_job::OriginalDomainView as V;match path{
  []=>Ok(V::IntrinsicObject(2)),[0]=>Ok(V::IntrinsicText(match self{Self::Payload(_)=>"payload",Self::Value(_)=>"value",Self::Export(_)=>"export",Self::Import(_)=>"import",Self::SchemaMismatch{..}=>"schemaMismatch",Self::NoImporter(_)=>"noImporter"})),
  [1,rest @ ..]=>match self{Self::Payload(message)|Self::NoImporter(message)if rest.is_empty()=>Ok(V::IntrinsicText(message)),Self::Value(error)=>semio_framework_job::project_original_value_error(error,rest),Self::Import(error)=>semio_framework_job::project_original_fault(error,rest),Self::Export(error)=>media_operation_refusal::project_media_error(error,rest),Self::SchemaMismatch{expected,found}=>match rest{[]=>Ok(V::IntrinsicObject(2)),[0]=>Ok(V::IntrinsicText(expected)),[1]=>Ok(V::IntrinsicText(found)),_=>Err(media_projection_error())},_=>Err(media_projection_error())},_=>Err(media_projection_error())
 }}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{match path{[]=>["kind","original"].get(index).copied().ok_or_else(media_projection_error),[1,rest @ ..]=>match self{Self::Value(error)=>semio_framework_job::key_original_value_error(error,rest,index),Self::Import(error)=>semio_framework_job::key_original_fault(error,rest,index),Self::Export(error)=>media_operation_refusal::key_media_error(error,rest,index),Self::SchemaMismatch{..}if rest.is_empty()=>["expected","found"].get(index).copied().ok_or_else(media_projection_error),_=>Err(media_projection_error())},_=>Err(media_projection_error())}}
}

/// 🧳️ Preserves media artifact domain refusals beside complete initiating turn failures.
#[derive(Debug,semio_framework_value::RetireOwned)]
pub enum MediaArtifactOperationFailure{Domain(MediaArtifactError),Original(semio_framework_job::OriginalTurnFailure)}

impl From<MediaArtifactError> for MediaArtifactOperationFailure{fn from(source:MediaArtifactError)->Self{Self::Domain(source)}}

impl From<semio_framework_job::OriginalTurnFailure> for MediaArtifactOperationFailure{fn from(source:semio_framework_job::OriginalTurnFailure)->Self{Self::Original(source)}}

impl From<ValueError> for MediaArtifactOperationFailure{fn from(source:ValueError)->Self{Self::Original(source.into())}}

impl From<Fault> for MediaArtifactOperationFailure{fn from(source:Fault)->Self{Self::Original(source.into())}}

impl std::fmt::Display for MediaArtifactError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Payload(message) => formatter.write_str(message),
            Self::Value(error) => std::fmt::Display::fmt(error,formatter),
            Self::Export(error) => std::fmt::Display::fmt(error,formatter),
            Self::Import(error) => formatter.write_str(&error.message),
            Self::SchemaMismatch { expected, found } => write!(formatter, "document schema mismatch: expected {expected}, found {found}"),
            Self::NoImporter(format) => write!(formatter, "no binary importer registered for format {format:?}"),
        }
    }
}

impl std::error::Error for MediaArtifactError {
    fn source(&self)->Option<&(dyn std::error::Error+'static)>{match self{Self::Value(error)=>Some(error),Self::Export(error)=>Some(error),_=>None}}
}

impl From<ValueError> for MediaArtifactError {
    fn from(error:ValueError)->Self{Self::Value(error)}
}

/// 🎞️ What consuming one `MediaArtifact` asks of the runtime: the import was applied (an ordinary, undoable edit or the app's
/// own typed operation), or the artifact is a whole document of the app's own schema, whose stamped archive the runtime admits
/// as a stepped document archive load (`📓️api-stepped-document-load.md` §4) — a whole document never folds inside the call.
#[derive(Debug)]
pub enum MediaConsumption {
    Applied,
    DocumentLoad(protocol::DocumentArchivePack),
}

/// 🚫️ The framework code a whole document of a foreign schema is refused with (`{found}`, `{expected}`; notice in the framework
/// table `FRAMEWORK_FAULT_NOTICE_LABELS`).
pub const MEDIA_SCHEMA_MISMATCH_CODE: &str = "plugin.media.schema-mismatch";

/// 🪧️ The codes of the whole-document load and save surface; each has its framework notice in every locale (kernel table
/// `FRAMEWORK_FAULT_NOTICE_LABELS`).
pub const DOCUMENT_LOAD_UNAVAILABLE_CODE: &str = "plugin.document-load.unavailable";

pub const DOCUMENT_LOAD_TOO_MANY_MEMBERS_CODE: &str = "plugin.document-load.too-many-members";

pub const DOCUMENT_LOAD_TOO_LARGE_CODE: &str = "plugin.document-load.too-large";

pub const DOCUMENT_LOAD_MEMBER_TOO_LARGE_CODE: &str = "plugin.document-load.member-too-large";

pub const DOCUMENT_LOAD_BUSY_CODE: &str = "plugin.document-load.busy";

pub const DOCUMENT_LOAD_INCOMPLETE_CODE: &str = "plugin.document-load.incomplete";

pub const DOCUMENT_LOAD_MEMBER_INVALID_CODE: &str = "plugin.document-load.member-invalid";

pub const DOCUMENT_LOAD_HISTORY_INVALID_CODE: &str = "plugin.document-load.history-invalid";

pub const DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE: &str = "plugin.document-load.operation-unknown";

pub const DOCUMENT_LOAD_CHANGED_CODE: &str = "plugin.document-load.changed";

pub const DOCUMENT_LOAD_FAILED_CODE: &str = "plugin.document-load.failed";

pub const DOCUMENT_LOAD_OTHER_DOCUMENT_CODE: &str = "plugin.document-load.other-document";

pub const DOCUMENT_LOAD_MEMBERS_DIFFER_CODE: &str = "plugin.document-load.members-differ";

/// 🚫️ A named refusal of the whole-document load and save surface: `code` is one of the `DOCUMENT_LOAD_*_CODE`s, the message
/// keeps the engineering detail a log reads.
pub fn document_load_fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new(code), message)
}

/// 🎞️ The archive a [`whole_document_media`] carrier holds.
pub async fn whole_document_archive(data: &[u8]) -> Result<protocol::DocumentArchivePack, MediaArtifactError> {
    let text = std::str::from_utf8(data).map_err(|_| MediaArtifactError::Payload("a whole-document media carrier is pk: base64 text".into()))?;
    let bytes = store::pack_rt::pack_value_from_base64(text).map_err(|error| MediaArtifactError::Payload(error.to_string()))?;
    protocol::decode_document_archive_bytes(&bytes).await.map_err(|error| MediaArtifactError::Payload(error.to_string()))
}

/// 🚫️ The fault a refused media artifact answers: a foreign document schema under [`MEDIA_SCHEMA_MISMATCH_CODE`] with both schemas
/// as notice parameters, anything else as the runtime's internal fault.
pub fn media_artifact_fault(error: MediaArtifactError) -> Fault {
    match error {
        MediaArtifactError::SchemaMismatch { expected, found } => Fault::new(FaultOrigin::Framework, FaultCode::new(MEDIA_SCHEMA_MISMATCH_CODE), format!("document schema mismatch: expected {expected}, found {found}")).with_param("expected", expected).with_param("found", found),
        other => Fault::new(FaultOrigin::Plugin, FaultCode::new("plugin.internal"), other.to_string()),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️streamed-decode/🦀️.rs"]
mod streamed_decode_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️open-extensions/🦀️.rs"]
mod open_extensions_tests;
