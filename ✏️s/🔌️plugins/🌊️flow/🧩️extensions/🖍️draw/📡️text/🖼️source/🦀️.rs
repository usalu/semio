//! 🖼️ Retained source-owner continuation from the original Draw store into a text payload.
use super::*;
use flow_extension_sdk::{DrawingReadState, DrawingTextRead, DrawingTextSource, DrawingTextTransfer};
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementFailure, RetainedWorkPoll};

fn birth<T: semio_framework_value::retirement::RetireOwned>() -> RetirementDemand { RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() } }
/// 🪢️ Holds the exact source read, string cursor, and all partial owners until paid close.
pub struct TextSceneSourceRead {
    key: Option<[u8; 64]>, reader: Option<DrawingTextRead>, source: Option<DrawingTextSource>,
    transfer: Option<DrawingTextTransfer>, output: Option<DrawingTextTransferOutput>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>, progress: RetainedCloneProgress, phase: u8, closing: bool,
}
impl TextSceneSourceRead {
    pub fn admit_demand() -> RetirementDemand { let mut d = TextBinding::key_demand(); d.copy_bytes += std::mem::size_of::<Option<Self>>(); d }
    pub const fn admit_work_demand() -> u64 { TextBinding::key_work_demand() + 1 }
    pub fn admit(binding: &TextBinding, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid()); }
            let d = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < Self::admit_work_demand() { return Ok(None); }
            let mut key = None; let Some(mut progress) = binding.key_into(&mut key, effect).result? else { return Ok(None); };
            if !effect.performed(1)? { return Err(invalid()); }
            *output = Some(Self { key, reader: None, source: None, transfer: None, output: None, retirement: None, progress: Default::default(), phase: 0, closing: false });
            progress.copied_bytes += std::mem::size_of::<Option<Self>>(); Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text source admission receipt") }
    }
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    pub fn ready(&self) -> bool { !self.closing && self.phase == 7 && self.output.is_some() }
    pub fn demand(&self, body: usize, maximum: u64) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.closing { return self.close_demand(body).map(Some); }
        Ok(match self.phase {
            0 => Some((DrawingTextRead::admit_demand(), DrawingTextRead::admit_work_demand())),
            1 => return flow_extension_sdk::drawing_text_quote(self.reader.as_ref().ok_or_else(invalid)?, body),
            2 => Some((DrawingTextRead::take_demand(), DrawingTextRead::take_work_demand())),
            3 => Some((DrawingTextTransfer::admit_demand(), DrawingTextTransfer::admit_work_demand())),
            4 => Some(self.transfer.as_ref().ok_or_else(invalid)?.next_demand(body, maximum)?),
            5 => Some(self.transfer.as_ref().ok_or_else(invalid)?.next_demand(body, maximum)?),
            6 => { let transfer = self.transfer.as_ref().ok_or_else(invalid)?; Some((transfer.next_close_demand(body)?, transfer.next_close_work_demand(body)?)) },
            7 => Some((Self::take_demand(), 1)),
            _ => return Err(invalid()),
        })
    }
    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalRetirementFailure> {
        let before = effect.performed_boundary();
        self.progress = Default::default();
        let result: Result<RetainedCloneProgress, OriginalRetirementFailure> = (|| {
            if self.closing { return Err(invalid().into()); }
            let Some((demand, work)) = self.demand(body, effect.remaining_work_units()?)? else { return Ok(Default::default()); };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(Default::default()); }
            match self.phase {
                0 => { let turn = DrawingTextRead::admit(self.key.as_ref().ok_or_else(invalid)?, &mut self.reader, effect); let step = turn.result?; if self.reader.is_some() { self.phase = 1; } Ok(step.progress()) },
                1 => { let Some(turn) = flow_extension_sdk::drawing_text_step(self.reader.as_mut().ok_or_else(invalid)?, effect)? else { return Ok(Default::default()); }; let step = turn.result?; match step.state { DrawingReadState::Ready => self.phase = 2, DrawingReadState::Absent | DrawingReadState::Unsupported => return Err(invalid().into()), DrawingReadState::Progress => {} } Ok(step.progress) },
                2 => { let Some(turn) = flow_extension_sdk::drawing_text_take(self.reader.as_mut().ok_or_else(invalid)?, &mut self.source, effect)? else { return Ok(Default::default()); }; let progress = turn.result?.unwrap_or_default(); if self.source.is_some() { self.phase = 3; } Ok(progress) },
                3 => { let progress = DrawingTextTransfer::admit(&mut self.source, &mut self.transfer, effect).result?.progress(); if self.transfer.is_some() { self.phase = 4; } Ok(progress) },
                4 => { let transfer = self.transfer.as_mut().ok_or_else(invalid)?; let ready = transfer.step(body, effect)?; let progress = transfer.progress(); if ready { self.phase = 5; } Ok(progress) },
                5 => { let transfer = self.transfer.as_mut().ok_or_else(invalid)?; let progress = transfer.take(&mut self.output, effect).result?.unwrap_or_default(); if self.output.is_some() { transfer.begin_close(); self.phase = 6; } Ok(progress) },
                6 => { let transfer = self.transfer.as_mut().ok_or_else(invalid)?; match transfer.close_step(body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => { let progress = turn.result?.progress(); if transfer.terminal_is_empty() { self.transfer = None; self.phase = 7; } Ok(progress) } } },
                7 => Ok(Default::default()), _ => Err(invalid().into()),
            }
        })();
        self.progress = match &result { Ok(progress) => *progress, Err(error) => error.retained_progress() };
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text source step receipt") }
    }
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<DrawingTextTransferOutput>>(), depth: 1, ..Default::default() } }
    pub fn take(&mut self, output: &mut Option<DrawingTextTransferOutput>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.ready() || output.is_some() { return Err(invalid()); }
            let demand = Self::take_demand(); if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = self.output.take(); self.phase = 8; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text source handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; if let Some(transfer) = &mut self.transfer { transfer.begin_close(); } }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.key.is_none() && self.reader.is_none() && self.source.is_none() && self.transfer.is_none() && self.output.is_none() && self.retirement.is_none() }
    pub fn close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(transfer) = &self.transfer { return Ok((transfer.next_close_demand(body)?, transfer.next_close_work_demand(body)?)); }
        if let Some(retirement) = &self.retirement { return Ok((semio_framework_value::factory_ticket_demands(retirement, body)?, retirement.next_computational_work(body)?.max(1))); }
        if self.output.is_some() { return Ok((birth::<DrawingTextTransferOutput>(), 1)); }
        if self.source.is_some() { return Ok((birth::<DrawingTextSource>(), 1)); }
        if self.reader.is_none() && self.key.is_none() { return Ok((Default::default(), 0)); }
        Ok((RetirementDemand { copy_bytes: std::mem::size_of::<Option<DrawingTextRead>>() + std::mem::size_of::<Option<[u8; 64]>>(), depth: 1, ..Default::default() }, 1))
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalRetirementFailure> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.closing { return Err(invalid().into()); }
            if let Some(transfer) = &mut self.transfer { return match transfer.close_step(body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => { let progress = turn.result?.progress(); if transfer.terminal_is_empty() { self.transfer = None; } Ok(progress) } }; }
            if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => Ok(turn.result?.progress()) }; }
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); } }; }
            retire!(output); retire!(source);
            if self.reader.is_some() || self.key.is_some() { let (d, work) = self.close_demand(body)?; if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok(Default::default()); } if !effect.performed(work)? { return Err(invalid().into()); } self.reader = None; self.key = None; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }); }
            Ok(Default::default())
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text source close receipt") }
    }
}
