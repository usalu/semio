//! 🧺️ Runs a bounded wave of observations while retaining physical occupancy across waves.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct ReaderSlots(Arc<Mutex<BTreeSet<&'static str>>>);

pub(crate) struct Slot {
    slots: ReaderSlots,
    id: &'static str,
}

impl Drop for Slot {
    fn drop(&mut self) { self.slots.0.lock().unwrap().remove(self.id); }
}

impl ReaderSlots {
    fn acquire(&self, id: &'static str) -> Option<Arc<Slot>> {
        self.0.lock().unwrap().insert(id).then(|| Arc::new(Slot { slots: self.clone(), id }))
    }
}

pub(crate) type Work<T> = Box<dyn FnOnce(Arc<Slot>) -> Result<T, String> + Send>;

pub(crate) struct Task<T> {
    pub id: &'static str,
    pub deadline: Instant,
    pub stop: Arc<AtomicBool>,
    pub work: Option<Work<T>>,
}

pub(crate) enum Outcome<T> {
    Read(Result<T, String>),
    Deadline,
    Cancelled,
}

pub(crate) fn run<T: Send + 'static>(
    mut tasks: Vec<Task<T>>,
    slots: &ReaderSlots,
    stop: &Arc<AtomicBool>,
    tick: Duration,
    mut observe: impl FnMut(usize, Option<&Outcome<T>>),
) -> Vec<(Outcome<T>, u128)> {
    let started = Instant::now();
    let (send, receive) = mpsc::channel::<(usize, Instant, Result<T, String>)>();
    let mut outcomes: Vec<Option<(Outcome<T>, u128)>> = tasks.iter().map(|_| None).collect();
    let mut notified = vec![false; tasks.len()];
    let mut message = None;
    loop {
        let cancelled = stop.load(Ordering::Acquire);
        for (index, finished, result) in message.take().into_iter().chain(receive.try_iter()) {
            if !cancelled && finished <= tasks[index].deadline && outcomes[index].is_none() {
                outcomes[index] = Some((Outcome::Read(result), finished.saturating_duration_since(started).as_millis()));
            }
        }
        let now = Instant::now();
        let mut next = None::<Instant>;
        for (index, task) in tasks.iter_mut().enumerate() {
            if outcomes[index].is_none() {
                if cancelled || now >= task.deadline {
                    task.stop.store(true, Ordering::Release);
                    let outcome = if cancelled { Outcome::Cancelled } else { Outcome::Deadline };
                    outcomes[index] = Some((outcome, now.duration_since(started).as_millis()));
                } else {
                    next = Some(next.map_or(task.deadline, |at| at.min(task.deadline)));
                    if task.work.is_some() {
                        if let Some(slot) = slots.acquire(task.id) {
                            let work = task.work.take().unwrap();
                            let (send, stop, local, deadline) = (send.clone(), stop.clone(), task.stop.clone(), task.deadline);
                            let worker = std::thread::Builder::new().name("repo-fleet-reader".into()).spawn(move || {
                                if stop.load(Ordering::Acquire) || local.load(Ordering::Acquire) || Instant::now() >= deadline { return; }
                                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(slot.clone())))
                                    .unwrap_or_else(|_| Err("reader panicked".to_owned()));
                                let _ = send.send((index, Instant::now(), result));
                            });
                            if let Err(error) = worker {
                                outcomes[index] = Some((Outcome::Read(Err(error.to_string())), started.elapsed().as_millis()));
                            }
                        }
                    }
                }
            }
            if !notified[index] {
                let result = outcomes[index].as_ref().map(|(value, _)| value);
                observe(index, result);
                notified[index] = result.is_some();
            }
        }
        let Some(next) = next.filter(|_| outcomes.iter().any(Option::is_none)) else { break };
        message = receive.recv_timeout(tick.min(next.saturating_duration_since(Instant::now()))).ok();
    }
    outcomes.into_iter().map(|result| result.expect("reader outcome")).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
