//! 🎣️ The change detection tiers of a replica: the hot set, the directory table, the tier clocks and the passive latency percentiles, the Rust side of `./🟦️.ts` over the same vectors.
//! @see ./🧬️schema/🔣️.json
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, VecDeque};

/// ⏱️ The background tiers that are timed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier { Hot, Sweep, File, Walk, View }

impl Tier {
    /// 🏷️ The name of the tier in the attestation.
    pub fn name(self) -> &'static str { match self { Tier::Hot => "hot", Tier::Sweep => "sweep", Tier::File => "file", Tier::Walk => "walk", Tier::View => "view" } }
    /// 📋️ Every tier in report order.
    pub const ALL: [Tier; 5] = [Tier::Hot, Tier::Sweep, Tier::File, Tier::Walk, Tier::View];
}

/// 🔋 The wait before a tier starts again: the larger of its `floor` and the time that keeps its duty cycle at `duty` percent of one core after a pass that cost `cost` milliseconds.
pub fn next_delay(floor: f64, cost: f64, duty: f64) -> u64 { floor.max((cost * (100.0 / duty - 1.0)).ceil()).max(0.0) as u64 }

/// 📐️ The nearest-rank percentile of a list: the value at rank `ceil(percent / 100 * n)` of the sorted list; `None` for an empty list.
pub fn percentile(values: &[f64], percent: f64) -> Option<f64> {
    if values.is_empty() { return None; }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = ((percent / 100.0 * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    Some(sorted[rank - 1])
}

/// 🪫 What the last pass of one tier cost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clock { pub passes: u64, pub cost: f64, pub delay: f64 }

/// 🕰️ The timings of the tiers.
#[derive(Clone, Debug, Default)]
pub struct TierClocks { rows: BTreeMap<Tier, Clock> }

impl TierClocks {
    /// 📝️ Notes the cost of a pass and the wait that was chosen after it.
    pub fn record(&mut self, tier: Tier, cost: f64, delay: f64) { let passes = self.rows.get(&tier).map_or(0, |row| row.passes) + 1; self.rows.insert(tier, Clock { passes, cost, delay }); }
    /// 📊️ Passes, last cost and resulting duty cycle of every tier.
    pub fn report(&self) -> Value {
        let mut out = serde_json::Map::new();
        for tier in Tier::ALL {
            let row = match self.rows.get(&tier) {
                None => json!({"passes": 0, "lastMs": null, "dutyPercent": null}),
                Some(known) => json!({"passes": known.passes, "lastMs": js_round(known.cost), "dutyPercent": js_round(known.cost / (known.cost + known.delay).max(1.0) * 1000.0) / 10.0}),
            };
            out.insert(tier.name().to_owned(), row);
        }
        Value::Object(out)
    }
}

fn js_round(value: f64) -> f64 { (value + 0.5).floor() }

fn number(value: f64) -> Value { if value.fract() == 0.0 && value.abs() < 9e15 { json!(value as i64) } else { json!(value) } }

fn quantiles(values: &[f64]) -> Value { json!({"p50": percentile(values, 50.0).map(number), "p95": percentile(values, 95.0).map(number)}) }

/// ⏲️ The newest samples of publish and apply latency.
pub struct Latency { publishes: VecDeque<(f64, f64)>, applies: VecDeque<(f64, f64)>, pub tiers: TierClocks, capacity: usize, window: f64, retain: f64, now: Box<dyn Fn() -> f64> }

impl Latency {
    /// 🆕️ A sampler with the defaults (100 samples, ten minute window, one hour retention) on the wall clock.
    pub fn new() -> Self { Self::with(100, 600_000.0, 3_600_000.0, Box::new(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |span| span.as_millis() as f64))) }
    /// 🧰️ A sampler with its own limits and clock.
    pub fn with(capacity: usize, window: f64, retain: f64, now: Box<dyn Fn() -> f64>) -> Self { Self { publishes: VecDeque::new(), applies: VecDeque::new(), tiers: TierClocks::default(), capacity, window, retain, now } }
    fn record(list: &mut VecDeque<(f64, f64)>, capacity: usize, window: f64, at: f64, milliseconds: f64) {
        if !milliseconds.is_finite() || milliseconds > window || milliseconds < -window { return; }
        list.push_back((at, js_round(milliseconds).max(0.0)));
        if list.len() > capacity { list.pop_front(); }
    }
    fn current(list: &VecDeque<(f64, f64)>, oldest: f64) -> Vec<f64> { list.iter().filter(|row| row.0 >= oldest).map(|row| row.1).collect() }
    /// ✏️ Notes the time from an edit to its published event.
    pub fn publish(&mut self, milliseconds: f64) { let at = (self.now)(); Self::record(&mut self.publishes, self.capacity, self.window, at, milliseconds); }
    /// 📥️ Notes the time from a remote event to its application.
    pub fn apply(&mut self, milliseconds: f64) { let at = (self.now)(); Self::record(&mut self.applies, self.capacity, self.window, at, milliseconds); }
    /// 📈️ The latency report of the attestation.
    pub fn report(&self) -> Value {
        let oldest = (self.now)() - self.retain;
        let (publishes, applies) = (Self::current(&self.publishes, oldest), Self::current(&self.applies, oldest));
        json!({"publishMs": quantiles(&publishes), "applyMs": quantiles(&applies), "samples": {"publish": publishes.len(), "apply": applies.len()}, "tiers": self.tiers.report()})
    }
}

impl Default for Latency { fn default() -> Self { Self::new() } }

/// 🔥 The hot set: the paths that were published, applied, hinted or seen by the watcher recently, newest last.
pub struct HotSet { stamps: HashMap<String, (u64, u64)>, order: BTreeMap<u64, String>, counter: u64, pub limit: usize, pub ttl: u64 }

impl HotSet {
    /// 🆕️ A hot set with its own limit and time to live in milliseconds.
    pub fn new(limit: usize, ttl: u64) -> Self { Self { stamps: HashMap::new(), order: BTreeMap::new(), counter: 0, limit, ttl } }
    /// 🔥 The hot set of the daemon: 20000 paths for ten minutes.
    pub fn standard() -> Self { Self::new(20_000, 600_000) }
    /// 📏️ How many paths are hot.
    pub fn size(&self) -> usize { self.stamps.len() }
    /// 📝️ Notes a path, renewing it when it is known and dropping the oldest beyond the limit.
    pub fn note(&mut self, path: &str, now: u64) {
        if let Some((_, sequence)) = self.stamps.remove(path).map(|row| (row.0, row.1)) { self.order.remove(&sequence); }
        self.counter += 1;
        self.stamps.insert(path.to_owned(), (now, self.counter));
        self.order.insert(self.counter, path.to_owned());
        if self.stamps.len() > self.limit { if let Some((_, oldest)) = self.order.pop_first() { self.stamps.remove(&oldest); } }
    }
    /// 📚️ Notes many paths unless there are more than `bulk` of them.
    pub fn note_many<'a>(&mut self, paths: impl IntoIterator<Item = &'a str>, count: usize, now: u64, bulk: usize) { if count <= bulk { for path in paths { self.note(path, now); } } }
    /// ❓️ Whether a path is hot.
    pub fn has(&self, path: &str) -> bool { self.stamps.contains_key(path) }
    /// ⌛️ Drops the paths whose latest note is older than the time to live.
    pub fn expire(&mut self, now: u64) {
        while let Some((_, path)) = self.order.first_key_value() {
            let stamp = self.stamps[path].0;
            if now.saturating_sub(stamp) <= self.ttl { break; }
            let (_, path) = self.order.pop_first().expect("first");
            self.stamps.remove(&path);
        }
    }
    /// 📸️ The hot paths after the expiry, oldest first.
    pub fn snapshot(&mut self, now: u64) -> Vec<String> { self.expire(now); self.order.values().cloned().collect() }
}

#[derive(Clone, Copy, Debug)]
struct Row { mtime: f64, present: bool, listed: bool }

/// 🌳️ The known directories of the shared tree with the modification time they had when they were last listed; a pass of `begin` and `next` visits every present directory once, in the order they were learnt.
#[derive(Default)]
pub struct DirectoryTable { rows: HashMap<String, Row>, members: Vec<String>, cursor: usize, stale: usize, pub size: usize }

impl DirectoryTable {
    /// 🆕️ An empty table.
    pub fn new() -> Self { Self::default() }
    /// 📝️ Learns a directory or renews its time.
    pub fn set(&mut self, path: &str, mtime: f64) {
        let row = self.rows.entry(path.to_owned()).or_insert(Row { mtime, present: false, listed: false });
        if !row.present {
            row.present = true;
            self.size += 1;
            if row.listed { self.stale -= 1; } else { row.listed = true; self.members.push(path.to_owned()); }
        }
        row.mtime = mtime;
    }
    /// 🔎️ The time a present directory had.
    pub fn get(&self, path: &str) -> Option<f64> { self.rows.get(path).filter(|row| row.present).map(|row| row.mtime) }
    /// ❓️ Whether the directory is known and present.
    pub fn has(&self, path: &str) -> bool { self.get(path).is_some() }
    /// 🗑️ Forgets a directory.
    pub fn delete(&mut self, path: &str) { if let Some(row) = self.rows.get_mut(path).filter(|row| row.present) { row.present = false; self.size -= 1; self.stale += 1; } }
    /// 🌿️ The present directories at most three levels below the worktree, the root included.
    pub fn shallow(&self) -> Vec<String> { self.members.iter().filter(|path| self.rows[*path].present && depth(path) <= 3).cloned().collect() }
    /// ▶️ Starts a pass over every present directory.
    pub fn begin(&mut self) {
        if self.stale * 2 > self.members.len() {
            let rows = &mut self.rows;
            self.members.retain(|path| { let row = rows.get_mut(path).expect("member"); if !row.present { row.listed = false; } row.present });
            self.stale = 0;
        }
        self.cursor = 0;
    }
    /// ⏭️ The next present directory of the pass.
    pub fn next(&mut self) -> Option<String> {
        while self.cursor < self.members.len() { let path = &self.members[self.cursor]; self.cursor += 1; if self.rows[path].present { return Some(path.clone()); } }
        None
    }
    /// 📏️ How many directories of the pass are left, stale ones included.
    pub fn remaining(&self) -> usize { self.members.len() - self.cursor }
    /// 📍️ How far the pass has come: the number of members passed and the last one, the generation stamp that `resume` checks.
    pub fn position(&self) -> (usize, Option<&str>) { (self.cursor, self.cursor.checked_sub(1).map(|index| self.members[index].as_str())) }
    /// ⏩️ Continues a pass at `position` after `begin`, only when the member before it is still `last` (the same learnt order); otherwise the pass stays at its start.
    pub fn resume(&mut self, position: usize, last: &str) -> bool {
        if position == 0 || position > self.members.len() || self.members[position - 1] != last { return false; }
        self.cursor = position;
        true
    }
}

/// 🧭️ The scan order of the known files: the newest recorded modification time first, equal times by id.
pub fn recency_order(ids: &[u64], mtime_of: impl Fn(u64) -> f64) -> Vec<u64> {
    let mut order = ids.to_vec();
    order.sort_by(|left, right| mtime_of(*right).total_cmp(&mtime_of(*left)).then(left.cmp(right)));
    order
}

/// 📍️ Where a pass over a recency order stopped: the pass start and the last file it covered (its recorded time and id).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScanCursor { pub started_ms: f64, pub mtime_ms: f64, pub id: u64 }

/// ⏩️ The first position of `order` behind the cursor; 0 without a cursor or when the pass began more than `max_age_ms` before `now`.
pub fn scan_resume(order: &[u64], mtime_of: impl Fn(u64) -> f64, cursor: Option<&ScanCursor>, now: f64, max_age_ms: f64) -> usize {
    let Some(cursor) = cursor else { return 0 };
    if now - cursor.started_ms > max_age_ms || now < cursor.started_ms { return 0; }
    order.partition_point(|id| { let time = mtime_of(*id); time > cursor.mtime_ms || (time == cursor.mtime_ms && *id <= cursor.id) })
}

/// 📌️ The cursor of a pass that has covered the first `done` entries of `order`; `None` before the first.
pub fn scan_cursor_at(order: &[u64], mtime_of: impl Fn(u64) -> f64, done: usize, started_ms: f64) -> Option<ScanCursor> {
    if done == 0 || done > order.len() { return None; }
    let id = order[done - 1];
    Some(ScanCursor { started_ms, mtime_ms: mtime_of(id), id })
}

/// 🧾️ Reads a kept cursor text; `None` for anything that is not exactly one.
pub fn decode_scan_cursor(text: &str) -> Option<ScanCursor> {
    let value: Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    if keys != ["id", "mtimeMs", "startedMs", "version"] || object["version"] != json!(1) { return None; }
    let (started_ms, mtime_ms, id) = (object["startedMs"].as_f64()?, object["mtimeMs"].as_f64()?, object["id"].as_f64()?);
    if id < 0.0 || id.fract() != 0.0 { return None; }
    Some(ScanCursor { started_ms, mtime_ms, id: id as u64 })
}

/// 🌿️ The directories to list first: the parents of the newest of `rows` (path, recorded time) written since `since_ms`, newest first, each once, at most `dir_limit`; only the newest `file_limit` rows are looked at.
pub fn recent_directories(rows: &[(String, f64)], since_ms: f64, file_limit: usize, dir_limit: usize) -> Vec<String> {
    let mut fresh: Vec<&(String, f64)> = rows.iter().filter(|row| row.1 >= since_ms).collect();
    fresh.sort_by(|left, right| right.1.total_cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let mut found: Vec<String> = Vec::new();
    for row in fresh.into_iter().take(file_limit) {
        let parent = row.0.rfind('/').map_or("", |cut| &row.0[..cut]);
        if !found.iter().any(|known| known == parent) { found.push(parent.to_owned()); }
        if found.len() >= dir_limit { break; }
    }
    found
}

/// 🐤️ The declared bounds of the canary probe of the event source (milliseconds, and probes in a row).
pub struct EventSourcePolicy { pub grace_ms: f64, pub live_every_ms: f64, pub proving_every_ms: f64, pub dead_misses: u32 }
/// 🐤️ The declared bounds of the canary probe.
pub const EVENT_SOURCE_POLICY: EventSourcePolicy = EventSourcePolicy { grace_ms: 10_000.0, live_every_ms: 60_000.0, proving_every_ms: 15_000.0, dead_misses: 2 };

/// 🐤️ What the canary probe knows of the event source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceState { Unknown, Live, Dead }

impl SourceState {
    /// 🏷️ The name of the state in the attestation.
    pub fn name(self) -> &'static str { match self { SourceState::Unknown => "unknown", SourceState::Live => "live", SourceState::Dead => "dead" } }
}

/// 🐤️ The canary probe: the state, since when, probes missed in a row, the open probe (`None` when none) and the time of the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventSource { pub state: SourceState, pub since_ms: f64, pub misses: u32, pub sent_ms: Option<f64>, pub next_ms: f64 }

impl EventSource {
    /// 🆕️ The state before the first probe; the first probe is due at once.
    pub fn start(now: f64) -> Self { Self { state: SourceState::Unknown, since_ms: now, misses: 0, sent_ms: None, next_ms: now } }
    /// 👣️ One step of the probe at `now`; `seen_ms` is the time of the newest event of the source. Returns the next state and whether the caller touches the canary file now.
    pub fn step(self, now: f64, seen_ms: Option<f64>, policy: &EventSourcePolicy) -> (Self, bool) {
        let mut next = self;
        if let Some(sent) = next.sent_ms {
            if seen_ms.is_some_and(|seen| seen >= sent) {
                if next.state != SourceState::Live { next.since_ms = now; }
                next.state = SourceState::Live; next.misses = 0; next.sent_ms = None;
            } else if now - sent >= policy.grace_ms {
                next.misses += 1; next.sent_ms = None;
                if next.misses >= policy.dead_misses && next.state != SourceState::Dead { next.state = SourceState::Dead; next.since_ms = now; }
            }
        }
        let probe = next.sent_ms.is_none() && now >= next.next_ms;
        if probe { next.sent_ms = Some(now); next.next_ms = now + if next.state == SourceState::Live { policy.live_every_ms } else { policy.proving_every_ms }; }
        (next, probe)
    }
}

fn depth(path: &str) -> usize { if path.is_empty() { 0 } else { 1 + path.bytes().filter(|byte| *byte == b'/').count() } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
