//! 🧯️ Source-funded bounded fault custody for cold-pair replies.
use semio_framework_diagnostic::{Fault, FaultWireCursor};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::{MaybeUninit, size_of};

const COLD_FAULT_LIMIT: usize = 4096;
type FaultSlot = Option<Fault>;
type FaultBuffer = [MaybeUninit<u8>; COLD_FAULT_LIMIT];

/// 🧳️ Holds stable source and target allocations across original turns.
pub struct ColdFaultCarrier {
    source: Option<OriginalSourceBinding>,
    operation: Option<u64>,
    fault: Option<Box<FaultSlot>>,
    inbound: Option<Fault>,
    buffer: Option<Box<FaultBuffer>>,
    cursor: FaultWireCursor,
    written: Option<usize>,
    literal: Option<&'static [u8]>,
    literal_offset: usize,
    retirement: Option<ControlledRetirement<Fault>>,
}
impl ColdFaultCarrier {
    pub fn new() -> Self { Self { source: None, operation: None, fault: None, inbound: None, buffer: None, cursor: FaultWireCursor::new(), written: None, literal: None, literal_offset: 0, retirement: None } }
    fn invalid() -> ValueError { ValueError::invariant("cold fault carrier requires its exact original Source and phase") }
    fn check(&self, operation: u64, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?;
        if operation==0 || self.operation.is_some_and(|held| held!=operation) || self.source.is_some_and(|source| !source.matches(cx)) { return Err(Self::invalid().into()); }
        Ok(())
    }
    /// 🪪️ Validates the retained original Source and exact archive operation.
    pub fn validate(&self, operation: u64, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.check(operation, cx)?;
        if self.source.is_none() || self.operation != Some(operation) { return Err(Self::invalid().into()); }
        Ok(())
    }
    /// 📦️ Preallocates one stable slot or one bounded output buffer per original effect.
    pub fn prepare(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(operation, cx)?;
        if self.fault.is_some() && self.buffer.is_some() { return Ok(true); }
        if self.source.is_none() {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<OriginalSourceBinding>>() + size_of::<Option<u64>>(), ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); self.source = Some(OriginalSourceBinding::borrow(cx)); self.operation = Some(operation); return Ok(false);
        }
        let grant = cx.retained_grant();
        let Some((answer, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
            let grant = effect.grant();
            let capacity = if self.fault.is_none() { size_of::<FaultSlot>() } else { size_of::<FaultBuffer>() };
            let copied = if self.fault.is_none() { size_of::<Option<Box<FaultSlot>>>() } else { size_of::<Option<Box<FaultBuffer>>>() };
            if effect.actual().is_some() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || grant.maximum_capacity_bytes < capacity || !effect.performed(1)? { return Ok(None); }
            *effect.actual() = Some(0);
            if self.fault.is_none() { self.fault = Some(Box::try_new(None).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "cold fault slot allocation failed"))?); }
            else { self.buffer = Some(Box::try_new([MaybeUninit::uninit(); COLD_FAULT_LIMIT]).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "cold fault output allocation failed"))?); }
            *effect.actual() = Some(capacity);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, ..Default::default() }))
        })? else { return Ok(false); };
        cx.consume_work(work); if let Some(progress) = answer? { cx.consume_retained(progress)?; }
        Ok(self.fault.is_some() && self.buffer.is_some())
    }
    /// ✍️ Copies an exact bounded static terminal refusal under the original Source.
    pub fn write_literal(&mut self, operation: u64, literal: &'static [u8], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(operation,cx)?;
        if self.source.is_none() || self.buffer.is_none() || self.inbound.is_some() || self.fault.as_ref().is_none_or(|slot| slot.is_some()) || !self.cursor.terminal_is_empty() || literal.len()>COLD_FAULT_LIMIT { return Err(Self::invalid().into()); }
        if self.literal.is_some_and(|held| !std::ptr::eq(held,literal)) { return Err(Self::invalid().into()); }
        if self.written.is_some() { return Ok(true); }
        if self.literal.is_none() {
            let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<&'static [u8]>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.literal=Some(literal);return Ok(false);
        }
        if self.literal_offset==literal.len() {
            let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<usize>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.written=Some(literal.len());return Ok(true);
        }
        let grant=cx.retained_grant();let available=grant.maximum_copy_bytes.saturating_sub(size_of::<usize>());
        let count=(literal.len()-self.literal_offset).min(available).min(256);
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || grant.maximum_items==0 || count==0 { return Ok(false); }
        let progress=RetainedCloneProgress { copied_items:1,copied_bytes:count+size_of::<usize>(),..Default::default() };
        cx.consume_retained(progress)?;cx.consume_fuel(1);
        let start=self.literal_offset;let buffer=self.buffer.as_mut().unwrap();
        for (target,byte) in buffer[start..start+count].iter_mut().zip(&literal[start..start+count]) { target.write(*byte); }
        self.literal_offset+=count;Ok(false)
    }
    /// 🎟️ Reserves the retained fault handoff before lending the caller a bounded poll turn.
    pub fn poll_reserved<R: Copy>(&mut self, operation: u64, cx: &mut StepContext<'_>, run: impl FnOnce(&mut StepContext<'_>, &mut Option<Fault>) -> Result<R, OriginalTurnFailure>) -> Result<Option<R>, OriginalTurnFailure> {
        self.check(operation, cx)?;
        if self.source.is_none() || self.buffer.is_none() || self.literal.is_some() || self.inbound.is_some() || self.fault.as_ref().is_none_or(|slot| slot.is_some()) { return Err(Self::invalid().into()); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Fault>>() * 2, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() < 2 || !progress.fits(cx.retained_grant()) { return Ok(None); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        let budget = cx.fuel_remaining() - 1;
        let outcome = cx.with_original_work_loan(budget, u64::MAX, |loan| run(loan, &mut self.inbound));
        if self.inbound.is_some() {
            self.check(operation, cx)?;
            cx.consume_fuel(1);
            **self.fault.as_mut().unwrap() = self.inbound.take();
        }
        outcome.map(Some)
    }
    /// 📥️ Moves one already-owned fault only after both stable allocations exist.
    pub fn accept(&mut self, operation: u64, input: &mut Option<Fault>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(operation, cx)?;
        if self.source.is_none() || self.buffer.is_none() || self.literal.is_some() || self.inbound.is_some() || self.fault.as_ref().is_none_or(|slot| slot.is_some()) || input.is_none() { return Err(Self::invalid().into()); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Fault>>() * 2, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1); **self.fault.as_mut().unwrap() = input.take(); Ok(true)
    }
    /// ✍️ Advances one original field/byte step without moving source or target.
    pub fn advance(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(operation, cx)?;
        if self.written.is_some() { return Ok(true); }
        if self.cursor.is_complete() {
            let progress = RetainedCloneProgress { copied_items:1, copied_bytes:size_of::<Option<usize>>(), ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); self.written=Some(self.cursor.written()); return Ok(true);
        }
        let fault = self.fault.as_ref().and_then(|slot| slot.as_ref().as_ref()).ok_or_else(Self::invalid)?;
        let buffer = self.buffer.as_mut().ok_or_else(Self::invalid)?;
        let step = self.cursor.advance_one(fault, buffer.as_mut_slice(), cx.retained_grant());
        semio_framework_job::receive_original_retained_work(cx, step)?;
        Ok(false)
    }
    /// 📤️ Closes the cursor, then transfers the same bounded output allocation.
    pub fn take_bytes(&mut self, operation: u64, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(operation, cx)?;
        if output.is_some() || self.written.is_none() || self.buffer.is_none() { return Err(Self::invalid().into()); }
        if !self.cursor.terminal_is_empty() {
            let step = self.cursor.close_step(cx.retained_grant()); semio_framework_job::receive_original_retained_work(cx, step)?; return Ok(false);
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Box<FaultBuffer>>>() + size_of::<Option<Vec<u8>>>() + size_of::<Option<usize>>() + size_of::<Option<&'static [u8]>>() + size_of::<usize>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        let length = self.written.take().unwrap(); let buffer = self.buffer.take().unwrap(); self.literal=None; self.literal_offset=0;
        let ptr = Box::into_raw(buffer).cast::<u8>();
        *output = Some(unsafe { Vec::from_raw_parts(ptr, length, COLD_FAULT_LIMIT) }); Ok(true)
    }
    /// ♻️ Returns the typed original and its empty stable box under the same Source.
    pub fn close(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(operation, cx)?;
        if !self.cursor.terminal_is_empty() { let step = self.cursor.close_step(cx.retained_grant()); semio_framework_job::receive_original_retained_work(cx, step)?; return Ok(false); }
        if self.inbound.is_some() {
            if cx.fuel_remaining()==0 { return Ok(false); }
            if self.fault.as_ref().is_none_or(|slot| slot.is_some()) { return Err(Self::invalid().into()); }
            cx.consume_fuel(1); **self.fault.as_mut().unwrap()=self.inbound.take(); return Ok(false);
        }
        if self.buffer.is_some() {
            let grant = cx.retained_grant(); let Some((answer, work)) = cx.with_original_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                let grant = effect.grant(); let copied = size_of::<Option<Box<FaultBuffer>>>() + size_of::<Option<usize>>() + size_of::<Option<&'static [u8]>>() + size_of::<usize>();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || grant.maximum_release_bytes < COLD_FAULT_LIMIT || !effect.performed(1)? { return Ok(None); }
                self.buffer.take(); self.written = None; self.literal=None; self.literal_offset=0;
                Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, released_bytes: COLD_FAULT_LIMIT, ..Default::default() }))
            })? else { return Ok(false); }; cx.consume_work(work); if let Some(progress)=answer? { cx.consume_retained(progress)?; } return Ok(false);
        }
        if self.retirement.is_none() && self.fault.as_ref().is_some_and(|slot| slot.is_some()) {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Fault>>() + size_of::<Option<ControlledRetirement<Fault>>>(), ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); let fault = self.fault.as_mut().unwrap().take().unwrap(); self.retirement = Some(ControlledRetirement::retain(fault)); return Ok(false);
        }
        if let Some(retirement) = self.retirement.as_mut() {
            if !retirement.terminal_is_empty() {
                let grant = cx.retained_grant(); let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| retirement.step(grant.maximum_copy_bytes, effect))? else { return Ok(false); };
                cx.consume_work(work); if let semio_framework_value::RetainedWorkPoll::Complete(result) = turn { cx.consume_retained(result.result?.progress())?; } return Ok(false);
            }
            let progress = RetainedCloneProgress { copied_items:1, copied_bytes:size_of::<Option<ControlledRetirement<Fault>>>(), ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); self.retirement = None; return Ok(false);
        }
        if self.fault.is_some() {
            let grant = cx.retained_grant(); let Some((answer, work)) = cx.with_original_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                let grant = effect.grant(); let copied = size_of::<Option<Box<FaultSlot>>>(); let release = size_of::<FaultSlot>();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || grant.maximum_release_bytes < release || !effect.performed(1)? { return Ok(None); }
                self.fault.take(); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, released_bytes: release, ..Default::default() }))
            })? else { return Ok(false); }; cx.consume_work(work); if let Some(progress)=answer? { cx.consume_retained(progress)?; } return Ok(false);
        }
        if self.source.is_some() {
            let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<u64>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.source=None;self.operation=None;
        }
        Ok(true)
    }
}
impl Drop for ColdFaultCarrier { fn drop(&mut self) { assert!(std::thread::panicking() || self.source.is_none() && self.operation.is_none() && self.fault.is_none() && self.inbound.is_none() && self.buffer.is_none() && self.literal.is_none() && self.literal_offset==0 && self.cursor.terminal_is_empty() && self.retirement.is_none(), "cold fault carrier requires funded closure"); } }
