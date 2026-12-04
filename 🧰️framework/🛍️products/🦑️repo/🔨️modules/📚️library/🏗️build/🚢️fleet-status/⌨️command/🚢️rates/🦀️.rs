//! 🚢️ The trailing-window totals from each origin's published counters.

use super::{duration, policy, session_store, store_gate, text};
use semio_framework_process_metrics::{metric_window_totals_with, RingInput};
use super::observations;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, LazyLock};
use std::time::{Duration, Instant};

static CATALOGUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json")).expect("metrics catalogue"));

type Metrics = BTreeMap<String, Vec<i64>>;


pub(super) struct Section {
    windows: Vec<u64>,
    origins: BTreeMap<String, Metrics>,
}

impl Section {
    fn new() -> Self {
        Self { windows: session_store::rows(&policy()["rates"]["windowsSeconds"]).iter().filter_map(Value::as_u64).collect(), origins: BTreeMap::new() }
    }

    fn fleet(&self) -> Metrics {
        let mut totals: Metrics = BTreeMap::new();
        for row in self.origins.values() {
            for (id, counts) in row {
                let windows = totals.entry(id.clone()).or_insert_with(|| vec![0; self.windows.len()]);
                for (sum, count) in windows.iter_mut().zip(counts) { *sum = sum.saturating_add(*count); }
            }
        }
        totals
    }

    pub(super) fn value(&self) -> Value {
        json!({"windowsSeconds":self.windows,"origins":self.origins,"fleet":self.fleet()})
    }

    pub(super) fn render(&self, language: &str) -> String {
        let fleet = self.fleet();
        if fleet.is_empty() { return String::new(); }
        let windows = self.windows.iter().map(|seconds| duration(language, *seconds)).collect::<Vec<_>>().join(" / ");
        let mut lines = vec![text(language, "rates", &[("windows", &windows)])];
        for id in session_store::rows(&policy()["rates"]["metrics"]).iter().filter_map(Value::as_str) {
            let Some(values) = fleet.get(id).filter(|values| values.iter().any(|value| *value > 0)) else { continue; };
            let label = session_store::rows(&CATALOGUE["metrics"]).iter().find(|metric| metric["id"] == id)
                .and_then(|metric| metric["label"][language].as_str()).unwrap_or(id);
            let origins = self.origins.values().filter(|row| row.contains_key(id)).count().to_string();
            let values = values.iter().map(i64::to_string).collect::<Vec<_>>().join(" / ");
            lines.push(text(language, "rates.row", &[("label", label), ("values", &values), ("origins", &origins)]));
        }
        lines.join("\n") + "\n"
    }
}

fn valid_origin(name: &str) -> bool {
    name.len() <= 64 && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name.bytes().all(|value| value.is_ascii_lowercase() || value.is_ascii_digit() || value == b'-')
}

enum Reading {
    Origin(String, Option<Metrics>),
    Failed(&'static str),
    Complete,
}

fn limit(key: &str) -> usize {
    super::SCHEMA["definitions"]["NativeRatesReadPolicy"]["const"][key].as_u64().expect("native rates policy limit") as usize
}

fn origins(base: &std::path::Path) -> io::Result<(Vec<String>, bool)> {
    let (mut names, listed) = match semio_framework_repo_dashboard_fleet::store::origin_names(base, limit("maximumEntries"), valid_origin) {
        Ok(observed) => observed,
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), true),
        Err(error) => return Err(error),
    };
    let complete = listed && names.len() <= limit("maximumOrigins");
    names.truncate(limit("maximumOrigins"));
    Ok((names, complete))
}

fn metrics() -> Vec<String> {
    session_store::rows(&policy()["rates"]["metrics"]).iter().filter_map(Value::as_str).map(str::to_owned).collect()
}

fn read_origins(base: PathBuf, names: Vec<String>, now: u64, windows: Vec<u64>, cache: Option<PathBuf>) -> mpsc::Receiver<(String, Option<Metrics>, bool)> {
    let metrics = metrics();
    let origins = names.into_iter().enumerate().collect();
    super::read_parallel(origins, limit("parallelism"), move |(slot, name)| {
        let mut reused = false;
        let totals = metric_window_totals_with(&base.join(name).join("metrics"), &metrics, now, &windows,
            |path, tier| {
                let eligible = tier as usize == limit("witnessTier") && *slot < limit("maximumWitnessSlots");
                let observed = observations::open(path, cache.as_deref().filter(|_| eligible), *slot, limit("maximumWitnessBytes") as u64)?;
                reused |= observed.reused;
                Ok(match observed.extent {
                    Some(length) => RingInput::from_observation(observed.file, length),
                    None => observed.file.into(),
                })
            }).ok();
        (name.clone(), totals, reused)
    })
}

pub(super) fn collect(store: PathBuf, now: u64, workspace: Option<PathBuf>, send: mpsc::Sender<Value>) -> io::Result<()> {
    let base = store.join("v1").join("origins");
    let (names, complete) = origins(&base)?;
    let cache = workspace.as_deref().and_then(|workspace| super::observation_directory(workspace, &store, "mr", limit("maximumWitnessSlots")));
    let recording = cache.is_some();
    for (name, totals, reused) in read_origins(base, names, now, Section::new().windows, cache) {
        let mut frame = json!({"type":"origin","origin":name,"totals":totals});
        if recording { frame["reusedMinuteRing"] = reused.into(); }
        if send.send(frame).is_err() { return Ok(()); }
    }
    let _ = send.send(json!({"type":"complete","complete":complete}));
    Ok(())
}

pub(super) fn read(workspace: &Path, store_root: impl FnOnce() -> Option<PathBuf> + Send + 'static, language: &str) -> (Option<Section>, Option<String>) {
    let policy = policy();
    let duration = Duration::from_millis(policy["readers"]["timeoutMilliseconds"].as_u64().expect("status reader timeout"));
    let deadline = Instant::now() + duration;
    let (writer, reader) = mpsc::channel();
    let mut section = Section::new();
    let windows = section.windows.clone();
    let workspace = workspace.to_owned();
    let worker = std::thread::Builder::new().name("fleet-rates".into()).spawn(move || {
        let Some(store) = store_root() else {
            let _ = writer.send(Reading::Complete);
            return;
        };
        let access = store_gate::probe(&store);
        if access != "ok" {
            let _ = writer.send(Reading::Failed(access));
            return;
        }
        let root = store.join("v1").join("origins");
        let Ok((names, complete)) = origins(&root) else { return; };
        let cache = super::observation_directory(&workspace, &store, "mr", limit("maximumWitnessSlots"));
        let results = read_origins(root, names, session_store::now(), windows, cache);
        loop {
            match results.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok((name, totals, _)) => {
                    if writer.send(Reading::Origin(name, totals)).is_err() { return; }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) if complete => {
                    let _ = writer.send(Reading::Complete);
                    return;
                }
                Err(_) => return,
            }
        }
    });
    let mut sampled = false;
    let timed_out = || text(language, "error.timeout", &[("seconds", &duration.as_secs().to_string())]);
    if worker.is_err() { return (None, Some(timed_out())); }
    while let Ok(message) = reader.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        match message {
            Reading::Origin(name, totals) => { sampled = true; if let Some(totals) = totals { section.origins.insert(name, totals); } }
            Reading::Failed(access) => {
                let skip = store_gate::skip(access);
                return (None, skip[language].as_str().map(str::to_owned));
            }
            Reading::Complete => return ((!section.origins.is_empty()).then_some(section), None),
        }
    }
    (sampled.then_some(section), Some(timed_out()))
}
