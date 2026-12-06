//! 🔧️ The shared Wasmtime engine of the plugin host: one pooled engine per process, demand-driven epoch deadlines, the per-store resource limiter, the compiled-artifact cache, isolated compilation and the host worker pool.

use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicBool;
use std::collections::BTreeSet;
use wasmtime::component::Component;
use wasmtime::{Config, Engine, InstanceAllocationStrategy, PoolingAllocationConfig, ResourceLimiter, Store};
use crate::original_deadline::{OriginalDeadlineError, remaining_original_deadline_us};
use std::path::{Path, PathBuf};
use semio_plugin_guest_contract::{PluginHostError, TurnFault, identity_turn_fault};
use semio_framework_async::{ProcessKind, WorkerPool, WorkerPoolConfig};

#[path = "../⏱️deadline/🦀️.rs"]
pub mod original_deadline;

#[path = "🔌️wasm-port/🦀️.rs"]
pub mod wasm;

#[cfg(test)]
#[path = "🧪️tests/🔌️wasm-port/🦀️.rs"]
mod wasm_port_tests;

#[cfg(test)]
#[path = "🎞️guest-trace-replay/🦀️.rs"]
pub mod guest_trace_replay;

//#region 🔧️SharedWasmtimeEngine
/// 🚧️ Staged for packet `B1-host-native` (`📓️design-runtime.md` §2, `//#region 🦀️WasmtimeRuntime`).
/// The blocked pieces — the `GuestRuntime` trait, the `WasmtimeRuntime` impl that closes over it,
/// `ShardLoop`, `MockGuestRuntime`, and the deletion of `WasmPluginRuntime`/`ExtensionRuntime`/both
/// `ProgramSupervisorState`s/`PLUGIN_FUEL_BUDGET` — all need `RuntimeActorId` (packet `A1-actor`,
/// crate `semio-framework-actor`, not yet a workspace member) and `Effect`/`Event`/`Budget`/
/// `TurnResult`/`JobBudget`/`JobStep`/`TurnFault` (packet `A3-kernel-types`, not yet landed in
/// `🎠️kernel/🦀️.rs`). This region holds only the four pieces of §2 that do NOT depend on
/// either: the one-per-process `Engine` (pooling allocator + on-demand fallback + fuel/epoch config),
/// demand-driven epoch deadlines, a generic per-store `ResourceLimiter`, and the compiled-artifact cache.
/// Wiring plan once A1/A3 land is in `📓️terra-B1-host-native-report.md`.
/// ⚙️ Knobs for [`build_shared_engine`] — mirrors §2's pooling-allocator list verbatim. Plain fields
/// rather than a `Budget`-derived config (A3's type) so this compiles today; `WasmtimeRuntime` will
/// build one from `Budget` fields with a one-line call once A3 lands.
#[derive(Clone, Copy, Debug)]
pub struct SharedEngineConfig {
    pub total_component_instances: u32,
    pub max_memory_bytes: usize,
    pub linear_memory_keep_resident_bytes: usize,
    pub force_on_demand: bool,
    /// ⛽️ Whether guest code is compiled with fuel metering, so a finite `Budget.fuel` can cut a
    /// turn. Metering instruments every block of every guest: measured 2026-09-24 (ticket 26/09/23
    /// slice G6) the `🀄️wfc` genesis solve ran 35.9–53.9 s unmetered against 79.6–84.1 s metered,
    /// back to back in one process kind. A process whose every budget disarms fuel (`u64::MAX`) and
    /// bounds guest calls by epoch deadline alone — the semio MCP gateway — builds its engine
    /// unmetered; its compiled code lives under its own engine-config hash.
    pub fuel_metering: bool,
}

/// 🧩️ Core instances (and memories/tables) the pooling allocator must reserve per component
/// instance. A `wasm32-wasip2` component is a graph of core modules — guest module, the WASI
/// adapter, whatever `wit-bindgen` composes — so the core pools must be a multiple of the component
/// pool, never equal to it. Measured need is small; the headroom is cheap because these pools are
/// virtual-address reservations, and `build_shared_engine` already falls back to on-demand
/// allocation if the host refuses the reservation.
const CORE_INSTANCES_PER_COMPONENT: u32 = 8;

/// 💾️ Linear memories per component instance. Kept far below [`CORE_INSTANCES_PER_COMPONENT`] on
/// purpose: the memory pool is a VIRTUAL ADDRESS RESERVATION of `total_memories × max_memory_size`,
/// so multiplying it by the core-instance factor asks the OS for tens of terabytes and the pooling
/// allocator is refused outright — `build_shared_engine` then silently falls back to on-demand and
/// the whole pooling design is lost. Core-instance slots are cheap bookkeeping; memory slots are not.
const MEMORIES_PER_COMPONENT: u32 = 1;

/// 🪑️ Table slots per component instance. Each slot reserves virtual address space for its capacity.
const TABLES_PER_COMPONENT: u32 = 4;

/// 📏️ Finite native bounds for the shipped guests' indirect-call tables and their escaped function contexts.
const MAXIMUM_GUEST_TABLE_ELEMENTS: u32 = 1 << 18;
const MAXIMUM_GUEST_CORE_CONTEXT_BYTES: usize = 16 << 20;
const MAXIMUM_GUEST_COMPONENT_CONTEXT_BYTES: usize = 32 << 20;

impl Default for SharedEngineConfig {
    fn default() -> Self {
        Self { total_component_instances: 4096, max_memory_bytes: 512 * 1024 * 1024, linear_memory_keep_resident_bytes: 2 * 1024 * 1024, force_on_demand: false, fuel_metering: true }
    }
}

/// 🐎️ ONE shared `Engine` for the process (§2). `epoch_interruption` is always enabled and
/// `consume_fuel` follows [`SharedEngineConfig::fuel_metering`], so every `Store` built on it MUST
/// install [`EpochDeadlines::install`]'s callback and arm [`EpochDeadlines::arm`] (and, when metered, `set_fuel`) before each wasm call — the bug this replaces (`WasmPluginRuntime::build_engine`/`prepare_call` below)
/// sets fuel once and an epoch deadline of `u64::MAX`, so nothing is ever enforced. Falls back to
/// `OnDemand` allocation — the fallback knob §2 asks for — if the pooling allocator rejects `cfg` on
/// this host (e.g. insufficient virtual address space, or a hardened container); the returned `bool`
/// reports which strategy actually got used, for logging/metrics.
///
/// 🧬️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (B1 world-collapse): NOT optional. `world
/// actor` imports `host-async`, whose 24 `async func`s only lift/lower under the
/// component-model async ABI; and S7's categorical finding runs the other way too — with
/// this on, a plain sync `func` export becomes uncallable, which is exactly why all seven of
/// the world's exports gained `async` in the same edit. `Config::concurrency_support` (what
/// `Store::run_concurrent` and `StreamReader` need) defaults to `true` and is left alone —
/// wasmtime rejects a Config that enables component-model-async while disabling it.
///
/// 🐛️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (V1b): `total_component_instances` alone is
/// not enough — the pooling allocator meters CORE instances, memories and tables from
/// separate pools that each default to 1000, and one component instance consumes several
/// of each (guest module + wasip2 adapter + composed modules). At full scale the bench
/// died with "maximum concurrent limit of 1000 for core instances reached" while the
/// component pool still had thousands free. Sized off the component budget rather than
/// hardcoded, so raising one knob no longer silently leaves the others behind.
///
/// ♻️ The FOURTH sub-pool with its own 1000 default, found only because fixing the third
/// let the bench run far enough to hit it ("maximum concurrent GC heap limit of 1000
/// reached"). Every one of these caps is invisible until the scale exceeds it, so they
/// surface one run at a time; sized off the same component budget as the rest.
pub async fn build_shared_engine(cfg: SharedEngineConfig) -> Result<(Engine, bool), PluginHostError> {
    let build = |pooling: bool| -> wasmtime::Result<Engine> {
        let mut config = Config::new();
        config.wasm_component_model(true);
        config.wasm_component_model_async(true);
        config.consume_fuel(cfg.fuel_metering);
        config.epoch_interruption(true);
        config.parallel_compilation(false);
        if pooling {
            let mut pooling_cfg = PoolingAllocationConfig::default();
            pooling_cfg.total_component_instances(cfg.total_component_instances);
            pooling_cfg.total_core_instances(cfg.total_component_instances * CORE_INSTANCES_PER_COMPONENT);
            pooling_cfg.total_memories(cfg.total_component_instances * MEMORIES_PER_COMPONENT);
            pooling_cfg.total_tables(cfg.total_component_instances * TABLES_PER_COMPONENT);
            pooling_cfg.total_gc_heaps(cfg.total_component_instances * MEMORIES_PER_COMPONENT);
            pooling_cfg.max_memory_size(cfg.max_memory_bytes);
            pooling_cfg.table_elements(MAXIMUM_GUEST_TABLE_ELEMENTS as usize);
            pooling_cfg.max_core_instance_size(MAXIMUM_GUEST_CORE_CONTEXT_BYTES);
            pooling_cfg.max_component_instance_size(MAXIMUM_GUEST_COMPONENT_CONTEXT_BYTES);
            pooling_cfg.linear_memory_keep_resident(cfg.linear_memory_keep_resident_bytes);
            config.allocation_strategy(InstanceAllocationStrategy::Pooling(pooling_cfg));
        } else {
            config.allocation_strategy(InstanceAllocationStrategy::OnDemand);
        }
        Engine::new(&config)
    };
    if !cfg.force_on_demand {
        if let Ok(engine) = build(true) {
            return Ok((engine, true));
        }
    }
    let engine = build(false).map_err(|error| PluginHostError::Wasmtime(error.to_string()))?;
    Ok((engine, false))
}
//#region 🧵️PluginHostWorkerPool
/// 🧵️ Returns the process-wide `WorkerPool` owned by `semio-framework-async`.
/// `ProcessKind::InteractiveNative` — this crate is loaded by both interactive hosts (the
/// renderer) and headless ones (`🏃️run`, the MCP gateway, the `semio-shard` child binary), and
/// `InteractiveNative`'s only cost for a headless caller is reserving one core it was never going to
/// saturate anyway, the same tradeoff `global_worker_pool` already accepted.
///
/// 🎚️ Sizing normally reads `std::thread::available_parallelism()`, but `SEMIO_PLUGIN_HOST_WORKER_COUNT`
/// (read ONCE, at first construction) overrides it — `👶️child/🦀️.rs` sets it to `1` before this
/// pool is ever touched: an out-of-process shard's own `ShardLoop::pump` runs directly on that
/// process's main thread (never submitted to this pool), so the ONLY work this pool ever carries
/// there is the heartbeat sender (below) — sizing it to `available_parallelism()-1`
/// (potentially many cores) would spin up that many OS threads per shard CHILD PROCESS for one
/// sub-millisecond periodic job, multiplying total host thread count by however many shard processes
/// are running. No other caller (the renderer, `🏃️run`, the MCP gateway) sets this variable, so they
/// keep the full-parallelism default.
pub fn plugin_host_worker_pool() -> WorkerPool {
    let cores = std::env::var("SEMIO_PLUGIN_HOST_WORKER_COUNT").ok().and_then(|value| value.parse::<usize>().ok()).filter(|count| *count > 0).unwrap_or_else(|| std::thread::available_parallelism().map_or(1, std::num::NonZero::get));
    semio_framework_async::process_worker_pool(WorkerPoolConfig::new(ProcessKind::InteractiveNative, cores))
}
//#endregion 🧵️PluginHostWorkerPool
//#region ⏲️PeriodicPoolTimer
/// ⏲️ P1f: the shared shape behind a "tick forever" mechanism (`process_transport::StdioTransport`'s
/// heartbeat sender). Each tick is one callback on the
/// pool's timer wheel, run by the worker that fires the wheel, and registers the next deadline from
/// there — waiting owns no worker, and a tick wakes exactly one.
///
/// ⏱️ It used to `submit_at` a lane job per tick, so every tick woke the timer keeper
/// AND a second worker to run the resubmitted job: measured 2026-09-24 (ticket 26/09/23 slice G6)
/// in a solving semio MCP process, all nine pool workers each spent ~5.7 % of a core on it.
///
/// Heartbeat senders are not process singletons, so retaining their waits in the pool's timer wheel
/// prevents any number of concurrent tickers from consuming worker permits.
pub struct PeriodicPoolTimer {
    stop: Arc<AtomicBool>,
}

impl PeriodicPoolTimer {
    /// ▶️ Registers the first tick. `tick` must be quick and non-blocking — it runs inside the pool's
    /// timer firing — as the epoch/heartbeat bodies below are: a single atomic increment or a short,
    /// already-buffered write.
    /// 🚫️async: E1-adjacent — no suspension point of its own (only REGISTERS the tick). See R9.
    pub fn start(pool: &WorkerPool, interval_ms: u64, tick: impl FnMut() -> bool + Send + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        Self::schedule(pool, interval_ms, Arc::new(Mutex::new(tick)), Arc::clone(&stop));
        Self { stop }
    }

    /// 🔁️ One timer registration = one `tick()`, one next registration.
    fn schedule(pool: &WorkerPool, interval_ms: u64, tick: Arc<Mutex<dyn FnMut() -> bool + Send>>, stop: Arc<AtomicBool>) {
        let driver_pool = pool.clone();
        pool.callback_at(pool.now_ms().saturating_add(interval_ms), move || {
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            let should_continue = (tick.lock().unwrap_or_else(std::sync::PoisonError::into_inner))();
            if should_continue {
                Self::schedule(&driver_pool, interval_ms, tick, stop);
            }
        });
    }
}

impl Drop for PeriodicPoolTimer {
    /// 🛑️ Requests the next scheduled callback to stop rather than register another deadline.
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}
//#endregion ⏲️PeriodicPoolTimer
//#region ⏱️EpochDeadlines
/// ⏱️ Demand-driven epoch interruption for ONE shared `Engine`: the engine's epoch advances only when
/// an armed guest call's wall deadline arrives, and while a timesliced call runs. Every `Store`
/// installs [`EpochDeadlines::install`]'s callback, which answers `Interrupt` once the store's own
/// deadline ([`EpochDeadlineCell`]) has passed and `Continue(1)` otherwise, so an advance meant for
/// another store costs this one a single callback. With no call armed no timer is registered, and an
/// idle engine costs nothing.
///
/// ⏱️ It replaces a 1 ms periodic ticker that ran whenever an engine existed — measured 2026-09-24
/// (ticket 26/09/23 slice G6) at ~8 % of a core in an idle semio MCP gateway, and 1 000 wake-ups a
/// second in every guest call even though a deadline is reached once or never.
#[derive(Clone)]
pub struct EpochDeadlines {
    pub inner: Arc<EpochDeadlinesInner>,
}

pub struct EpochDeadlinesInner {
    pub engine: Engine,
    pub pool: WorkerPool,
    demands: Mutex<EpochDemands>,
}

/// 📋️ Armed deadlines as (pool ms, demand id), running timeslices, the instants a timer is already
/// registered for, and the latest instant every deadline up to which has advanced the epoch.
#[derive(Default)]
struct EpochDemands {
    deadlines: BTreeSet<(u64, u64)>,
    timeslices: usize,
    armed: BTreeSet<u64>,
    advanced_through: u64,
    advances: u64,
    next_id: u64,
}

/// 🎚️ A store's current wall deadline on the pool clock, read by its epoch callback.
#[derive(Debug)]
pub struct EpochDeadlineCell(pub std::sync::atomic::AtomicU64,pub std::sync::atomic::AtomicU64,pub Option<fn()->Option<u64>>);

impl Default for EpochDeadlineCell {
    fn default() -> Self {
        Self(std::sync::atomic::AtomicU64::new(u64::MAX),std::sync::atomic::AtomicU64::new(u64::MAX),None)
    }
}

/// 🔒️ One armed guest call's demand on the epoch; dropping it withdraws the demand.
pub struct EpochDemand {
    pub inner: Arc<EpochDeadlinesInner>,
    pub kind: EpochDemandKind,
}

enum EpochDemandKind {
    Deadline((u64, u64)),
    Timeslice,
}

impl EpochDeadlines {
    /// ▶️ `pool` is normally [`plugin_host_worker_pool`]; a test passes its own deterministic pool.
    pub fn new(engine: &Engine, pool: &WorkerPool) -> Self {
        Self { inner: Arc::new(EpochDeadlinesInner { engine: engine.clone(), pool: pool.clone(), demands: Mutex::new(EpochDemands::default()) }) }
    }

    /// 🪝️ Installs the deadline callback on a store built on this engine. Once per store: wasmtime
    /// holds exactly one callback, and it reads `cell` fresh on every advance.
    pub fn install<T: 'static>(&self, store: &mut Store<T>, cell: Arc<EpochDeadlineCell>) {
        let pool = self.inner.pool.clone();
        store.epoch_deadline_callback(move |_| Ok(if pool.now_ms() >= cell.0.load(std::sync::atomic::Ordering::Acquire)||cell.2.is_some_and(|clock|clock().is_none_or(|now|now>=cell.1.load(std::sync::atomic::Ordering::Acquire))) { wasmtime::UpdateDeadline::Interrupt } else { wasmtime::UpdateDeadline::Continue(1) }));
        store.set_epoch_deadline(1);
    }

    /// ⏰️ Arms one guest call: `store` is interrupted once `after_ms` of wall time have passed, for
    /// as long as the returned demand lives.
    pub fn arm<T>(&self, store: &mut Store<T>, cell: &EpochDeadlineCell, after_ms: u64) -> EpochDemand {
        cell.1.store(u64::MAX,std::sync::atomic::Ordering::Release);
        let deadline = self.inner.pool.now_ms().saturating_add(after_ms);
        cell.0.store(deadline, std::sync::atomic::Ordering::Release);
        store.set_epoch_deadline(1);
        let mut demands = self.inner.demands.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = (deadline, demands.next_id);
        demands.next_id += 1;
        demands.deadlines.insert(key);
        EpochDeadlinesInner::rearm(&self.inner, &mut demands);
        EpochDemand { inner: Arc::clone(&self.inner), kind: EpochDemandKind::Deadline(key) }
    }

    /// 🕰️ Arms the unchanged absolute caller deadline while translating its wake to the pool clock.
    pub fn arm_original<T>(&self,store:&mut Store<T>,cell:&EpochDeadlineCell,deadline_us:u64)->Result<EpochDemand,TurnFault>{
        let clock=cell.2.ok_or_else(||identity_turn_fault(semio_plugin_guest_contract::operation_authority::refusal(4)))?;
        let remaining=remaining_original_deadline_us(clock(),deadline_us).map_err(|error|match error{OriginalDeadlineError::MissingClock=>identity_turn_fault(semio_plugin_guest_contract::operation_authority::refusal(4)),OriginalDeadlineError::Expired=>TurnFault::DeadlineExceeded})?;
        let demand=self.arm(store,cell,remaining.div_ceil(1_000));
        cell.1.store(deadline_us,std::sync::atomic::Ordering::Release);
        Ok(demand)
    }

    /// 🔁️ Arms a timesliced call: the epoch advances every millisecond while the demand lives, for a
    /// store whose callback yields between slices.
    pub fn arm_timeslice(&self) -> EpochDemand {
        let mut demands = self.inner.demands.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        demands.timeslices += 1;
        EpochDeadlinesInner::rearm(&self.inner, &mut demands);
        EpochDemand { inner: Arc::clone(&self.inner), kind: EpochDemandKind::Timeslice }
    }

    /// 🔎️ Timers registered on the pool for this engine. A withdrawn deadline's timer stays
    /// registered until its instant and then fires once without advancing anything.
    pub fn armed_timers(&self) -> usize {
        self.inner.demands.lock().unwrap_or_else(std::sync::PoisonError::into_inner).armed.len()
    }

    /// 🔢️ How many times this engine's epoch has advanced.
    pub fn advances(&self) -> u64 {
        self.inner.demands.lock().unwrap_or_else(std::sync::PoisonError::into_inner).advances
    }
}

impl EpochDeadlinesInner {
    /// 📅️ Registers a timer for the next instant the epoch must advance, unless one no later is
    /// already registered: the first deadline not yet advanced through, or the next slice.
    fn rearm(inner: &Arc<Self>, demands: &mut EpochDemands) {
        let now = inner.pool.now_ms();
        let deadline = demands.deadlines.iter().map(|(at, _)| *at).find(|at| *at > demands.advanced_through);
        let slice = (demands.timeslices > 0).then(|| now.saturating_add(1));
        let Some(next) = deadline.into_iter().chain(slice).min() else { return };
        if demands.armed.first().is_some_and(|first| *first <= next) {
            return;
        }
        demands.armed.insert(next);
        let weak = Arc::downgrade(inner);
        inner.pool.callback_at(next, move || {
            if let Some(inner) = weak.upgrade() {
                Self::fire(&inner, next);
            }
        });
    }

    fn fire(inner: &Arc<Self>, at: u64) {
        let mut demands = inner.demands.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        demands.armed.remove(&at);
        let now = inner.pool.now_ms();
        let due = demands.timeslices > 0 || demands.deadlines.iter().any(|(deadline, _)| *deadline > demands.advanced_through && *deadline <= now);
        if due {
            inner.engine.increment_epoch();
            demands.advances += 1;
            demands.advanced_through = demands.advanced_through.max(now);
        }
        Self::rearm(inner, &mut demands);
    }
}

impl Drop for EpochDemand {
    fn drop(&mut self) {
        let mut demands = self.inner.demands.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match self.kind {
            EpochDemandKind::Deadline(key) => {
                demands.deadlines.remove(&key);
            }
            EpochDemandKind::Timeslice => demands.timeslices -= 1,
        }
    }
}
//#endregion ⏱️EpochDeadlines
/// 📏️ Generic per-store `ResourceLimiter` (§2: "a `ResourceLimiter` per store bounding
/// memory/tables/instances against the budget"). Plain numeric bounds rather than a `Budget`-typed
/// constructor — `Budget` is A3's type, not yet landed — so `WasmtimeRuntime` builds one from
/// `budget.memory_bytes` etc. with a one-line call once it lands.
pub struct BudgetLimiter {
    pub max_memory_bytes: usize,
    /// 📈️ High-water mark of the guest's linear memory, in bytes — the host-side twin of the
    /// guest's own `semio_framework_trace::guest_linear_memory_bytes` (`memory.size`). Wasm memory
    /// never shrinks, so this equals the CURRENT size and every `memory.grow` updates it. It is
    /// what turns "the actor trapped on a failed allocation" into a per-turn growth curve — see
    /// `📓️poll-task-leak-2026-09-10.md`.
    pub peak_memory_bytes: usize,
    pub max_table_elements: u32,
    pub max_instances: usize,
    pub max_tables: usize,
    pub max_memories: usize,
}

/// 🐛️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (V1b): `max_instances` was `1`, `max_tables`/
/// `max_memories` `8`. Those are *core-module* numbers, and this limiter guards a **component**
/// store: the component model instantiates one core instance per module in the component graph
/// (guest module + the `wasm32-wasip2` adapter + whatever else `wit-bindgen` composes), so the very
/// first real plugin died at its SECOND core instance with `resource limit exceeded: instance count
/// too high at 2`. Every budget in the scale bench except the pure-JS registry parse failed on that
/// one line — the runtime could not instantiate ANY real component, and nothing had noticed because
/// the only path that had ever instantiated one (the `🖨️describe` emitter) installs no limiter at
/// all. Sized to bound a hostile component while leaving ordinary composition room; re-measure
/// rather than re-guess if a legitimate component ever trips it.
impl Default for BudgetLimiter {
    fn default() -> Self {
        Self { max_memory_bytes: 512 * 1024 * 1024, peak_memory_bytes: 0, max_table_elements: MAXIMUM_GUEST_TABLE_ELEMENTS, max_instances: 256, max_tables: 128, max_memories: 128 }
    }
}

impl ResourceLimiter for BudgetLimiter {
    fn memory_growing(&mut self, _current: usize, desired: usize, _maximum: Option<usize>) -> wasmtime::Result<bool> {
        let admitted = desired <= self.max_memory_bytes;
        if admitted {
            self.peak_memory_bytes = self.peak_memory_bytes.max(desired);
        }
        Ok(admitted)
    }

    fn table_growing(&mut self, _current: usize, desired: usize, _maximum: Option<usize>) -> wasmtime::Result<bool> {
        Ok(desired <= self.max_table_elements as usize)
    }

    fn instances(&self) -> usize {
        self.max_instances
    }

    fn tables(&self) -> usize {
        self.max_tables
    }

    fn memories(&self) -> usize {
        self.max_memories
    }
}

/// 💾️ Compiled-artifact cache (§2): `Component::serialize`/`deserialize_file` keyed by
/// `<engine-config-hash>/<package-hash>.cwasm` under `~/.semio/cache/wasmtime/`. Both hashes are
/// plain `[u8; 32]` (blake3) rather than A1's `PackageHash` newtype — `compiled_cache_path` becomes a
/// one-line call with `package_hash.0` once that crate is a workspace member.
pub async fn default_compiled_cache_root() -> PathBuf {
    let home = std::env::var("SEMIO_HOME").or_else(|_| std::env::var("HOME")).or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".semio").join("cache").join("wasmtime")
}

/// 🧹️ The compiled cache root after its rate-limited retirement (age limit and size cap of [`CacheRetirementPolicy`]): the engine start of every runtime calls this instead of [`default_compiled_cache_root`], so a cache nobody reads again cannot fill the volume.
pub async fn prepared_compiled_cache_root() -> PathBuf {
    let root = default_compiled_cache_root().await;
    let _ = retire_compiled_cache_if_due(&root, now_epoch_ms(), &CacheRetirementPolicy::shipped());
    root
}

pub async fn shared_engine_config_hash(cfg: &SharedEngineConfig, pooling_active: bool) -> [u8; 32] {
    let descriptor = format!("wasmtime=47.0.3;component_model=1;fuel={};epoch=1;pooling={};instances={};max_memory={};keep_resident={}", u8::from(cfg.fuel_metering), pooling_active, cfg.total_component_instances, cfg.max_memory_bytes, cfg.linear_memory_keep_resident_bytes);
    *semio_framework_hash::hash(descriptor.as_bytes()).as_bytes()
}

// 🚫️async: E1 pure formatter consumed by `impl Debug for CompiledHandle` (external trait,
// sync-only) — R9.
pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub async fn compiled_cache_path(cache_root: &Path, engine_config_hash: &[u8; 32], package_hash: &[u8; 32]) -> PathBuf {
    cache_root.join(hex_encode(engine_config_hash)).join(format!("{}.cwasm", hex_encode(package_hash)))
}

#[path = "🧹️cache-retirement/🦀️.rs"]
pub mod cache_retirement;

pub use cache_retirement::{CacheEntry, CacheRetirement, CacheRetirementPolicy, now_epoch_ms, retire_compiled_cache, retire_compiled_cache_if_due, scan_compiled_cache, select_retired, touch_compiled_cache_entry};

#[path = "🔒️compile-admission/🦀️.rs"]
mod compile_admission;

pub use compile_admission::{require_compile_memory, try_native_compile};
use compile_admission::{native_compile_lock, read_compile_input};

/// ⚠️ SAFETY: `deserialize_file` trusts the file completely (wasmtime docs). Callers MUST only point
/// this at paths written via [`store_compiled_component`] by an engine of the SAME config (so the
/// same compiled ABI) — this process's own, or an isolated compile process that rebuilt it from
/// [`SharedEngineConfig::to_isolated_arg`] — a hostile or stale `.cwasm` is a sandbox escape, not a
/// cache-miss. Any I/O or deserialize error is treated as a cache miss (`None`), never surfaced as a
/// fault: recompiling from the original component bytes is always the safe fallback.
pub async fn load_compiled_component(engine: &Engine, path: &Path) -> Option<Component> {
    if !path.exists() {
        return None;
    }
    let component = unsafe { Component::deserialize_file(engine, path).ok() };
    if component.is_some() {
        touch_compiled_cache_entry(path, now_epoch_ms(), &CacheRetirementPolicy::shipped());
    }
    component
}

/// 💾️ Writes the compiled code under a scratch name owned by this process and renames it into
/// place, so a reader never sees a partial `.cwasm` and a writer killed midway leaves only its own
/// [`compiled_cache_scratch_path`] behind.
pub async fn store_compiled_component(component: &Component, path: &Path) -> std::io::Result<()> {
    write_compiled_cache_entry(&component.serialize().map_err(|error| std::io::Error::other(error.to_string()))?, path)
}

/// 🧊️ Compiles `bytes` to serialized code with [`Engine::precompile_component`] and stores it at `path`, then returns the cache entry memory-mapped. The code is held once (the compiler output, freed after the write) instead of three times (resident [`Component`], its `serialize` copy, the compiler's own buffers), so a cold compile peaks at the compiler's working set plus one code copy and the loaded component is file-backed pages the OS may drop.
pub async fn precompile_to_cache(engine: &Engine, bytes: &[u8], path: &Path) -> Result<Option<Component>, PluginHostError> {
    let compiled = engine.precompile_component(bytes).map_err(|error| PluginHostError::Wasmtime(error.to_string()))?;
    write_compiled_cache_entry(&compiled, path).map_err(|error| PluginHostError::Plugin(format!("storing {}: {error}", path.display())))?;
    drop(compiled);
    Ok(load_compiled_component(engine, path).await)
}

/// 💾️ The one atomic write every `.cwasm` takes: scratch name of this process, then rename into place.
fn write_compiled_cache_entry(bytes: &[u8], path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let scratch = compiled_cache_scratch_path(path, std::process::id());
    std::fs::write(&scratch, bytes)?;
    std::fs::rename(&scratch, path)
}

/// 🧻️ Where process `pid` stages a `.cwasm` before renaming it to `path`.
pub fn compiled_cache_scratch_path(path: &Path, pid: u32) -> PathBuf {
    let mut name = path.file_name().map(std::ffi::OsStr::to_os_string).unwrap_or_default();
    name.push(format!(".{pid}.scratch"));
    path.with_file_name(name)
}
//#region 🧊️IsolatedCompile
/// 🧊️ Compiling a component is the one guest-preparation step with no interruption point inside it:
/// Cranelift runs to its end once started. A host that must be able to
/// abandon a compile runs it in a process of its own — [`compile_component_isolated`] is that
/// process's whole body — and kills the process, which returns every thread and byte the compile
/// held. The compiled code reaches the host through the same on-disk cache every other load reads,
/// written atomically, so a killed compile leaves no entry behind.
pub struct IsolatedCompileTarget {
    /// 🗂️ The `.cwasm` the isolated process writes and the host then loads.
    pub cache_path: PathBuf,
    /// ⚙️ The host engine's configuration, as [`SharedEngineConfig::to_isolated_arg`] encodes it.
    pub engine: String,
}

impl SharedEngineConfig {
    /// ⚙️ One argument an isolated compile process rebuilds exactly this engine from.
    pub fn to_isolated_arg(&self) -> String {
        format!("instances={};max-memory={};keep-resident={};on-demand={};fuel={}", self.total_component_instances, self.max_memory_bytes, self.linear_memory_keep_resident_bytes, u8::from(self.force_on_demand), u8::from(self.fuel_metering))
    }

    pub fn from_isolated_arg(arg: &str) -> Result<Self, PluginHostError> {
        let mut cfg = Self::default();
        for field in arg.split(';') {
            let (key, value) = field.split_once('=').ok_or_else(|| PluginHostError::Plugin(format!("isolated compile engine field `{field}` is not key=value")))?;
            let number = value.parse::<u64>().map_err(|error| PluginHostError::Plugin(format!("isolated compile engine field `{key}`: {error}")))?;
            match key {
                "instances" => cfg.total_component_instances = u32::try_from(number).map_err(|error| PluginHostError::Plugin(error.to_string()))?,
                "max-memory" => cfg.max_memory_bytes = usize::try_from(number).map_err(|error| PluginHostError::Plugin(error.to_string()))?,
                "keep-resident" => cfg.linear_memory_keep_resident_bytes = usize::try_from(number).map_err(|error| PluginHostError::Plugin(error.to_string()))?,
                "on-demand" => cfg.force_on_demand = number != 0,
                "fuel" => cfg.fuel_metering = number != 0,
                other => return Err(PluginHostError::Plugin(format!("isolated compile engine field `{other}` is unknown"))),
            }
        }
        Ok(cfg)
    }
}

/// 🧊️ The whole body of an isolated compile process: rebuild the host's engine from `engine`,
/// compile `bytes` straight to its serialized code ([`Engine::precompile_component`]) and store it at
/// `cache_path`. The code is never published as executable memory here, so the process registers — and on
/// its way out tears down — no unwind frame: macOS deregisters each frame by a linear scan of every frame,
/// which kept a finished 330 MB compile (stdio) stuck in `__deregister_frame` for more than 15 minutes
/// after its `.cwasm` was written, while the host waited for its exit (ticket 26/09/23, G12 session 14c).
pub fn compile_component_isolated(engine: &str, input: impl std::io::Read, component_bytes: usize, cache_path: &Path) -> Result<(), PluginHostError> {
    let cache_root = cache_path.parent().and_then(Path::parent).filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| PluginHostError::Io(std::io::Error::new(std::io::ErrorKind::InvalidInput, "isolated compile requires a cache root and engine namespace")))?;
    let cache_was_absent = !cache_path.try_exists().map_err(PluginHostError::Io)?;
    let admission = native_compile_lock(cache_root).map_err(PluginHostError::Io)?;
    admission.lock().map_err(PluginHostError::Io)?;
    if cache_was_absent && cache_path.try_exists().map_err(PluginHostError::Io)? {
        return Ok(());
    }
    let cfg = SharedEngineConfig::from_isolated_arg(engine)?;
    require_compile_memory(component_bytes).map_err(PluginHostError::Io)?;
    let bytes = read_compile_input(input, component_bytes).map_err(PluginHostError::Io)?;
    require_compile_memory(component_bytes).map_err(PluginHostError::Io)?;
    let (engine, _pooling_active) = semio_framework_async::block_on(build_shared_engine(cfg))?;
    let compiled = engine.precompile_component(&bytes).map_err(|error| PluginHostError::Wasmtime(error.to_string()))?;
    drop(bytes);
    write_compiled_cache_entry(&compiled, cache_path).map_err(|error| PluginHostError::Plugin(format!("storing {}: {error}", cache_path.display())))
}

/// ⏳️ The isolated worker's temporary host admission refusal.
pub const ISOLATED_COMPILE_DEFERRED_EXIT: i32 = 75;

/// 🚪️ The isolated worker exit status preserves a retryable capacity refusal.
pub fn isolated_compile_exit_code(result: Result<(), PluginHostError>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(PluginHostError::Io(error)) if error.kind() == std::io::ErrorKind::WouldBlock => ISOLATED_COMPILE_DEFERRED_EXIT,
        Err(_) => 1,
    }
}
//#endregion 🧊️IsolatedCompile
#[cfg(any(test, feature = "testkit"))]
pub fn minimal_component_without_actor_world() -> &'static [u8] {
    b"\0asm\x0d\0\x01\0"
}
//#endregion 🔧️SharedWasmtimeEngine

#[cfg(test)]
#[path = "🧪️tests/🧊️precompile/🦀️.rs"]
mod precompile_tests;

#[cfg(test)]
#[path = "🧪️tests/🏊️capacity/🦀️.rs"]
mod native_capacity_tests;

#[cfg(test)]
#[path = "🧹️cache-retirement/🧪️tests/🦀️.rs"]
mod cache_retirement_tests;
