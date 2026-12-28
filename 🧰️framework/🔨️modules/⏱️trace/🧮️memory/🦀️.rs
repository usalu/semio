//! 🧮️ The guest's linear-memory budget and the witness that weighs it.
//!
//! 🧊️ A plugin component runs in ONE fixed wasm linear memory with ONE allocator and no threads, so
//! an owner nothing ever frees is invisible in a native suite and a hard `rust_oom` → `unreachable`
//! trap in a browser tab. [`GUEST_LINEAR_MEMORY_MAXIMUM_BYTES`] is that memory's declared `maximum`
//! and [`GUEST_LINEAR_MEMORY_INSTALL_PEAK_PERCENT`] the share of it a boot + contributions-install +
//! first-mesh sequence may peak at, both pinned to `🧮️memory/🧬️schema/🔣️.json`.
//!
//! 🩺️ [`HeapWitness`] is the measuring instrument: a `GlobalAlloc` wrapper a TEST binary installs to
//! read retained and peak bytes for the whole process. Production guests never install it — on wasm
//! the same reading is free through [`guest_linear_memory_bytes`], which is one `memory.size`.

use std::sync::atomic::{AtomicIsize, Ordering};

//#region 📏️Budget
/// 📏️ Largest linear memory a plugin guest may grow to — `maximumBytes`. Linked in as
/// `wasm-ld --max-memory` by `.cargo/config.toml`'s `[target.wasm32-wasip2]` rustflags and read back
/// off the staged component's memory section by the law in `🧪️tests/🔬️memory`.
pub const GUEST_LINEAR_MEMORY_MAXIMUM_BYTES: usize = 1_073_741_824;

/// 🥞️ Shadow stack reserved inside that memory — `stackBytes`, linked in as `wasm-ld -zstack-size`
/// by `.cargo/config.toml`'s `[target.wasm32-wasip2]` rustflags.
pub const GUEST_LINEAR_MEMORY_STACK_BYTES: usize = 8_388_608;

/// 🍕️ Share of [`GUEST_LINEAR_MEMORY_MAXIMUM_BYTES`], in percent, the boot + contributions-install +
/// first-mesh sequence's retained-heap peak must stay under — `installPeakPercent`. Headroom for the
/// evaluation, tessellation and render work that runs AFTER the sequence a law can bound.
pub const GUEST_LINEAR_MEMORY_INSTALL_PEAK_PERCENT: usize = 60;

/// 🛑️ Share of [`GUEST_LINEAR_MEMORY_MAXIMUM_BYTES`], in percent, past which a guest refuses to start or continue unbounded work with a typed fault instead of allocating into a `rust_oom` abort — `refusalPercent`. Above [`GUEST_LINEAR_MEMORY_INSTALL_PEAK_PERCENT`] on purpose: that one is a diagnostic ceiling, this one is the last point where a refusal can still allocate its own fault.
pub const GUEST_LINEAR_MEMORY_REFUSAL_PERCENT: usize = 85;

thread_local! {
    static GRANTED_BYTES: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// 🎚️ Records the linear memory the host granted this guest (the `memoryBytes` quota of `instance-open`); the host has set the module's memory maximum to the same value. A guest that is told nothing runs at [`GUEST_LINEAR_MEMORY_MAXIMUM_BYTES`], the linked maximum. @see 🎚️grant/🧬️schema/🔣️.json
pub fn grant_guest_linear_memory(bytes: Option<u64>) {
    if let Some(bytes) = bytes {
        GRANTED_BYTES.set(Some(usize::try_from(bytes).unwrap_or(usize::MAX)));
    }
}

/// 🎫️ The linear memory this guest may grow to.
pub fn guest_linear_memory_grant_bytes() -> usize {
    GRANTED_BYTES.get().unwrap_or(GUEST_LINEAR_MEMORY_MAXIMUM_BYTES)
}

/// 🎫️ The grant the host actually told this guest; `None` until it did, and then a limit that protects a small device applies.
pub fn guest_linear_memory_known_grant_bytes() -> Option<usize> {
    GRANTED_BYTES.get()
}

fn share_of_grant(percent: usize) -> usize {
    (guest_linear_memory_grant_bytes() as u64 * percent as u64 / 100) as usize
}

/// 💰️ [`GUEST_LINEAR_MEMORY_INSTALL_PEAK_PERCENT`] of the grant, in bytes — the number a law
/// compares a measured peak against, so no call site re-derives the percentage.
pub fn guest_linear_memory_install_peak_ceiling_bytes() -> usize {
    share_of_grant(GUEST_LINEAR_MEMORY_INSTALL_PEAK_PERCENT)
}

/// 🛑️ [`GUEST_LINEAR_MEMORY_REFUSAL_PERCENT`] of the grant, in bytes.
pub fn guest_linear_memory_refusal_ceiling_bytes() -> usize {
    share_of_grant(GUEST_LINEAR_MEMORY_REFUSAL_PERCENT)
}

/// 🧱️ Largest CONTIGUOUS block a routine, per-command or per-turn guest path may request —
/// `contiguousRequestCeilingBytes`, one wasm page.
///
/// 🧊️ The guest runs on one linear memory that grows and never shrinks, served by `dlmalloc` with a
/// 64 KiB `granularity` (its `memory.grow` unit; `dlmalloc-rs` `Dlmalloc::granularity: 64 * 1024`).
/// A request at or under one granularity unit is served from a small bin, a split of `dv`/`top`, or
/// one page of growth. A larger request needs either a pre-existing large free chunk or a multi-page
/// grow, so it is the FIRST request a fragmented or nearly-full guest refuses — which is exactly how
/// build #29 of ticket 26/09/02 died: the command-ingress prologue asked for 262 272 B per command
/// at 4 Hz and answered `plugin.command-page-allocation` thirty-two times before the guest trapped.
/// A path that runs once per command or once per turn must therefore stay at or under this.
pub const GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES: usize = 65_536;

/// ☁️ Largest ASSEMBLED answer the host may deliver into a guest for ONE outstanding request —
/// `hostAnswerCeilingBytes`.
///
/// 🧨️ [`GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`] bounds what a SINGLE lowering asks the guest
/// allocator for; this bounds what the pages add up to. Both are needed, and for different reasons:
/// a lowering the allocator refuses is not a fault the actor can report — `cabi_realloc` answers a
/// null with `handle_alloc_error` → `abort_internal` → `unreachable`, an unrecoverable actor trap
/// raised BEFORE one instruction of guest code runs (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, boot
/// #12: every extension result trapped `procedural#1` in an endless restore loop). Past THIS
/// ceiling the guest still owns the decision and answers the request with a typed fault.
pub const GUEST_HOST_ANSWER_CEILING_BYTES: usize = 8_388_608;

/// 🗃️ Largest ASSEMBLED command that carries a whole document archive into a guest: whatever may be saved can be
/// loaded, so it is the archive's ceiling plus its command header.
pub const DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES: usize = 128 * 1_024 * 1_024 + 65_536;

/// 📄️ How many [`GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`] pages an answer of `bytes` occupies — the
/// count a host-side pager and a guest-side law both derive from the one budget.
pub const fn guest_host_answer_pages(bytes: usize) -> usize {
    bytes.div_ceil(GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES)
}
//#endregion 📏️Budget

//#region 🧮️HeapWitness
/// ⚙️ Bytes this process has allocated and not yet freed. Signed: a `realloc` shrink and a free of
/// memory allocated before the witness was installed both legitimately push it down, so a law reads
/// DIFFERENCES of it and never its absolute value.
static RETAINED_BYTES: AtomicIsize = AtomicIsize::new(0);

/// 🏔️ Largest [`RETAINED_BYTES`] reading since the last [`reset_heap_peak`].
static PEAK_BYTES: AtomicIsize = AtomicIsize::new(0);

/// ⚖️ A `GlobalAlloc` that forwards to [`std::alloc::System`] and weighs what it hands out.
///
/// 🧵️ Process-wide, deliberately NOT per-thread: natively a mounted worker session allocates its
/// owners on a pool thread and frees them on the caller's, so a per-thread counter reads a growing
/// leak as a NEGATIVE number on the reader's own thread and reports the exact opposite of the truth.
///
/// 🚫️ Never installed by a production target: two relaxed atomics per allocation is a measurement
/// cost, and the guest this measures reads its own footprint for free with [`guest_linear_memory_bytes`].
pub struct HeapWitness;

/// 🖊️ The same signed reading, attributed to the thread that made the allocation — the measurement
/// scope a growth law needs when it shares a test process with hundreds of unrelated laws running on
/// libtest's other threads. `Cell<isize>` has no destructor and the slot is `const`-initialised, so
/// reading it inside the allocator neither allocates nor runs lazy initialisation.
thread_local! {
    static THREAD_RETAINED_BYTES: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
    static THREAD_PEAK_BYTES: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

fn record(delta: isize) {
    let retained = RETAINED_BYTES.fetch_add(delta, Ordering::Relaxed).saturating_add(delta);
    if delta > 0 {
        PEAK_BYTES.fetch_max(retained, Ordering::Relaxed);
    }
    let _ = THREAD_RETAINED_BYTES.try_with(|thread_retained| {
        let retained = thread_retained.get().saturating_add(delta);
        thread_retained.set(retained);
        if delta > 0 {
            let _ = THREAD_PEAK_BYTES.try_with(|peak| peak.set(peak.get().max(retained)));
        }
    });
}

/// ➡️ Retained bytes right now — the reading a growth law differences.
pub fn retained_heap_bytes() -> isize {
    RETAINED_BYTES.load(Ordering::Relaxed)
}

/// 🧵️ Retained bytes attributed to the CALLING thread — the reading a growth law differences when it
/// must weigh its own work and nothing else.
///
/// ⚖️ Use this, not [`retained_heap_bytes`], for a law that runs under `cargo test`: libtest runs the
/// whole file in one process on many threads, so a process-wide difference measures every concurrent
/// law's allocations as if they were the measured turn's (the reactor turn-retention law reads −144 B
/// alone and tens of kilobytes in a full suite for exactly that reason).
///
/// 🚫️ Do NOT use it for a path that allocates on one thread and frees on another — a mounted worker
/// session does, and a per-thread counter then reads a real leak as a negative number. That case is
/// what [`retained_heap_bytes`] is process-wide for.
pub fn retained_heap_bytes_on_this_thread() -> isize {
    THREAD_RETAINED_BYTES.try_with(std::cell::Cell::get).unwrap_or(0)
}

/// ⛰️🧵️ Peak of [`retained_heap_bytes_on_this_thread`] since the last [`reset_heap_peak_on_this_thread`]
/// — the reading a ceiling law compares when it must weigh one block its own thread asked for.
pub fn peak_heap_bytes_on_this_thread() -> isize {
    THREAD_PEAK_BYTES.try_with(std::cell::Cell::get).unwrap_or(0)
}

/// 🔄️🧵️ Arms this thread's peak at its current retained reading.
pub fn reset_heap_peak_on_this_thread() {
    let retained = retained_heap_bytes_on_this_thread();
    let _ = THREAD_PEAK_BYTES.try_with(|peak| peak.set(retained));
}

/// 🔚️ Peak retained bytes since the last [`reset_heap_peak`] — the reading a ceiling law compares.
pub fn peak_heap_bytes() -> isize {
    PEAK_BYTES.load(Ordering::Relaxed)
}

/// ⏭️ Arms the peak at the current retained reading, so the next measurement window starts empty.
pub fn reset_heap_peak() {
    PEAK_BYTES.store(RETAINED_BYTES.load(Ordering::Relaxed), Ordering::Relaxed);
}

/// 🔬️ Separate allocator events prevent net shrink from hiding retained or replaced backing.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct HeapAllocationObservation{pub requested_bytes:usize,pub released_bytes:usize,pub largest_release_bytes:usize,pub overflowed:bool}
impl HeapAllocationObservation{
    fn add(mut self,requested:usize,released:usize)->Self{match self.requested_bytes.checked_add(requested){Some(value)=>self.requested_bytes=value,None=>self.overflowed=true}match self.released_bytes.checked_add(released){Some(value)=>self.released_bytes=value,None=>self.overflowed=true}self.largest_release_bytes=self.largest_release_bytes.max(released);self}
    fn merge(self,other:Self)->Self{let mut value=self.add(other.requested_bytes,other.released_bytes);value.largest_release_bytes=self.largest_release_bytes.max(other.largest_release_bytes);value.overflowed|=other.overflowed;value}
}
thread_local!{static THREAD_ALLOCATION_EVENTS:std::cell::Cell<Option<HeapAllocationObservation>>=const{std::cell::Cell::new(None)};}
fn record_allocation_event(requested:usize,released:usize){let _=THREAD_ALLOCATION_EVENTS.try_with(|slot|{if let Some(value)=slot.get(){slot.set(Some(value.add(requested,released)));}});}
/// 👀️ Copies the current original allocator observation without allocating or resetting its scope.
pub fn heap_allocation_observation_on_this_thread()->Option<HeapAllocationObservation>{THREAD_ALLOCATION_EVENTS.with(std::cell::Cell::get)}
/// 🧪️ Captures successful system allocation events on the caller thread without allocating a recorder.
pub fn observe_heap_allocations_on_this_thread<T>(operation:impl FnOnce()->T)->(T,HeapAllocationObservation){
    struct Restore(Option<HeapAllocationObservation>);
    impl Drop for Restore{fn drop(&mut self){let _=THREAD_ALLOCATION_EVENTS.try_with(|slot|{let current=slot.replace(None).unwrap_or_default();slot.set(self.0.map(|prior|prior.merge(current)));});}}
    let restore=Restore(THREAD_ALLOCATION_EVENTS.with(|slot|slot.replace(Some(HeapAllocationObservation::default()))));let result=operation();let observation=THREAD_ALLOCATION_EVENTS.with(|slot|slot.get().expect("allocator observation scope remains installed"));drop(restore);(result,observation)
}

unsafe impl std::alloc::GlobalAlloc for HeapWitness {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let pointer = unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, layout) };
        if !pointer.is_null() {
            record_allocation_event(layout.size(),0);record(layout.size() as isize);
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        let pointer = unsafe { std::alloc::GlobalAlloc::alloc_zeroed(&std::alloc::System, layout) };
        if !pointer.is_null() {
            record_allocation_event(layout.size(),0);record(layout.size() as isize);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: std::alloc::Layout) {
        record_allocation_event(0,layout.size());record(-(layout.size() as isize));
        unsafe { std::alloc::GlobalAlloc::dealloc(&std::alloc::System, pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        let grown = unsafe { std::alloc::GlobalAlloc::realloc(&std::alloc::System, pointer, layout, new_size) };
        if !grown.is_null() {
            record_allocation_event(new_size,layout.size());record(new_size as isize - layout.size() as isize);
        }
        grown
    }
}
//#endregion 🧮️HeapWitness

//#region 🌐️GuestReading
/// 🌐️ The guest's own linear memory size in bytes — one `memory.size`, free enough to read at every
/// turn boundary. `None` off wasm, where a process has no single linear memory to weigh and the
/// measurement runs through [`HeapWitness`] instead.
#[cfg(target_arch = "wasm32")]
pub fn guest_linear_memory_bytes() -> Option<usize> {
    Some(core::arch::wasm32::memory_size(0) * 65_536)
}

/// 🖥️ Off wasm there is no single linear memory: see the wasm arm above.
#[cfg(not(target_arch = "wasm32"))]
pub fn guest_linear_memory_bytes() -> Option<usize> {
    None
}

/// 📊️ Share of the grant, in percent, a reading occupies — what a
/// diagnostics trace prints so a boot log says how close the guest is to trapping.
pub fn guest_linear_memory_percent(bytes: usize) -> usize {
    (bytes as u64 * 100 / guest_linear_memory_grant_bytes().max(1) as u64) as usize
}

/// 🛑️ Whether the guest's linear memory has grown past [`guest_linear_memory_refusal_ceiling_bytes`] — always `false` off wasm, where [`guest_linear_memory_bytes`] reads nothing.
pub fn guest_linear_memory_over_refusal_ceiling() -> bool {
    guest_linear_memory_bytes().is_some_and(|bytes| bytes >= guest_linear_memory_refusal_ceiling_bytes())
}
//#endregion 🌐️GuestReading

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️memory/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

