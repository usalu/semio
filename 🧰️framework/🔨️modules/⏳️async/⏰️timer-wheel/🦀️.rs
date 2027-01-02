//! ⏲️ `TimerWheel`: the deadline heap the worker pool fires from, and its `TimerSleep` future.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::task::{Context, Poll, Waker};

//#region ⏰️TimerWheel
/// ⏰️ One registered [`TimerWheel::sleep_until`] wait: its logical deadline, the `Waker` to fire
/// once due, and whether it has already fired (checked by [`TimerSleep::poll`] on a spurious
/// re-poll before the waker's task actually runs again).
struct TimerRegistration {
    #[allow(dead_code)]
    pub(crate) deadline_ms: u64,
    pub(crate) waker: Option<Waker>,
    fired: bool,
    heap_index: Option<usize>,
}

type TimerCallback = Box<dyn FnOnce() + Send + 'static>;
struct TimerCallbackEntry { callback: TimerCallback, heap_index: Option<usize> }
pub const TIMER_ACTIONS_PER_POOL_TURN: usize = 32;

struct TimerWheelState {
    heap: Vec<(u64, u64)>,
    pub(crate) entries: HashMap<u64, TimerRegistration>,
    callbacks: HashMap<u64, TimerCallbackEntry>,
    pub(crate) next_id: u64,
    last_now_ms: u64,
}

/// ⛏️ Min-heap-of-deadlines timer primitive shared by `WorkerPool` (native: an idle-parked worker
/// calls [`TimerWheel::fire_due`] with its own elapsed-wall-clock reading each time it wakes; wasm:
/// `WorkerPool::pump` calls it with the host-supplied `now_ms`) — the epoch-ticker OS thread Phase
/// 0's census found (`🧵️shard/…host.rs` `"semio-epoch-ticker"`, 1 ms poll loop) disappears; deadline
/// tracking becomes this reactive structure plus `Lane::Timer` instead of a dedicated thread.
/// Deliberately does NOT read a clock itself (this crate's "caller supplies `now_ms`" discipline,
/// same as [`HostAsyncRuntime::now_ms`]) — [`TimerWheel::fire_due`] is always told the current time
/// by whichever driver called it.
pub struct TimerWheel {
    pub(crate) state: Mutex<TimerWheelState>,
    earlier_deadline: OnceLock<Box<dyn Fn() + Send + Sync>>,
}

impl TimerWheel {
    pub fn new() -> TimerWheel {
        TimerWheel { state: Mutex::new(TimerWheelState { heap: Vec::new(), entries: HashMap::new(), callbacks: HashMap::new(), next_id: 1, last_now_ms: 0 }), earlier_deadline: OnceLock::new() }
    }

    /// 🔔️ Installs the one callback told whenever a registration becomes the wheel's new earliest
    /// deadline — how a parked driver learns it must wake sooner than it planned. Called outside the
    /// wheel's lock. A second install is refused, so the driver that owns the wheel stays the only one.
    #[cfg(not(target_arch = "wasm32"))]
    #[doc(hidden)]
    pub fn install_earlier_deadline_hook(&self, hook: Box<dyn Fn() + Send + Sync>) {
        let _ = self.earlier_deadline.set(hook);
    }

    fn set_heap_index(state: &mut TimerWheelState, id: u64, index: Option<usize>) {
        if let Some(entry) = state.entries.get_mut(&id) { entry.heap_index = index; }
        else { state.callbacks.get_mut(&id).expect("timer heap owner").heap_index = index; }
    }

    fn swap_heap(state: &mut TimerWheelState, a: usize, b: usize) {
        state.heap.swap(a, b);
        let first = state.heap[a].1;
        let second = state.heap[b].1;
        Self::set_heap_index(state, first, Some(a));
        Self::set_heap_index(state, second, Some(b));
    }

    fn sift_up(state: &mut TimerWheelState, mut at: usize) {
        while at > 0 {
            let parent = (at - 1) / 2;
            if state.heap[parent] <= state.heap[at] { break; }
            Self::swap_heap(state, parent, at);
            at = parent;
        }
    }

    fn sift_down(state: &mut TimerWheelState, mut at: usize) {
        loop {
            let left = at * 2 + 1;
            if left >= state.heap.len() { break; }
            let right = left + 1;
            let child = if right < state.heap.len() && state.heap[right] < state.heap[left] { right } else { left };
            if state.heap[at] <= state.heap[child] { break; }
            Self::swap_heap(state, at, child);
            at = child;
        }
    }

    fn remove_deadline(state: &mut TimerWheelState, at: usize) -> (u64, u64) {
        let last = state.heap.len() - 1;
        if at != last { Self::swap_heap(state, at, last); }
        let removed = state.heap.pop().expect("timer heap slot");
        Self::set_heap_index(state, removed.1, None);
        if at < state.heap.len() {
            if at > 0 && state.heap[at] < state.heap[(at - 1) / 2] { Self::sift_up(state, at); }
            else { Self::sift_down(state, at); }
        }
        removed
    }

    fn push_deadline(state: &mut TimerWheelState, deadline_ms: u64, id: u64) -> bool {
        let earliest = state.heap.first().is_none_or(|(head, _)| deadline_ms < *head);
        let at = state.heap.len();
        state.heap.push((deadline_ms, id));
        Self::set_heap_index(state, id, Some(at));
        Self::sift_up(state, at);
        earliest
    }

    fn announce_earlier_deadline(&self, earliest: bool) {
        if earliest {
            if let Some(hook) = self.earlier_deadline.get() {
                hook();
            }
        }
    }

    /// 💤️ A future that resolves once this wheel has been [`TimerWheel::fire_due`]'d with a
    /// `now_ms >= deadline_ms` (or was already, before this fn was even called).
    pub fn sleep_until(&self, deadline_ms: u64) -> TimerSleep<'_> {
        TimerSleep { wheel: self, deadline_ms, id: None }
    }

    #[doc(hidden)] pub fn register(&self, deadline_ms: u64, waker: Waker) -> u64 {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let id = state.next_id;
        state.next_id += 1;
        state.entries.insert(id, TimerRegistration { deadline_ms, waker: Some(waker), fired: false, heap_index: None });
        let earliest = Self::push_deadline(&mut state, deadline_ms, id);
        drop(state);
        self.announce_earlier_deadline(earliest);
        id
    }

    fn update_waker(&self, id: u64, waker: Waker) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = state.entries.get_mut(&id) {
            entry.waker = Some(waker);
        }
    }

    #[doc(hidden)] pub fn schedule_callback(&self, deadline_ms: u64, callback: TimerCallback) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let id = state.next_id;
        state.next_id += 1;
        state.callbacks.insert(id, TimerCallbackEntry { callback, heap_index: None });
        let earliest = Self::push_deadline(&mut state, deadline_ms, id);
        drop(state);
        self.announce_earlier_deadline(earliest);
    }

    fn is_fired(&self, id: u64) -> bool {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.entries.get(&id).is_none_or(|entry| entry.fired)
    }

    fn forget(&self, id: u64) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = state.entries.get(&id).and_then(|entry| entry.heap_index) {
            Self::remove_deadline(&mut state, at);
        }
        state.entries.remove(&id);
    }

    fn last_now_ms(&self) -> u64 {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).last_now_ms
    }

    /// ⌛️ The earliest still-pending deadline, if any — used by `WorkerPool`'s idle-park loop to
    /// bound how long a worker sleeps before it must re-check timers.
    pub fn next_deadline_ms(&self) -> Option<u64> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.heap.first().map(|(deadline, _)| *deadline)
    }

    /// 🔥️ Wakes registrations due by `now_ms`, returning how many fired.
    /// 🧹️ Dropped waits remove their exact indexed deadlines.
    pub fn fire_due(&self, now_ms: u64) -> u32 {
        self.fire_due_batch(now_ms, usize::MAX)
    }

    /// ⏱️ Fires at most `max_items` heaped registrations, including stale entries, so a pool
    /// turn cannot hide an unbounded timer scan.
    pub fn fire_due_batch(&self, now_ms: u64, max_items: usize) -> u32 {
        let mut woken = Vec::new();
        let mut callbacks = Vec::new();
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.last_now_ms = state.last_now_ms.max(now_ms);
            let mut processed_items = 0usize;
            while processed_items < max_items {
                let Some((deadline, id)) = state.heap.first().copied() else { break };
                if deadline > now_ms {
                    break;
                }
                Self::remove_deadline(&mut state, 0);
                processed_items += 1;
                if let Some(entry) = state.entries.get_mut(&id) {
                    if !entry.fired {
                        entry.fired = true;
                        if let Some(waker) = entry.waker.take() {
                            woken.push(waker);
                        }
                    }
                } else if let Some(callback) = state.callbacks.remove(&id) {
                    callbacks.push(callback.callback);
                }
            }
        }
        let count = (woken.len() + callbacks.len()) as u32;
        for waker in woken {
            waker.wake();
        }
        for callback in callbacks {
            callback();
        }
        count
    }
}

impl Default for TimerWheel {
    fn default() -> TimerWheel {
        TimerWheel::new()
    }
}

/// 🌙️ Future returned by [`TimerWheel::sleep_until`]. Registers itself into the wheel on first
/// poll (or resolves immediately if the wheel's last known `now_ms` already reached the deadline),
/// then relies entirely on [`TimerWheel::fire_due`] waking it — no busy-polling.
pub struct TimerSleep<'a> {
    pub(crate) wheel: &'a TimerWheel,
    pub(crate) deadline_ms: u64,
    pub(crate) id: Option<u64>,
}

impl Future for TimerSleep<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        if this.wheel.last_now_ms() >= this.deadline_ms {
            return Poll::Ready(());
        }
        match this.id {
            Some(id) if this.wheel.is_fired(id) => Poll::Ready(()),
            Some(id) => {
                this.wheel.update_waker(id, cx.waker().clone());
                Poll::Pending
            }
            None => {
                this.id = Some(this.wheel.register(this.deadline_ms, cx.waker().clone()));
                Poll::Pending
            }
        }
    }
}

impl Drop for TimerSleep<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            self.wheel.forget(id);
        }
    }
}
//#endregion ⏰️TimerWheel

#[cfg(test)]
mod indexed_timer_tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::task::{Wake, Waker};

    struct Record { id: u64, output: Arc<Mutex<Vec<u64>>> }
    impl Wake for Record {
        fn wake(self: Arc<Self>) { self.output.lock().unwrap().push(self.id); }
    }

    #[test]
    fn cancelled_far_future_sleep_removes_its_deadline() {
        let wheel = TimerWheel::new();
        let wake = Waker::noop();
        let mut cx = Context::from_waker(wake);
        let mut initial_heap_capacity = None;
        for _ in 0..2048 {
            let mut sleep = Box::pin(wheel.sleep_until(1_000_000));
            assert!(sleep.as_mut().poll(&mut cx).is_pending());
            drop(sleep);
            let state = wheel.state.lock().unwrap();
            assert!(state.entries.is_empty());
            assert!(state.heap.is_empty());
            let capacity = *initial_heap_capacity.get_or_insert(state.heap.capacity());
            assert_eq!(state.heap.capacity(), capacity);
        }
        assert_eq!(wheel.next_deadline_ms(), None);
    }

    #[test]
    fn callback_deadlines_survive_an_unrelated_cancel() {
        let wheel = TimerWheel::new();
        let output = Arc::new(Mutex::new(Vec::new()));
        for value in [4, 7] {
            let target = output.clone();
            wheel.schedule_callback(30, Box::new(move || target.lock().unwrap().push(value)));
        }
        let id = wheel.register(10, Waker::noop().clone());
        wheel.forget(id);
        assert_eq!(wheel.next_deadline_ms(), Some(30));
        assert_eq!(wheel.fire_due(30), 2);
        assert_eq!(*output.lock().unwrap(), vec![4, 7]);
    }

    #[test]
    fn removal_preserves_earliest_and_tie_wakeup_order() {
        let wheel = TimerWheel::new();
        let output = Arc::new(Mutex::new(Vec::new()));
        let waker = |id| Waker::from(Arc::new(Record { id, output: output.clone() }));
        let a = wheel.register(30, waker(1));
        let b = wheel.register(30, waker(2));
        let c = wheel.register(10, waker(3));
        wheel.forget(c);
        assert_eq!(wheel.next_deadline_ms(), Some(30));
        assert_eq!(wheel.fire_due_batch(30, 1), 1);
        assert_eq!(*output.lock().unwrap(), vec![1]);
        assert_eq!(wheel.fire_due_batch(30, 1), 1);
        assert_eq!(*output.lock().unwrap(), vec![1, 2]);
        wheel.forget(a);
        wheel.forget(b);
        assert!(wheel.state.lock().unwrap().heap.is_empty());
    }
}
