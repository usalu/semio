//! 🧳️ Original Source custody between cold fault transfer and acknowledgement.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

/// 📦️ Keeps one transferred fault until the same operation acknowledges or cancels.
pub struct ColdTerminalSlot {
    source: Option<OriginalSourceBinding>,
    operation: Option<u64>,
    bytes: Option<Vec<u8>>,
    acknowledged: bool,
    ack_observed: bool,
    retirement: Option<ControlledRetirement<Vec<u8>>>,
}
impl ColdTerminalSlot {
    pub const fn new() -> Self { Self { source: None, operation: None, bytes: None, acknowledged: false, ack_observed: false, retirement: None } }
    fn invalid() -> ValueError { ValueError::invariant("cold terminal slot requires its original Source and phase") }
    fn check(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.source.is_some_and(|source| !source.matches(cx)) { return Err(Self::invalid().into()); }
        Ok(())
    }
    /// 👁️ Reports whether the original transfer is retained.
    pub fn has_bytes(&self) -> bool { self.bytes.is_some() }
    /// 🧷️ Binds the exact original Source before an Active owner transfers bytes.
    pub fn open(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if operation==0 || self.operation.is_some_and(|held| held!=operation) { return Err(Self::invalid().into()); }
        if self.source.is_some() { return Ok(true); }
        let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<u64>>(),..Default::default() };
        if cx.should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);self.source=Some(OriginalSourceBinding::borrow(cx));self.operation=Some(operation);Ok(true)
    }
    /// 📥️ Lends the empty retained destination to the original Active transfer.
    pub fn destination<'a>(&'a mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<Option<&'a mut Option<Vec<u8>>>, OriginalTurnFailure> {
        self.check(cx)?;
        if self.operation!=Some(operation) || self.source.is_none() || self.bytes.is_some() || self.acknowledged || self.ack_observed || self.retirement.is_some() { return Err(Self::invalid().into()); }
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 { return Ok(None); }
        Ok(Some(&mut self.bytes))
    }
    /// 🪹️ Admits an empty terminal when no Active fault allocation exists.
    pub fn seed_empty(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if self.operation!=Some(operation) || self.source.is_none() || self.bytes.is_some() || self.acknowledged || self.ack_observed || self.retirement.is_some() { return Err(Self::invalid().into()); }
        let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<Vec<u8>>>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);self.bytes=Some(Vec::new());Ok(true)
    }
    /// 🔎️ Borrows unchanged custody for any failed acknowledgement attempt.
    pub fn pending<'a>(&'a self, operation: u64, cx: &mut StepContext<'_>) -> Result<Option<&'a [u8]>, OriginalTurnFailure> {
        self.check(cx)?;
        if self.operation!=Some(operation) || self.source.is_none() || self.bytes.is_none() || self.acknowledged || self.ack_observed || self.retirement.is_some() { return Err(Self::invalid().into()); }
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 { return Ok(None); }
        cx.consume_fuel(1);Ok(self.bytes.as_deref())
    }
    /// ✅️ Reserves the exact receipt before invoking the actual acknowledgement.
    pub fn try_acknowledge(&mut self, operation: u64, cx: &mut StepContext<'_>, run: impl FnOnce(&mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if self.operation!=Some(operation) || self.source.is_none() || self.bytes.is_none() || self.retirement.is_some() { return Err(Self::invalid().into()); }
        if self.acknowledged { return Ok(true); }
        if self.ack_observed {
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 { return Ok(false); }
            cx.consume_fuel(1);self.ack_observed=false;self.acknowledged=true;return Ok(true);
        }
        let progress=RetainedCloneProgress { copied_items:1,copied_bytes:2*size_of::<bool>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()<2 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);let budget=cx.fuel_remaining()-1;
        let outcome=cx.with_original_work_loan(budget,u64::MAX,|loan|{let acknowledged=run(loan)?;if acknowledged {self.ack_observed=true;}Ok(acknowledged)});
        if self.ack_observed {
            self.check(cx)?;
            cx.consume_fuel(1);self.ack_observed=false;self.acknowledged=true;
        }
        outcome
    }
    /// 📤️ Returns the same acknowledged allocation to its original recipient.
    pub fn take(&mut self, operation: u64, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if self.operation!=Some(operation) || self.source.is_none() || !self.acknowledged || self.bytes.is_none() || output.is_some() || self.retirement.is_some() { return Err(Self::invalid().into()); }
        let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<Vec<u8>>>()*2,..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);*output=self.bytes.take();Ok(true)
    }
    /// ♻️ Returns cancellation bytes and metadata through the original Source.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check(cx)?;
        if self.ack_observed {
            if cx.fuel_remaining()==0 { return Ok(false); }
            cx.consume_fuel(1);self.ack_observed=false;return Ok(false);
        }
        if self.retirement.is_none() && self.bytes.is_some() {
            let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<Vec<u8>>>()+size_of::<Option<ControlledRetirement<Vec<u8>>>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.retirement=Some(ControlledRetirement::retain(self.bytes.take().unwrap()));return Ok(false);
        }
        if let Some(retirement)=self.retirement.as_mut() {
            if !retirement.terminal_is_empty() {
                let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retirement.step(grant.maximum_copy_bytes,effect))? else{return Ok(false)};
                cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}return Ok(false);
            }
            let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<ControlledRetirement<Vec<u8>>>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.retirement=None;return Ok(false);
        }
        if self.source.is_some() {
            let progress=RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<u64>>()+size_of::<bool>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.source=None;self.operation=None;self.acknowledged=false;
        }
        Ok(true)
    }
}
impl Drop for ColdTerminalSlot { fn drop(&mut self) { assert!(std::thread::panicking() || self.source.is_none() && self.operation.is_none() && self.bytes.is_none() && !self.acknowledged && !self.ack_observed && self.retirement.is_none(), "cold terminal slot requires original Source closure"); } }
