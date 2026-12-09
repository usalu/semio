//! 🔌️ The context of the native fleet status readers: what one reader may use from its surroundings, what a run shares between its readers and the bounded concurrent collection of any set of readers.
//!
//! @see ../🦀️.rs the readers and their runner, ../🟦️.ts the TypeScript twin and oracle

#![cfg_attr(windows, feature(windows_by_handle))]

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::text::{fill, policy};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[path = "🧭️native/🦀️.rs"]
pub mod native;
#[path = "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🦀️.rs"]
pub mod host_capacity;

/// 🚪️ The resolved and gated fleet store of one run: probed once, shared by every reader of the shared store.
type Gate = OnceLock<Result<Option<PathBuf>, String>>;

/// 🔌️ What one reader may use from its surroundings.
#[derive(Clone)]
pub struct Context {
    pub root: PathBuf,
    pub language: String,
    pub now: u64,
    pub origin: Option<String>,
    pub worker_origin: Option<String>,
    pub deadline: Instant,
    environment: Arc<BTreeMap<String, String>>,
    cancelled: Arc<AtomicBool>,
    run_cancelled: Arc<AtomicBool>,
    gate: Arc<Gate>,
    partial: Arc<Mutex<Option<Json>>>,
}

impl Context {
    /// 🌱️ The context of one reader that works for a run until its deadline, with a store gate of its own.
    pub fn new(base: &Base, deadline: Instant) -> Self {
        Self {
            root: base.root.clone(), language: base.language.clone(), now: base.now, origin: base.origin.clone(), worker_origin: base.worker_origin.clone(),
            deadline, environment: base.environment.clone(), cancelled: Arc::default(), run_cancelled: base.cancelled.clone(), gate: Arc::default(), partial: Arc::default(),
        }
    }

    pub fn env(&self, name: &str) -> Option<String> { self.environment.get(name).cloned() }

    pub fn cancelled(&self) -> bool { self.cancelled.load(Ordering::Relaxed) || self.run_cancelled.load(Ordering::Relaxed) }

    pub fn remaining(&self) -> Duration { self.deadline.saturating_duration_since(Instant::now()) }

    pub fn publish(&self, facts: Json) { if !self.cancelled() { *self.partial.lock().expect("partial facts") = Some(facts); } }

    pub fn timeout(&self) -> String { fill(&self.language, "error.timeout", &[("seconds", (policy()["readers"]["timeoutMilliseconds"].as_f64().unwrap_or(5000.0) / 1000.0).to_string())]) }

    /// 🗄️ The fleet store behind the gate: `None` without a store, the root while it answers, the reason in the chosen language when it holds its opens or does not answer.
    pub fn store(&self) -> Result<Option<PathBuf>, String> {
        self.gate.get_or_init(|| {
            let env = |name: &str| self.env(name);
            let Some(store) = native::store_root(&self.root, &env) else { return Ok(None) };
            let cancelled = || self.run_cancelled.load(Ordering::Relaxed);
            let access = native::store_gate::probe_observed(&store, Some(&cancelled));
            if access == "ok" { return Ok(Some(store)); }
            Err(native::store_gate::skip(access)[self.language.as_str()].as_str().unwrap_or("?").to_owned())
        }).clone()
    }
}

/// 🧱️ What a run shares between its readers.
#[derive(Clone)]
pub struct Base {
    pub root: PathBuf,
    pub language: String,
    pub now: u64,
    pub origin: Option<String>,
    pub worker_origin: Option<String>,
    pub environment: Arc<BTreeMap<String, String>>,
    pub cancelled: Arc<AtomicBool>,
}

/// 📥️ One reader: the facts of its section from its context, or why it failed.
pub type Reader = fn(&Context) -> Result<Json, String>;

pub fn merge(into: &mut Vec<(String, Json)>, part: Json) {
    for (key, value) in part.entries() {
        match into.iter_mut().find(|(name, _)| name == key) { Some(slot) => slot.1 = value.clone(), None => into.push((key.clone(), value.clone())) }
    }
}

/// 📡️ What a running collection reports to its observer: the facts a reader published while it works, and its outcome once it ends.
pub enum Event<'a> {
    Partial(&'a str, &'a Json),
    Done(&'a str, &'a Result<Json, String>),
}

/// 🧺️ Runs the given readers at once, each with its own budget (a summary gives the readers of the shared store only `interactiveMilliseconds`), and merges what they returned into the facts; a reader that fails, panics or misses its budget is a failed source, never a failed command.
pub fn collect(readers: &[(&'static str, Reader)], base: &Base, only: Option<&[&str]>, interactive: bool, timeout: Duration) -> Json { collect_observed(readers, base, only, interactive, timeout, &mut |_| {}) }

/// 🔭️ Like `collect`, telling `observe` about the facts a reader publishes and about every outcome as it happens, so a view fills in while the slower readers still run; setting `Base::cancelled` ends the readers early.
pub fn collect_observed(readers: &[(&'static str, Reader)], base: &Base, only: Option<&[&str]>, interactive: bool, timeout: Duration, observe: &mut dyn FnMut(Event<'_>)) -> Json {
    let settings = &policy()["readers"];
    let interactive_readers: Vec<&str> = settings["interactiveReaders"].as_array().map(|ids| ids.iter().filter_map(|id| id.as_str()).collect()).unwrap_or_default();
    let interactive_budget = Duration::from_millis(settings["interactiveMilliseconds"].as_u64().unwrap_or(400));
    let started = Instant::now();
    let gate: Arc<Gate> = Arc::default();
    let chosen: Vec<(&str, Reader)> = readers.iter().copied().filter(|(id, _)| only.is_none_or(|only| only.contains(id))).collect();
    let (send, receive) = channel();
    let mut running: Vec<(usize, Instant, Context, bool, Duration)> = Vec::new();
    for (index, (id, reader)) in chosen.iter().enumerate() {
        let budgeted = interactive && interactive_readers.contains(id) && interactive_budget < timeout;
        let limit = if budgeted { interactive_budget } else { timeout };
        let mut context = Context::new(base, started + limit);
        context.gate = gate.clone();
        running.push((index, Instant::now(), context.clone(), budgeted, limit));
        let (send, reader) = (send.clone(), *reader);
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reader(&context))).unwrap_or_else(|_| Err("reader panicked".to_owned()));
            let _ = send.send((index, result));
        });
    }
    drop(send);
    let mut outcome: Vec<Option<(Result<Json, String>, u128)>> = chosen.iter().map(|_| None).collect();
    let mut told: Vec<bool> = chosen.iter().map(|_| false).collect();
    let mut shown: Vec<Option<Json>> = chosen.iter().map(|_| None).collect();
    let tick = Duration::from_millis(settings["observeMilliseconds"].as_u64().unwrap_or(50));
    while outcome.iter().any(Option::is_none) {
        let next = running.iter().filter(|row| outcome[row.0].is_none()).map(|row| started + row.4).min().expect("a reader is pending");
        let waited = receive.recv_timeout(next.saturating_duration_since(Instant::now()).min(tick));
        match &waited {
            Ok((index, result)) => { if outcome[*index].is_none() { outcome[*index] = Some((result.clone(), running[*index].1.elapsed().as_millis())); } }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                let (now, closed) = (Instant::now(), matches!(waited, Err(RecvTimeoutError::Disconnected)));
                for (index, at, context, budgeted, limit) in &running {
                    if outcome[*index].is_some() || started + *limit > now && !closed { continue; }
                    context.cancelled.store(true, Ordering::Relaxed);
                    let key = if *budgeted { "error.budget" } else { "error.timeout" };
                    let message = fill(&base.language, key, &[("seconds", (limit.as_secs_f64()).to_string())]);
                    outcome[*index] = Some((Err(message), at.elapsed().as_millis()));
                }
            }
        }
        for (index, (id, _)) in chosen.iter().enumerate() {
            if told[index] { continue; }
            match &outcome[index] {
                Some((result, _)) => { told[index] = true; observe(Event::Done(id, result)); }
                None => {
                    let published = running[index].2.partial.lock().expect("partial facts").clone();
                    if let Some(part) = published.filter(|part| shown[index].as_ref() != Some(part)) { observe(Event::Partial(id, &part)); shown[index] = Some(part); }
                }
            }
        }
    }
    let mut facts: Vec<(String, Json)> = Vec::new();
    let mut sources = Vec::new();
    for (index, (id, _)) in chosen.iter().enumerate() {
        let (result, milliseconds) = outcome[index].take().expect("reader outcome");
        let published = running[index].2.partial.lock().expect("partial facts").take();
        let mut source = Json::obj().with("id", Json::from(*id));
        match result {
            Ok(part) => { merge(&mut facts, part); source.set("ok", Json::Bool(true)); source.set("milliseconds", Json::from(milliseconds as u64)); }
            Err(error) => {
                if let Some(part) = published { merge(&mut facts, part); }
                source.set("ok", Json::Bool(false));
                source.set("milliseconds", Json::from(milliseconds as u64));
                source.set("error", Json::from(error.chars().take(200).collect::<String>()));
            }
        }
        sources.push(source);
    }
    let mut out = Json::Obj(facts);
    out.set("version", Json::from(1_u64));
    out.set("atMs", Json::from(base.now));
    out.set("workspace", Json::from(base.root.to_string_lossy().into_owned()));
    out.set("sources", Json::Arr(sources));
    out
}
