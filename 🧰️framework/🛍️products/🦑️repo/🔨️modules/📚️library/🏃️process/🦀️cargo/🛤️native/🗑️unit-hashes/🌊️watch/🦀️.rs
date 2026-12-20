//! 🌊️ The pressure of a cache image and the watcher that keeps it relieved: the free bytes below which an image is collected, how much a collection frees, how urgent the collection is, what the host volume under the images needs, which idle lanes go first and the loop that senses the image, collects below the floor and ends when the image stays quiet, stalls or expires. Rules are pure; the loop touches the world only through its ports.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🐍️watch.py

use super::relief;
use semio_framework_repo_cargo_lanes as lanes;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

fn rule(name: &str) -> &'static serde_json::Value { &super::policy()["watch"][name] }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("watch policy number") }
fn share(name: &str) -> f64 { rule(name).as_f64().expect("watch policy share") }
fn relief_number(name: &str) -> u64 { super::policy()["relief"][name].as_u64().expect("relief policy number") }
fn floor_of(volume: u64, share: f64) -> u64 { (volume as f64 * share).floor() as u64 }

/// 🚧️ The free bytes below which an image of this size is collected: the share of its high-water mark, raised toward `collectAboveFreeBytes` while keeping the minimum gap between the collection floor and the low-water target.
pub fn collect_below_free_bytes(volume: u64) -> u64 {
    let high = volume - floor_of(volume, share("highWaterShare"));
    let room = volume - floor_of(volume, share("lowWaterShare"));
    high.max(number("collectAboveFreeBytes").min(room.saturating_sub(number("watchMinimumGapBytes"))))
}

/// 📏️ The unit cache bound of an image: `(start, target)` free bytes, the lane minimum plus headroom and the high watermark, both cut to `boundMaximumShare` of the volume; `None` below `boundMinimumVolumeBytes`. Twin of `gcBoundV1`.
pub fn bound(volume: u64) -> Option<(u64, u64)> {
    if volume < number("boundMinimumVolumeBytes") { return None; }
    let cap = floor_of(volume, share("boundMaximumShare"));
    let start = (number("laneMinimumFreeBytes") + number("boundHeadroomBytes")).min(cap);
    Some((start, start.max(number("boundTargetFreeBytes").min(cap))))
}

/// 🌊️ The bytes the bound frees: nothing at or above its start, else what lifts the image to its target free bytes. Twin of `gcBoundNeedBytesV1`.
pub fn bound_need_bytes(volume: u64, free: u64) -> u64 {
    match bound(volume) { Some((start, target)) if free < start => target - free, _ => 0 }
}

/// 🌊️ The bytes a collection must free: the bound's need, and nothing more while the image has at least `collect_below_free_bytes` free, everything above the low-water mark once it is crossed.
pub fn need_bytes(volume: u64, free: u64) -> u64 {
    let used = volume.saturating_sub(free);
    let water = if free < collect_below_free_bytes(volume) { used.saturating_sub(floor_of(volume, share("lowWaterShare"))) } else { 0 };
    water.max(bound_need_bytes(volume, free))
}

/// ⚖️ How urgent a collection of an image is: `enough`, `maintain`, `watch`, `launch`, `throttled` or `collect-now`.
pub fn pressure(volume: u64, free: u64, emergency: u64, now_ms: u64, last_launch_ms: Option<u64>) -> &'static str {
    let age = last_launch_ms.map(|last| now_ms as i128 - last as i128);
    let recent = age.is_some_and(|age| age < number("collectorIntervalMilliseconds") as i128);
    if let Some((start, _)) = bound(volume) { if free < start && free >= emergency { return if recent { "throttled" } else { "launch" }; } }
    if volume.saturating_sub(free) <= floor_of(volume, share("lowWaterShare")) { return if age.is_none_or(|age| age >= number("maintenanceIntervalMilliseconds") as i128) { "maintain" } else { "enough" }; }
    if free >= collect_below_free_bytes(volume) { return if recent { "throttled" } else { "watch" }; }
    if free < emergency { return "collect-now"; }
    if recent { "throttled" } else { "launch" }
}

/// 🌍️ The bytes a collection must free because the host volume under the images is low: nothing at or above the hard host mark, else what lifts it to the hard mark plus the usable floor. `None` (no sharded partition) needs nothing.
pub fn host_need_bytes(host_free: Option<u64>) -> u64 {
    let Some(free) = host_free else { return 0 };
    if !matches!(relief::pressure(free, &[]).level.as_str(), "hard" | "critical") { return 0; }
    (relief_number("hardHostFreeBytes") + relief_number("floorFreeBytes")).saturating_sub(free)
}

/// 🧮️ One measured lane.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Lane { pub id: String, pub bytes: u64, pub incremental_bytes: u64, pub last_used_ms: u64, pub live: bool, #[serde(default)] pub retained: bool, #[serde(default)] pub held: bool, #[serde(default)] pub own: bool }

fn oldest_first(lanes: &mut [&Lane]) { lanes.sort_by(|left, right| left.last_used_ms.cmp(&right.last_used_ms).then_with(|| left.id.cmp(&right.id))); }

/// 🧵️ The lanes a pressure may remove, in removal order: idle lanes oldest first, those not retained before the retained ones; a retained lane that lives in an image of its own only with `allow_own`.
pub fn relief_order(lanes: &[Lane], allow_own: bool) -> Vec<&Lane> {
    let mut idle: Vec<&Lane> = lanes.iter().filter(|lane| !lane.live && !lane.held).collect();
    oldest_first(&mut idle);
    idle.iter().copied().filter(|lane| !lane.retained).chain(idle.iter().copied().filter(|lane| lane.retained && (allow_own || !lane.own))).collect()
}

/// 📋️ Everything the lane plan decides on.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Input { pub capacity_bytes: u64, pub volume_bytes: u64, pub free_bytes: u64, pub now_ms: u64, pub lanes: Vec<Lane>, #[serde(default)] pub demand_bytes: u64, #[serde(default)] pub host_need_bytes: u64 }

/// 🗓️ What a collection removes: whole lanes and the incremental sets of lanes that stay, both sorted.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Plan { pub remove_lanes: Vec<String>, pub remove_incremental: Vec<String> }

fn keep_prefix<'a>(rows: &[&'a Lane], bytes: &dyn Fn(&Lane) -> u64, budget: u64) -> Vec<&'a Lane> {
    let mut sorted: Vec<&Lane> = rows.to_vec();
    sorted.sort_by(|left, right| right.last_used_ms.cmp(&left.last_used_ms).then_with(|| left.id.cmp(&right.id)));
    let (mut sum, mut overflow, mut removed) = (0u128, false, Vec::new());
    for row in sorted { sum += bytes(row) as u128; if overflow || sum > budget as u128 { overflow = true; removed.push(row); } }
    removed
}

/// 🧹️ Plans the bounded cleanup of one cache root: idle lanes past their age, free-space pressure down to the low-water mark or the demand or host need when that is more (incremental sets, then lanes), then the lane and incremental shares of the capacity. Live and held lanes are never touched.
pub fn plan(input: &Input) -> Plan {
    let cap = |share_name: &str| floor_of(input.capacity_bytes, share(share_name));
    let (mut lanes_out, mut incremental_out) = (BTreeSet::<String>::new(), BTreeSet::<String>::new());
    let mut sorted: Vec<&Lane> = input.lanes.iter().collect();
    oldest_first(&mut sorted);
    let idle: Vec<&Lane> = sorted.iter().copied().filter(|lane| !lane.live && !lane.held).collect();
    let pressure_order = relief_order(&input.lanes, true);
    let whole = relief_order(&input.lanes, input.host_need_bytes > 0);
    for lane in &idle { if !lane.retained && input.now_ms.saturating_sub(lane.last_used_ms) > number("laneIdleMilliseconds") { lanes_out.insert(lane.id.clone()); } }
    let held = |lanes_out: &BTreeSet<String>, incremental_out: &BTreeSet<String>, lane: &Lane| if lanes_out.contains(&lane.id) { 0 } else { lane.bytes - if incremental_out.contains(&lane.id) { lane.incremental_bytes } else { 0 } };
    let freed = |lanes_out: &BTreeSet<String>, incremental_out: &BTreeSet<String>| -> u64 { input.lanes.iter().map(|lane| lane.bytes - held(lanes_out, incremental_out, lane)).sum() };
    let wanted = need_bytes(input.volume_bytes, input.free_bytes).max(input.demand_bytes);
    if wanted > 0 {
        for lane in &pressure_order { if freed(&lanes_out, &incremental_out) >= wanted { break; } if !lanes_out.contains(&lane.id) && !incremental_out.contains(&lane.id) && lane.incremental_bytes > 0 { incremental_out.insert(lane.id.clone()); } }
        for lane in &whole { if freed(&lanes_out, &incremental_out) >= wanted { break; } lanes_out.insert(lane.id.clone()); }
    }
    if input.host_need_bytes > 0 { for lane in &whole { if freed(&lanes_out, &incremental_out) >= input.host_need_bytes { break; } lanes_out.insert(lane.id.clone()); } }
    let live_bytes: u64 = input.lanes.iter().filter(|lane| lane.live).map(|lane| lane.bytes).sum();
    let candidates: Vec<&Lane> = idle.iter().copied().filter(|lane| !lanes_out.contains(&lane.id) && !lane.retained).collect();
    let (now_lanes, now_incremental) = (lanes_out.clone(), incremental_out.clone());
    for lane in keep_prefix(&candidates, &|lane| held(&now_lanes, &now_incremental, lane), cap("laneShare").saturating_sub(live_bytes)) { lanes_out.insert(lane.id.clone()); }
    let live_incremental: u64 = input.lanes.iter().filter(|lane| lane.live).map(|lane| lane.incremental_bytes).sum();
    let candidates: Vec<&Lane> = idle.iter().copied().filter(|lane| !lanes_out.contains(&lane.id) && !lane.retained).collect();
    for lane in keep_prefix(&candidates, &|lane| if incremental_out.contains(&lane.id) { 0 } else { lane.incremental_bytes }, cap("incrementalShare").saturating_sub(live_incremental)) { if lane.incremental_bytes > 0 { incremental_out.insert(lane.id.clone()); } }
    Plan { remove_incremental: incremental_out.into_iter().filter(|id| !lanes_out.contains(id)).collect(), remove_lanes: lanes_out.into_iter().collect() }
}

/// 👁️ How a watch ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Watch { Running, Done { reason: &'static str, rounds: u64, collections: u64, freed_bytes: u64 } }

/// 🔬️ What one sense of the cache volume sees: its size and free bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sense { pub volume_bytes: u64, pub free_bytes: u64 }

/// 🧺️ What one collection did: whether another collector held the claim and how many things it removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Collected { pub running: bool, pub removed: u64 }

/// 🔌️ What the loop touches: the image sense, the host free bytes (`None` for no sharded partition), the collection, the fill sample, the shrink under host pressure, the clock, the pause (false once cancelled) and whether another watcher took over.
pub struct Ports<'a> {
    pub sense: &'a dyn Fn() -> Sense,
    pub host: &'a dyn Fn() -> Option<u64>,
    pub collect: &'a mut dyn FnMut(u64) -> Collected,
    pub sample: &'a mut dyn FnMut(u64, Sense, bool),
    pub shrink: &'a mut dyn FnMut(),
    pub now: &'a dyn Fn() -> u64,
    pub pause: &'a mut dyn FnMut(u64) -> bool,
    pub superseded: &'a dyn Fn() -> bool,
}

/// ⌚️ Keeps an image relieved while compiles run: one watcher per cache root (its claim), sensing the image every sense interval and sampling its fill every poll; below the floor it collects at once and after a collection that freed nothing retries only after the poll interval; between floor and target it maintains once and then every maintenance interval; it ends when the image is at the target for the quiet period, after its maximum lifetime, after the stalled rounds in a row that freed nothing, when superseded or when cancelled.
pub fn watch(root: &Path, ports: &mut Ports<'_>) -> Watch {
    let Some(claim) = lanes::try_claim(&root.join(super::policy()["headroom"]["locksDirectory"].as_str().expect("locks")), rule("watchClaim").as_str().expect("watch claim"), None) else { return Watch::Running };
    let started = (ports.now)();
    let (mut shrunk, mut sampled, mut scanned, mut maintained, mut retry_at) = (None::<u64>, None::<u64>, None::<u64>, None::<u64>, 0u64);
    let (mut rounds, mut collections, mut freed, mut idle, mut quiet_since) = (0u64, 0u64, 0u64, 0u64, None::<u64>);
    let outcome = loop {
        rounds += 1;
        let done = |reason, rounds, collections, freed| Watch::Done { reason, rounds, collections, freed_bytes: freed };
        if (ports.superseded)() { break done("superseded", rounds, collections, freed); }
        let before = (ports.sense)();
        let at = (ports.now)();
        let sampling = sampled.is_none_or(|last| at.saturating_sub(last) >= number("watchPollMilliseconds"));
        let due = sampling && scanned.is_none_or(|last| at.saturating_sub(last) >= number("watchScanMilliseconds"));
        if sampling { sampled = Some(at); if due { scanned = Some(at); } (ports.sample)(at, before, due); }
        let host = (ports.host)();
        let level = host.map_or_else(|| "none".to_owned(), |free| relief::pressure(free, &[]).level);
        if level != "none" && shrunk.is_none_or(|last| at.saturating_sub(last) >= number("watchPollMilliseconds")) { shrunk = Some(at); if level == "critical" { relief::release_ballast(root); } (ports.shrink)(); }
        let wanted = need_bytes(before.volume_bytes, before.free_bytes).max(host_need_bytes(host));
        let target = before.volume_bytes - floor_of(before.volume_bytes, share("lowWaterShare"));
        if wanted > 0 {
            quiet_since = None;
            if at >= retry_at {
                let result = (ports.collect)(at);
                collections += 1;
                let after = (ports.sense)();
                let gained = after.free_bytes.saturating_sub(before.free_bytes);
                freed += gained;
                idle = if gained > 0 || result.removed > 0 { 0 } else { idle + 1 };
                if idle >= number("watchStalledRounds") { break done("stalled", rounds, collections, freed); }
                retry_at = if idle == 0 { at } else { (ports.now)() + number("watchPollMilliseconds") };
            }
        } else if before.free_bytes >= target {
            idle = 0;
            if sampling { relief::ensure_ballast(root, Some(before.free_bytes)); }
            let since = *quiet_since.get_or_insert(at);
            if at.saturating_sub(since) >= number("watchQuietMilliseconds") { break done("quiet", rounds, collections, freed); }
        } else {
            idle = 0;
            quiet_since = None;
            if maintained.is_none_or(|last| at.saturating_sub(last) >= number("maintenanceIntervalMilliseconds")) { maintained = Some(at); (ports.collect)(at); collections += 1; }
        }
        if (ports.now)().saturating_sub(started) >= number("watchMaximumMilliseconds") { break done("expired", rounds, collections, freed); }
        if !(ports.pause)(number("watchSenseMilliseconds")) { break done("cancelled", rounds, collections, freed); }
    };
    claim.release();
    outcome
}

/// 🚰️ Serves `--watch` for a cache root: senses the image with the cheap native measure (the host free bytes of a sharded partition come with it), collects with the native stages under the shared collector claim, records the fill samples and ends with its bilingual line on `report`. The root is never superseded by a sealed implementation (the native binary is replaced at its exec boundary) and the lane image shrink under host pressure belongs to the image owner, so it is a no-op here. Cancellation ends the watch with `cancelled`.
pub fn serve(u_root: &Path, capacity_bytes: u64, language: &str, cancelled: &dyn Fn() -> bool, report: &dyn Fn(&str)) -> Watch {
    let host = std::cell::Cell::new(None::<u64>);
    let unmeasured = Sense { volume_bytes: 1, free_bytes: u64::MAX };
    let sense = || match super::lease::measure_full(u_root, capacity_bytes) {
        Some(measured) => { host.set(measured.host_free_bytes); Sense { volume_bytes: measured.facts.volume_bytes, free_bytes: measured.facts.free_bytes } }
        None => unmeasured,
    };
    let hosted = || host.get();
    let locks = u_root.join(super::policy()["headroom"]["locksDirectory"].as_str().expect("locks"));
    let mut collect = |at: u64| {
        let before = sense();
        let wanted = need_bytes(before.volume_bytes, before.free_bytes).max(host_need_bytes(host.get()));
        let Some(claim) = lanes::try_claim(&locks, rule("collectorClaim").as_str().expect("collector claim"), None) else { return Collected { running: true, removed: 0 } };
        let progress = |_: usize, _: usize, _: &str| ();
        let collection = super::collect(u_root, wanted, capacity_bytes, &super::Options { dry_run: false, now_ms: at, cancelled, progress: &progress });
        claim.release();
        let swept = collection.lanes.as_ref().map_or(0, |sweep| sweep.applied.lanes + sweep.applied.incremental);
        Collected { running: false, removed: swept + u64::from(super::collected_bytes(&collection) > 0) }
    };
    let mut sample = |_: u64, _: Sense, scan: bool| super::fill::sample(u_root, scan);
    let mut shrink = || ();
    let mut pause = |milliseconds: u64| { let end = lanes::now_ms() + milliseconds; while lanes::now_ms() < end { if cancelled() { return false; } std::thread::sleep(std::time::Duration::from_millis(50.min(milliseconds))); } !cancelled() };
    let superseded = || false;
    let outcome = watch(u_root, &mut Ports { sense: &sense, host: &hosted, collect: &mut collect, sample: &mut sample, shrink: &mut shrink, now: &lanes::now_ms, pause: &mut pause, superseded: &superseded });
    let area = super::area().to_owned();
    report(&match &outcome {
        Watch::Running => super::say("watchRunning", language, &[("area", area)]),
        Watch::Done { reason, rounds, collections, freed_bytes } => super::say("watchEnded", language, &[("area", area), ("reason", (*reason).to_owned()), ("rounds", rounds.to_string()), ("collections", collections.to_string()), ("freed", super::size(*freed_bytes))]),
    });
    outcome
}
