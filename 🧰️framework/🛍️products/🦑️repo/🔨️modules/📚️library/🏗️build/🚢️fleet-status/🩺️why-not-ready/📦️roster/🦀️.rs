//! 📦️ Keeps one physical store observation live and merges its bounded roster batches in order.

use std::io;
use std::sync::{Condvar, Mutex};
use std::time::Instant;

pub(crate) static ROSTER_FLIGHT: RosterFlight = RosterFlight {
    held: Mutex::new(false),
    released: Condvar::new(),
};

#[derive(Default)]
pub(crate) struct RosterFlight {
    held: Mutex<bool>,
    released: Condvar,
}

pub(crate) struct Flight<'a>(&'a RosterFlight);

impl RosterFlight {
    pub(crate) fn acquire(&self, deadline: Instant) -> io::Result<Flight<'_>> {
        let mut held = self.held.lock().map_err(|_| io::ErrorKind::BrokenPipe)?;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
            if !*held {
                *held = true;
                return Ok(Flight(self));
            }
            held = self.released.wait_timeout(held, remaining).map_err(|_| io::ErrorKind::BrokenPipe)?.0;
        }
    }
}

impl Drop for Flight<'_> {
    fn drop(&mut self) {
        let mut held = self.0.held.lock().unwrap_or_else(|error| error.into_inner());
        *held = false;
        self.0.released.notify_all();
    }
}

pub(super) fn read_roster_batches<T: Send>(
    names: &[String], width: usize, stopped: &(impl Fn() -> bool + Sync),
    read: &(impl Fn(&str) -> Result<T, &'static str> + Sync),
) -> Result<Vec<T>, &'static str> {
    let mut rows = Vec::with_capacity(names.len());
    for batch in names.chunks(width.max(1)) {
        if stopped() { return Err("store-timeout"); }
        std::thread::scope(|scope| {
            let mut work = Vec::with_capacity(batch.len());
            let mut unavailable = false;
            for name in batch {
                if stopped() { break; }
                match std::thread::Builder::new().name("repo-readiness-row".into())
                    .spawn_scoped(scope, move || if stopped() { Err("store-timeout") } else { read(name) })
                {
                    Ok(job) => work.push(job),
                    Err(_) => { unavailable = true; break; }
                }
            }
            let mut failure = None;
            for job in work {
                match job.join().unwrap_or(Err("store-unavailable")) {
                    Ok(row) => rows.push(row),
                    Err(error) => { failure.get_or_insert(error); }
                }
            }
            failure.or_else(|| unavailable.then_some("store-unavailable")).map_or(Ok(()), Err)
        })?;
    }
    if stopped() { return Err("store-timeout"); }
    Ok(rows)
}

#[cfg(test)]
#[path = "../🧪️tests/📦️roster/🦀️.rs"]
mod tests;
