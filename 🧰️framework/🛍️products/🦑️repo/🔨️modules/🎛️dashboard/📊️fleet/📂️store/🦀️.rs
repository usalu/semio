//! 📂️ The reader of the shared store: it turns `origins/<origin>/…` into the rows and the drill-down of a snapshot. Nothing
//! here writes or waits for a lock. Missing publications leave their metric or readiness values empty.
//! A failed readiness observation cannot replace a complete fleet snapshot.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🔣️.json
//! @see 🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🦀️.rs

use super::model::{group_table, overview_ids, Detail, Freshness, Group, HostName, Point, Policy, Ready, Request, Row, Scope, Series, SeriesKind, Snapshot, StoreState, Totals, WorkerDiagnosis};
use super::{journal_observations, readiness};
use semio_framework_process_metrics::{read_available_series, ring_tiers, Point as RingPoint};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, OnceLock};

const CATALOGUE: &str = include_str!("../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json");
const MAXIMUM_FILE_BYTES: u64 = 1 << 20;
const PRODUCTION_TIER_MS: [u64; 5] = [1000, 10_000, 60_000, 600_000, 3_600_000];

#[derive(Deserialize)]
struct CatalogueRow {
    id: String,
    kind: String,
    unit: String,
    scope: String,
    source: String,
    #[serde(default)]
    platforms: Vec<String>,
    label: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Catalogue {
    metrics: Vec<CatalogueRow>,
}

fn catalogue() -> &'static BTreeMap<String, CatalogueRow> {
    static ROWS: OnceLock<BTreeMap<String, CatalogueRow>> = OnceLock::new();
    ROWS.get_or_init(|| serde_json::from_str::<Catalogue>(CATALOGUE).expect("the metrics catalogue is closed").metrics.into_iter().map(|row| (row.id.clone(), row)).collect())
}

/// 🏷️ The label of a metric in `language` from the metrics catalogue, if the catalogue knows the metric.
pub fn metric_label(id: &str, language: &str) -> Option<&'static str> {
    catalogue().get(id).and_then(|row| row.label.get(language)).map(String::as_str)
}

/// 📏️ The unit a metric of the catalogue is measured in.
pub fn metric_unit(id: &str) -> Option<&'static str> {
    catalogue().get(id).map(|row| row.unit.as_str())
}

/// 🌐️ Whether the catalogue says a metric is measured per origin or once for the fleet.
pub fn metric_scope(id: &str) -> Option<Scope> {
    catalogue().get(id).map(|row| if row.scope == "fleet" { Scope::Fleet } else { Scope::Origin })
}

/// 🧭️ Whether a machine of `platform` (`darwin`/`macos`, `linux`, `win32`/`windows`) can measure a metric at all: the catalogue lists `platforms` only for a metric that some platform has no source for, so an absent series there is `n/a`, not a gap. A metric the catalogue does not know counts as supported.
pub fn metric_supported(id: &str, platform: &str) -> bool {
    let name = match platform { "macos" => "darwin", "windows" => "win32", other => other };
    catalogue().get(id).is_none_or(|row| row.platforms.is_empty() || row.platforms.iter().any(|listed| listed == name))
}

/// 🗄️ Where the origins of the fleet publish: the explicit store root, else the `storeRoot` that `<state>/f/machine.json` of this machine names, below `v1/origins`.
/// `state` is the declared machine state directory (it stands for `<workspace>/.cache`), `None` keeps the state in the workspace.
pub fn origins_directory(workspace: &Path, explicit: Option<&str>, state: Option<&Path>) -> Option<PathBuf> {
    let named = explicit.filter(|root| !root.is_empty()).map(PathBuf::from).or_else(|| {
        let machine = state.map_or_else(|| workspace.join(".cache"), Path::to_path_buf).join("f").join("machine.json");
        let value: serde_json::Value = serde_json::from_slice(&read_small(&machine)?).ok()?;
        value.get("storeRoot")?.as_str().filter(|root| !root.is_empty()).map(PathBuf::from)
    })?;
    Some(named.join("v1").join("origins"))
}

/// 📄️ Reads a bounded record from a regular file, even if it grows while being read.
pub fn read_record(path: &Path, maximum: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > maximum { return None; }
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(maximum.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= maximum).then_some(bytes)
}

fn read_small(path: &Path) -> Option<Vec<u8>> {
    read_record(path, MAXIMUM_FILE_BYTES)
}

/// 🗂️ Lists physical origin directories with the caller's naming and scan limits.
pub fn origin_names(origins: &Path, limit: usize, accept: impl Fn(&str) -> bool) -> std::io::Result<(Vec<String>, bool)> {
    let mut names = Vec::new();
    let mut complete = true;
    for (index, entry) in std::fs::read_dir(origins)?.enumerate() {
        if index == limit { complete = false; break; }
        let Ok(entry) = entry else { complete = false; continue };
        let Ok(name) = entry.file_name().into_string() else { continue };
        if !accept(&name) { continue; }
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => names.push(name),
            Ok(_) => {},
            Err(_) => complete = false,
        }
    }
    names.sort_unstable();
    Ok((names, complete))
}

fn read_json(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_slice(&read_small(path)?).ok()
}

fn round(value: f64) -> f64 {
    let scale = 10f64.powi(Policy::get().decimals as i32);
    (value * scale).round() / scale
}

fn ready_of(value: &serde_json::Value) -> Option<Ready> {
    let text = |key: &str| value.get(key).and_then(|found| found.as_str()).map(str::to_string);
    let number = |key: &str| value.get(key).and_then(serde_json::Value::as_u64);
    let refusal = match value.get("refusal") {
        Some(serde_json::Value::String(code)) => Some(code.clone()),
        Some(serde_json::Value::Object(map)) => map.get("code").and_then(|code| code.as_str()).map(str::to_string),
        _ => None,
    };
    Some(Ready {
        state: text("state")?,
        ready: value.get("ready")?.as_bool()?,
        stage: text("stage"),
        stage_index: number("stageIndex").unwrap_or(0),
        stage_count: number("stageCount").unwrap_or(0),
        updated_ms: number("updatedMs")?,
        beat_ms: number("beatMilliseconds").unwrap_or(Policy::get().default_beat_ms),
        platform: text("platform"),
        refusal,
    })
}

fn host_name_of(origin: &Path) -> (HostName, u32) {
    let Some(value) = read_json(&origin.join("addresses.json")) else { return (HostName::Unknown, 0) };
    let advertise = value.get("advertise");
    let enabled = advertise.and_then(|found| found.get("enabled")).and_then(serde_json::Value::as_bool).unwrap_or(true);
    let duplicates = advertise.and_then(|found| found.get("duplicates")).and_then(|found| found.as_array()).map_or(0, Vec::len) as u32;
    (if enabled && duplicates == 0 { HostName::Ok } else { HostName::Warning }, duplicates)
}

fn memory_percent_from_record(origin: &Path) -> Option<f64> {
    let value = read_json(&origin.join("memory.json"))?;
    let host = value.get("host")?;
    let total = host.get("totalMegabytes")?.as_f64()?;
    let available = host.get("availableMegabytes")?.as_f64()?;
    (total > 0.0).then(|| round(((total - available) / total * 100.0).clamp(0.0, 100.0)))
}

struct Samples {
    tier_ms: Vec<u64>,
    series: BTreeMap<String, Vec<RingPoint>>,
}

impl Samples {
    fn merge(&mut self, other: Samples) {
        if self.tier_ms.len() < other.tier_ms.len() { self.tier_ms.resize(other.tier_ms.len(), 0); }
        for (index, width) in other.tier_ms.into_iter().enumerate() { self.tier_ms[index] = self.tier_ms[index].max(width); }
        self.series.extend(other.series);
    }

    fn bucket_ms(&self, point: &RingPoint) -> u64 {
        self.tier_ms.get(usize::from(point.tier)).copied().filter(|width| *width > 0).unwrap_or_else(|| PRODUCTION_TIER_MS.get(usize::from(point.tier)).copied().unwrap_or(point.width.max(1)))
    }

    fn rows(&self, id: &str, kind: SeriesKind) -> Vec<Bucket> {
        self.series.get(id).map_or_else(Vec::new, |points| {
            points.iter().filter(|point| point.count > 0).map(|point| {
                let mean = point.sum / f64::from(point.count);
                if kind == SeriesKind::Counter {
                    let rate = point.sum / self.bucket_ms(point) as f64 * 60_000.0;
                    Bucket { start: point.start, width: point.width, tier: point.tier, min: rate, max: rate, mean: rate, last: rate }
                } else {
                    Bucket { start: point.start, width: point.width, tier: point.tier, min: point.min, max: point.max, mean, last: point.last }
                }
            }).collect()
        })
    }

    fn total(&self, id: &str) -> Option<f64> {
        let points = self.series.get(id)?;
        let seen = points.iter().any(|point| point.count > 0);
        seen.then(|| points.iter().map(|point| point.sum).sum())
    }

    fn last(&self, id: &str) -> Option<f64> {
        self.series.get(id)?.iter().rev().find(|point| point.count > 0).map(|point| point.last)
    }

    fn newest_end(&self) -> Option<u64> {
        self.series.values().flat_map(|points| points.iter().filter(|point| point.count > 0).map(|point| point.start + point.width)).max()
    }
}

/// 🪣️ One bucket of a series, counters already turned into a rate per minute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bucket {
    pub start: u64,
    pub width: u64,
    pub tier: u16,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub last: f64,
}

fn load_samples(directory: &Path, ids: &[String], from: u64, to: u64) -> Option<Samples> {
    if ids.is_empty() { return None; }
    let series = read_available_series(directory, from, to, ids).ok()?;
    if series.metrics.is_empty() { return None; }
    let mut tier_ms: Vec<u64> = Vec::new();
    for (_, points) in &series.metrics {
        for point in points.iter().filter(|point| !point.partial) {
            let index = usize::from(point.tier);
            if tier_ms.len() <= index { tier_ms.resize(index + 1, 0); }
            tier_ms[index] = tier_ms[index].max(point.width);
        }
    }
    Some(Samples { tier_ms, series: series.metrics.into_iter().collect() })
}

/// 🌍️ The series of the fleet-scope metrics among `ids`: each lives in the fleet rings of its catalogue source, `<store>/v1/fleet/metrics/<source>/`; `origins` is the origins folder, so the fleet folder is its sibling.
fn fleet_samples(origins: &Path, ids: &[String], from: u64, to: u64) -> Option<Samples> {
    let base = origins.parent()?.join("fleet").join("metrics");
    let mut sources: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for id in ids { if let Some(row) = catalogue().get(id).filter(|row| row.scope == "fleet") { sources.entry(row.source.as_str()).or_default().push(id.clone()); } }
    let mut merged: Option<Samples> = None;
    for (source, wanted) in sources {
        let Some(found) = load_samples(&base.join(source), &wanted, from, to) else { continue };
        match merged.as_mut() { Some(all) => all.merge(found), None => merged = Some(found) }
    }
    merged
}

fn totals_of(origins: &Path, from: u64, to: u64) -> Option<Totals> {
    let names = overview_ids();
    let ids: Vec<String> = ["offloadIn", "queueRunning", "queueQueued", "remoteEntries", "remoteBytes"].iter().filter_map(|role| names.get(*role).cloned()).collect();
    let samples = fleet_samples(origins, &ids, from, to)?;
    let name = |role: &str| names.get(role).map_or("", String::as_str);
    Some(Totals { offload_in: samples.total(name("offloadIn")).map(round), queue_running: samples.last(name("queueRunning")).map(round), queue_queued: samples.last(name("queueQueued")).map(round), remote_entries: samples.last(name("remoteEntries")).map(round), remote_bytes: samples.last(name("remoteBytes")).map(round) })
}

/// 🪜 Folds buckets into `columns` equal time columns of `[from, to)`: min of mins, max of maxes, overlap-weighted mean, last of the latest; a column without data is left out.
pub fn fold_columns(rows: &[Bucket], from: u64, to: u64, columns: usize) -> Vec<Point> {
    let span = u128::from(to.saturating_sub(from).max(1));
    let mut out = Vec::new();
    for column in 0..columns {
        let c0 = u128::from(from) + span * column as u128 / columns as u128;
        let c1 = (u128::from(from) + span * (column as u128 + 1) / columns as u128).max(c0 + 1);
        let mut inside: Vec<(&Bucket, f64)> = Vec::new();
        for row in rows {
            let (start, end) = (u128::from(row.start), u128::from(row.start) + u128::from(row.width.max(1)));
            let overlap = end.min(c1).saturating_sub(start.max(c0));
            if overlap > 0 { inside.push((row, overlap as f64)); }
        }
        let Some(latest) = inside.iter().map(|(row, _)| *row).max_by_key(|row| row.start) else { continue };
        let weight: f64 = inside.iter().map(|(_, overlap)| overlap).sum();
        let mean = inside.iter().map(|(row, overlap)| row.mean * overlap).sum::<f64>() / weight;
        let min = inside.iter().map(|(row, _)| row.min).fold(f64::INFINITY, f64::min);
        let max = inside.iter().map(|(row, _)| row.max).fold(f64::NEG_INFINITY, f64::max);
        out.push([c0 as f64, (c1 - c0) as f64, round(min), round(max), round(mean), round(latest.last)]);
    }
    out
}

/// ✂️ Thins buckets to about `budget` points: every tier run keeps its own width (equal chunks from the newest end, the odd oldest buckets of a run are dropped), so tier boundaries stay where they are.
pub fn thin(rows: &[Bucket], budget: usize) -> Vec<Point> {
    let mut runs: Vec<&[Bucket]> = Vec::new();
    let mut begin = 0;
    for index in 1..=rows.len() {
        if index == rows.len() || rows[index].tier != rows[begin].tier {
            runs.push(&rows[begin..index]);
            begin = index;
        }
    }
    let roots: Vec<f64> = runs.iter().map(|run| (run.iter().map(|row| row.width as f64).sum::<f64>()).sqrt()).collect();
    let total: f64 = roots.iter().sum::<f64>().max(f64::EPSILON);
    let floor = Policy::get().minimum_run_columns;
    let mut out = Vec::new();
    for (run, root) in runs.iter().zip(roots) {
        let share = ((budget as f64 * root / total).round() as usize).max(floor);
        let group = run.len().div_ceil(share).max(1);
        let skip = run.len() % group;
        for chunk in run[skip..].chunks(group) {
            let width: u64 = chunk.iter().map(|row| row.width).sum();
            let weight: f64 = chunk.iter().map(|row| row.width as f64).sum::<f64>().max(1.0);
            let mean = chunk.iter().map(|row| row.mean * row.width as f64).sum::<f64>() / weight;
            let min = chunk.iter().map(|row| row.min).fold(f64::INFINITY, f64::min);
            let max = chunk.iter().map(|row| row.max).fold(f64::NEG_INFINITY, f64::max);
            out.push([chunk[0].start as f64, width as f64, round(min), round(max), round(mean), round(chunk[chunk.len() - 1].last)]);
        }
    }
    out
}

fn percent_used(free: Option<f64>, total: Option<f64>) -> Option<f64> {
    let (free, total) = (free?, total?);
    (total > 0.0).then(|| round(((total - free) / total * 100.0).clamp(0.0, 100.0)))
}

fn row_of(origins: &Path, origin: &str, from: u64, to: u64, columns: usize) -> Row {
    let directory = origins.join(origin);
    let mut row = Row::empty(origin);
    row.ready = read_json(&directory.join("ready.json")).as_ref().and_then(ready_of);
    (row.host_name, row.duplicates) = host_name_of(&directory);
    let names = overview_ids();
    if let Some(platform) = row.ready.as_ref().and_then(|ready| ready.platform.as_deref()) {
        row.unsupported = names.values().filter(|id| !metric_supported(id, platform)).cloned().collect();
        row.unsupported.sort();
    }
    let ids: Vec<String> = names.values().filter(|id| metric_scope(id) == Some(Scope::Origin) && !row.unsupported.contains(id)).cloned().collect();
    let samples = load_samples(&directory.join("metrics"), &ids, from, to);
    let name = |role: &str| names.get(role).map_or("", String::as_str);
    if let Some(samples) = &samples {
        row.metrics_ms = samples.newest_end();
        row.cpu = samples.last(name("cpu")).map(round);
        row.memory = percent_used(samples.last(name("memoryAvailable")), samples.last(name("memoryTotal")));
        row.disk = percent_used(samples.last(name("diskFree")), samples.last(name("diskTotal")));
        let units = samples.rows(name("units"), SeriesKind::Counter);
        row.units_per_minute = (!units.is_empty()).then(|| round(units.iter().map(|point| point.mean * point.width as f64).sum::<f64>() / units.iter().map(|point| point.width as f64).sum::<f64>().max(1.0)));
        row.cpu_series = fold_columns(&samples.rows(name("cpu"), SeriesKind::Gauge), from, to, columns);
        row.units_series = fold_columns(&units, from, to, columns);
        let total = |role: &str| samples.total(name(role)).map(round);
        (row.local_hit, row.local_miss, row.remote_hit, row.remote_miss, row.offload_out) = (total("localHit"), total("localMiss"), total("remoteHit"), total("remoteMiss"), total("offloadOut"));
    }
    if row.memory.is_none() { row.memory = memory_percent_from_record(&directory); }
    row
}

fn classify(row: &mut Row, now: u64) {
    row.freshness = match &row.ready {
        Some(ready) => {
            let allowed = Policy::get().stale_beats.saturating_mul(ready.beat_ms.max(1));
            if now.saturating_sub(ready.updated_ms) <= allowed { Freshness::Live } else { Freshness::Stale }
        }
        None if row.metrics_ms.is_some() => Freshness::Stale,
        None => Freshness::Missing,
    };
}

type Revision = journal_observations::Revision;

#[derive(PartialEq, Eq)]
struct Stamp {
    readiness: Option<Revision>,
    addresses: Option<Revision>,
    memory: Option<Revision>,
    rings: Vec<(u16, Revision)>,
}

fn file_revision(path: &Path) -> Option<Option<Revision>> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(None),
        _ => return None,
    };
    #[cfg(windows)]
    let file = Some(std::fs::File::open(path).ok()?);
    #[cfg(not(windows))]
    let file = None;
    journal_observations::revision(file.as_ref(), &metadata).map(Some)
}

fn stamp_of(directory: &Path) -> Option<Stamp> {
    let readiness = file_revision(&directory.join("ready.json"))?;
    let addresses = file_revision(&directory.join("addresses.json"))?;
    let memory = file_revision(&directory.join("memory.json"))?;
    let metrics = directory.join("metrics");
    let rings = ring_tiers(&metrics)?.into_iter().map(|tier| {
        Some((tier, file_revision(&metrics.join(format!("t{tier}.ring")))??))
    }).collect::<Option<Vec<_>>>()?;
    Some(Stamp { readiness, addresses, memory, rings })
}

struct Remembered {
    stamp: Stamp,
    window: (u64, u64, u16),
    read_ms: u64,
    row: Row,
}

/// 🧠️ What the daemon remembers between two reads: the row of every origin with physical revisions of its records and tiers. A read of an origin none of whose physical revisions changed (and that is younger than `rememberMs`) probes those revisions without loading the rings; the freshness of a remembered row is judged again at every read.
#[derive(Default)]
pub struct Reader {
    origins: Option<PathBuf>,
    rows: BTreeMap<String, Remembered>,
}

fn detail_of(origins: &Path, row: &Row, from: u64, to: u64, columns: usize, now: u64) -> Option<Detail> {
    let origin = row.origin.as_str();
    let directory = origins.join(origin);
    if !directory.is_dir() { return None; }
    let readiness = readiness::valid_origin(origin).then(|| readiness::observe(&directory, origin, now)).and_then(|worker| {
        let recent = worker.stage.as_deref().and_then(|stage| readiness::recent_of(&directory, stage, now));
        let compact = |text: String| text.chars().take(512).map(|character| if character.is_control() { ' ' } else { character }).collect();
        let refusal = worker.refusal.map(|value| readiness::Refusal { code: compact(value.code), en: compact(value.en), de: compact(value.de) });
        (worker.stage.is_some() || worker.attempts > 0 || refusal.is_some() || recent.is_some()).then_some(WorkerDiagnosis {
            liveness: worker.liveness, attempts: worker.attempts, refusal, recent,
        })
    });
    let table = group_table();
    let platform = row.ready.as_ref().and_then(|ready| ready.platform.as_deref());
    let unsupported = |id: &str| platform.is_some_and(|platform| !metric_supported(id, platform));
    let ids: Vec<String> = table.iter().flat_map(|(_, _, metrics)| metrics.iter().cloned()).collect();
    let own: Vec<String> = ids.iter().filter(|id| metric_scope(id) == Some(Scope::Origin) && !unsupported(id)).cloned().collect();
    let mut samples = load_samples(&directory.join("metrics"), &own, from, to);
    if let Some(fleet) = fleet_samples(origins, &ids, from, to) { match samples.as_mut() { Some(all) => all.merge(fleet), None => samples = Some(fleet) } }
    let groups = table.into_iter().map(|(id, _, metrics)| {
        let series = metrics.into_iter().filter_map(|metric| {
            let kind = match catalogue().get(&metric)?.kind.as_str() { "counter" => SeriesKind::Counter, "state" => SeriesKind::State, _ => SeriesKind::Gauge };
            let unit: String = metric_unit(&metric).unwrap_or("count").into();
            let scope = metric_scope(&metric).unwrap_or(Scope::Origin);
            if unsupported(&metric) { return Some(Series { id: metric, kind, unit, scope, unsupported: true, points: Vec::new() }); }
            let rows = samples.as_ref()?.rows(&metric, kind);
            (!rows.is_empty()).then(|| Series { id: metric.clone(), kind, unit, scope, unsupported: false, points: thin(&rows, columns) })
        }).collect();
        Group { id, series }
    }).collect();
    Some(Detail { origin: origin.into(), groups, readiness })
}

fn observe_origins<T: Send>(count: usize, cancelled: &AtomicBool, read: impl Fn(usize) -> T + Sync, mut observed: impl FnMut(usize, T)) {
    let next = AtomicUsize::new(0);
    let (writer, reader) = mpsc::channel();
    let read = &read;
    let next = &next;
    let work = |send: mpsc::Sender<(usize, T)>| {
        while !cancelled.load(Ordering::Acquire) {
            let index = next.fetch_add(1, Ordering::Relaxed);
            if index >= count || send.send((index, read(index))).is_err() { break; }
        }
    };
    std::thread::scope(|scope| {
        let mut started = false;
        for _ in 0..count.min(Policy::get().parallel_origin_reads) {
            let send = writer.clone();
            started |= std::thread::Builder::new().name("fleet-origin".into()).spawn_scoped(scope, move || work(send)).is_ok();
        }
        if !started { work(writer.clone()); }
        drop(writer);
        for (index, record) in reader { observed(index, record); }
    });
}

/// 📸️ Reads the snapshot a request asks for at `now_ms`: one row per origin folder (sorted by id) and, when the request names an origin, its drill-down.
/// The window ends at the end of the current chart column so the columns stay put between two reads; `origins` is `None` when no store is configured.
pub fn read_snapshot(origins: Option<&Path>, request: &Request, now_ms: u64) -> Snapshot {
    read_snapshot_with(&mut Reader::default(), origins, request, now_ms)
}

/// 📸️ Like `read_snapshot`, reusing what `reader` remembers of the origins that did not change since its last read.
pub fn read_snapshot_with(reader: &mut Reader, origins: Option<&Path>, request: &Request, now_ms: u64) -> Snapshot {
    read_snapshot_with_control(reader, origins, request, now_ms, &AtomicBool::new(false), None)
}

/// 🛰️ Refreshes physically witnessed origins in parallel while the watch remains active.
pub fn read_snapshot_with_control(reader: &mut Reader, origins: Option<&Path>, request: &Request, now_ms: u64, cancelled: &AtomicBool, preview: Option<&mut dyn FnMut(&Snapshot)>) -> Snapshot {
    let request = request.clone().clamped();
    let span = request.range.span_ms();
    let step = (span / u64::from(request.columns)).max(1000);
    let to = (now_ms / step + 1) * step;
    let from = to.saturating_sub(span);
    let detail = request.origin.as_ref().map(|origin| Detail { origin: origin.clone(), groups: Vec::new(), readiness: None });
    let mut snapshot = Snapshot { at_ms: now_ms, range: request.range, columns: request.columns, from_ms: from, to_ms: to, store: StoreState::Unavailable, rows: Vec::new(), fleet: None, detail };
    if reader.origins.as_deref() != origins {
        reader.origins = origins.map(Path::to_path_buf);
        reader.rows.clear();
    }
    let Some(origins) = origins.filter(|_| !cancelled.load(Ordering::Acquire)) else { return snapshot };
    let Ok((names, complete)) = origin_names(origins, usize::MAX, |name| !name.starts_with('.') && name.len() <= 128) else {
        reader.rows.clear();
        return snapshot;
    };
    let wanted: Vec<_> = names.iter().filter(|name| request.origin.as_ref().is_none_or(|origin| origin == *name)).collect();
    let window = (from, to, request.columns);
    if let Some(publish) = preview.filter(|_| request.origin.is_none()) {
        let mut status = Snapshot { store: StoreState::Observing, ..snapshot.clone() };
        let read = |index: usize| {
            let origin = wanted[index];
            let mut row = Row::empty(origin);
            row.ready = read_json(&origins.join(origin).join("ready.json")).as_ref().and_then(ready_of);
            classify(&mut row, now_ms);
            row
        };
        observe_origins(wanted.len(), cancelled, read, |_, row| {
            if row.ready.is_none() || cancelled.load(Ordering::Acquire) { return; }
            let index = status.rows.binary_search_by(|other| other.origin.cmp(&row.origin)).unwrap_or_else(|index| index);
            status.rows.insert(index, row);
            publish(&status);
        });
    }
    if !complete { return snapshot; }
    let previous = &reader.rows;
    let mut observed = Vec::new();
    observe_origins(wanted.len(), cancelled, |index| {
        let name = wanted[index];
        let stamp = stamp_of(&origins.join(name));
        if cancelled.load(Ordering::Acquire) { return None; }
        let kept = previous.get(name).filter(|kept| kept.window == window && stamp.as_ref() == Some(&kept.stamp)
            && now_ms.checked_sub(kept.read_ms).is_some_and(|age| age < Policy::get().remember_ms));
        let (mut row, read_ms) = kept.map_or_else(|| (row_of(origins, name, from, to, usize::from(request.columns)), now_ms),
            |kept| (kept.row.clone(), kept.read_ms));
        classify(&mut row, now_ms);
        Some((index, row, stamp, read_ms))
    }, |_, row| observed.extend(row));
    if cancelled.load(Ordering::Acquire) { return snapshot; }
    observed.sort_unstable_by_key(|(index, ..)| *index);
    let mut complete = true;
    for (_, row, stamp, read_ms) in observed {
        if let Some(stamp) = stamp.filter(|stamp| stamp.readiness.is_some() == row.ready.is_some()) {
            reader.rows.insert(row.origin.clone(), Remembered { stamp, window, read_ms, row: row.clone() });
        } else {
            reader.rows.remove(&row.origin);
            complete = false;
            continue;
        }
        snapshot.rows.push(row);
    }
    reader.rows.retain(|name, _| names.binary_search(name).is_ok());
    if !complete {
        if request.origin.is_some() { return read_snapshot(None, &request, now_ms); }
        snapshot.rows.retain(|row| row.ready.is_some());
        for row in &mut snapshot.rows {
            let ready = row.ready.take();
            let freshness = row.freshness;
            *row = Row { ready, freshness, ..Row::empty(&row.origin) };
        }
        if !snapshot.rows.is_empty() { snapshot.store = StoreState::Partial; }
        return snapshot;
    }
    snapshot.store = StoreState::Available;
    if request.origin.is_none() { snapshot.fleet = totals_of(origins, from, to); }
    if let Some(detail) = request.origin.as_ref().and_then(|origin| snapshot.row(origin)).and_then(|row| detail_of(origins, row, from, to, usize::from(request.columns), now_ms)) {
        snapshot.detail = Some(detail);
    }
    if cancelled.load(Ordering::Acquire) { return read_snapshot(None, &request, now_ms); }
    snapshot
}

/// 🪜️ Dispatches a bounded set of concurrent fleet reads.
pub fn read_parallel<T: Send + Sync + 'static, R: Send + 'static>(
    items: Vec<T>, parallelism: usize, read: impl Fn(&T) -> R + Send + Sync + 'static,
) -> mpsc::Receiver<R> {
    let concurrency = parallelism.min(items.len());
    let items = Arc::new(items);
    let next = Arc::new(AtomicUsize::new(0));
    let read = Arc::new(read);
    let (send, receive) = mpsc::sync_channel(concurrency.max(1));
    for _ in 0..concurrency {
        let (items, next, read, send) = (items.clone(), next.clone(), read.clone(), send.clone());
        std::thread::spawn(move || {
            while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                if send.send(read(item)).is_err() { break; }
            }
        });
    }
    receive
}

/// 🔤️ Renders an authored fleet text template.
pub fn format_template(mut template: &str, values: &[(&str, &str)]) -> String {
    let mut output = String::new();
    while let Some((head, tail)) = template.split_once('{') {
        output.push_str(head);
        let Some((key, rest)) = tail.split_once('}') else {
            output.push('{');
            output.push_str(tail);
            return output;
        };
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) { output.push_str(value); }
        else { output.push_str(&format!("{{{key}}}")); }
        template = rest;
    }
    output.push_str(template);
    output
}

