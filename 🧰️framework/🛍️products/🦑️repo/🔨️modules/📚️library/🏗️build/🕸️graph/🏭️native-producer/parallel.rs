//! 🧵️ Scoped std-thread helpers: ordered parallel map and a cooperative directory work queue.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};

/// 🧵️ Maps every item on up to `threads` scoped threads and returns the results in item order; `None` once cancelled.
pub fn map<T: Sync, R: Send>(items: &[T], threads: usize, cancelled: &(dyn Fn() -> bool + Sync), work: &(dyn Fn(&T) -> R + Sync)) -> Option<Vec<R>> {
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, items.len().max(1)) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                if index >= items.len() || cancelled() { return; }
                let value = work(&items[index]);
                *slots[index].lock().expect("result slot") = Some(value);
            });
        }
    });
    if cancelled() { return None; }
    slots.into_iter().map(|slot| slot.into_inner().expect("result slot")).collect()
}

struct Queue<T> { items: Vec<T>, active: usize }

/// 🚶️ Runs a breadth-first expansion: `expand` receives one item and a sink for new items; returns once the queue drains.
pub fn expand<T: Send>(seed: Vec<T>, threads: usize, cancelled: &(dyn Fn() -> bool + Sync), expand: &(dyn Fn(T, &mut Vec<T>) + Sync)) {
    let queue = Mutex::new(Queue { items: seed, active: 0 });
    let ready = Condvar::new();
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| loop {
                let item = {
                    let mut state = queue.lock().expect("queue");
                    loop {
                        if cancelled() { state.items.clear(); }
                        if let Some(item) = state.items.pop() { state.active += 1; break item; }
                        if state.active == 0 { ready.notify_all(); return; }
                        state = ready.wait(state).expect("queue");
                    }
                };
                let mut found = Vec::new();
                expand(item, &mut found);
                let mut state = queue.lock().expect("queue");
                state.items.extend(found);
                state.active -= 1;
                ready.notify_all();
            });
        }
    });
}

/// 🧵️ The default worker count from the host parallelism, bounded by the declared maximum.
pub fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(2, usize::from).min(super::policy::POLICY.maximum_threads)
}
