//! ⏳️ Runs probes side by side, each under its own deadline, and hands every result out as it finishes.

use std::collections::VecDeque;
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Mutex};
use std::time::{Duration, Instant};

/// 🧵️ One piece of work of a bounded run.
pub type Job<'a, T> = Box<dyn FnOnce() -> T + Send + 'a>;

/// ⏱️ Runs with a cancellation that also turns true after `limit`; the flag says whether the limit did it.
pub fn within<T>(limit: Duration, cancelled: &(dyn Fn() -> bool + Sync), run: impl FnOnce(&(dyn Fn() -> bool + Sync)) -> T) -> (T, bool) {
    let deadline = Instant::now() + limit;
    let expired = AtomicBool::new(false);
    let stop = || {
        if cancelled() { return true; }
        let late = Instant::now() >= deadline;
        if late { expired.store(true, Ordering::Relaxed); }
        late
    };
    let value = run(&stop);
    (value, expired.load(Ordering::Relaxed))
}

/// 🚦️ Runs at most `width` jobs at once and returns the results in job order, `None` once cancelled; `finished` sees each result with the number done so far.
pub fn run<T: Send>(jobs: Vec<Job<'_, T>>, width: usize, cancelled: &(dyn Fn() -> bool + Sync), mut finished: impl FnMut(usize, &T)) -> Option<Vec<T>> {
    let total = jobs.len();
    let queue = Mutex::new(jobs.into_iter().enumerate().collect::<VecDeque<_>>());
    let mut results: Vec<Option<T>> = std::iter::repeat_with(|| None).take(total).collect();
    std::thread::scope(|scope| {
        let (send, receive) = mpsc::channel();
        for _ in 0..width.clamp(1, total.max(1)) {
            let (send, queue) = (send.clone(), &queue);
            scope.spawn(move || while !cancelled() {
                let Some((index, job)) = queue.lock().expect("probe queue").pop_front() else { break; };
                if send.send((index, job())).is_err() { break; }
            });
        }
        drop(send);
        for (done, (index, value)) in receive.into_iter().enumerate() {
            finished(done + 1, &value);
            results[index] = Some(value);
        }
    });
    if cancelled() { return None; }
    results.into_iter().collect()
}
