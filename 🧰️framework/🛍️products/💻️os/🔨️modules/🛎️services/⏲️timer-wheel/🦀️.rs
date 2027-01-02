//! ⏲️ The single host timer wheel: pure `WheelCore` arithmetic plus the finite driver chain that posts firings to a `CompletionSink`.

use semio_framework_actor::PackageId;
use semio_framework_async::{Lane, WorkerPool};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use super::completion_sink::CompletionSink;

//#region ⏲️TimerWheel
/// 🔖️ Identity of one armed timer, minted by [`WheelCore::arm`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimerId(u64);

/// 🚫️ [`WheelCore::arm`]'s only failure mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimerError {
    QuotaExceeded { plugin: PackageId, limit: u32 },
}

impl std::fmt::Display for TimerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TimerError::QuotaExceeded { plugin, limit } => write!(f, "plugin {:?} already has {limit} timers armed", plugin.0),
        }
    }
}
impl std::error::Error for TimerError {}

/// 🔔️ What fired: enough to route a [`CompletionSink::complete`] call to the right actor without
/// `WheelCore` needing to know anything about actors beyond these four bare fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimerFired {
    pub id: TimerId,
    pub plugin: PackageId,
    pub actor: u64,
    pub generation: u16,
    pub lane: u8,
}

struct TimerEntry {
    pub(super) plugin: PackageId,
    pub(super) actor: u64,
    pub(super) generation: u16,
    pub(super) lane: u8,
    repeat_ms: Option<u64>,
    heap_index: usize,
}

/// ⏲️ Pure timer-wheel arithmetic: no tokio, no clock of its own — every `now_ms` is caller-supplied
/// — and unit-testable directly with no runtime at all. Exactly ONE of these exists per host process
/// (owned by [`TimerWheel`]); plugins declare timers through it and never own a timer of their own.
pub struct WheelCore {
    pub(super) next_id: u64,
    next_seq: u64,
    entries: HashMap<TimerId, TimerEntry>,
    pub(super) order: Vec<(u128, u64, TimerId)>,
    per_plugin_counts: HashMap<PackageId, u32>,
    quota_per_plugin: u32,
}

impl WheelCore {
    pub async fn new(quota_per_plugin: u32) -> WheelCore {
        WheelCore { next_id: 1, next_seq: 0, entries: HashMap::new(), order: Vec::new(), per_plugin_counts: HashMap::new(), quota_per_plugin }
    }

    /// ⏲️ Arms a timer for `plugin`/`actor` firing at `at_ms`, optionally repeating every
    /// `repeat_ms`. The per-plugin quota is checked BEFORE any insertion, so a rejected call leaves
    /// the wheel completely untouched.
    #[allow(clippy::too_many_arguments)]
    pub fn arm(&mut self, plugin: PackageId, actor: u64, generation: u16, lane: u8, at_ms: u64, repeat_ms: Option<u64>) -> Result<TimerId, TimerError> {
        let count = self.per_plugin_counts.get(&plugin).copied().unwrap_or(0);
        if count >= self.quota_per_plugin {
            return Err(TimerError::QuotaExceeded { plugin, limit: self.quota_per_plugin });
        }
        let id = TimerId(self.next_id);
        self.next_id += 1;
        let seq = self.next_seq;
        self.next_seq += 1;
        self.entries.insert(id, TimerEntry { plugin: plugin.clone(), actor, generation, lane, repeat_ms, heap_index: self.order.len() });
        self.push_deadline((u128::from(at_ms), seq, id));
        *self.per_plugin_counts.entry(plugin).or_insert(0) += 1;
        Ok(id)
    }

    fn swap_deadlines(&mut self, a: usize, b: usize) {
        self.order.swap(a, b);
        let first = self.order[a].2;
        let second = self.order[b].2;
        self.entries.get_mut(&first).expect("timer heap owner").heap_index = a;
        self.entries.get_mut(&second).expect("timer heap owner").heap_index = b;
    }

    fn sift_up(&mut self, mut at: usize) {
        while at > 0 {
            let parent = (at - 1) / 2;
            if self.order[parent] <= self.order[at] { break; }
            self.swap_deadlines(parent, at);
            at = parent;
        }
    }

    fn sift_down(&mut self, mut at: usize) {
        loop {
            let left = at * 2 + 1;
            if left >= self.order.len() { break; }
            let right = left + 1;
            let child = if right < self.order.len() && self.order[right] < self.order[left] { right } else { left };
            if self.order[at] <= self.order[child] { break; }
            self.swap_deadlines(at, child);
            at = child;
        }
    }

    fn push_deadline(&mut self, deadline: (u128, u64, TimerId)) {
        let at = self.order.len();
        self.order.push(deadline);
        self.entries.get_mut(&deadline.2).expect("timer heap owner").heap_index = at;
        self.sift_up(at);
    }

    fn remove_deadline(&mut self, at: usize) -> (u128, u64, TimerId) {
        let last = self.order.len() - 1;
        if at != last { self.swap_deadlines(at, last); }
        let removed = self.order.pop().expect("timer heap slot");
        if at < self.order.len() {
            if at > 0 && self.order[at] < self.order[(at - 1) / 2] { self.sift_up(at); }
            else { self.sift_down(at); }
        }
        removed
    }

    /// 🔕️ Removes one exact armed timer and its deadline, returning whether it was live.
    pub fn disarm(&mut self, id: TimerId) -> bool {
        let Some(at) = self.entries.get(&id).map(|entry| entry.heap_index) else { return false };
        self.remove_deadline(at);
        let entry = self.entries.remove(&id).expect("timer heap owner");
        if let Some(count) = self.per_plugin_counts.get_mut(&entry.plugin) { *count = count.saturating_sub(1); }
        true
    }

    /// 🔔️ Pops every timer whose expiry is `<= now_ms`, rearming repeaters at `expiry + repeat_ms`
    /// and catching up (rather than drifting) if more than one repeat period has actually elapsed.
    pub fn pop_expired(&mut self, now_ms: u64) -> Vec<TimerFired> {
        self.pop_expired_batch(now_ms, usize::MAX)
    }

    /// ⏱️ Pops at most `max_items` due timers so one driver turn has a hard item bound.
    pub fn pop_expired_batch(&mut self, now_ms: u64, max_items: usize) -> Vec<TimerFired> {
        let mut fired = Vec::new();
        let mut processed_items = 0usize;
        while processed_items < max_items {
            let Some(&(expiry, _seq, id)) = self.order.first() else { break };
            let Ok(expiry) = u64::try_from(expiry) else { break };
            if expiry > now_ms {
                break;
            }
            self.remove_deadline(0);
            processed_items += 1;
            let Some(entry) = self.entries.get_mut(&id) else { continue };
            fired.push(TimerFired { id, plugin: entry.plugin.clone(), actor: entry.actor, generation: entry.generation, lane: entry.lane });
            match entry.repeat_ms {
                Some(repeat) if repeat > 0 => {
                    let elapsed = now_ms - expiry;
                    let next_expiry = u128::from(now_ms) + u128::from(repeat - elapsed % repeat);
                    let seq = self.next_seq;
                    self.next_seq += 1;
                    self.push_deadline((next_expiry, seq, id));
                }
                _ => {
                    let plugin = entry.plugin.clone();
                    self.entries.remove(&id);
                    if let Some(count) = self.per_plugin_counts.get_mut(&plugin) {
                        *count = count.saturating_sub(1);
                    }
                }
            }
        }
        fired
    }

    /// ⏰️ The earliest armed expiry representable by the clock. Later entries retain their cancellation identity.
    pub fn next_expiry_ms(&self) -> Option<u64> {
        self.order.first().and_then(|(expiry, _, _)| u64::try_from(*expiry).ok())
    }

    pub fn armed_count(&self, plugin: &PackageId) -> u32 {
        self.per_plugin_counts.get(plugin).copied().unwrap_or(0)
    }
}

/// 🐌️ Maximum delay between finite timer-driver turns while the wheel is empty.
const TIMER_DRIVER_MAX_IDLE_MS: u64 = 4;
const TIMER_DRIVER_BATCH_ITEMS: usize = 8;

/// ⏲️ The ONE host timer wheel for every plugin's timers — see the crate doc. Owns a [`WheelCore`]
/// behind a `Mutex` plus the finite driver chain ([`TimerWheel::spawn_driver`]) that posts
/// firings to a [`CompletionSink`]. Plugins arm/disarm through here; they must never spin up a timer
/// of their own.
pub struct TimerWheel {
    core: Arc<Mutex<WheelCore>>,
    driver_started: AtomicBool,
}

impl TimerWheel {
    pub async fn new(quota_per_plugin: u32) -> TimerWheel {
        TimerWheel { core: Arc::new(Mutex::new(WheelCore::new(quota_per_plugin).await)), driver_started: AtomicBool::new(false) }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn arm(&self, plugin: PackageId, actor: u64, generation: u16, lane: u8, at_ms: u64, repeat_ms: Option<u64>) -> Result<TimerId, TimerError> {
        let id = self.core.lock().expect("TimerWheel core mutex poisoned").arm(plugin, actor, generation, lane, at_ms, repeat_ms)?;
        Ok(id)
    }

    pub async fn disarm(&self, id: TimerId) -> bool {
        self.core.lock().expect("TimerWheel core mutex poisoned").disarm(id)
    }

    pub async fn armed_count(&self, plugin: &PackageId) -> u32 {
        self.core.lock().expect("TimerWheel core mutex poisoned").armed_count(plugin)
    }

    /// ▶️ Starts a chain of finite timer-lane turns. Each turn handles at most
    /// [`TIMER_DRIVER_BATCH_ITEMS`] firings and schedules its successor without occupying a worker
    /// while it waits. The four-millisecond idle cadence bounds newly-armed-timer latency without a
    /// permanent polling task.
    pub fn spawn_driver(&self, pool: &WorkerPool, sink: Arc<dyn CompletionSink>) {
        if self.driver_started.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            schedule_timer_driver_turn(pool, self.core.clone(), sink);
        }
    }
}

fn schedule_timer_driver_turn(pool: &WorkerPool, core: Arc<Mutex<WheelCore>>, sink: Arc<dyn CompletionSink>) {
    let now_ms = pool.now_ms();
    let idle_limit = now_ms.saturating_add(TIMER_DRIVER_MAX_IDLE_MS);
    let deadline_ms = core.lock().expect("TimerWheel core mutex poisoned").next_expiry_ms().unwrap_or(idle_limit).min(idle_limit);
    let turn_pool = pool.clone();
    pool.submit_at(
        deadline_ms,
        Lane::Timer,
        Box::new(move || {
            let now_ms = turn_pool.now_ms();
            let fired = core.lock().expect("TimerWheel core mutex poisoned").pop_expired_batch(now_ms, TIMER_DRIVER_BATCH_ITEMS);
            for timer in fired {
                sink.complete(timer.actor, timer.generation, timer.id.0.to_le_bytes().to_vec(), timer.lane);
            }
            schedule_timer_driver_turn(&turn_pool, core, sink);
        }),
    );
}
//#endregion ⏲️TimerWheel
