//! 🗃️ Local read model of the claim journals: one snapshot per source folder, keyed by the event file names already read,
//! so a warm read lists the folders and fetches only the new events. Reads are bounded in parallelism and time,
//! cancellable, skip events older than the retention and, when the store does not answer, replay the snapshot.
//! See `../🧬️schema/🔣️.json` (`Policy`).

use super::{limit, Event, Unsupported};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// 🎛️ What a caller observes while a read runs: the clock, the cancellation and the progress of the event fetch.
pub struct Query<'a> {
    pub now: u64,
    pub cancelled: &'a dyn Fn() -> bool,
    pub progress: &'a dyn Fn(usize, usize),
}

/// 🩺️ How complete a read was; every field zero or false means the journals were read completely and freshly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub pending: usize,
    pub unlisted: usize,
    pub offline: bool,
    pub interrupted: bool,
    pub fetched: usize,
    pub age: Option<u64>,
}

impl Status {
    pub fn fresh(&self) -> bool { self.pending == 0 && self.unlisted == 0 && !self.offline && !self.interrupted }
}

#[derive(Default)]
struct Source {
    checked: u64,
    files: BTreeMap<String, Option<Value>>,
}

fn stamp(name: &str) -> Option<u64> { name.split('-').next()?.parse().ok() }

fn current(name: &str, cutoff: u64) -> bool { stamp(name).is_none_or(|at| at >= cutoff) }


type FetchJob = (String, PathBuf, String);

fn file_id(name: &str) -> &str { name.rsplit_once('-').map_or(name, |(_, id)| id) }

fn newest_first(left: &str, right: &str) -> std::cmp::Ordering {
    stamp(right).unwrap_or(u64::MAX).cmp(&stamp(left).unwrap_or(u64::MAX))
        .then_with(|| file_id(right).cmp(file_id(left)))
        .then_with(|| left.cmp(right))
}

fn cached_count(sources: &BTreeMap<String, Source>) -> usize {
    sources.values().map(|source| source.files.len()).sum()
}

fn cached_files(sources: &BTreeMap<String, Source>) -> impl Iterator<Item = (&str, &str)> {
    sources.iter().flat_map(|(source, values)| values.files.keys().map(move |file| (source.as_str(), file.as_str())))
}

fn bound_fetches(sources: &BTreeMap<String, Source>, mut jobs: Vec<FetchJob>, maximum: usize) -> (Vec<FetchJob>, usize) {
    jobs.sort_unstable_by(|left, right| newest_first(&left.2, &right.2).then_with(|| left.0.cmp(&right.0)));
    let omitted = (cached_count(sources) + jobs.len()).saturating_sub(maximum);
    if omitted == 0 { return (jobs, 0); }

    let mut ranked: Vec<_> = cached_files(sources).map(|(source, file)| (source, file, None))
        .chain(jobs.iter().enumerate().map(|(index, (source, _, file))| (source.as_str(), file.as_str(), Some(index))))
        .collect();
    ranked.sort_unstable_by(|left, right| newest_first(left.1, right.1).then_with(|| left.0.cmp(right.0)));
    let selected: BTreeSet<_> = ranked.into_iter().take(maximum).filter_map(|(_, _, index)| index).collect();
    (jobs.into_iter().enumerate().filter_map(|(index, job)| selected.contains(&index).then_some(job)).collect(), omitted)
}

fn trim_snapshot(sources: &mut BTreeMap<String, Source>, maximum: usize) {
    if cached_count(sources) <= maximum { return; }
    let mut ranked: Vec<_> = cached_files(sources).collect();
    ranked.sort_unstable_by(|left, right| newest_first(left.1, right.1).then_with(|| left.0.cmp(right.0)));
    let omitted: Vec<_> = ranked.into_iter().skip(maximum).map(|(source, file)| (source.to_owned(), file.to_owned())).collect();
    for (source, file) in omitted {
        if let Some(source) = sources.get_mut(&source) { source.files.remove(&file); }
    }
}

fn load(file: &Path) -> BTreeMap<String, Source> {
    let value: Value = fs::read(file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    if value["version"] != 1 { return BTreeMap::new(); }
    value["sources"].as_object().into_iter().flatten().map(|(path, source)| {
        let files = source["files"].as_object().into_iter().flatten().map(|(name, event)| (name.clone(), (!event.is_null()).then(|| event.clone()))).collect();
        (path.clone(), Source { checked: source["checkedAtMs"].as_u64().unwrap_or(0), files })
    }).collect()
}

fn save(file: &Path, sources: &BTreeMap<String, Source>) -> io::Result<()> {
    let rows: serde_json::Map<String, Value> = sources.iter().map(|(path, source)| {
        let files: serde_json::Map<String, Value> = source.files.iter().map(|(name, event)| (name.clone(), event.clone().unwrap_or(Value::Null))).collect();
        (path.clone(), json!({"checkedAtMs":source.checked,"files":files}))
    }).collect();
    let directory = file.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(directory)?;
    let temporary = directory.join(format!(".{}.{}.tmp", std::process::id(), file.file_name().map(|name| name.to_string_lossy()).unwrap_or_default()));
    let result = fs::write(&temporary, json!({"version":1,"sources":rows}).to_string()).and_then(|()| fs::rename(&temporary, file));
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

/// 🧵️ Runs the jobs on a bounded pool and returns what finished before the deadline or the cancellation; abandoned
/// jobs are never started, a worker blocked in the filesystem is left behind instead of awaited.
pub fn gather<J: Send + 'static, R: Send + 'static>(
    jobs: Vec<J>, deadline: Instant, query: &Query<'_>, report: bool, work: impl Fn(J) -> R + Send + Sync + 'static,
) -> (Vec<R>, bool) {
    let total = jobs.len();
    let queue = Arc::new(Mutex::new(VecDeque::from(jobs)));
    let stop = Arc::new(AtomicBool::new(false));
    let work = Arc::new(work);
    let (sender, receiver) = mpsc::channel();
    for _ in 0..(limit("readConcurrency") as usize).min(total) {
        let (queue, stop, work, sender) = (Arc::clone(&queue), Arc::clone(&stop), Arc::clone(&work), sender.clone());
        let spawned = std::thread::Builder::new().name("claim-read".into()).spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let Some(job) = queue.lock().ok().and_then(|mut jobs| jobs.pop_front()) else { break; };
                if sender.send(work(job)).is_err() { break; }
            }
        });
        if spawned.is_err() { break; }
    }
    drop(sender);
    let mut results = Vec::with_capacity(total);
    while results.len() < total {
        if (query.cancelled)() || Instant::now() >= deadline { break; }
        match receiver.recv_timeout(Duration::from_millis(25)) {
            Ok(result) => { results.push(result); if report { (query.progress)(results.len(), total); } }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    stop.store(true, Ordering::Relaxed);
    let complete = results.len() == total;
    (results, complete)
}

pub(super) fn collect_names(
    entries: impl IntoIterator<Item = io::Result<std::ffi::OsString>>, cutoff: u64,
) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in entries {
        let Ok(name) = entry?.into_string() else { continue; };
        if super::is_journal_file(Path::new(&name)) && current(&name, cutoff) {
            names.push(name);
        }
    }
    Ok(names)
}

fn names(directory: &Path, cutoff: u64) -> io::Result<Vec<String>> {
    match fs::read_dir(directory) {
        Ok(entries) => collect_names(entries.map(|entry| entry.map(|entry| entry.file_name())), cutoff),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

enum Fetched {
    Event(Value),
    Skipped,
    Unavailable,
    Unsupported,
}

fn fetch(path: &Path) -> Fetched {
    let maximum = limit("maximumEventBytes");
    let mut bytes = Vec::new();
    if File::open(path).and_then(|file| file.take(maximum + 1).read_to_end(&mut bytes)).is_err() { return Fetched::Unavailable; }
    if bytes.len() as u64 > maximum { return Fetched::Skipped; }
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => match Event::parse(&value) {
            Ok(Some(_)) => Fetched::Event(value),
            Ok(None) => Fetched::Skipped,
            Err(Unsupported) => Fetched::Unsupported,
        },
        Err(error) if error.to_string().contains("surrogate") => Fetched::Unsupported,
        Err(_) => Fetched::Skipped,
    }
}

/// 📖️ Reads the events of the `listed` folders through the snapshot at `model`; with `replay` the other folders of the
/// snapshot are answered from it without touching the store, `offline` only records that the store was not asked.
pub fn observe(
    model: Option<&Path>, listed: Vec<PathBuf>, replay: bool, offline: bool, query: &Query<'_>,
) -> Result<(Vec<Event>, Status), Unsupported> {
    observe_window(model, listed, replay, offline, query, limit("maximumEvents") as usize)
}

pub(super) fn observe_window(
    model: Option<&Path>, listed: Vec<PathBuf>, replay: bool, offline: bool, query: &Query<'_>, maximum: usize,
) -> Result<(Vec<Event>, Status), Unsupported> {
    let deadline = Instant::now() + Duration::from_millis(limit("readDeadlineMilliseconds"));
    let cutoff = query.now.saturating_sub(limit("retentionMilliseconds"));
    let key = |path: &Path| path.to_string_lossy().into_owned();
    let wanted: BTreeSet<String> = listed.iter().map(|path| key(path)).collect();
    let mut sources = model.map(load).unwrap_or_default();
    let known: BTreeMap<String, BTreeSet<String>> = sources.iter().map(|(path, source)| (path.clone(), source.files.keys().cloned().collect())).collect();
    let mut status = Status { offline, ..Status::default() };
    let (listings, _) = gather(listed, deadline, query, false, move |path| { let names = names(&path, cutoff).ok(); (path, names) });
    let mut answered = BTreeSet::new();
    let mut jobs = Vec::new();
    for (path, names) in listings {
        let Some(names) = names else { continue; };
        let name = key(&path);
        if !answered.insert(name.clone()) { continue; }
        let source = sources.entry(name.clone()).or_default();
        let present: BTreeSet<_> = names.iter().cloned().collect();
        source.files.retain(|file, _| present.contains(file));
        source.checked = query.now;
        jobs.extend(names.into_iter().filter(|file| !source.files.contains_key(file)).map(|file| (name.clone(), path.join(&file), file)));
    }
    let mut unverified = Vec::new();
    for name in &wanted {
        if !answered.contains(name) {
            status.unlisted += 1;
            if let Some(source) = sources.get(name) { unverified.push(source.checked); }
        }
    }
    if replay {
        unverified.extend(sources.iter().filter(|(name, _)| !wanted.contains(*name)).map(|(_, source)| source.checked));
    } else {
        sources.retain(|name, _| wanted.contains(name));
    }
    for source in sources.values_mut() { source.files.retain(|file, _| current(file, cutoff)); }
    let (jobs, omitted) = bound_fetches(&sources, jobs, maximum);
    let total = jobs.len();
    let (fetched, complete) = gather(jobs, deadline, query, true, |(name, path, file)| { let result = fetch(&path); (name, file, result) });
    status.pending = omitted + total - fetched.len();
    status.interrupted = !complete && (query.cancelled)();
    for (name, file, result) in fetched {
        let source = sources.entry(name).or_default();
        match result {
            Fetched::Event(value) => { source.files.insert(file, Some(value)); status.fetched += 1; }
            Fetched::Skipped => { source.files.insert(file, None); status.fetched += 1; }
            Fetched::Unavailable => status.pending += 1,
            Fetched::Unsupported => return Err(Unsupported),
        }
    }
    trim_snapshot(&mut sources, maximum);
    if let Some(file) = model {
        let changed = sources.len() != known.len() || sources.iter().any(|(name, source)| {
            known.get(name).is_none_or(|files| files.len() != source.files.len() || !source.files.keys().all(|file| files.contains(file)))
        });
        let aged = fs::metadata(file).and_then(|meta| meta.modified()).ok().and_then(|time| time.elapsed().ok())
            .is_none_or(|age| age >= Duration::from_millis(limit("modelRefreshMilliseconds")));
        if changed || aged { let _ = save(file, &sources); }
    }
    status.age = unverified.into_iter().min().map(|checked| query.now.saturating_sub(checked));
    let mut events = Vec::new();
    for (name, source) in &sources {
        if !replay && !wanted.contains(name) { continue; }
        for (file, value) in &source.files {
            if !current(file, cutoff) { continue; }
            if let Some(event) = value.as_ref().map(Event::parse).transpose()?.flatten() { events.push(event); }
        }
    }
    events.sort_by(|left, right| right.at.cmp(&left.at).then_with(|| right.id.cmp(&left.id)));
    events.truncate(maximum);
    Ok((events, status))
}
