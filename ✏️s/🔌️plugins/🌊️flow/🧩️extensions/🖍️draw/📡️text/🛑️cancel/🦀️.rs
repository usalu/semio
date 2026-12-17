//! 🛑️ Exact-bound retained cancellation and acknowledgment.
use super::*;
use pack::record::OwnedProjectedPackWireCursor;
use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::NativeDecodeProgress;
type Wire = semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>;
fn birth<T: semio_framework_value::retirement::RetireOwned>() -> RetirementDemand { RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() } }
fn header<T>() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>(), depth: 1, ..Default::default() } }
/// 🪢️ Holds the cancel request and exact match until the original invocation is closed.
pub struct TextCancellation {
    request: Option<TextRequestRead>, binding: Option<TextBinding>, matcher: TextBindingMatch,
    shared: Option<SharedOriginalStorage<TextBinding>>, wire: Option<OwnedProjectedPackWireCursor<TextCancelled>>,
    completed: Option<TextCancelled>, ready_wire: Option<Wire>, retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    progress: RetainedCloneProgress, phase: u8, closing: bool,
}
impl TextCancellation {
    fn new() -> Self { Self { request: None, binding: None, matcher: Default::default(), shared: None, wire: None, completed: None, ready_wire: None, retirement: None, progress: Default::default(), phase: 0, closing: false } }
    pub fn admit_demand() -> RetirementDemand { header::<Self>() }
    pub fn admit(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| { if output.is_some() { return Err(invalid()); } let demand = Self::admit_demand(); if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); } if !effect.performed(1)? { return Err(invalid()); } *output = Some(Self::new()); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text cancel admission receipt") }
    }
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    pub fn matched(&self) -> bool { self.matcher.result() == Some(true) }
    pub fn closing(&self) -> bool { self.closing }
    pub fn ready(&self) -> bool { !self.closing && self.phase == 10 && self.ready_wire.is_some() }
    pub fn demand(&self, source: &[u8], body: usize) -> Result<RetirementDemand, TextInvocationFailure> {
        if self.closing { return self.close_demand(source, body); }
        Ok(match self.phase {
            0 => TextRequestRead::admit_demand(),
            1 | 3 => self.request.as_ref().ok_or_else(invalid)?.demand(source, body)?,
            2 => TextRequestRead::take_demand(),
            4 => TextBindingMatch::demand(),
            5 => RetirementDemand { depth: 1, ..Default::default() },
            6 => SharedOriginalStorage::<TextBinding>::source_admission_demand()?,
            7 => { let mut d = header::<OwnedProjectedPackWireCursor<TextCancelled>>(); d.copy_bytes += std::mem::size_of::<Option<SharedOriginalStorage<TextBinding>>>(); d },
            8 => self.wire.as_ref().ok_or_else(invalid)?.next_demand(body)?,
            9 => if let Some(retirement) = &self.retirement { semio_framework_value::factory_ticket_demands(retirement, body)? } else { birth::<TextCancelled>() },
            10 => Self::take_demand(), _ => return Err(invalid().into()),
        })
    }
    pub fn step(&mut self, source: &[u8], original: Option<&TextBinding>, original_closed: bool, effect: &mut RetainedAllocationEffect<'_>, proceed: &mut dyn FnMut(NativeDecodeProgress) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, TextInvocationFailure> {
        let before = effect.performed_boundary();
        self.progress = Default::default();
        let result = (|| {
            if self.closing { return Err(invalid().into()); }
            let body = effect.grant().maximum_copy_bytes; let demand = self.demand(source, body)?;
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
            match self.phase {
                0 => { let p = TextRequestRead::admit(source, true, &mut self.request, effect).result?.unwrap_or_default(); if self.request.is_some() { self.phase = 1; } Ok(p) },
                1 => { let request = self.request.as_mut().ok_or_else(invalid)?; let turn = request.step(source, effect, proceed); self.progress = request.progress(); let p = turn.result?; if request.ready() { self.phase = 2; } Ok(p) },
                2 => { let request = self.request.as_mut().ok_or_else(invalid)?; let p = request.take(&mut self.binding, effect).result?.unwrap_or_default(); if self.binding.is_some() { request.begin_close(); self.phase = 3; } Ok(p) },
                3 => { let request = self.request.as_mut().ok_or_else(invalid)?; let turn = request.step(source, effect, proceed); self.progress = request.progress(); let p = turn.result?; if request.terminal_is_empty() { self.request = None; self.phase = 4; } Ok(p) },
                4 => { let Some(original) = original else { return Ok(Default::default()); }; let p = self.matcher.step(original, self.binding.as_ref().ok_or_else(invalid)?, effect).result?; match self.matcher.result() { Some(true) => self.phase = 5, Some(false) => return Err(invalid().into()), None => {} } Ok(p) },
                5 => { if !original_closed || effect.remaining_work_units()? < 1 { return Ok(Default::default()); } if !effect.performed(1)? { return Err(invalid().into()); } self.phase = 6; Ok(RetainedCloneProgress { copied_items: 1, ..Default::default() }) },
                6 => { let p = SharedOriginalStorage::<TextBinding>::admit_from(&mut self.binding, &mut self.shared, effect).result?.progress(); if self.shared.is_some() { self.phase = 7; } Ok(p) },
                7 => { if effect.remaining_work_units()? < 1 { return Ok(Default::default()); } if !effect.performed(1)? { return Err(invalid().into()); } self.wire = Some(OwnedProjectedPackWireCursor::new(TextCancelled { binding: self.shared.take().ok_or_else(invalid)? }, 1)); self.phase = 8; Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) },
                8 => { let wire = self.wire.as_mut().ok_or_else(invalid)?; let step = match wire.advance(effect) { Ok(step) => step, Err(error) => { self.progress = error.reason.retained_progress(); return Err(error.into()); } }; let p = step.progress; if let Some(ready) = step.ready { self.completed = Some(ready.source); self.ready_wire = Some(ready.wire); self.wire = None; self.phase = 9; } Ok(p) },
                9 => { if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => { let p = turn.result?.progress(); if self.retirement.is_none() { self.phase = 10; } Ok(p) } }; } Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.completed, effect).result?.map_or(Default::default(), |(owner, p)| { self.retirement = Some(owner); p })) },
                10 => Ok(Default::default()), _ => Err(invalid().into()),
            }
        })(); if let Ok(progress) = &result { self.progress = *progress; } RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text cancellation receipt") }
    }
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Wire>>(), depth: 1, ..Default::default() } }
    pub fn take(&mut self, output: &mut Option<Wire>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary(); let result = (|| { if !self.ready() || output.is_some() { return Err(invalid()); } let d = Self::take_demand(); if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); } if !effect.performed(1)? { return Err(invalid()); } *output = self.ready_wire.take(); self.phase = 11; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text cancel handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; if let Some(request) = &mut self.request { request.begin_close(); } if let Some(wire) = &mut self.wire { wire.begin_close(); } }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.request.is_none() && self.binding.is_none() && self.shared.is_none() && self.wire.is_none() && self.completed.is_none() && self.ready_wire.is_none() && self.retirement.is_none() }
    pub fn close_demand(&self, source: &[u8], body: usize) -> Result<RetirementDemand, TextInvocationFailure> {
        if let Some(request) = &self.request { return Ok(request.demand(source, body)?); }
        if let Some(wire) = &self.wire { return Ok(wire.next_demand(body)?); }
        if let Some(retirement) = &self.retirement { return Ok(semio_framework_value::factory_ticket_demands(retirement, body)?); }
        if self.binding.is_some() { return Ok(birth::<TextBinding>()); }
        if self.shared.is_some() { return Ok(birth::<SharedOriginalStorage<TextBinding>>()); }
        if self.completed.is_some() { return Ok(birth::<TextCancelled>()); }
        if self.ready_wire.is_some() { return Ok(birth::<Wire>()); }
        Ok(Default::default())
    }
    pub fn close_step(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>, proceed: &mut dyn FnMut(NativeDecodeProgress) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, TextInvocationFailure> {
        let before = effect.performed_boundary(); let result = (|| {
            if !self.closing { return Err(invalid().into()); } let body = effect.grant().maximum_copy_bytes;
            if let Some(request) = &mut self.request { let p = request.step(source, effect, proceed).result?; if request.terminal_is_empty() { self.request = None; } return Ok(p); }
            if let Some(wire) = &mut self.wire { let p = wire.close_step(effect)?.progress(); if wire.terminal_is_empty() { self.wire = None; } return Ok(p); }
            if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => Ok(turn.result?.progress()) }; }
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, p)| { self.retirement = Some(owner); p })); } }; }
            retire!(binding); retire!(shared); retire!(completed); retire!(ready_wire); Ok(Default::default())
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text cancel close receipt") }
    }
}
