//! 📥️ Retained, source-bound JSON grammar for a text capability request.
use super::*;
use semio_framework_pack_json::{JsonError, JsonGrammarCursor, JsonMemberPolicy, Value};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneStep, RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeContinuation, NativeDecodeControl, NativeDecodeProgress};

/// 🪢️ The caller retains the original byte source while this cursor is active.
pub struct TextJsonRead {
    source: usize, length: usize,
    parser: Option<JsonGrammarCursor<Value>>, continuation: Option<NativeDecodeContinuation>,
    root: Option<Value>, progress: RetainedCloneProgress, retirement: Option<Box<dyn ErasedSnapshotRetirement>>, closing: bool,
}
impl TextJsonRead {
    fn new(source: &[u8]) -> Self { Self { source: source.as_ptr() as usize, length: source.len(), parser: Some(JsonGrammarCursor::new(JsonMemberPolicy::Reject)), continuation: None, root: None, progress: Default::default(), retirement: None, closing: false } }
    pub fn admit_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    pub const fn admit_work_demand() -> u64 { 1 }
    pub fn admit(source: &[u8], output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid()); }
            let demand = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::admit_work_demand() { return Ok(None); }
            if !effect.performed(Self::admit_work_demand())? { return Err(invalid()); }
            *output = Some(Self::new(source));
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text JSON admission receipt") }
    }
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    pub fn ready(&self) -> bool { self.root.is_some() && !self.closing }
    fn original(&self, source: &[u8]) -> Result<(), ValueError> { if self.source != source.as_ptr() as usize || self.length != source.len() { return Err(invalid()); } Ok(()) }
    pub fn demand(&self, source: &[u8]) -> Result<RetirementDemand, JsonError> { self.original(source)?; self.parser.as_ref().ok_or_else(invalid)?.normal_step_demands(source) }
    pub fn step(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>, proceed: &mut dyn FnMut(NativeDecodeProgress) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, JsonError> {
        let before = effect.performed_boundary();
        self.progress = Default::default();
        let result = (|| {
            self.original(source)?;
            if self.closing || self.root.is_some() { return Err(invalid().into()); }
            let mut control = match self.continuation.take() { Some(original) => NativeDecodeControl::resume(original, proceed).map_err(|(error, receipt)| { self.continuation = Some(receipt); error })?, None => NativeDecodeControl::new_retained(proceed) };
            let parser = self.parser.as_mut().ok_or_else(invalid)?;
            let parsed = parser.step_source(source, 1, &mut control, effect, false);
            let progress = parser.normal_step_progress();
            self.progress = progress;
            self.continuation = Some(control.pause().map_err(|(error, _)| error)?);
            if let Some(root) = parsed? { self.root = Some(root); }
            Ok(progress)
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text JSON parse receipt") }
    }
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Value>>(), depth: 1, ..Default::default() } }
    pub fn take_root(&mut self, output: &mut Option<Value>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.ready() || output.is_some() { return Err(invalid()); }
            let demand = Self::take_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = self.root.take();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text JSON handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.parser.is_none() && self.continuation.is_none() && self.root.is_none() && self.retirement.is_none() }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(retirement) = &self.retirement { return semio_framework_value::factory_ticket_demands(retirement, body); }
        if self.root.is_some() { return Ok(RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<Value>(), depth: 1, ..Default::default() }); }
        if self.parser.is_some() { return Ok(RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<JsonGrammarCursor<Value>>(), depth: 1, ..Default::default() }); }
        Ok(RetirementDemand { depth: usize::from(self.continuation.is_some()), ..Default::default() })
    }
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.closing { return Err(invalid()); }
            if self.retirement.is_some() {
                let body = effect.grant().maximum_copy_bytes;
                return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => turn.result.map(|step| step.progress()).map_err(|error| error.into_value_error()) };
            }
            if self.root.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.root, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); }
            if self.parser.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.parser, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); }
            if self.continuation.is_some() {
                let demand = self.close_demand(effect.grant().maximum_copy_bytes)?;
                if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(Default::default()); }
                if !effect.performed(1)? { return Err(invalid()); }
                self.continuation = None;
                return Ok(RetainedCloneProgress { copied_items: 1, ..Default::default() });
            }
            Ok(Default::default())
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text JSON close receipt") }
    }
}
