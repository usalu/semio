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

/// 🛰️ The declared event daemon of the machine (schema `EventDaemonPolicy`): platforms, program, listing command, read interval and read timeout.
pub fn event_daemon_policy() -> Value { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["EventDaemonPolicy"]["const"].clone() }

/// 🛰️ One generation of the event daemon: process id and start time (whitespace collapsed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventDaemonGeneration { pub pid: u32, pub start: String }

/// 🛰️ The generation of `program` in a `ps -axo pid=,lstart=,comm=` listing: the row whose command has exactly that base name (the lowest process id when several do); rows that are no process are skipped. Twin of `eventDaemonGenerationV1`.
pub fn event_daemon_generation(listing: &str, program: &str) -> Option<EventDaemonGeneration> {
    let mut found: Option<EventDaemonGeneration> = None;
    for line in listing.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() < 7 { continue; }
        let (Ok(pid), Ok(_), Ok(_)) = (words[0].parse::<u32>(), words[3].parse::<u8>(), words[5].parse::<u16>()) else { continue };
        let clock: Vec<&str> = words[4].split(':').collect();
        if words[5].len() != 4 || words[3].len() > 2 || clock.len() != 3 || !clock.iter().enumerate().all(|(index, part)| (if index == 0 { (1..=2).contains(&part.len()) } else { part.len() == 2 }) && part.bytes().all(|byte| byte.is_ascii_digit())) { continue; }
        if words[6..].join(" ").rsplit('/').next() != Some(program) { continue; }
        if found.as_ref().is_none_or(|known| pid < known.pid) { found = Some(EventDaemonGeneration { pid, start: words[1..6].join(" ") }); }
    }
    found
}

/// 🛰️ One read of the event daemon: no observation keeps what is known, the first generation seen is the baseline, a later different generation is a restart. Twin of `eventDaemonStepV1`.
pub fn event_daemon_step(known: Option<EventDaemonGeneration>, observed: Option<EventDaemonGeneration>) -> (Option<EventDaemonGeneration>, bool) {
    match observed {
        None => (known, false),
        Some(seen) => { let restarted = known.as_ref().is_some_and(|old| *old != seen); (Some(seen), restarted) }
    }
}

fn depth(path: &str) -> usize { if path.is_empty() { 0 } else { 1 + path.bytes().filter(|byte| *byte == b'/').count() } }

/// 🪞️ The echo-revert hold of the machine (schema `EchoRevertPolicy`): the window in seconds during which a local write of the content an apply just replaced is kept back.
pub fn echo_revert_window_seconds() -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["EchoRevertPolicy"]["const"]["windowSeconds"].as_u64().unwrap() }

/// 🪞️ The verdict on one local write of `sha256` (schema `EchoRevertCase`): hold inside the window, restore after it while the replaced content still sits on disk, publish otherwise; a write whose file stamp is newer than the stamp the apply left is a fresh local edit, never an echo.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum EchoVerdict { Publish, Hold, Restore }

/// 🪞️ What the last apply of a path replaced and applied, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EchoRecord { pub replaced: String, pub applied: String, pub at_ms: u64, pub stamp_ms: u64 }

/// 🪞️ See [`EchoVerdict`].
pub fn echo_revert_verdict(record: Option<&EchoRecord>, sha256: &str, write_ms: u64, now_ms: u64, window_seconds: u64, held: bool) -> EchoVerdict {
    let Some(record) = record else { return EchoVerdict::Publish };
    if sha256 != record.replaced || sha256 == record.applied || write_ms > record.stamp_ms { return EchoVerdict::Publish; }
    if now_ms.saturating_sub(record.at_ms) < window_seconds * 1000 { return EchoVerdict::Hold; }
    if held { EchoVerdict::Restore } else { EchoVerdict::Publish }
}

/// 🧓 The stale-base guard of the machine (schema `StaleBasePolicy`): how long before the event of its base a file may have been written last, in seconds.
pub fn stale_base_slack_seconds() -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["StaleBasePolicy"]["const"]["slackSeconds"].as_u64().unwrap() }

/// 🧓 The earliest stamp that counts as evidence of a stale copy, in milliseconds: an older stamp is synthetic.
pub fn stale_base_floor_milliseconds() -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["StaleBasePolicy"]["const"]["floorMilliseconds"].as_u64().unwrap() }

/// 🧓 The verdict on one local write on top of a base (schema `StaleBaseCase`): stale when the file was last written more than `slack_seconds` before the event that created the base content, however long ago, unless the stamp lies before `floor_ms` (synthetic).
pub fn stale_base_is_stale(base_hlc_ms: Option<u64>, mtime_ms: u64, slack_seconds: u64, floor_ms: u64) -> bool { base_hlc_ms.is_some_and(|base| mtime_ms + slack_seconds * 1000 < base && mtime_ms >= floor_ms) }

/// 🕳️ One figure of the `BlindPutPolicy` definition of the schema (when a publish round asks the journal and committed history about base-less puts).
pub fn blind_put_policy(key: &str) -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["BlindPutPolicy"]["const"][key].as_u64().expect("blind put policy key") }

/// 🧱️ The policy row of a clash between a kept local edit that is older than the head and that head (schema `KeptClashPolicy`): `on-top` or `head-stays`.
pub fn kept_clash_older_policy() -> String { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["KeptClashPolicy"]["const"]["olderLocalEdit"].as_str().expect("kept clash policy").to_owned() }

/// 🧱️ The verdict on a kept local edit whose applied base is older than the head of another origin (schema `KeptClashCase`, twin of `keptClashVerdictV1`): `applied` is `none`, `same` or `differs` (evidence is content, not a stamp), `known` (`unknown`, `behind`: a person's undo or revert wins, `ahead`: a version never applied here, a replay) where known content stands against the applied digest; the verdict is `unchanged`, `replay`, `merge`, `on-top` or `head-stays`.
pub fn kept_clash_verdict(merge: &str, applied: &str, known: &str, burst: bool, older: bool, older_policy: &str) -> &'static str {
    if applied == "same" { "unchanged" }
    else if applied == "differs" && known == "ahead" { "replay" }
    else if applied == "differs" && known == "behind" { if burst { "burst" } else { "on-top" } }
    else if merge == "clean" { "merge" }
    else if applied == "none" && older && older_policy == "head-stays" { "head-stays" }
    else { "on-top" }
}

/// 🧱️ The burst policy row (schema `KeptClashPolicy`): how many files within how many seconds are a burst.
pub fn kept_burst_policy() -> (u64, u64) {
    let row = &serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["KeptClashPolicy"]["const"];
    (row["burstFiles"].as_u64().expect("burst files"), row["burstWindowSeconds"].as_u64().expect("burst window"))
}

/// 🛡️ The invariant of every publish path (schema `PutBaseCase`, twin of `putBaseVerdictV1`): `keep`, `head`, `deleted` or `hold`.
pub fn put_base_verdict(head: &str, base_given: bool, same_content: bool, head_own: bool, kept_row: bool, saw_delete: bool) -> &'static str {
    if head == "none" || base_given || same_content { "keep" }
    else if head == "put" { if kept_row || head_own { "head" } else { "hold" } }
    else if saw_delete { "deleted" } else { "hold" }
}

/// 🏃️ Whether the replica has run continuously since the apply of a file (schema `RunContinuityCase`, twin of `appliedRunContinuousV1`): the register row was last seen during this run and after the last snapshot jump.
pub fn applied_run_continuous(seen_ms: Option<u64>, watching_since_ms: u64, jump_ms: Option<u64>) -> bool { seen_ms.is_some_and(|seen| seen >= watching_since_ms && jump_ms.is_none_or(|jump| seen >= jump)) }

/// 🔁️ Whether a file put back to known older content is a re-apply (schema `KeptReapplyCase`, twin of `keptReapplyV1`): `journal` are the rows `(hlc, content of a put or None)` of its path; the content is the own last published content of `origin` (`mode` `own-only`, the policy) or, under `own-or-previous`, also the content the current head replaced.
pub fn kept_reapply(journal: &[(String, Option<String>)], origin: &str, sha256: &str, mode: &str) -> bool {
    let mut puts: Vec<(&str, &str)> = journal.iter().filter_map(|(hlc, sha)| sha.as_deref().map(|sha| (hlc.as_str(), sha))).collect();
    puts.sort();
    let Some(head) = puts.last().map(|row| row.1) else { return false };
    if puts.iter().rev().find(|(hlc, _)| hlc.splitn(3, '-').nth(2) == Some(origin)).is_some_and(|(_, sha)| *sha == sha256) { return true; }
    mode == "own-or-previous" && puts.iter().rev().find(|(_, sha)| *sha != head).is_some_and(|(_, sha)| *sha == sha256)
}

/// 🧱️ The re-apply reading of the policy row (schema `KeptClashPolicy`): `own-only` or `own-or-previous`.
pub fn kept_reapply_mode() -> String { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["KeptClashPolicy"]["const"]["reapplyMode"].as_str().expect("reapply mode").to_owned() }

/// 🧱️ Which stamps of one publish pass are held as part of a burst (schema `KeptBurstCase`, twin of `keptBurstV1`): eligible stamps (some window of `window_seconds` seconds holds at least `files` stamps and contains it) form chains whose neighbours are at most the window apart; a chain is held unless every file in it is `reapplied`; a file whose head this writer authored (`own`) counts for the burst but is never held.
pub fn kept_burst(stamps_ms: &[u64], reapplied: &[bool], own: &[bool], files: u64, window_seconds: u64) -> Vec<bool> {
    let mut order: Vec<(u64, usize)> = stamps_ms.iter().copied().enumerate().map(|(index, stamp)| (stamp, index)).collect();
    order.sort();
    let (mut eligible, mut held) = (vec![false; stamps_ms.len()], vec![false; stamps_ms.len()]);
    for start in 0..order.len() {
        let mut end = start;
        while end + 1 < order.len() && order[end + 1].0 - order[start].0 <= window_seconds * 1000 { end += 1; }
        if (end - start + 1) as u64 >= files { for at in start..=end { eligible[order[at].1] = true; } }
    }
    let mut chain: Vec<usize> = Vec::new();
    let close = |chain: &mut Vec<usize>, held: &mut Vec<bool>| { if !chain.is_empty() && !chain.iter().all(|index| reapplied.get(*index).copied().unwrap_or(false)) { for index in chain.iter() { held[*index] = true; } } chain.clear(); };
    for (stamp, index) in order {
        if !eligible[index] { close(&mut chain, &mut held); continue; }
        if chain.last().is_some_and(|last| stamp - stamps_ms[*last] > window_seconds * 1000) { close(&mut chain, &mut held); }
        chain.push(index);
    }
    close(&mut chain, &mut held);
    held.iter().enumerate().map(|(index, flag)| *flag && !own.get(index).copied().unwrap_or(false)).collect()
}

/// 🧱️ The verdict on a put without a base against the committed history of its path (schema `ReplayCase`, twin of `replayVerdictV1`): `replay`, `retry` or `publish`; `head` is `foreign`, `other` or `unreadable`, `git` is `known`, `unknown`, `error` or `no-git`.
pub fn replay_verdict(base: Option<&str>, head: &str, git: &str) -> &'static str {
    if base.is_some() { return "publish"; }
    if git == "unchecked" { return "retry"; }
    if head == "other" { return "publish"; }
    if head == "unreadable" { return if git == "unknown" || git == "no-git" { "publish" } else { "retry" }; }
    match git { "known" => "replay", "error" => "retry", _ => "publish" }
}

/// 🧱️ The verdict on an untracked or kept local file of a path whose head this machine has not applied (schema `KeptEditCase`, twin of `keptEditVerdictV1`): `adopt` when the file is the head, `publish` when the head is the own one or the file was written at or after the moment the head's content began, `hold` otherwise.
pub fn kept_edit_verdict(head_origin: &str, origin: &str, head_ms: u64, run_start_ms: Option<u64>, mtime_ms: u64, same_content: bool, slack_seconds: u64, floor_ms: u64) -> &'static str {
    if same_content { return "adopt"; }
    if head_origin == origin { return "publish"; }
    if mtime_ms >= floor_ms && mtime_ms + slack_seconds * 1000 < head_ms.min(run_start_ms.unwrap_or(u64::MAX)) { "hold" } else { "publish" }
}

/// 🧱️ Whether a local file was last written before the head of its path was applied here (schema `FileBeforeApplyCase`, twin of `fileBeforeApplyV1`): its stamp is below the stamp the register row recorded for the head, or the head came from another origin and the file is older than that head. The hlc of an own head proves nothing.
pub fn file_before_apply(head_origin: &str, origin: &str, head_ms: u64, row_mtime_ms: Option<u64>, mtime_ms: u64) -> bool {
    row_mtime_ms.is_some_and(|row| row > 0 && mtime_ms < row) || (head_origin != origin && mtime_ms < head_ms)
}

/// 🧓 The hlc of the first put of exactly `sha256` in the journal of a path, ever (twin of `contentFirstSeenV1`, schema `ContentFirstSeenCase`): the moment the content first appeared in the fleet for this path, which republishes of the same content, also after other content in between, do not move.
pub fn content_first_seen(journal: &[(String, Option<String>)], sha256: &str) -> Option<String> {
    journal.iter().filter(|event| event.1.as_deref() == Some(sha256)).map(|event| event.0.clone()).min()
}

/// 🧳️ The change set policy (schema `SetPolicy`, twin of `SET_POLICY_V1`).
pub const SET_WAIT_SECONDS: u64 = 60;
pub const SET_ABANDON_SECONDS: u64 = 300;
pub const SET_HORIZON_SECONDS: u64 = 900;
pub const SET_MIN_MEMBERS: usize = 2;
pub const SET_MAX_MEMBERS: usize = 256;
pub const SET_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// 🔗️ How the applied version of a path stands to the base of an inbound entry in the lineage order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation { Same, Behind, Ahead }

/// 🔗️ The order of the applied version against the base of an inbound entry in the chain of recorded versions of the path, oldest first (schema `LineageRelationCase`, twin of `lineageRelationV1`).
pub fn lineage_relation(chain: &[String], applied: Option<&str>, base: Option<&str>) -> Relation {
    if applied == base { return Relation::Same; }
    let Some(applied) = applied else { return Relation::Behind };
    let Some(base) = base else { return Relation::Behind };
    let position = |sha: &str| chain.iter().position(|each| each == sha);
    match (position(applied), position(base)) { (None, _) => Relation::Behind, (Some(_), None) => Relation::Behind, (Some(one), Some(two)) => if one > two { Relation::Ahead } else { Relation::Behind } }
}

/// 🛡️ The verdict on one inbound put, link or delete (schema `BaseGuardCase`, twin of `baseGuardVerdictV1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseGuard { Same, Apply, SetBack, Diverged, StaleBase, LocalDeleted }

/// 🧭️ What an inbound put does to the local file at its path: `apply`, `lost-apply` or `merge-or-hold`.
///
/// See `🧬️schema/🔣️.json` `IncomingFateCase`.
pub fn incoming_fate(differs: bool, same: bool, base: bool, older: bool) -> &'static str {
    if !differs || same || base { "apply" } else if older { "lost-apply" } else { "merge-or-hold" }
}

/// ♻️ Whether a local write of known earlier content is stale: the head differs, the history holds the content and either the replica has just resumed (a restore or a copy written while it was down is indistinguishable from an edit by any file stamp, so no stamp proves it) or the file is not newer than the register row proves.
///
/// See `🧬️schema/🔣️.json` `UnprovenRevertCase`.
pub fn unproven_revert_is_stale(head: Option<&str>, sha256: &str, known: bool, register: Option<(u64, Option<u64>)>, file_mtime_ms: u64, resumed: bool) -> bool {
    let Some(head) = head else { return false };
    if head == sha256 || !known { return false }
    if resumed { return true }
    register.is_none_or(|(_, seen)| seen.is_none_or(|seen| file_mtime_ms <= seen))
}

/// 🕰️ Where the content of a local file stands in the events of its path against the head this replica has folded: `newer` when its latest put comes after the head (an unread backlog: nothing is decided, the file is held), `earlier` when the path held it up to the head, `unknown` when no event put it.
/// @see ./🧪️tests/🧫️fixtures/🔣️.json `contentOrders`
pub fn content_order<'a>(puts: impl IntoIterator<Item = (&'a str, Option<&'a str>)>, head_hlc: &str, sha256: &str) -> &'static str {
    match puts.into_iter().filter(|(_, held)| *held == Some(sha256)).map(|(hlc, _)| hlc).max() { None => "unknown", Some(latest) if latest > head_hlc => "newer", Some(_) => "earlier" }
}

/// ⏳️ The self-check policy of the publish path: `(boundMilliseconds, repeatMilliseconds, maximumWatched, maximumLogBytes, logPath)` of the schema.
///
/// See `🧬️schema/🔣️.json` `UnpublishedEditPolicy`.
pub fn unpublished_edit_policy() -> (u64, u64, usize, u64, String) {
    let policy = serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["UnpublishedEditPolicy"]["const"].clone();
    (policy["boundMilliseconds"].as_u64().unwrap(), policy["repeatMilliseconds"].as_u64().unwrap(), policy["maximumWatched"].as_u64().unwrap() as usize, policy["maximumLogBytes"].as_u64().unwrap(), policy["logPath"].as_str().unwrap().to_owned())
}

/// ⏳️ The verdict on one local file that was not published: `none` when it holds the winner of the manifest or is not newer than it, `watch` while it waited less than `bound_ms`, `report` from then on.
///
/// See `🧬️schema/🔣️.json` `UnpublishedEditCase`.
pub fn unpublished_edit_verdict(local: &str, winner: Option<&str>, winner_ms: Option<u64>, local_mtime_ms: u64, first_seen_ms: Option<u64>, now_ms: u64, bound_ms: u64) -> &'static str {
    if winner == Some(local) || winner_ms.is_some_and(|winner_ms| local_mtime_ms <= winner_ms) { return "none" }
    if first_seen_ms.is_some_and(|first| now_ms.saturating_sub(first) >= bound_ms) { "report" } else { "watch" }
}

/// 🚦️ The verdict of an external gate on one change set from the text of its record (`None` when there is none): `pass`, `veto` or `none`; see `SetGateRecord`.
pub fn set_gate_verdict(text: Option<&str>, required: bool) -> &'static str {
    let Some(text) = text else { return if required { "veto" } else { "none" } };
    let Ok(row) = serde_json::from_str::<serde_json::Value>(text) else { return "veto" };
    let Some(object) = row.as_object() else { return "veto" };
    let shaped = object.len() == 5 && object.get("version").and_then(serde_json::Value::as_u64) == Some(1) && object.get("id").is_some_and(serde_json::Value::is_string) && object.get("reason").is_some_and(serde_json::Value::is_string) && object.get("atMs").is_some_and(serde_json::Value::is_u64);
    if shaped && object.get("verdict").and_then(serde_json::Value::as_str) == Some("pass") { "pass" } else { "veto" }
}

/// 🛡️ Content ids are sha-256 hex, `None` is absent. An entry applies when the machine already holds it, never saw the path, holds an untouched applied version that is not ahead of the base, or holds the base or a version the fleet published; a declared stale tree sets a diverged file back; everything else is a conflict and the local file stays.
pub fn base_guard_verdict(local: Option<&str>, applied: Option<&str>, base: Option<&str>, incoming: Option<&str>, relation: Relation, published: bool, stale_tree: bool) -> BaseGuard {
    if local == incoming { return BaseGuard::Same; }
    match (local, applied) {
        (None, None) => BaseGuard::Apply,
        (None, Some(_)) => if stale_tree { BaseGuard::SetBack } else { BaseGuard::LocalDeleted },
        (Some(_), _) if local == applied => if relation == Relation::Ahead { BaseGuard::StaleBase } else { BaseGuard::Apply },
        _ if local == base || published => BaseGuard::Apply,
        _ => if stale_tree { BaseGuard::SetBack } else { BaseGuard::Diverged },
    }
}

/// 🧳️ What a receiver does with one change set (schema `SetVerdictCase`, twin of `setVerdictV1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetVerdict { Release, Conflict, Wait, Escalate, Abandon, Veto, Apply }

pub fn set_verdict(size: u64, missing: u64, conflicts: u64, superseded: u64, foreign: u64, age_seconds: u64, hlc_age_seconds: u64, vetoed: bool, wait: u64, abandon: u64, horizon: u64) -> SetVerdict {
    if size <= superseded + foreign || hlc_age_seconds > horizon { return SetVerdict::Release; }
    if conflicts > 0 { return SetVerdict::Conflict; }
    if missing > 0 { return if age_seconds >= abandon { SetVerdict::Abandon } else if age_seconds >= wait { SetVerdict::Escalate } else { SetVerdict::Wait }; }
    if vetoed { SetVerdict::Veto } else { SetVerdict::Apply }
}

/// 📦️ The publisher's grouping of one quiet window (schema `SetPlanCase`, twin of `setPlanV1`): (marked sets, unmarked paths).
pub fn set_plan(files: &[(String, u64)], min_members: usize, max_members: usize, max_bytes: u64) -> (Vec<Vec<String>>, Vec<String>) {
    let (mut odd, mut members): (Vec<String>, Vec<(String, u64)>) = (Vec::new(), Vec::new());
    for (path, bytes) in files { if path.starts_with(".git/") || path.starts_with(".cache/") || *bytes > max_bytes { odd.push(path.clone()); } else { members.push((path.clone(), *bytes)); } }
    if members.len() > max_members { let mut all: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect(); all.sort(); return (Vec::new(), all); }
    members.sort();
    let mut chunks: Vec<Vec<String>> = vec![Vec::new()];
    let mut used = 0u64;
    for (path, bytes) in members {
        if chunks.last().is_some_and(|last| !last.is_empty() && (last.len() == max_members || used + bytes > max_bytes)) { chunks.push(Vec::new()); used = 0; }
        chunks.last_mut().expect("chunk").push(path);
        used += bytes;
    }
    let (sets, rest): (Vec<_>, Vec<_>) = chunks.into_iter().partition(|chunk| chunk.len() >= min_members);
    odd.extend(rest.into_iter().flatten());
    odd.sort();
    (sets, odd)
}


fn ring_const(name: &str) -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["RecentHashRingPolicy"]["const"][name].as_u64().unwrap() }

/// 🗃️ Depth of the recent-hash ring per path (schema `RecentHashRingPolicy`).
pub fn ring_depth() -> usize { ring_const("depth") as usize }
/// 🗃️ Paths kept in memory.
pub fn ring_paths() -> usize { ring_const("paths") as usize }
/// 🗃️ Paths persisted in the replica state.
pub fn ring_saved() -> usize { ring_const("saved") as usize }
/// 🗃️ Seconds between two persists.
pub fn ring_save_seconds() -> u64 { ring_const("saveSeconds") }
/// 🗃️ The memo key of the ring and of the snapshot jump time in the replica state.
pub const RING_MEMO: &str = "recent.hashes";
/// 🧳️ The memo key of the snapshot jump time (schema `JumpPolicy`).
pub const JUMP_MEMO: &str = "snapshot.jump";

/// 🗃️ Pushes the content a head replaced into the ring of its path (twin of `ringPushV1`).
pub fn ring_push(ring: &[String], replaced: &str, depth: usize) -> Vec<String> {
    let mut next = ring.to_vec();
    if next.last().map(String::as_str) != Some(replaced) { next.push(replaced.to_owned()); }
    if next.len() > depth { next.drain(..next.len() - depth); }
    next
}

/// 🗃️ The verdict on one incoming put against the ring of its path (schema `RingCase`): true to hold.
pub fn ring_holds(ring: &[String], head: &str, sha256: &str, base: Option<&str>) -> bool {
    let limit = ring.iter().position(|item| item == head).unwrap_or(ring.len());
    let older = |content: &str| ring.iter().position(|item| item == content).is_some_and(|at| at < limit);
    sha256 != head && older(sha256) && base.is_none_or(|base| base != head && older(base))
}

/// 🧓 The stale-writer guard of the machine (schema `StaleWriterPolicy`): how much older than a put its head must be, in seconds, before a write on a superseded base is no concurrent edit.
pub fn stale_writer_grace_seconds() -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["StaleWriterPolicy"]["const"]["graceSeconds"].as_u64().unwrap() }

/// 🧓 The verdict on one put by the base of its writer (schema `StaleWriterCase`): true to hold. The base is an older content of the ring but not the head, so the writer never applied the head, and the head is at least `grace_seconds` older than the put (`head_age_seconds`, hlc against hlc), so the write is no concurrent edit: whatever its content, it would make the head lose the update it never saw.
///
/// See `🧬️schema/🔣️.json` `StaleWriterCase`.
pub fn stale_writer_holds(ring: &[String], head: &str, sha256: &str, base: Option<&str>, head_age_seconds: i64, grace_seconds: u64) -> bool {
    let limit = ring.iter().position(|item| item == head).unwrap_or(ring.len());
    let older = |content: &str| ring.iter().position(|item| item == content).is_some_and(|at| at < limit);
    sha256 != head && base.is_some_and(|base| base != head && older(base)) && head_age_seconds >= grace_seconds as i64
}

/// 🧱️ The verdict on one put by the base it is written on, against the head of its path at publish time (schema `PublishBaseCase`, twin of `publishBaseVerdictV1`): `old-file` when the bytes are an earlier version of the path and the head is not applied yet, the base is not the head or the file predates the head; `publish` for a path without a live head, the content of the head, and an edit or a deliberate revert on the applied head; otherwise the base is unknown or older than the head: `merge` when the line merge is clean, else `hold`.
///
/// See `🧬️schema/🔣️.json` `PublishBaseCase`.
pub fn publish_base_verdict(head: Option<&str>, base: Option<&str>, sha256: &str, earlier: &[String], head_applied: bool, file_before_head: bool, merge: &str) -> &'static str {
    let Some(head) = head else { return "publish" };
    if sha256 == head { return "publish"; }
    if earlier.iter().any(|item| item == sha256) && (base != Some(head) || !head_applied || file_before_head) { return "old-file"; }
    if base == Some(head) && head_applied { return "publish"; }
    if base.is_some() && merge == "clean" { "merge" } else { "hold" }
}

/// 🕳️ The verdict on one put against the journal of its path, whatever the register and manifest of the machine hold (schema `BlindPutCase`, twin of `blindPutVerdictV1`): `journal` holds `(hlc, content of a put or None for a delete, mode of a put when known)` per event of any origin. `adopt` when the newest event is a put of exactly this content and mode (the fleet head already is this, nothing is published), `stale` when there is no base, the newest event is a put of other content and an older event carried exactly these bytes, else `publish`.
///
/// See `🧬️schema/🔣️.json` `BlindPutCase`.
pub fn blind_put_verdict(journal: &[(String, Option<String>, Option<bool>)], sha256: &str, base: Option<&str>, executable: Option<bool>) -> &'static str {
    let Some(newest) = journal.iter().max_by(|left, right| left.0.cmp(&right.0)) else { return "publish" };
    let Some(head) = newest.1.as_deref() else { return "publish" };
    if head == sha256 { return if executable.is_none() || newest.2.is_none() || newest.2 == executable { "adopt" } else { "publish" }; }
    if base.is_none() && journal.iter().any(|event| event.0 < newest.0 && event.1.as_deref() == Some(sha256)) { "stale" } else { "publish" }
}

/// 🧬️ The committed-ancestry guard of a replica (schema `AncestryPolicy`, twin of `ANCESTRY_POLICY_V1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AncestryPolicy { pub enabled: bool, pub max_commits: usize, pub paths: usize, pub refs: Vec<String> }

/// 🧬️ Reads the committed-ancestry guard from the schema.
pub fn ancestry_policy() -> AncestryPolicy {
    let policy = serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["AncestryPolicy"]["const"].clone();
    AncestryPolicy { enabled: policy["enabled"].as_bool().unwrap(), max_commits: policy["maxCommits"].as_u64().unwrap() as usize, paths: policy["paths"].as_u64().unwrap() as usize, refs: policy["refs"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }
}

/// 🧬️ The git blob id of `bytes` (schema `GitBlobCase`, twin of `gitBlobIdV1`): SHA-1 over `blob <byte length>`, a NUL byte and the bytes.
pub fn git_blob_id(bytes: &[u8]) -> String {
    let mut hasher = objectsum::Sha1::default();
    hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
    hasher.update(bytes);
    objectsum::hex(&hasher.finish())
}

/// 🧬️ The verdict on one incoming put against the committed history of its path (schema `AncestryCase`, twin of `ancestorPutVerdictV1`): true to hold.
pub fn ancestor_put_holds(head: &str, sha256: &str, base: Option<&str>, blob: &str, ancestors: &dyn Fn(&str) -> bool, reassert: bool) -> bool {
    sha256 != head && base != Some(head) && !reassert && ancestors(blob)
}

/// 🧾️ The own SHA-1 of the replica, shared with the pack gate.
#[path = "../🔁️replica/🧷️packgate/🧾️objectsum/🦀️.rs"]
pub mod objectsum;

/// 🪞️ The head divergence self-check: the summary of the heads of a manifest, its comparison at equal cuts and the verdict on a repair.
#[path = "🪞️heads/🦀️.rs"]
pub mod heads;

/// 🕳️ What to do with a manifest path that is absent locally and was never in the local state (twin of `absentHeadVerdictV1`): `ignore`, `held`, `materialise` or `finding`; deletes of unknown state are never published.
pub fn absent_head_verdict(operation: &str, admitted: bool, blob_present: bool) -> &'static str {
    if operation != "put" { return "ignore"; }
    if !admitted { return "held"; }
    if blob_present { "materialise" } else { "finding" }
}

/// 🩹️ A number of the schema `RejudgePolicy`.
pub fn rejudge_policy(key: &str) -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["RejudgePolicy"]["const"][key].as_u64().unwrap() }

/// 🩹️ What the re-judge of a stranded path decides (schema `RejudgeCase`): keep the head, wait for the want, adopt the entry of the given hlc, or give the path up as lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejudged { Keep, Wait, Adopt(String), Lost }

/// 🩹️ The verdict on a path whose head blob may be unobtainable (schema `RejudgeCase`, twin of `rejudgeVerdictV1`): the head is kept while its blob is in the store, awaited while its want is younger than the policy bound, and then replaced by the newest candidate that is later than the head and has its blob; no such candidate leaves the path lost.
pub fn rejudge_verdict(head_hlc: &str, head_present: bool, waited_ms: u64, candidates: &[(String, bool)]) -> Rejudged {
    if head_present { return Rejudged::Keep; }
    if waited_ms < rejudge_policy("waitMilliseconds") { return Rejudged::Wait; }
    candidates.iter().filter(|(hlc, present)| *present && hlc.as_str() > head_hlc).map(|(hlc, _)| hlc).max().map_or(Rejudged::Lost, |hlc| Rejudged::Adopt(hlc.clone()))
}

/// 🔓️ The verdict on one put of an origin held by the publish gate (schema `ReleaseCase`): true to keep it held; a put on the head or on an own line of the origin that contains the head (`chain`) with content that is neither the head nor older is released (twin of `heldReleaseVerdictV1`).
pub fn held_stays_held(ring: &[String], head: Option<&str>, sha256: &str, base: Option<&str>, chain: bool) -> bool {
    let Some(head) = head else { return false };
    let limit = ring.iter().position(|item| item == head).unwrap_or(ring.len());
    !((base == Some(head) || chain && base.is_some()) && sha256 != head && !ring.iter().position(|item| item == sha256).is_some_and(|at| at < limit))
}

/// 🔓️ One event of a batch of a held origin as a fold without replica judges it (schema `HeldBatchCase`): the path, whether it is a put, its content and its base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldBatchEvent { pub path: String, pub put: bool, pub sha256: Option<String>, pub base: Option<String> }

/// 🔓️ The verdict on one batch of events of a held origin when no replica judges it (schema `HeldBatchCase`, twin of `heldBatchReleasedV1`): per event whether it is released, each put judged by `held_stays_held` (no ring, no chain) against the head of its path as the batch left it, the put it released last on that path, else `head_of`; a delete, a link, a Git object, a path below the shared cache and a held put never move the head.
pub fn held_batch_released(head_of: &dyn Fn(&str) -> Option<String>, events: &[HeldBatchEvent]) -> Vec<bool> {
    let mut running: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    events.iter().map(|event| {
        let Some(sha) = event.sha256.as_deref().filter(|_| event.put && !event.path.starts_with(".git/") && event.path != ".cache/f" && !event.path.starts_with(".cache/f/")) else { return false };
        let head = running.get(event.path.as_str()).map(|head| (*head).to_owned()).or_else(|| head_of(&event.path));
        if held_stays_held(&[], head.as_deref(), sha, event.base.as_deref(), false) { return false; }
        running.insert(event.path.as_str(), sha);
        true
    }).collect()
}

/// 🧭️ The marker file of a receive-only restart, relative to the worktree (schema `RebaselinePolicy`).
pub const REBASELINE_FILE: &str = ".cache/f/boot/rebaseline.json";

/// 🧭️ The verdict on one local file while the rebaseline marker exists (schema `RebaselineCase`, twin of `rebaselineVerdictV1`): `"publish"`, `"hold"` or `"restore"`.
pub fn rebaseline_verdict(active: bool, caught_up: bool, head: &str, same: bool) -> &'static str {
    if !active { "publish" } else if !caught_up { "hold" } else if same { "publish" } else { "restore" }
}

/// ✏️ The verdict on one local file of a receive-only restart (schema `RebaselineEditCase`, twin of `rebaselineEditVerdictV1`): `"kept"` for content never `published` that is newer than the fleet head or has none, and for an edit made on top of what was applied (written at or after the marker, or after the applied row `(hlc, mtime_ms)` was stamped while it is still the head `head_hlc`), else `"set-back"`.
pub fn rebaseline_edit_verdict(marker_at_ms: Option<u64>, mtime_ms: f64, applied: Option<(&str, f64)>, head_hlc: Option<&str>, published: bool) -> &'static str {
    if !published && head_hlc.is_none_or(|head| head.split('-').next().and_then(|ms| ms.parse::<u64>().ok()).is_some_and(|ms| mtime_ms as u64 > ms)) { return "kept"; }
    let ahead = applied.is_some_and(|(hlc, stamp)| stamp > 0.0 && head_hlc == Some(hlc) && mtime_ms > stamp + 1.0);
    if ahead || marker_at_ms.is_some_and(|at| mtime_ms as u64 >= at) { "kept" } else { "set-back" }
}

/// 🧭️ The file that records the hlc of the own retirement record the replica last resynced for, relative to the worktree (schema `RebaselinePolicy`).
pub const RESYNCED_FILE: &str = ".cache/f/boot/resynced.json";

/// 🧭️ How long the own retirement record read stays fresh while it is not in force, in milliseconds (schema `RebaselinePolicy`).
pub const OWN_RECORD_FRESH_MILLISECONDS: u64 = 2_000;

/// 🔁️ Whether a replica resyncs receive-only before its first publish after its own retirement was lifted (schema `LiftResyncCase`, twin of `liftResyncVerdictV1`): the own record is lifted and later than `done`.
pub fn lift_resync_verdict(record: Option<(&str, bool)>, done: Option<&str>) -> &'static str {
    match record { Some((hlc, false)) if done.is_none_or(|done| hlc > done) => "resync", _ => "none" }
}

/// 🔭️ The declared bounds of the rolling drift audit (schema `DriftAuditPolicy`): `slice_files`, `slice_bytes`, `slice_milliseconds`, `cycle_seconds` and `quiet_seconds`.
pub fn drift_audit_policy() -> Value { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["DriftAuditPolicy"]["const"].clone() }

/// 🔭️ One bound of the drift audit by its schema name (schema `DriftAuditPolicy`).
pub fn drift_audit_bound(name: &str) -> u64 { drift_audit_policy()[name].as_u64().unwrap_or_else(|| panic!("drift audit policy {name}")) }

/// 🔭️ The verdict on one register row of the drift audit (schema `DriftAuditCase`, twin of `driftAuditVerdictV1`): `"match"`, `"pending"`, `"held"`, `"recent"` or `"drift"`.
pub fn drift_audit_verdict(same: bool, pending: bool, held: bool, age_seconds: u64, quiet_seconds: u64) -> &'static str {
    if same { "match" } else if pending { "pending" } else if held { "held" } else if age_seconds < quiet_seconds { "recent" } else { "drift" }
}

/// 🔭️ Whether the drift audit looks at a slice now (schema `DriftAuditDueCase`, twin of `driftAuditDueV1`): `"run"` or `"wait"`.
pub fn drift_audit_due(started_ms: Option<u64>, running: bool, now_ms: u64, cycle_seconds: u64) -> &'static str {
    if running || started_ms.is_none_or(|started| now_ms >= started.saturating_add(cycle_seconds * 1000)) { "run" } else { "wait" }
}

/// 🔭️ Whether a busy turn of the daemon still looks at a drift audit slice (schema `DriftAuditStarveCase`, twin of `driftAuditStarvedV1`): `true` when none ran yet in this process or `starve_seconds` passed since the last.
pub fn drift_audit_starved(last_ms: Option<u64>, now_ms: u64, starve_seconds: u64) -> bool { last_ms.is_none_or(|last| now_ms >= last.saturating_add(starve_seconds.saturating_mul(1000))) }

/// 🪝️ Whether a replica adopts a put its stale-writer guard holds as the head of its path (schema `StaleHoldReleaseCase`, twin of `staleHoldReleaseVerdictV1`): `"release"` or `"keep"`.
pub fn stale_hold_release_verdict(age_seconds: u64, rebaselining: bool, release_seconds: u64) -> &'static str {
    if rebaselining || age_seconds >= release_seconds { "release" } else { "keep" }
}

/// 🧮️ How often the register-lag figures are read, in milliseconds (schema `RegisterLagPolicy`).
pub const REGISTER_LAG_CHECK_MILLISECONDS: u64 = 60_000;

/// 🧮️ Whether the applied register lags behind the fleet head it folded (schema `RegisterLagCase`, twin of `registerLagVerdictV1`): `"lagging"` or `"ok"`.
pub fn register_lag_verdict(manifest_live: u64, files: u64, queue: u64) -> &'static str {
    if manifest_live < 1_000 || queue * 10_000 > manifest_live * 100 { "ok" } else if files * 10_000 < manifest_live * 9_000 { "lagging" } else { "ok" }
}

/// 🚪️ How often the figures of the publish ground are read again while it is not `ok`, in milliseconds (schema `PublishGroundPolicy`).
pub const PUBLISH_GROUND_RETRY_MILLISECONDS: u64 = 2_000;

/// 🚪️ The reason a replica publishes or does not (schema `PublishGroundCase`, twin of `publishGroundVerdictV1`): `"unsealed"` when the running native binary is no sealed one of the store, `"basis"` when the manifest is not proven by the journals, `"register"` when the live register holds less than `survivorBasisPoints` of the rows the manifest expects (`manifest_rows + missing - extra`), else `"ok"`; only `"ok"` publishes.
pub fn publish_ground_verdict(sealed: bool, basis: &str, manifest_rows: u64, missing: u64, extra: u64, files: u64) -> &'static str {
    static POLICY: std::sync::LazyLock<(u64, u64)> = std::sync::LazyLock::new(|| { let schema: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).unwrap(); let policy = &schema["definitions"]["PublishGroundPolicy"]["const"]; (policy["minimumTracked"].as_u64().unwrap(), policy["survivorBasisPoints"].as_u64().unwrap()) });
    let expected = (manifest_rows + missing).saturating_sub(extra);
    if !sealed { "unsealed" } else if basis != "journal" { "basis" } else if expected < POLICY.0 { "ok" } else if files * 10_000 < expected * POLICY.1 { "register" } else { "ok" }
}

/// 🧳️ The sender rule after a snapshot jump (schema `JumpCase`): true for a leftover that is never published.
pub fn jump_leftover(jump_ms: Option<u64>, mtime_ms: u64) -> bool { jump_ms.is_some_and(|jump| mtime_ms < jump) }

/// 🧓 The verdict of the quarantine on one live put (schema `StaleContentCase`): stale only when it leaves content that differs from its predecessor, that content is an older version of the path (an earlier event, oldest first, or the Git HEAD as the oldest) that appeared before the first appearance of the predecessor, and the put was written on top of the predecessor, of another older known version (`base`) or on no base at all (a blind put); unique or newer content is never stale.
pub fn stale_content_is_stale(earlier: &[String], predecessor: &str, sha256: &str, head_sha256: Option<&str>, base: Option<&str>) -> bool {
    let rank = |content: &str| -> Option<i64> { if head_sha256 == Some(content) { Some(-1) } else { earlier.iter().position(|item| item == content).map(|index| index as i64) } };
    let live = earlier.iter().position(|item| item == predecessor).map_or(earlier.len() as i64, |index| index as i64);
    sha256 != predecessor && rank(sha256).is_some_and(|put| put < live) && base.is_none_or(|base| base == predecessor || rank(base).is_some_and(|written| written < live))
}

/// 🚪️ The minimum-publisher-code gate (schema `PublishFloorPolicy`): the floor of the publish level an origin must attest.
pub fn minimum_publish_code() -> u64 { publish_policy("minimumPublishCode") }

/// 🚪️ The publish level this code attests.
pub fn current_publish_code() -> u64 { publish_policy("currentPublishCode") }

/// 🚪️ How often the attestation of an origin is read, in seconds.
pub fn publish_check_seconds() -> u64 { publish_policy("checkSeconds") }

fn publish_policy(key: &str) -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["PublishFloorPolicy"]["const"][key].as_u64().unwrap() }

/// 🚪️ What the store says of the publish level of one origin (schema `PublishGateCase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishObservation { Unreadable, Missing, Attested(Option<u64>) }

/// 🚷️ The verdict on one put of an origin against its retirement record (schema `RetiredPutCase`): refused (`retired`) when the record is in force and the hlc of the put is later than the hlc of the record, admitted otherwise (`new-path` when the path had no head and no tombstone at the hlc of the put, else `ok`); a refused put never enters the fold, so it can neither become the head nor wedge the path.
pub fn retired_put_verdict(retirement: Option<(&str, bool)>, hlc: &str, path_had_head: bool) -> PublishGate {
    match retirement {
        Some((since, true)) if hlc > since => if path_had_head { PublishGate { admit: false, reason: "retired" } } else { PublishGate { admit: true, reason: "new-path" } },
        _ => PublishGate { admit: true, reason: "ok" },
    }
}

/// ♻️ A number of the schema `RetirementPolicy`.
pub fn retirement_policy(key: &str) -> u64 { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["RetirementPolicy"]["const"][key].as_u64().unwrap() }

/// 🛂️ The verdict on one put or delete of an origin against a lifted retirement with a probation (schema `ProbationPutCase`): `retirement` is the record's hlc, whether it is in force and the end of the probation in milliseconds; refused (`probation`) while the probation lasts when the event is later than the record, the path has a head put (`head`, its sha256) and the event is neither identical to it (`sha256`, none for a delete) nor its fast-forward (`base` is the head, or `base_held`: the base is the content of a held proven fast-forward put, `held_fast_forward`); admitted otherwise. Twin of `probationPutVerdictV1`.
pub fn probation_put_verdict(retirement: Option<(&str, bool, Option<u64>)>, now: u64, hlc: &str, head: Option<&str>, sha256: Option<&str>, base: Option<&str>, base_held: bool, guarded: bool) -> PublishGate {
    match (retirement, head) {
        (Some((since, false, Some(until))), Some(head)) if now < until && hlc > since && sha256 != Some(head) && base != Some(head) && !base_held && !(guarded && base.is_some()) => PublishGate { admit: false, reason: "probation" },
        _ => PublishGate { admit: true, reason: "ok" },
    }
}

/// 🧾️ The reassert limit per publish turn (schema `HeldPutPolicy`).
pub fn held_reassert_per_turn() -> usize { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["HeldPutPolicy"]["const"]["reassertPerTurn"].as_u64().unwrap() as usize }

/// 🧾️ What a replica does with one held put or delete (`held_sha256` is `None`) of the ledger (schema `HeldPutCase`, twin of `heldPutVerdictV1`): `"settled"` when the path has no head, the head is not older than the put or the head content is the held content; else `"reassert"`: the holder publishes its head again over the held put, so no machine and no journal reads a held put as the head.
pub fn held_put_verdict(held_hlc: &str, held_sha256: Option<&str>, head: Option<(&str, &str)>) -> &'static str {
    match head { Some((hlc, sha256)) if hlc < held_hlc && Some(sha256) != held_sha256 => "reassert", _ => "settled" }
}

/// 🧾️ Whether a held put was a proven fast-forward of the head when the receiver held it (schema `HeldPutCase`, twin of `heldFastForwardV1`): its `base` equals the head at that time.
pub fn held_fast_forward(base: Option<&str>, head_at_hold: Option<&str>) -> bool { base.is_some() && base == head_at_hold }

/// 🔎️ What an origin attests for its lift: when, its inbound queue, publish level, register, file count, daemon digest and activity stage (schema `RetirementWatchCase.attestation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftEvidence { pub wall_ms: u64, pub incoming: Option<u64>, pub publish_code: Option<u64>, pub sync: Option<bool>, pub expected: Option<u64>, pub daemon_digest: Option<String>, pub stage: Option<String> }

/// 🎯️ The head an attestation is held against: its file count and the digest of the daemon it runs (schema `RetirementWatchCase.head`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftHead { pub expected: Option<u64>, pub daemon_digest: Option<String> }

/// 🗣️ The text of one reason of the lift verdict in `language` (`en` or `de`), `None` for a reason that does not exist (schema `LiftReasonTexts`).
pub fn lift_reason_text(reason: &str, language: &str) -> Option<String> {
    serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["LiftReasonTexts"]["const"][reason][language].as_str().map(str::to_owned)
}

fn catch_up_stage(stage: &str) -> bool { serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).unwrap()["definitions"]["RetirementPolicy"]["const"]["catchUpStages"].as_array().unwrap().iter().any(|each| each.as_str() == Some(stage)) }

/// ♻️ The verdict on the attestation of one origin, the same for the watch and for a lift by hand (schema `RetirementWatchCase`): `Ok(())` to lift, else the first reason to keep. Twin of `liftVerdictV1`; a count, digest or stage that is not attested never lifts.
pub fn lift_verdict(attestation: Option<&LiftEvidence>, head: &LiftHead, now: u64) -> Result<(), &'static str> {
    let Some(found) = attestation else { return Err("no-attestation") };
    if now.saturating_sub(found.wall_ms) > retirement_policy("attestationBeatMilliseconds") * retirement_policy("attestationFreshBeats") { return Err("attest-age"); }
    if found.publish_code.is_none_or(|level| level < minimum_publish_code()) { return Err("publish-code"); }
    if found.incoming.is_none_or(|count| count > retirement_policy("incomingAtMost")) { return Err("incoming"); }
    if found.sync != Some(true) { return Err("sync"); }
    match (found.expected, head.expected) {
        (Some(own), Some(reference)) if own.abs_diff(reference) * 100 <= reference * retirement_policy("filesOffHeadPercent") => {}
        _ => return Err("files-off-head"),
    }
    if found.daemon_digest.is_none() || found.daemon_digest != head.daemon_digest { return Err("daemon"); }
    if found.stage.as_deref().is_none_or(catch_up_stage) { return Err("catching-up"); }
    Ok(())
}

/// ♻️ The verdict of the retirement watch on one record (schema `RetirementWatchCase`): `Ok(())` to lift, else the first reason to keep. Twin of `retirementWatchVerdictV1`.
pub fn retirement_watch(retired: bool, auto_lift: bool, breach: bool, record_ms: u64, attestation: Option<&LiftEvidence>, head: &LiftHead, now: u64) -> Result<(), &'static str> {
    if !retired { return Err("not-retired"); }
    if !auto_lift && !breach { return Err("no-auto-lift"); }
    if now.saturating_sub(record_ms) < retirement_policy(if auto_lift { "minimumRetiredMilliseconds" } else { "struckMinimumRetiredMilliseconds" }) { return Err("cooldown"); }
    lift_verdict(attestation, head, now)
}

/// 🚨️ Whether a receiver may retire an origin again for a put on probation (schema `BreachAuthorityCase`, twin of `breachAuthorityVerdictV1`): not while it is retired itself and not while its own register is incomplete, because it then judges against a head it does not have yet. Returns `(authority, reason)`.
pub fn breach_authority_verdict(retired: bool, sync_complete: bool) -> (bool, &'static str) {
    if retired { (false, "retired") } else if !sync_complete { (false, "unsynced") } else { (true, "ok") }
}

/// 🌱️ Whether a sender that is held back (retired, or lagging behind the store) publishes one put (schema `NewPathPutCase`): only when the path has no head and no tombstone it knows of, because the first put of a path cannot overwrite anything and so cannot be stale; every other put of a held sender stays held (`held`). A sender that is not held publishes as always (`ok`). Twin of `newPathPutVerdictV1`.
pub fn new_path_put_verdict(held: bool, head: bool, tombstone: bool) -> PublishGate {
    if !held { PublishGate { admit: true, reason: "ok" } } else if head || tombstone { PublishGate { admit: false, reason: "held" } } else { PublishGate { admit: true, reason: "new-path" } }
}

/// 🧯️ Whether a boot source names code the boot stage chose because the worktree code did not start (`last-good`, `snapshot` or `store`); the Rust twin of `fallbackCodeV1`.
pub fn fallback_code_of(source: &str) -> bool { matches!(source, "last-good" | "snapshot" | "store") }

/// 🧯️ Whether this daemon runs fallback code, read from `SEMIO_FLEET_BOOT_SOURCE`.
pub fn fallback_code() -> bool { fallback_code_of(&std::env::var("SEMIO_FLEET_BOOT_SOURCE").unwrap_or_default()) }

/// 🚪️ The verdict on the events of one origin: whether they are applied, and why (`ok`, `unreadable`, `below`, `missing`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublishGate { pub admit: bool, pub reason: &'static str }

/// 🚪️ See [`PublishGate`]: a missing attestation holds nothing (while the daemon runs fallback code of the boot stage, `fallback`, it is held), an unreadable one keeps the verdict it had (`was_held`), an attestation without `publishCode` is level 0, a level below the floor is held.
pub fn publish_gate_verdict(observation: PublishObservation, floor: u64, was_held: bool, fallback: bool) -> PublishGate {
    let level = match observation { PublishObservation::Unreadable => return PublishGate { admit: !was_held, reason: "unreadable" }, PublishObservation::Missing => return PublishGate { admit: !fallback, reason: "missing" }, PublishObservation::Attested(level) => level.unwrap_or(0) };
    if level >= floor { PublishGate { admit: true, reason: "ok" } } else { PublishGate { admit: false, reason: "below" } }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🥇️ Splits the paths of one publish round into what it takes and what waits: every hot path in order, then at most `cap` bulk paths (everything below `.git/objects/`); the rest of the bulk waits for the next round.
pub fn publish_split(paths: &[String], cap: usize) -> (Vec<String>, Vec<String>) {
    let bulk = |path: &&String| path.starts_with(".git/objects/");
    let mut take: Vec<String> = paths.iter().filter(|path| !bulk(path)).cloned().collect();
    let objects: Vec<&String> = paths.iter().filter(bulk).collect();
    take.extend(objects.iter().take(cap).map(|path| (*path).clone()));
    (take, objects.iter().skip(cap).map(|path| (*path).clone()).collect())
}

/// 🧳️ The record of a set published in more than one batch after `events` `(hlc, path)` are added (schema `OpenSetRecord`, twin of `openSetRecordV1`): `None` while nothing has to stay open. `planned` keeps what is still to be looked at: the paths that wait, and earlier planned ones that are neither published nor held and still differ.
pub fn open_set_record(open: Option<&Value>, events: &[(&str, &str)], waiting: &[String], held: &[String], differs: &dyn Fn(&str) -> bool) -> Option<Value> {
    let open = open.filter(|value| value["complete"] == false);
    if open.is_none() && (waiting.is_empty() || events.is_empty()) { return None; }
    let list = |key: &str| open.and_then(|value| value[key].as_array()).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<String>>();
    let id = open.and_then(|value| value["id"].as_str()).or_else(|| events.first().map(|event| event.0))?;
    let mut members = list("members");
    members.extend(events.iter().map(|event| event.0.to_owned()));
    let mut planned: std::collections::BTreeSet<String> = list("planned").into_iter().filter(|path| !held.contains(path) && !events.iter().any(|event| event.1 == path) && differs(path)).collect();
    planned.extend(waiting.iter().cloned());
    Some(serde_json::json!({"version": 1, "id": id, "complete": false, "count": members.len(), "members": members, "planned": planned}))
}

/// 🧳️ The queued paths `(path, hlc)` a peer holds back for one record (twin of `openSetHeldV1`): the members of an incomplete set beyond the first `released` ones, which a person released by hand.
pub fn open_set_held(record: &Value, released: usize, queued: &[(&str, &str)]) -> Vec<String> {
    if record["complete"] != false { return Vec::new(); }
    let members: std::collections::HashSet<&str> = record["members"].as_array().into_iter().flatten().skip(released).filter_map(Value::as_str).collect();
    queued.iter().filter(|(_, hlc)| members.contains(hlc)).map(|(path, _)| (*path).to_owned()).collect()
}

/// 🪦️ What a put without a base does over a path another origin deleted (twin of `deletedPathPutVerdictV1`), from what the history of the path says about its bytes: `known` (they are an earlier version, a stale checkout: the delete is applied) gives `stale`, `error` (the history cannot be read whole) gives `hold`, `unknown` or `no-git` (a new file under an old name) gives `publish`.
pub fn deleted_path_put_verdict(git: &str) -> &'static str { match git { "known" => "stale", "error" => "hold", _ => "publish" } }

/// ✂️ How many distinct lines the head gained over its base that an incoming content no longer has, twin of `droppedLinesV1`.
pub fn dropped_lines(base: &str, head: &str, incoming: &str) -> usize {
    let lines = |text: &str| text.split('\n').map(str::trim).filter(|line| line.chars().count() > 3).map(str::to_owned).collect::<std::collections::BTreeSet<_>>();
    let (before, after) = (lines(base), lines(incoming));
    lines(head).iter().filter(|line| !before.contains(*line) && !after.contains(*line)).count()
}
