//! 📥️ Owned request parsing, member extraction and paid cleanup for Draw text.
use super::*;
use semio_framework_pack_json::{JsonError, Value};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::NativeDecodeProgress;

#[derive(Debug, semio_framework_value::RetireOwned)]
pub enum TextRequestFailure { Json(JsonError), Native(ValueError) }
impl From<ValueError> for TextRequestFailure { fn from(value: ValueError) -> Self { Self::Native(value) } }
impl From<JsonError> for TextRequestFailure { fn from(value: JsonError) -> Self { Self::Json(value) } }
fn birth<T: semio_framework_value::retirement::RetireOwned>() -> RetirementDemand { RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() } }

/// 🧷️ Owns all parsed input until the binding is transferred or cancellation retires it.
pub struct TextRequestRead {
    json: Option<TextJsonRead>, decoder: Option<TextBindingDecode>, root: Option<Value>,
    member: Option<(String, Value)>, retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    binding: Option<TextBinding>, progress: RetainedCloneProgress, closing: bool,
}
impl TextRequestRead {
    pub fn admit_demand() -> RetirementDemand { let mut d = TextJsonRead::admit_demand(); d.copy_bytes += std::mem::size_of::<Option<Self>>(); d }
    pub const fn admit_work_demand() -> u64 { TextJsonRead::admit_work_demand() + 1 }
    pub fn admit(source: &[u8], cancel: bool, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid()); }
            let demand = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::admit_work_demand() { return Ok(None); }
            let mut json = None; let turn = TextJsonRead::admit(source, &mut json, effect); let Some(mut progress) = turn.result? else { return Ok(None); };
            if !effect.performed(1)? { return Err(invalid()); }
            *output = Some(Self { json, decoder: Some(TextBindingDecode::new(cancel)), root: None, member: None, retirement: None, binding: None, progress: Default::default(), closing: false });
            progress.copied_bytes += std::mem::size_of::<Option<Self>>();
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text request admission receipt") }
    }
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    pub fn ready(&self) -> bool { !self.closing && self.binding.is_some() && self.root.is_none() && self.member.is_none() && self.retirement.is_none() && self.json.is_none() }
    pub fn demand(&self, source: &[u8], body: usize) -> Result<RetirementDemand, TextRequestFailure> {
        if let Some(retirement) = &self.retirement { return Ok(semio_framework_value::factory_ticket_demands(retirement, body)?); }
        if self.member.is_some() { return Ok(birth::<(String, Value)>()); }
        if self.closing {
            if self.binding.is_some() { return Ok(birth::<TextBinding>()); }
            if self.decoder.is_some() { return Ok(birth::<TextBindingDecode>()); }
            if self.root.is_some() { return Ok(birth::<Value>()); }
            if let Some(json) = &self.json { return Ok(json.close_demand(body)?); }
            return Ok(Default::default());
        }
        if let Some(root) = &self.root {
            let _ = root;
            if self.binding.is_some() { return Ok(birth::<Value>()); }
            let decoder = self.decoder.as_ref().ok_or_else(invalid)?;
            return Ok(if decoder.complete() { TextBindingDecode::take_demand() } else { TextBindingDecode::demand() });
        }
        if let Some(json) = &self.json {
            if self.binding.is_some() { return Ok(json.close_demand(body)?); }
            if json.ready() { return Ok(TextJsonRead::take_demand()); }
            return Ok(json.demand(source)?);
        }
        Ok(Default::default())
    }
    pub fn step(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>, proceed: &mut dyn FnMut(NativeDecodeProgress) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, TextRequestFailure> {
        let before = effect.performed_boundary();
        self.progress = Default::default();
        let result = (|| {
            if self.ready() { return Ok(Default::default()); }
            if self.retirement.is_some() {
                let body = effect.grant().maximum_copy_bytes;
                return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => turn.result.map(|step| step.progress()).map_err(|error| error.into_value_error().into()) };
            }
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); } }; }
            retire!(member);
            if self.closing {
                retire!(binding); retire!(decoder); retire!(root);
                if let Some(json) = &mut self.json { json.begin_close(); let turn = json.close_step(effect); let progress = turn.result?; if json.terminal_is_empty() { self.json = None; } return Ok(progress); }
                return Ok(Default::default());
            }
            if self.root.is_some() {
                if self.binding.is_some() { retire!(root); }
                let decoder = self.decoder.as_mut().ok_or_else(invalid)?;
                if decoder.complete() { return Ok(decoder.take(&mut self.binding, effect).result?.unwrap_or_default()); }
                return Ok(decoder.step(self.root.as_mut().unwrap(), &mut self.member, effect).result?);
            }
            if let Some(json) = &mut self.json {
                if self.binding.is_some() { json.begin_close(); let turn = json.close_step(effect); let progress = turn.result?; if json.terminal_is_empty() { self.json = None; } return Ok(progress); }
                if json.ready() { return Ok(json.take_root(&mut self.root, effect).result?.unwrap_or_default()); }
                let turn = json.step(source, effect, proceed); self.progress = json.progress(); return Ok(turn.result?);
            }
            Err(invalid().into())
        })();
        if let Ok(progress) = &result { self.progress = *progress; }
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text request step receipt") }
    }
    pub fn take_demand() -> RetirementDemand { TextBindingDecode::take_demand() }
    pub fn take(&mut self, output: &mut Option<TextBinding>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.ready() || output.is_some() { return Err(invalid()); }
            let demand = Self::take_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = self.binding.take();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text request handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; if let Some(json) = &mut self.json { json.begin_close(); } }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.json.is_none() && self.decoder.is_none() && self.root.is_none() && self.member.is_none() && self.retirement.is_none() && self.binding.is_none() }
}
