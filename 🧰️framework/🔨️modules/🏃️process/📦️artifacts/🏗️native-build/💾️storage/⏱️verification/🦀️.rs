//! ⏱️ Opt-in bounded verification diagnostics of native storage: an observer is handed explicitly to the one accepted caller (no ambient frame), phases and backends are the closed schema vocabulary, and a failing or panicking observer can neither change the native decision nor replace a primary error. Timings summarize finite inclusive wall time per backend and phase, including phases that are still active.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🔣️.json

use serde_json::Value;
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("verification schema"));

fn vocabulary(name: &str) -> Vec<String> { SCHEMA["definitions"][name]["enum"].as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect()) }

fn maximum() -> u64 { SCHEMA["definitions"]["Policy"]["const"]["maximumCounter"].as_u64().unwrap_or(u64::MAX) }

/// 🏁️ Ends one observed span; ending twice is harmless.
pub type End = Box<dyn FnOnce() + Send>;

/// 👁️ Receives the start of one phase on one backend and may return its end.
pub type Observer = Arc<dyn Fn(&str, &str) -> Option<End> + Send + Sync>;

/// 📊️ The timing of one phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing { pub started: u64, pub active: u64, pub milliseconds: u64 }

#[derive(Clone, Copy)]
struct Row { started: u64, active: u64, elapsed: f64, at: f64 }

/// 📊️ Counters by backend and phase over an injectable clock in milliseconds.
pub struct Timings { clock: Box<dyn Fn() -> f64 + Send + Sync>, rows: Mutex<BTreeMap<String, BTreeMap<String, Row>>> }

fn elapsed(row: &Row, now: f64) -> f64 { (row.elapsed + (now - row.at).max(0.0) * row.active as f64).min(maximum() as f64) }

impl Timings {
    pub fn new(clock: impl Fn() -> f64 + Send + Sync + 'static) -> Arc<Self> { Arc::new(Self { clock: Box::new(clock), rows: Mutex::new(BTreeMap::new()) }) }

    /// 🛰️ The observer that feeds these counters.
    pub fn observer(self: &Arc<Self>) -> Observer {
        let timings = self.clone();
        Arc::new(move |backend, phase| timings.start(backend, phase))
    }

    fn start(self: &Arc<Self>, backend: &str, phase: &str) -> Option<End> {
        if !vocabulary("Backend").iter().any(|row| row == backend) || !vocabulary("Phase").iter().any(|row| row == phase) { return None; }
        let now = (self.clock)();
        let mut rows = self.rows.lock().unwrap();
        let row = rows.entry(backend.to_owned()).or_default().entry(phase.to_owned()).or_insert(Row { started: 0, active: 0, elapsed: 0.0, at: now });
        row.elapsed = elapsed(row, now);
        row.at = now;
        row.started = (row.started + 1).min(maximum());
        row.active += 1;
        drop(rows);
        let (timings, backend, phase, open) = (self.clone(), backend.to_owned(), phase.to_owned(), AtomicBool::new(true));
        Some(Box::new(move || {
            if !open.swap(false, Ordering::SeqCst) { return; }
            let now = (timings.clock)();
            let mut rows = timings.rows.lock().unwrap();
            if let Some(row) = rows.get_mut(&backend).and_then(|group| group.get_mut(&phase)) { row.elapsed = elapsed(row, now); row.at = now; row.active -= 1; }
        }))
    }

    /// 📊️ Summarizes the counters by backend and phase.
    pub fn stats(&self) -> BTreeMap<String, BTreeMap<String, Timing>> {
        let now = (self.clock)();
        self.rows.lock().unwrap().iter().map(|(backend, group)| (backend.clone(), group.iter().map(|(phase, row)| (phase.clone(), Timing { started: row.started, active: row.active.min(maximum()), milliseconds: elapsed(row, now).floor() as u64 })).collect())).collect()
    }
}

/// 🛰️ The observation one accepted caller enables for one backend; closing it drops every later or deferred span.
pub struct Observation { backend: String, observer: Mutex<Option<Observer>>, closed: AtomicBool }

impl Observation {
    /// 🛰️ Enables diagnostics for a declared backend; an undeclared backend observes nothing.
    pub fn new(backend: &str, observer: Observer) -> Self {
        let declared = vocabulary("Backend").iter().any(|row| row == backend);
        Self { backend: backend.to_owned(), observer: Mutex::new(declared.then_some(observer)), closed: AtomicBool::new(false) }
    }

    /// ⏳️ Starts an opt-in span; a failing observer cannot change the decision.
    pub fn start(&self, phase: &str) -> Option<End> {
        if self.closed.load(Ordering::SeqCst) || !vocabulary("Phase").iter().any(|row| row == phase) { return None; }
        let observer = self.observer.lock().unwrap().clone()?;
        let end = catch_unwind(AssertUnwindSafe(|| observer(&self.backend, phase))).ok().flatten()?;
        Some(Box::new(move || { let _ = catch_unwind(AssertUnwindSafe(end)); }))
    }

    /// 🔍️ Observes one existing operation while preserving its result and failure.
    pub fn observe<T>(&self, phase: &str, body: impl FnOnce() -> T) -> T {
        let end = self.start(phase);
        let result = catch_unwind(AssertUnwindSafe(body));
        if let Some(end) = end { end(); }
        match result { Ok(value) => value, Err(panic) => std::panic::resume_unwind(panic) }
    }

    /// 🔒️ Ends the observation: spans that start later, even from a retained callback, are dropped.
    pub fn close(&self) { self.closed.store(true, Ordering::SeqCst); *self.observer.lock().unwrap() = None; }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
