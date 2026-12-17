//! 🪢️ The Rust twin of the generated browser host shim (`🟦️.ts`): the `pure` imports a native test host gives a plugin
//! compiled natively, with the browser's clock binding, turn checkout, admission codes, semantic-fault capture and
//! `report-fault`. The vectors in `🧪️tests/🔣️.json` hold both implementations to the same answers.
//!
//! @see ./🟦️.ts
//! @see ../../../🧬️schema/🎛️pure/🦀️.rs — the seam it is installed into

use semio_plugin_abi::pure::{NativePureHost, OperationReturnAllocation};
use std::cell::{Cell, RefCell};

/// 🚦️ The admission codes the browser shim answers (`originalCheck` and the grant checks).
pub mod code {
    pub const ADMITTED: u32 = 0;
    pub const CANCELLED: u32 = 1;
    pub const OVER_GRANT: u32 = 2;
    pub const DEADLINE: u32 = 3;
    pub const FOREIGN_MAXIMUM: u32 = 4;
    pub const NO_CHECKOUT: u32 = 6;
}

/// 🎟️ The turn a bridge checks out before a poll: its deadline, cancellation and grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckedOutTurn {
    pub deadline_us: u64,
    pub cancelled: bool,
    pub maximum_capacity_bytes: u64,
    pub maximum_items: u64,
}

/// 🪢️ One activation's native host: the twin of `createActorHost(actorId, activationGeneration)`.
pub struct NativeBrowserHost {
    clock: RefCell<Box<dyn FnMut() -> Option<u64>>>,
    now_ms: RefCell<Box<dyn FnMut() -> i64>>,
    turn: Cell<Option<CheckedOutTurn>>,
    actor_fault: RefCell<Option<String>>,
    guest_fault: RefCell<Option<Vec<u8>>>,
}

impl NativeBrowserHost {
    /// 🌱️ A host whose original operation clock is `clock` (the bridge's `__bindOriginalClock`) and whose wall clock is `now_ms`.
    pub fn new(clock: impl FnMut() -> Option<u64> + 'static, now_ms: impl FnMut() -> i64 + 'static) -> Self {
        Self { clock: RefCell::new(Box::new(clock)), now_ms: RefCell::new(Box::new(now_ms)), turn: Cell::new(None), actor_fault: RefCell::new(None), guest_fault: RefCell::new(None) }
    }

    /// 🎟️ `__checkoutOriginal`: exactly one turn at a time.
    pub fn checkout(&self, turn: CheckedOutTurn) -> Result<(), &'static str> {
        if self.turn.get().is_some() {
            return Err("original-turn.checkout-refused");
        }
        self.turn.set(Some(turn));
        Ok(())
    }

    /// ↩️ `__returnOriginal`: only the checked-out turn returns.
    pub fn return_turn(&self) -> Result<(), &'static str> {
        self.turn.take().map(|_| ()).ok_or("original-turn.foreign-return")
    }

    /// 🔎️ `__takeActorFault`: the last `original-turn.semantic` detail, once.
    pub fn take_actor_fault(&self) -> Option<String> {
        self.actor_fault.borrow_mut().take()
    }

    /// 🩹️ `__guestFault`: the fault the guest reported, which ends every later call of this activation.
    pub fn guest_fault(&self) -> Option<semio_framework::Fault> {
        self.guest_fault.borrow().as_deref().map(semio_framework_diagnostic::decode_fault_bytes)
    }

    fn clock_us(&self) -> Option<u64> {
        (self.clock.borrow_mut())()
    }

    fn check(&self) -> Result<CheckedOutTurn, u32> {
        let turn = self.turn.get().ok_or(code::NO_CHECKOUT)?;
        if turn.cancelled {
            return Err(code::CANCELLED);
        }
        if self.clock_us().is_some_and(|now| now >= turn.deadline_us) {
            return Err(code::DEADLINE);
        }
        Ok(turn)
    }

    fn admit(&self, over: impl FnOnce(CheckedOutTurn) -> bool) -> u32 {
        match self.check() {
            Err(refused) => refused,
            Ok(turn) if over(turn) => code::OVER_GRANT,
            Ok(_) => code::ADMITTED,
        }
    }
}

impl NativePureHost for NativeBrowserHost {
    fn log(&self, level: &str, message: &str) {
        if level == "error" {
            if let Some(detail) = message.strip_prefix("original-turn.semantic ") {
                *self.actor_fault.borrow_mut() = Some(detail.to_owned());
            }
        }
        eprintln!("[actor] {message}");
    }

    fn now_ms(&self) -> i64 {
        (self.now_ms.borrow_mut())()
    }

    fn operation_clock_us(&self, _clock_binding: u64) -> Option<u64> {
        self.clock_us()
    }

    fn actor_execution_clock_us(&self, _clock_binding: u64) -> Option<u64> {
        None
    }

    fn trace_span(&self, _name: &str) {}

    fn original_query_actor(&self, _index: u32) -> i32 { -1 }
    fn operation_begin(&self) -> Result<u64, u32> {
        self.check().map(|turn| turn.maximum_capacity_bytes)
    }

    fn operation_progress(&self, _completed: u64, _total: u64, owned: u64) -> u32 {
        self.admit(|turn| owned > turn.maximum_capacity_bytes)
    }

    fn operation_allocation(&self, _bytes: u64, owned: u64, next: u64, maximum: u64) -> u32 {
        match self.check() {
            Err(refused) => refused,
            Ok(turn) if maximum != turn.maximum_capacity_bytes => code::FOREIGN_MAXIMUM,
            Ok(turn) if owned > turn.maximum_capacity_bytes || next > turn.maximum_capacity_bytes - owned => code::OVER_GRANT,
            Ok(_) => code::ADMITTED,
        }
    }

    fn operation_reserve_return(&self, kind: OperationReturnAllocation, count: u64) -> u32 {
        self.admit(|turn| count > if matches!(kind, OperationReturnAllocation::Bytes | OperationReturnAllocation::StringBytes) { turn.maximum_capacity_bytes } else { turn.maximum_items })
    }

    fn operation_finish(&self, owned: u64) -> u32 {
        self.admit(|turn| owned > turn.maximum_capacity_bytes)
    }

    fn report_fault(&self, fault: &[u8]) {
        *self.guest_fault.borrow_mut() = Some(fault.to_vec());
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
