//! 🧵️ Retained Draw text request to projected Pack response.
use super::*;
use pack::record::{BorrowedProjectedPackFailure, OwnedProjectedPackWireCursor};
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementFailure, RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::NativeDecodeProgress;

type Wire = semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>;
#[derive(Debug, semio_framework_value::RetireOwned)]
pub enum TextInvocationFailure { Request(TextRequestFailure), Source(semio_framework_job::OriginalTurnFailure), Native(ValueError), Wire(BorrowedProjectedPackFailure) }
impl From<ValueError> for TextInvocationFailure { fn from(value: ValueError) -> Self { Self::Native(value) } }
impl From<TextRequestFailure> for TextInvocationFailure { fn from(value: TextRequestFailure) -> Self { Self::Request(value) } }
impl From<OriginalRetirementFailure> for TextInvocationFailure { fn from(value: OriginalRetirementFailure) -> Self { Self::Source(value.into()) } }
impl From<BorrowedProjectedPackFailure> for TextInvocationFailure { fn from(value: BorrowedProjectedPackFailure) -> Self { Self::Wire(value) } }
fn birth<T: semio_framework_value::retirement::RetireOwned>() -> RetirementDemand { RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() } }
fn header<T>() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>(), depth: 1, ..Default::default() } }

/// 🪢️ Keeps every request, source and wire owner until publication or paid cancellation.
pub struct TextInvocation {
    request: Option<TextRequestRead>, binding: Option<TextBinding>, authority: Option<SharedOriginalStorage<TextBinding>>, reply_binding: Option<SharedOriginalStorage<TextBinding>>, scene: Option<TextSceneSourceRead>,
    output: Option<DrawingTextTransferOutput>, owner: Option<DrawingTextDecimal>, epoch: Option<DrawingTextDecimal>,
    reply: Option<TextReply>, wire: Option<OwnedProjectedPackWireCursor<TextReply>>,
    completed: Option<TextReply>, ready_wire: Option<Wire>, retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    progress: RetainedCloneProgress, phase: u8, closing: bool,
}
impl TextInvocation {
    fn new() -> Self { Self { request: None, binding: None, authority: None, reply_binding: None, scene: None, output: None, owner: None, epoch: None, reply: None, wire: None, completed: None, ready_wire: None, retirement: None, progress: Default::default(), phase: 0, closing: false } }
    pub fn admit_demand() -> RetirementDemand { header::<Self>() }
    pub const fn admit_work_demand() -> u64 { 1 }
    pub fn admit(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid()); }
            let demand = Self::admit_demand(); if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::admit_work_demand() { return Ok(None); }
            if !effect.performed(Self::admit_work_demand())? { return Err(invalid()); }
            *output = Some(Self::new());
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text invocation admission receipt") }
    }
    pub fn closing(&self) -> bool { self.closing }
    pub fn ready(&self) -> bool { !self.closing && self.phase == 16 && self.ready_wire.is_some() }
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    pub fn binding(&self) -> Option<&TextBinding> { self.binding.as_ref().or_else(|| self.authority.as_ref().map(SharedOriginalStorage::get)) }
    pub fn demand(&self, source: &[u8], body: usize, maximum: u64) -> Result<Option<RetirementDemand>, TextInvocationFailure> {
        if self.closing { return self.close_demand(source, body, maximum); }
        Ok(match self.phase {
            0 => Some(TextRequestRead::admit_demand()),
            1 | 3 => Some(self.request.as_ref().ok_or_else(invalid)?.demand(source, body)?),
            2 => Some(TextRequestRead::take_demand()),
            4 => Some(TextSceneSourceRead::admit_demand()),
            5 => self.scene.as_ref().ok_or_else(invalid)?.demand(body, maximum)?.map(|(d, _)| d),
            6 => Some(TextSceneSourceRead::take_demand()),
            7 => Some(self.scene.as_ref().ok_or_else(invalid)?.close_demand(body)?.0),
            8 => Some(SharedOriginalStorage::<TextBinding>::source_admission_demand()?),
            9 => Some(SharedOriginalStorage::<TextBinding>::duplicate_demand()),
            10 | 11 => Some(DrawingTextDecimal::demand()),
            12 => Some(TextReply::admit_demand()),
            13 => { let mut demand = header::<OwnedProjectedPackWireCursor<TextReply>>(); demand.copy_bytes += std::mem::size_of::<Option<TextReply>>(); Some(demand) },
            14 => Some(self.wire.as_ref().ok_or_else(invalid)?.next_demand(body)?),
            15 => if let Some(retirement) = &self.retirement { Some(semio_framework_value::factory_ticket_demands(retirement, body)?) } else { Some(birth::<TextReply>()) },
            16 => Some(Self::take_demand()), _ => return Err(invalid().into()),
        })
    }
    pub fn step(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>, proceed: &mut dyn FnMut(NativeDecodeProgress) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, TextInvocationFailure> {
        let before = effect.performed_boundary();
        self.progress = Default::default();
        let result = (|| {
            if self.closing { return Err(invalid().into()); }
            let body = effect.grant().maximum_copy_bytes;
            let Some(demand) = self.demand(source, body, effect.remaining_work_units()?)? else { return Ok(Default::default()); };
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
            match self.phase {
                0 => { let progress = TextRequestRead::admit(source, false, &mut self.request, effect).result?.unwrap_or_default(); if self.request.is_some() { self.phase = 1; } Ok(progress) },
                1 => { let request = self.request.as_mut().ok_or_else(invalid)?; let turn = request.step(source, effect, proceed); self.progress = request.progress(); let progress = turn.result?; if request.ready() { self.phase = 2; } Ok(progress) },
                2 => { let request = self.request.as_mut().ok_or_else(invalid)?; let progress = request.take(&mut self.binding, effect).result?.unwrap_or_default(); if self.binding.is_some() { request.begin_close(); self.phase = 3; } Ok(progress) },
                3 => { let request = self.request.as_mut().ok_or_else(invalid)?; let turn = request.step(source, effect, proceed); self.progress = request.progress(); let progress = turn.result?; if request.terminal_is_empty() { self.request = None; self.phase = 4; } Ok(progress) },
                4 => { let progress = TextSceneSourceRead::admit(self.binding.as_ref().ok_or_else(invalid)?, &mut self.scene, effect).result?.unwrap_or_default(); if self.scene.is_some() { self.phase = 5; } Ok(progress) },
                5 => { let scene = self.scene.as_mut().ok_or_else(invalid)?; let turn = scene.step(body, effect); self.progress = scene.progress(); let progress = turn.result?; if scene.ready() { self.phase = 6; } Ok(progress) },
                6 => { let scene = self.scene.as_mut().ok_or_else(invalid)?; let progress = scene.take(&mut self.output, effect).result?.unwrap_or_default(); if self.output.is_some() { scene.begin_close(); self.phase = 7; } Ok(progress) },
                7 => { let scene = self.scene.as_mut().ok_or_else(invalid)?; let progress = scene.close_step(body, effect).result?; if scene.terminal_is_empty() { self.scene = None; self.phase = 8; } Ok(progress) },
                8 => { let progress = SharedOriginalStorage::<TextBinding>::admit_from(&mut self.binding, &mut self.authority, effect).result?.progress(); if self.authority.is_some() { self.phase = 9; } Ok(progress) },
                9 => { let authority = self.authority.as_ref().ok_or_else(invalid)?; if effect.remaining_work_units()? < authority.duplicate_work_demand()? { return Ok(Default::default()); } let progress = authority.duplicate_into(&mut self.reply_binding, effect).result?.progress(); if self.reply_binding.is_some() { self.phase = 10; } Ok(progress) },
                10 => { let value = self.output.as_ref().ok_or_else(invalid)?.owner; let progress = DrawingTextDecimal::write(value, &mut self.owner, effect).result?.unwrap_or_default(); if self.owner.is_some() { self.phase = 11; } Ok(progress) },
                11 => { let value = self.output.as_ref().ok_or_else(invalid)?.epoch; let progress = DrawingTextDecimal::write(value, &mut self.epoch, effect).result?.unwrap_or_default(); if self.epoch.is_some() { self.phase = 12; } Ok(progress) },
                12 => { let progress = TextReply::admit(&mut self.reply_binding, &mut self.output, &mut self.owner, &mut self.epoch, &mut self.reply, effect).result?.unwrap_or_default(); if self.reply.is_some() { self.phase = 13; } Ok(progress) },
                13 => { if effect.remaining_work_units()? < 1 { return Ok(Default::default()); } if !effect.performed(1)? { return Err(invalid().into()); } self.wire = Some(OwnedProjectedPackWireCursor::new(self.reply.take().ok_or_else(invalid)?, 1)); self.phase = 14; Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) },
                14 => { let wire = self.wire.as_mut().ok_or_else(invalid)?; let step = match wire.advance(effect) { Ok(step) => step, Err(error) => { self.progress = error.reason.retained_progress(); return Err(error.into()); } }; let progress = step.progress; if let Some(ready) = step.ready { self.completed = Some(ready.source); self.ready_wire = Some(ready.wire); self.wire = None; self.phase = 15; } Ok(progress) },
                15 => { if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => { let progress = turn.result?.progress(); if self.retirement.is_none() { self.phase = 16; } Ok(progress) } }; } let progress = semio_framework_value::retirement::admit_owned_retirement(&mut self.completed, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress }); Ok(progress) },
                16 => Ok(Default::default()), _ => Err(invalid().into()),
            }
        })();
        if let Ok(progress) = &result { self.progress = *progress; }
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text invocation receipt") }
    }
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Wire>>(), depth: 1, ..Default::default() } }
    pub fn take(&mut self, output: &mut Option<Wire>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.ready() || output.is_some() { return Err(invalid()); }
            let demand = Self::take_demand(); if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = self.ready_wire.take(); self.phase = 17; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text wire handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; if let Some(request) = &mut self.request { request.begin_close(); } if let Some(scene) = &mut self.scene { scene.begin_close(); } if let Some(wire) = &mut self.wire { wire.begin_close(); } }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.request.is_none() && self.binding.is_none() && self.authority.is_none() && self.reply_binding.is_none() && self.scene.is_none() && self.output.is_none() && self.owner.is_none() && self.epoch.is_none() && self.reply.is_none() && self.wire.is_none() && self.completed.is_none() && self.ready_wire.is_none() && self.retirement.is_none() }
    pub fn close_demand(&self, source: &[u8], body: usize, maximum: u64) -> Result<Option<RetirementDemand>, TextInvocationFailure> {
        if let Some(request) = &self.request { return Ok(Some(request.demand(source, body)?)); }
        if let Some(scene) = &self.scene { return Ok(Some(scene.close_demand(body)?.0)); }
        if let Some(wire) = &self.wire { return Ok(Some(wire.next_demand(body)?)); }
        if let Some(retirement) = &self.retirement { return Ok(Some(semio_framework_value::factory_ticket_demands(retirement, body)?)); }
        if self.binding.is_some() { return Ok(Some(birth::<TextBinding>())); }
        if self.authority.is_some() || self.reply_binding.is_some() { return Ok(Some(birth::<SharedOriginalStorage<TextBinding>>())); }
        if self.output.is_some() { return Ok(Some(birth::<DrawingTextTransferOutput>())); }
        if self.reply.is_some() || self.completed.is_some() { return Ok(Some(birth::<TextReply>())); }
        if self.ready_wire.is_some() { return Ok(Some(birth::<Wire>())); }
        let _ = maximum; if self.owner.is_none() && self.epoch.is_none() { return Ok(Some(Default::default())); } Ok(Some(RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<DrawingTextDecimal>>(), depth: 1, ..Default::default() }))
    }
    pub fn close_step(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>, proceed: &mut dyn FnMut(NativeDecodeProgress) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, TextInvocationFailure> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.closing { return Err(invalid().into()); }
            let body = effect.grant().maximum_copy_bytes;
            if let Some(request) = &mut self.request { let progress = request.step(source, effect, proceed).result?; if request.terminal_is_empty() { self.request = None; } return Ok(progress); }
            if let Some(scene) = &mut self.scene { let progress = scene.close_step(body, effect).result?; if scene.terminal_is_empty() { self.scene = None; } return Ok(progress); }
            if let Some(wire) = &mut self.wire { let progress = wire.close_step(effect)?.progress(); if wire.terminal_is_empty() { self.wire = None; } return Ok(progress); }
            if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => Ok(turn.result?.progress()) }; }
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); } }; }
            retire!(binding); retire!(reply_binding); retire!(authority); retire!(output); retire!(reply); retire!(completed); retire!(ready_wire);
            if self.owner.is_some() || self.epoch.is_some() { let demand = self.close_demand(source, body, effect.remaining_work_units()?)?.ok_or_else(invalid)?; if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(Default::default()); } if !effect.performed(1)? { return Err(invalid().into()); } self.owner = None; self.epoch = None; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }); }
            Ok(Default::default())
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text invocation close receipt") }
    }
}
