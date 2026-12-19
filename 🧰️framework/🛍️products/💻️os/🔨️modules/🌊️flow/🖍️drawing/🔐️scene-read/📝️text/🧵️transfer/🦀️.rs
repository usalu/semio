//! 🧵️ Paged original text copy and paid source retirement for scene transport.
use super::*;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, ReplyStash, RetainedWorkPoll};
use semio_framework_value::retained_clone::{RetainedClone, RetainedCloneCursor, retained_clone_grant_admits};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_framework_value_source_hold::SourceHold;
use std::mem::ManuallyDrop;

type StringCursor = <String as RetainedClone>::Cursor;
type Hold = SourceHold<String, ArcLease<String>>;

/// 🔢️ Inline decimal identity text avoids allocating while retaining all 64 identity bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingTextDecimal { bytes: [u8; 20], start: usize }
semio_framework_value::artifact_retire_leaf!(DrawingTextDecimal);
impl DrawingTextDecimal {
    pub fn demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }
    pub const fn work_demand() -> u64 { 21 }
    pub fn write(value: u64, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid("decimal identity output occupied")); }
            let demand = Self::demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::work_demand() { return Ok(None); }
            if !effect.performed(Self::work_demand())? { return Err(invalid("decimal identity lost Work")); }
            let mut digits = [0; 20];
            let mut position = digits.len();
            let mut rest = value;
            loop { position -= 1; digits[position] = b'0' + (rest % 10) as u8; rest /= 10; if rest == 0 { break; } }
            *output = Some(Self { bytes: digits, start: position });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("decimal identity receipt") }
    }
    pub fn as_str(&self) -> &str { std::str::from_utf8(&self.bytes[self.start..]).expect("decimal identity is ASCII") }
}

/// 📤️ Complete typed text payload; the actor attaches its own window and revision authority.
#[derive(semio_framework_value::RetireOwned)]
pub struct DrawingTextTransferOutput {
    pub content: String,
    pub view: TextSceneView,
    pub handle: [u8; 64],
    pub owner: u64,
    pub epoch: u64,
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Fields {
    hold: Option<Hold>,
    content: Option<String>,
    view: TextSceneView,
    handle: [u8; 64],
    owner: u64,
    epoch: u64,
}

/// 🧷️ Owns the exact source lease and every partial string until paid handback and close.
pub struct DrawingTextTransfer {
    fields: ManuallyDrop<Option<Fields>>,
    cursor: Option<StringCursor>,
    retirement: Option<ControlledRetirement<Fields>>,
    hold_reply: ReplyStash<OriginalRetirementFailure>,
    clone_reply: ReplyStash<OriginalRetirementFailure>,
    take_reply: ReplyStash<ValueError>,
    close_reply: ReplyStash<OriginalRetirementFailure>,
    close_start: bool,
    phase: u8,
    closing: bool,
    progress: RetainedCloneProgress,
}

fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn done(step: RetainedCloneStep) -> OriginalRetirementPoll { RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(step), work: 0 }) }

impl DrawingTextTransfer {
    pub const fn admit_work_demand() -> u64 { 1 }
    pub const fn take_work_demand() -> u64 { 1 }
    pub fn admit_demand() -> RetirementDemand { fixed(size_of::<Option<DrawingTextSource>>() + size_of::<Option<Self>>()) }
    pub fn admit(source: &mut Option<DrawingTextSource>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_boundary();
        let result = (|| {
            if source.is_none() || output.is_some() { return Err(invalid("text transfer admission places changed")); }
            let d = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(invalid("text transfer admission lost Work")); }
            let DrawingTextSource { content, view, handle, owner, epoch } = source.take().unwrap();
            *output = Some(Self { fields: ManuallyDrop::new(Some(Fields { hold: Some(Hold::new(content)), content: None, view, handle, owner, epoch })), cursor: None, retirement: None, hold_reply: Default::default(), clone_reply: Default::default(), take_reply: Default::default(), close_reply: Default::default(), close_start: false, phase: 0, closing: false, progress: Default::default() });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text transfer admission receipt") }
    }
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    pub fn output_ready(&self) -> bool { self.phase == 5 && !self.closing }
    fn hold(&self) -> Result<&Hold, ValueError> { self.fields.as_ref().and_then(|fields| fields.hold.as_ref()).ok_or_else(|| invalid("text transfer source is absent")) }
    pub fn next_demand(&self, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Ok((self.next_close_demand(body)?, self.next_close_work_demand(body)?)); }
        match self.phase {
            0 => Ok((self.hold()?.quote(body)?, self.hold()?.work_quote(body)?)),
            1 => Ok((fixed(size_of::<Option<StringCursor>>()), 1)),
            2 => { let cursor = self.cursor.as_ref().ok_or_else(|| invalid("text cursor is absent"))?; let source = self.hold()?.original()?; Ok((cursor.advance_demands(source, body, maximum)?, cursor.advance_work_demand(source, body, maximum)?)) },
            3 => { let cursor = self.cursor.as_ref().ok_or_else(|| invalid("text cursor is absent"))?; Ok((cursor.take_demand()?, cursor.take_work_demand()?)) },
            4 => { let cursor = self.cursor.as_ref().ok_or_else(|| invalid("text cursor is absent"))?; Ok((if cursor.close_started() { cursor.close_demands(body)? } else { cursor.begin_close_demand()? }, if cursor.close_started() { cursor.close_work_demand(body)? } else { cursor.begin_close_work_demand()? })) },
            5 => Ok((fixed(size_of::<Option<DrawingTextTransferOutput>>()), 1)),
            _ => Err(invalid("text transfer output was already handed back")),
        }
    }
    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, OriginalRetirementFailure> {
        if self.closing { return Err(invalid("text transfer is closing").into()); }
        self.progress = Default::default();
        let maximum = effect.remaining_work_units()?;
        let (d, work) = self.next_demand(body, maximum)?;
        if !retained_clone_grant_admits(effect.grant(), d) || maximum < work { return Ok(false); }
        match self.phase {
            0 => {
                let hold = self.fields.as_mut().unwrap().hold.as_mut().unwrap();
                if let Some(result) = self.hold_reply.run(|reply, recover| hold.step_into(body, effect, reply, recover).map(drop))? { self.progress = result?.progress(); }
                if self.hold()?.ready() { self.phase = 1; }
            }
            1 => {
                if !effect.performed(1)? { return Ok(false); }
                self.cursor = Some(String::retained_clone_cursor());
                self.progress = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() };
                self.phase = 2;
            }
            2 => {
                let Self { fields, cursor, clone_reply, .. } = &mut *self;
                let source = fields.as_ref().unwrap().hold.as_ref().unwrap().original()?;
                let cursor = cursor.as_mut().unwrap();
                if let Some(result) = clone_reply.run(|reply, recover| if recover { cursor.recover_advance_into(source, body, maximum, effect, reply) } else { cursor.advance_into(source, body, maximum, effect, reply) }.map(drop))? { self.progress = result?.progress(); }
                if self.cursor.as_ref().unwrap().output_ready() { self.phase = 3; }
            }
            3 => {
                let mut output = None;
                let cursor = self.cursor.as_mut().unwrap();
                if let Some(result) = self.take_reply.run(|reply, _| cursor.take(&mut output, effect, reply).map(drop))? {
                    self.progress = result?.progress();
                    if let Some(content) = output { self.fields.as_mut().unwrap().content = Some(content); self.phase = 4; }
                }
            }
            4 => { if self.close_cursor(body, effect)?.is_some() && self.cursor.as_ref().unwrap().terminal_is_empty() { self.cursor = None; self.phase = 5; } }
            5 => return Ok(true),
            _ => return Err(invalid("text transfer output was already handed back").into()),
        }
        Ok(self.output_ready())
    }
    fn close_cursor(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<()>, OriginalRetirementFailure> {
        let cursor = self.cursor.as_mut().ok_or_else(|| invalid("text cursor is absent"))?;
        if !self.close_reply.pending() { self.close_start = !cursor.close_started(); }
        let answer = self.close_reply.run(|reply, recover| match (self.close_start, recover) {
            (true, false) => cursor.begin_close_into(effect, reply),
            (true, true) => cursor.recover_begin_close_into(effect, reply),
            (false, false) => cursor.close_into(body, effect, reply),
            (false, true) => cursor.recover_close_into(body, effect, reply),
        }.map(drop))?;
        if let Some(result) = answer { self.progress = result?.progress(); Ok(Some(())) } else { Ok(None) }
    }
    pub fn take(&mut self, output: &mut Option<DrawingTextTransferOutput>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.output_ready() || output.is_some() { return Err(invalid("text transfer output is not ready")); }
            let d = fixed(size_of::<Option<DrawingTextTransferOutput>>());
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("text transfer output lost Work")); }
            let fields = self.fields.as_mut().unwrap();
            *output = Some(DrawingTextTransferOutput { content: fields.content.take().ok_or_else(|| invalid("text transfer output is absent"))?, view: fields.view, handle: fields.handle, owner: fields.owner, epoch: fields.epoch });
            self.phase = 6;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text transfer handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn next_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(cursor) = &self.cursor { return if cursor.close_started() { cursor.close_demands(body) } else { cursor.begin_close_demand() }; }
        if let Some(owner) = &self.retirement { return owner.selected_demand(body); }
        if self.fields.is_none() { return Ok(Default::default()); }
        Ok(fixed(size_of::<ControlledRetirement<Fields>>()))
    }
    pub fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(cursor) = &self.cursor { return if cursor.close_started() { cursor.close_work_demand(body) } else { cursor.begin_close_work_demand() }; }
        if let Some(owner) = &self.retirement { return owner.next_computational_work(body); }
        Ok(u64::from(self.fields.is_some()))
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("text transfer close was not begun").into()), work: 0 }); }
        if self.terminal_is_empty() { return done(RetainedCloneStep::Complete(Default::default())); }
        if self.cursor.is_some() {
            let before = effect.performed_boundary();
            let result = self.close_cursor(body, effect);
            let work = effect.performed_since(before).expect("text cursor close receipt");
            return match result {
                Ok(None) => RetainedWorkPoll::Pending { work },
                Ok(Some(())) => { if self.cursor.as_ref().unwrap().terminal_is_empty() { self.cursor = None; } RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(self.progress)), work }) },
                Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error), work }),
            };
        }
        if let Some(owner) = self.retirement.as_mut() { let poll = owner.step(body, effect); if owner.terminal_is_empty() { self.retirement = None; } return poll; }
        let before = effect.performed_boundary();
        let result = (|| {
            let demand = self.next_close_demand(body)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(invalid("text retirement admission lost Work").into()); }
            self.retirement = Some(ControlledRetirement::new(self.fields.take().unwrap()).unwrap_or_else(|_| unreachable!("text fields declare controlled retirement")));
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text retirement admission receipt") })
    }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.cursor.is_none() && self.fields.is_none() && self.retirement.is_none() }
}
impl Drop for DrawingTextTransfer {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "text transfer requires paid close");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.fields) } }
    }
}
