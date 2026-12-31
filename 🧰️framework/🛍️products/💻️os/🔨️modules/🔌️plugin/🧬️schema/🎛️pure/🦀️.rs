//! 🎛️ The one way guest code reaches the `pure` imports: the WIT import on `wasm32-wasip2`, the installed
//! [`NativePureHost`] on every other target. A native test host installs the twin of the browser host shim, so a
//! plugin compiled natively reads the same clocks, admissions and fault channel the browser gives it.
//!
//! @see ../📜️pure.wit
//! @see ../../🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts — the browser host it mirrors

#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
pub use crate::wasip2::semio::framework::pure::OperationReturnAllocation;

/// 📦️ The native twin of the WIT `operation-return-allocation` enum, with the same cases in the same order.
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationReturnAllocation { Bytes, StringBytes, U64List, UiPatchList, PatchOpList, EffectList, PresenceUpdateList, StringPairList }

/// 🧪️ The native twin of the browser host's `pure` imports, installed per thread by a native test host.
pub trait NativePureHost {
    /// 📝️ `pure.log`.
    fn log(&self, level: &str, message: &str);
    /// ⏰️ `pure.now-ms`.
    fn now_ms(&self) -> i64;
    /// ⏱️ `pure.operation-clock-us`.
    fn operation_clock_us(&self, clock_binding: u64) -> Option<u64>;
    /// 🎛️ `pure.actor-execution-clock-us`.
    fn actor_execution_clock_us(&self, clock_binding: u64) -> Option<u64>;
    /// 🔐️ `pure.original-query-actor`.
    fn original_query_actor(&self, index: u32) -> i32;
    /// 🔒️ `pure.post-apply-edge-context`; absent outside the guarded Source.
    fn post_apply_edge_context(&self, _index: u32) -> i32 { -1 }
    /// 📏️ `pure.trace-span`.
    fn trace_span(&self, name: &str);
    /// 🧵️ `pure.offload-capacity`; a host without helpers has none.
    fn offload_capacity(&self) -> u32 { 0 }
    /// 📤️ `pure.offload-submit`.
    fn offload_submit(&self, _task: &str, _input: &[u8]) -> u64 { 0 }
    /// 📥️ `pure.offload-poll`.
    fn offload_poll(&self, _ticket: u64) -> Option<Vec<u8>> { Some(Vec::new()) }
    /// 🎟️ `pure.operation-begin`.
    fn operation_begin(&self) -> Result<u64, u32>;
    /// 📊️ `pure.operation-progress`.
    fn operation_progress(&self, completed: u64, total: u64, owned: u64) -> u32;
    /// 🛂️ `pure.operation-allocation`.
    fn operation_allocation(&self, bytes: u64, owned: u64, next: u64, maximum: u64) -> u32;
    /// 📤️ `pure.operation-reserve-return`.
    fn operation_reserve_return(&self, kind: OperationReturnAllocation, count: u64) -> u32;
    /// ⏸️ `pure.operation-finish`.
    fn operation_finish(&self, owned: u64) -> u32;
    /// 🩹️ `pure.report-fault`: the guest's last word before its call ends.
    fn report_fault(&self, fault: &[u8]);
}

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
thread_local! {
    static NATIVE_HOST: std::cell::RefCell<Option<std::rc::Rc<dyn NativePureHost>>> = const { std::cell::RefCell::new(None) };
}

/// 🔌️ Restores the previously installed native host when dropped.
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
pub struct NativePureHostGuard(Option<std::rc::Rc<dyn NativePureHost>>);

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
impl Drop for NativePureHostGuard {
    fn drop(&mut self) {
        let previous = self.0.take();
        NATIVE_HOST.with(|slot| *slot.borrow_mut() = previous);
    }
}

/// 🔌️ Installs `host` as this thread's `pure` host until the guard drops.
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
pub fn install_native_host(host: std::rc::Rc<dyn NativePureHost>) -> NativePureHostGuard {
    NativePureHostGuard(NATIVE_HOST.with(|slot| slot.borrow_mut().replace(host)))
}

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
fn native<T>(call: impl FnOnce(&dyn NativePureHost) -> T, unbound: impl FnOnce() -> T) -> T {
    match NATIVE_HOST.with(|slot| slot.borrow().clone()) {
        Some(host) => call(host.as_ref()),
        None => unbound(),
    }
}

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
const UNBOUND_TURN: u32 = 6;

macro_rules! pure_call {
    ($wasm:expr, $native:expr, $unbound:expr) => {{
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        {
            $wasm
        }
        #[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
        {
            native($native, $unbound)
        }
    }};
}

#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
use crate::wasip2::semio::framework::pure as wit;

/// 🔐️ Reads one byte only from a Source-bound original query lease.
pub fn original_query_actor(index:u32)->i32{pure_call!(wit::original_query_actor(index),|host|host.original_query_actor(index),||-1)}

/// 🔐️ Reads one byte only from a Source-bound guarded edge context.
pub fn post_apply_edge_context(index:u32)->i32{pure_call!(wit::post_apply_edge_context(index),|host|host.post_apply_edge_context(index),||-1)}

/// 📝️ `pure.log`; an unbound native thread writes to stderr.
pub fn log(level: &str, message: &str) {
    pure_call!(wit::log(level, message), |host| host.log(level, message), || eprintln!("[actor:{level}] {message}"))
}

/// ⏰️ `pure.now-ms`; an unbound native thread reads the system clock.
pub fn now_ms() -> i64 {
    pure_call!(wit::now_ms(), |host| host.now_ms(), || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as i64))
}

/// ⏱️ `pure.operation-clock-us`; an unbound native thread has no original clock.
pub fn operation_clock_us(clock_binding: u64) -> Option<u64> {
    pure_call!(wit::operation_clock_us(clock_binding), |host| host.operation_clock_us(clock_binding), || None)
}

/// 🎛️ `pure.actor-execution-clock-us`; an unbound native thread has none.
pub fn actor_execution_clock_us(clock_binding: u64) -> Option<u64> {
    pure_call!(wit::actor_execution_clock_us(clock_binding), |host| host.actor_execution_clock_us(clock_binding), || None)
}

/// 📏️ `pure.trace-span`; an unbound native thread drops it.
pub fn trace_span(name: &str) {
    pure_call!(wit::trace_span(name), |host| host.trace_span(name), || ())
}

/// 🎟️ `pure.operation-begin`; an unbound native thread has no checked-out turn.
pub fn operation_begin() -> Result<u64, u32> {
    pure_call!(wit::operation_begin(), |host| host.operation_begin(), || Err(UNBOUND_TURN))
}

/// 📊️ `pure.operation-progress`.
pub fn operation_progress(completed: u64, total: u64, owned: u64) -> u32 {
    pure_call!(wit::operation_progress(completed, total, owned), |host| host.operation_progress(completed, total, owned), || UNBOUND_TURN)
}

/// 🛂️ `pure.operation-allocation`.
pub fn operation_allocation(bytes: u64, owned: u64, next: u64, maximum: u64) -> u32 {
    pure_call!(wit::operation_allocation(bytes, owned, next, maximum), |host| host.operation_allocation(bytes, owned, next, maximum), || UNBOUND_TURN)
}

/// 📤️ `pure.operation-reserve-return`.
pub fn operation_reserve_return(kind: OperationReturnAllocation, count: u64) -> u32 {
    pure_call!(wit::operation_reserve_return(kind, count), |host| host.operation_reserve_return(kind, count), || UNBOUND_TURN)
}

/// ⏸️ `pure.operation-finish`.
pub fn operation_finish(owned: u64) -> u32 {
    pure_call!(wit::operation_finish(owned), |host| host.operation_finish(owned), || UNBOUND_TURN)
}

/// 🩹️ `pure.report-fault`; a host ends the current call with this fault, an unbound native thread drops it.
pub fn report_fault(fault: &[u8]) {
    pure_call!(wit::report_fault(fault), |host| host.report_fault(fault), || ())
}

/// 🧵️ `pure.offload-capacity`; an unbound native thread has no helpers.
pub fn offload_capacity() -> u32 {
    pure_call!(wit::offload_capacity(), |host| host.offload_capacity(), || 0)
}

/// 📤️ `pure.offload-submit`.
pub fn offload_submit(task: &str, input: &[u8]) -> u64 {
    pure_call!(wit::offload_submit(task, input), |host| host.offload_submit(task, input), || 0)
}

/// 📥️ `pure.offload-poll`.
pub fn offload_poll(ticket: u64) -> Option<Vec<u8>> {
    pure_call!(wit::offload_poll(ticket), |host| host.offload_poll(ticket), || Some(Vec::new()))
}
