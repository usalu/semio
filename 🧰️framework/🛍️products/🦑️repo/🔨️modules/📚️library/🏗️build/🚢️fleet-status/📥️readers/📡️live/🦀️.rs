//! 📡️ The live read model of the fleet status for a long-running view: the readers run again on the cadence of the view, the facts they publish show up while the slower readers still work, and a reader that fails or is slow keeps the last good facts of its section on screen. Never starts a process.
//!
//! @see ../🦀️.rs the readers, ../../🧬️schema/🔣️.json the facts and the policy

use super::{collect_live, ids, merge, policy, section_lines, Base, Event};
use crate::status::clock;
use semio_framework_repo_dashboard_fleet::{StatusFailure, StatusView};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::aggregate::summarize;
use semio_framework_repo_fleet_status::render::{format_summary, Surroundings};
use semio_framework_repo_fleet_status::summary::summarize_report;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// 🗣️ The languages every view of the model is rendered in, so each client picks its own.
pub const LANGUAGES: [&str; 2] = ["en", "de"];

/// 📏️ The rows a section of the summary lists, as `repo fleet status` does by default.
pub const ROWS: usize = 20;

/// ⏱️ The budget of one read of one reader, from the policy.
pub fn timeout() -> Duration { Duration::from_millis(policy()["readers"]["timeoutMilliseconds"].as_u64().unwrap_or(5000)) }

/// 🧱️ The surroundings of one refresh of `root` at `now`: the environment of this process and the flag that cancels it.
pub fn base(root: &Path, now: u64, cancelled: Arc<AtomicBool>) -> Base {
    Base { root: root.to_path_buf(), language: LANGUAGES[0].to_owned(), now, origin: None, worker_origin: None, environment: Arc::new(std::env::vars().collect()), cancelled }
}

/// 🧠️ The newest facts of every reader: the last good ones, what a running reader published so far and why a reader failed.
#[derive(Clone, Debug, Default)]
pub struct Model {
    good: BTreeMap<String, Json>,
    partial: BTreeMap<String, Json>,
    errors: BTreeMap<String, String>,
    refreshing: BTreeSet<String>,
    at_ms: u64,
    workspace: String,
    slots: context::ReaderSlots,
}

impl Model {
    /// 🆕️ A model that knows nothing yet.
    pub fn new() -> Self { Self::default() }

    /// 🚦️ Marks a refresh at `now` of the readers `only` (all when `None`); the facts of the last good read stay.
    pub fn begin(&mut self, base: &Base, only: Option<&[&str]>) {
        self.at_ms = base.now;
        self.workspace = base.root.to_string_lossy().into_owned();
        self.partial.clear();
        self.refreshing = ids().into_iter().filter(|id| only.is_none_or(|only| only.contains(id))).map(str::to_owned).collect();
    }

    /// 📥️ Takes one report of a running collection; a reader stopped by cancellation is neither good nor failed.
    pub fn apply(&mut self, event: Event<'_>, cancelled: bool) {
        match event {
            Event::Cancelled(id) => {
                self.refreshing.remove(id);
                self.partial.remove(id);
            }
            Event::Partial(id, facts) if !cancelled => { self.partial.insert(id.to_owned(), facts.clone()); }
            Event::Partial(..) => {}
            Event::Done(id, result) => {
                self.refreshing.remove(id);
                if cancelled {
                    self.partial.remove(id);
                    return;
                }
                match result {
                    Ok(facts) => { self.good.insert(id.to_owned(), facts.clone()); self.partial.remove(id); self.errors.remove(id); }
                    Err(error) => { self.errors.insert(id.to_owned(), error.chars().take(200).collect()); }
                }
            }
        }
    }

    /// 🔁️ Runs the readers once and calls `changed` with the model after every report; the readers stop early when `base.cancelled` is set.
    pub fn refresh(&mut self, base: &Base, only: Option<&[&str]>, timeout: Duration, changed: &mut dyn FnMut(&Model)) {
        self.begin(base, only);
        changed(self);
        let slots = self.slots.clone();
        collect_live(base, only, timeout, &slots, &mut |event| { self.apply(event, base.cancelled.load(Ordering::Acquire)); changed(self); });
        self.refreshing.clear();
        changed(self);
    }

    /// 🧾️ The facts in the shape `summarize` reads: per reader the last good facts, else what it published, in the order of the readers.
    pub fn facts(&self) -> Json {
        let mut facts: Vec<(String, Json)> = Vec::new();
        let mut sources = Vec::new();
        for id in ids() {
            let part = self.good.get(id).or_else(|| self.partial.get(id));
            if let Some(part) = part { merge(&mut facts, part.clone()); }
            let mut source = Json::obj().with("id", Json::from(id));
            source.set("ok", Json::Bool(!self.errors.contains_key(id) && self.good.contains_key(id)));
            if let Some(error) = self.errors.get(id) { source.set("error", Json::from(error.as_str())); }
            sources.push(source);
        }
        let mut out = Json::Obj(facts);
        out.set("version", Json::from(1_u64));
        out.set("atMs", Json::from(self.at_ms));
        out.set("workspace", Json::from(self.workspace.as_str()));
        out.set("sources", Json::Arr(sources));
        out
    }

    /// 🪟️ What a view shows: the summary lines in every language, the readers still running and the readers whose last read failed.
    pub fn view(&self) -> StatusView {
        let facts = self.facts();
        let around = Surroundings { clock: &clock::clock, section: &section_lines };
        let lines = LANGUAGES.iter().map(|language| {
            let summary = summarize_report(&summarize(&facts, language), ROWS);
            ((*language).to_owned(), format_summary(language, &summary, &around))
        }).collect();
        let failed = self.errors.iter().map(|(id, error)| StatusFailure { id: id.clone(), error: error.clone() }).collect();
        StatusView { at_ms: self.at_ms, lines, refreshing: self.refreshing.iter().cloned().collect(), failed }
    }
}
