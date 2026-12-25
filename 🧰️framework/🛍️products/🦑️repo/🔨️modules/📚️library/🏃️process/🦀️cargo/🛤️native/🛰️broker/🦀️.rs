//! 🛰️ The compiler memory broker of one native Cargo session: laws, unit history and the admission server the rustc scheduler talks to.
//! The laws and the wire protocol are those of the admission module (`🎟️admission`), so the existing scheduler wrapper is the client and the TypeScript laws are the oracle.
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs

use serde::Deserialize;
use serde_json::Value;
use semio_framework_capacity_run_request::unit_ceiling;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static NATIVE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("native schema"));
static WARDEN: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json")).expect("warden schema"));

#[path = "🛡️warden/🦀️.rs"]
mod warden;
#[path = "🔗️peer/🦀️.rs"]
pub mod peer;
#[path = "🔖️attempt/🦀️.rs"]
pub mod attempt;
#[path = "🌲️tree-observation/🦀️.rs"]
mod tree_peak;

fn policy() -> &'static Value { &NATIVE["definitions"]["Admission"]["const"] }
fn number(name: &str) -> f64 { policy()[name].as_f64().expect("admission policy number") }
fn broker_rule(name: &str) -> u64 { NATIVE["definitions"]["Protocol"]["const"]["broker"][name].as_u64().expect("broker rule") }

pub use semio_framework_repo_cargo_growth as growth;

/// 📐️ The R-7 quantile of `values` (Excel and NumPy default).
pub fn quantile_r7(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let position = (sorted.len() - 1) as f64 * q;
    let lower = position.floor() as usize;
    if lower + 1 >= sorted.len() { sorted[lower] } else { sorted[lower] + (position - lower as f64) * (sorted[lower + 1] - sorted[lower]) }
}

/// 🧊️ What the cold model of a unit knows: its source size, the recorded peaks of the component finals when it is one, and the source kind.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cold<'a> { pub kloc: f64, pub component: Option<&'a [f64]>, pub external: bool, pub budget_bytes: Option<f64>, pub lean: bool }

/// 🧹️ The peaks of the last window that the newest measurement still stands behind: a peak more than `outlierFactor` times the newest one is an outlier of a thrashing host or of a unit since carved smaller, and a newer measurement replaces it.
pub fn measured_peaks(peaks: &[f64]) -> Vec<f64> {
    let tail = &peaks[peaks.len().saturating_sub(number("window") as usize)..];
    let newest = tail[tail.len() - 1];
    tail.iter().enumerate().filter(|(index, peak)| *index == tail.len() - 1 || **peak <= newest * number("outlierFactor")).map(|(_, peak)| *peak).collect()
}

/// 🔮️ What a unit is expected to need at its peak, in bytes: headroom over the recorded p95, else the cold component model, else the cold model of its source size.
pub fn predict_peak_bytes(peaks: &[f64], cold: &Cold<'_>) -> u64 {
    let floor = number("floorBytes");
    if !peaks.is_empty() {
        return ((number("headroom") * quantile_r7(&measured_peaks(peaks), number("quantile"))).ceil()).max(floor) as u64;
    }
    let Some(component) = cold.component else {
        let bytes = if cold.external {
            (number("coldExternalBaseBytes") + number("coldExternalBytesPerKloc") * cold.kloc).ceil().min(cold.budget_bytes.unwrap_or(f64::INFINITY))
        } else { (number("coldBaseBytes") + number("coldBytesPerKloc") * cold.kloc).ceil() };
        return bytes.max(floor) as u64;
    };
    if (component.len() as f64) < number("componentColdMinimumRows") { return number(if cold.lean { "componentLeanFinalBytes" } else { "componentFinalBytes" }) as u64; }
    ((number("headroom") * quantile_r7(component, number("componentColdQuantile"))).ceil()).max(floor) as u64
}

/// 🧢️ The cold forecast of a never measured metadata unit held to what its class has ever needed: at most `headroom` over the largest metadata peak, once `componentColdMinimumRows` are measured. Every other unit keeps `predicted`.
/// @see ../🧪️tests/🦀️.rs
pub fn class_ceiling_bytes(key: &str, predicted: u64, history: &BTreeMap<String, Vec<Observation>>) -> u64 {
    if !key.ends_with("|metadata") { return predicted; }
    let peaks: Vec<f64> = history.iter().filter(|(other, _)| other.ends_with("|metadata")).flat_map(|(_, rows)| rows.iter().map(|row| row.peak_rss_bytes as f64)).collect();
    if (peaks.len() as f64) < number("componentColdMinimumRows") { return predicted; }
    predicted.min((number("headroom") * peaks.iter().copied().fold(0.0, f64::max)).ceil().max(number("floorBytes")) as u64)
}

/// 🔑️ The parts of a unit key: identity, target, profile and crate types.
pub fn key_parts(key: &str) -> Option<[&str; 4]> {
    let mut parts = key.split('|');
    Some([parts.next()?, parts.next()?, parts.next()?, parts.next()?])
}

/// 🧊️ Whether a history key names a component final (a non-host `cdylib`) of `profile` and, when given, `target`.
pub fn component_final_key(key: &str, profile: &str, target: Option<&str>) -> bool {
    key_parts(key).is_some_and(|[_, key_target, key_profile, types]| key_target != "host" && target.is_none_or(|wanted| wanted == key_target) && key_profile == profile && types.split(',').any(|kind| kind == "cdylib"))
}

/// 🗂️ Every recorded peak of the component finals of `profile`: the evidence the cold component model reads.
pub fn component_final_peaks(history: &BTreeMap<String, Vec<Observation>>, profile: &str, target: Option<&str>) -> Vec<f64> {
    history.iter().filter(|(key, _)| component_final_key(key, profile, target)).flat_map(|(_, rows)| rows.iter().map(|row| row.peak_rss_bytes as f64)).collect()
}

/// 🧬️ The rows recorded for a source of comparable size: the forecast follows the unit's inputs, rows without a recorded size are stale.
pub fn forecast_history(rows: &[Observation], lines: u64) -> Vec<Observation> {
    let bound = 1.0 + number("forecastSizeToleranceBasisPoints") / 10000.0;
    rows.iter().filter(|row| row.lines.is_some_and(|recorded| if lines == 0 || recorded == 0 { recorded == lines } else { recorded.max(lines) as f64 <= bound * recorded.min(lines) as f64 })).cloned().collect()
}

fn lto_of_profile(profile: &str) -> Option<&str> {
    let at = profile.find("+lto-")?;
    let rest = &profile[at + 5..];
    let name = rest.split('+').next()?;
    (!name.is_empty() && name.bytes().all(|byte| byte.is_ascii_lowercase()) && (rest == name || rest[name.len()..].strip_prefix("+cgu-").is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()) && !digits.is_empty()))).then_some(name)
}

fn sibling_family(key: &str) -> Option<String> {
    let [identity, target, profile, types] = key_parts(key)?;
    let units = profile.rfind("+cgu-").filter(|&at| profile[at + 5..].bytes().all(|byte| byte.is_ascii_digit()) && at + 5 < profile.len()).map_or("", |at| &profile[at + 5..]);
    Some(format!("{identity}|{target}|{types}|{}|{units}", lto_of_profile(profile).unwrap_or("thin")))
}

/// 🧬️ The rows recorded for the same unit under another profile or other inputs: the evidence a unit has when its exact key was never measured; it replaces the cold size model and never the exact history.
pub fn sibling_history(key: &str, lines: u64, history: &BTreeMap<String, Vec<Observation>>, external: bool) -> Vec<Observation> {
    let Some(family) = sibling_family(key) else { return Vec::new() };
    let rows: Vec<Observation> = history.iter().filter(|(other, _)| sibling_family(other).as_deref() == Some(family.as_str())).flat_map(|(_, rows)| rows.iter().cloned()).collect();
    if external { rows.iter().filter(|row| row.lines.is_none()).cloned().chain(forecast_history(&rows, lines)).collect() } else { forecast_history(&rows, lines) }
}

/// ⏳️ The median recorded wall time of a unit, rounded.
pub fn expected_wall_ms(walls: &[f64]) -> Option<u64> {
    if walls.is_empty() { return None; }
    let window = number("window") as usize;
    Some(quantile_r7(&walls[walls.len().saturating_sub(window)..], 0.5).round() as u64)
}

/// 🧠️ Memory the broker may plan with: the physical bytes, bounded by an actual positive constraint.
pub fn memory_bytes(physical: u64, constrained: u64) -> u64 { if constrained > 0 { physical.min(constrained) } else { physical } }

/// 🛟️ The memory kept back from admission.
pub fn reserve_bytes(effective: u64) -> u64 { (number("maximumReserveBytes") as u64).min((effective as f64 * number("reserveBasisPoints") / 10000.0).floor() as u64) }

/// ⚖️ Shares effective memory after the unchanged reserve.
pub fn memory_share(effective: u64, tokens: u64, parallelism: u64) -> u64 {
    let reserve = reserve_bytes(effective);
    effective.min(reserve + ((effective - reserve) as f64 * tokens as f64 / parallelism as f64).floor() as u64)
}

/// 💰️ What the compiler units may hold together: what is left of the machine after the reserve, bounded by the parent grant, less what other processes use.
pub fn budget_bytes(physical: u64, reserve: u64, parent_allowance: Option<u64>, non_compiler: u64) -> u64 {
    physical.saturating_sub(reserve).min(parent_allowance.unwrap_or(u64::MAX)).saturating_sub(non_compiler)
}

/// 🧍️ One unit waiting for admission.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Waiter {
    pub predicted_bytes: u64,
    pub expected_wall_ms: Option<u64>,
    pub remaining_ms: u64,
    pub arrival: u64,
    #[serde(default)]
    pub serial: bool,
    #[serde(default)]
    pub heavy: bool,
}

/// 🏃️ One unit that runs.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Running { pub predicted_bytes: u64, pub expected_end_ms: Option<u64>, #[serde(default)] pub heavy: bool }

/// 📋️ The state the admission law judges.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub budget_bytes: u64,
    pub parent_memory_allowance_bytes: Option<u64>,
    pub frozen: bool,
    pub now_ms: u64,
    pub running: Vec<Running>,
}

/// 🥇️ Waiter priority: longest recorded remaining path first, then the largest predicted peak, then arrival order.
pub fn admission_order(waiters: &[Waiter]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..waiters.len()).collect();
    order.sort_by(|&left, &right| waiters[right].remaining_ms.cmp(&waiters[left].remaining_ms).then(waiters[right].predicted_bytes.cmp(&waiters[left].predicted_bytes)).then(waiters[left].arrival.cmp(&waiters[right].arrival)));
    order
}

/// 🚦️ Which ordered waiters start now (EASY backfilling): a waiter starts while the predicted total fits the budget, the first that does not fit holds a reservation, later ones only start if they fit and end before it or fit beside it; nothing running always lets one start; a frozen broker starts nothing while anything runs; a heavy waiter never starts beside another heavy one.
pub fn admit_waiters(state: &State, ordered: &[Waiter]) -> Vec<usize> {
    let infinite = f64::INFINITY;
    let mut admitted = Vec::new();
    let mut releases: Vec<(f64, f64)> = state.running.iter().map(|row| (row.predicted_bytes as f64, row.expected_end_ms.map_or(infinite, |at| at as f64))).collect();
    let parent = state.parent_memory_allowance_bytes.map_or(infinite, |bytes| bytes as f64);
    let mut available = (state.budget_bytes as f64).min(parent) - releases.iter().map(|row| row.0).sum::<f64>();
    let mut running = releases.len();
    let mut shadow: Option<(f64, f64)> = None;
    let mut heavy = state.running.iter().any(|row| row.heavy);
    for (index, waiter) in ordered.iter().enumerate() {
        let bytes = waiter.predicted_bytes as f64;
        let end = waiter.expected_wall_ms.map_or(infinite, |wall| (state.now_ms + wall) as f64);
        if waiter.heavy && heavy { continue; }
        if waiter.heavy { heavy = true; }
        let mut start = |available: &mut f64, running: &mut usize, releases: &mut Vec<(f64, f64)>| {
            admitted.push(index);
            *running += 1;
            *available -= bytes;
            releases.push((bytes, end));
        };
        if waiter.serial && running == 0 { start(&mut available, &mut running, &mut releases); continue; }
        if bytes > parent { continue; }
        if running == 0 { start(&mut available, &mut running, &mut releases); continue; }
        if state.frozen { break; }
        match shadow {
            None => {
                if bytes <= available { start(&mut available, &mut running, &mut releases); continue; }
                let (mut free, mut at) = (available, state.now_ms as f64);
                let mut sorted = releases.clone();
                sorted.sort_by(|left, right| left.1.total_cmp(&right.1));
                for release in sorted {
                    if free >= bytes { break; }
                    free += release.0;
                    at = release.1;
                }
                shadow = Some((at, free - bytes));
            }
            Some((at, extra)) => {
                if bytes > available || !(end < at || bytes <= extra) { continue; }
                admitted.push(index);
                running += 1;
                available -= bytes;
                if end >= at { shadow = Some((at, extra - bytes)); }
            }
        }
    }
    admitted
}

/// 🔭️ Whether a unit that asked now would queue.
pub fn admission_would_wait(state: &State, waiting: &[Waiter], candidate: Waiter) -> bool {
    let mut all = waiting.to_vec();
    all.push(candidate);
    let order = admission_order(&all);
    let ordered: Vec<Waiter> = order.iter().map(|&index| all[index]).collect();
    let position = order.iter().position(|&index| index == all.len() - 1).expect("candidate");
    !admit_waiters(state, &ordered).contains(&position)
}

/// 🧊️ Admission freeze with hysteresis: freeze when the measured memory exceeds the budget or the swap-out rate its limit, resume below the resume fraction.
pub fn admission_frozen(was_frozen: bool, actual_bytes: u64, budget_bytes: u64, swap_out_bytes_per_second: Option<u64>) -> bool {
    if actual_bytes > budget_bytes || swap_out_bytes_per_second.is_some_and(|rate| rate as f64 > number("swapOutBytesPerSecond")) { return true; }
    was_frozen && budget_bytes > 0 && actual_bytes as f64 >= number("resumeFraction") * budget_bytes as f64
}

fn effective_profile(lto: Option<&str>, profile: &str) -> String {
    let Some(lto) = lto else { return profile.to_owned() };
    let base = match profile.rfind("+lto-") { Some(at) if profile[at + 5..].bytes().all(|byte| byte.is_ascii_lowercase()) && at + 5 < profile.len() => &profile[..at], _ => profile };
    if lto == "thin" { base.to_owned() } else { format!("{base}+lto-{lto}") }
}

/// 🔑️ The scheduling identity of a unit.
pub fn unit_key(package: &str, crate_name: &str, version: &str, target: &str, crate_types: &[String], profile: &str, codegen_units: Option<u32>, lto: Option<&str>, emits_link: bool) -> String {
    let owner = if crate_name == "build_script_build" && !version.is_empty() { format!("{package}#{version}") } else { package.to_owned() };
    let mut types = crate_types.to_vec();
    types.sort();
    let units = codegen_units.map_or(String::new(), |count| format!("+cgu-{count}"));
    format!("{owner}@{crate_name}|{target}|{}{units}|{}", effective_profile(lto, profile), if emits_link { types.join(",") } else { "metadata".to_owned() })
}

/// 🖨️ The bytes of a unit's compiler outputs, excluding cache metadata and atomic temporaries.
pub fn unit_output_bytes(artifact: &str, entries: &[String], size: &dyn Fn(&str) -> u64) -> u64 {
    let stem = artifact.rsplit(['/', '\\']).next().unwrap_or(artifact);
    let ignored = |name: &str| {
        let strip = name.rsplit_once('.').filter(|(_, tail)| tail.len() == 6 && tail.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())).map_or(name, |(head, _)| head);
        [name, strip].iter().any(|candidate| [".semio-key", ".semio-unit", ".semio-run", ".d.semio-canonical"].iter().any(|suffix| candidate.ends_with(suffix)))
    };
    entries.iter().filter(|name| (name.starts_with(&format!("{stem}.")) || name.starts_with(&format!("lib{stem}."))) && !ignored(name)).map(|name| size(name)).sum()
}

/// 🧾️ One recorded measurement of a finished unit.
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub v: u8,
    pub key: String,
    pub peak_rss_bytes: u64,
    pub output_bytes: u64,
    pub wall_ms: u64,
    pub cpu_ms: u64,
    pub remaining_ms: u64,
    pub at_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<u64>,
}

/// 🗜️ Keeps the newest `window` observations of every key, ordered by time; an observation is identified by key and time.
pub fn compact_history(rows: Vec<Observation>) -> BTreeMap<String, Vec<Observation>> {
    let mut identities: BTreeMap<(u64, String), Observation> = BTreeMap::new();
    for row in rows { identities.insert((row.at_ms, row.key.clone()), row); }
    let window = number("window") as usize;
    let mut history: BTreeMap<String, Vec<Observation>> = BTreeMap::new();
    for ((_, key), row) in identities {
        let rows = history.entry(key).or_default();
        rows.push(row);
        if rows.len() > window { rows.remove(0); }
    }
    history
}

/// 📖️ Reads a unit history: only newline-terminated lines count, a torn or invalid line is a miss, an oversized file is read from its tail.
pub fn read_history(path: &Path) -> BTreeMap<String, Vec<Observation>> {
    let Ok(bytes) = std::fs::read(path) else { return BTreeMap::new() };
    let maximum = number("unitHistoryReadMaximumBytes") as usize;
    let line_maximum = number("unitHistoryReadMaximumLineBytes") as usize;
    let tail = if bytes.len() > maximum { &bytes[bytes.len() - maximum..] } else { &bytes[..] };
    let Some(end) = tail.iter().rposition(|&byte| byte == b'\n') else { return BTreeMap::new() };
    let mut lines = tail[..end].split(|&byte| byte == b'\n');
    if bytes.len() > maximum { lines.next(); }
    compact_history(lines.filter(|line| line.len() <= line_maximum).filter_map(|line| serde_json::from_slice::<Observation>(line).ok()).filter(|row| row.v == 1).collect())
}

/// 📝️ The unit history file of this compiler host.
pub fn history_path(store: &Path) -> PathBuf {
    let os = match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other };
    let arch = match std::env::consts::ARCH { "aarch64" => "arm64", "x86_64" => "x64", other => other };
    store.join(policy()["storeDirectory"].as_str().expect("store directory")).join(format!("units-{os}-{arch}.jsonl"))
}

/// 📥️ Appends one observation as a single line.
pub fn append_observation(path: &Path, row: &Observation) {
    let _ = (|| -> std::io::Result<()> {
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        let mut line = serde_json::to_string(row).map_err(std::io::Error::other)?;
        line.push('\n');
        std::fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(line.as_bytes())
    })();
}

#[path = "📏️lines/🦀️.rs"]
mod lines;

/// 📏️ Source size in lines: the modules the crate root reaches, else every Rust file below its directory without skipped directories and the folders of other packages; the reason of an unreadable closure is printed in both languages.
/// @see ./📏️lines/🦀️.rs
pub fn source_lines(source: &str) -> u64 {
    let skipped: Vec<&str> = policy()["sourceSkipDirectories"].as_array().expect("skip directories").iter().filter_map(Value::as_str).collect();
    let report = |reason: &str| for language in ["en", "de"] { eprintln!("[admission] {}", NATIVE["definitions"]["Messages"]["const"][language]["closure"].as_str().expect("closure message").replace("{source}", source).replace("{reason}", reason)); };
    let text = |field: &str| policy()[field].as_str().expect("admission text");
    lines::source_lines(source, &skipped, text("sourceExtension"), text("packageManifestFile"), text("packageDirectory"), &report)
}

/// 🌐️ Whether a unit's source comes from a registry, a git checkout or vendored code.
pub fn external_source(source: &str) -> bool {
    let normal = source.replace('\\', "/");
    policy()["externalSourceMarkers"].as_array().expect("markers").iter().filter_map(Value::as_str).any(|marker| normal.contains(marker))
}

/// 🧹️ Removes the session directories of ended builds; `alive` says whether a process id runs.
pub fn sweep_sessions(directory: &Path, alive: &dyn Fn(u32) -> bool) -> usize {
    let prefix = NATIVE["definitions"]["Protocol"]["const"]["session"]["directoryPrefix"].as_str().expect("prefix");
    let Ok(entries) = std::fs::read_dir(directory) else { return 0 };
    entries.flatten().filter(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix(prefix) else { return false };
        let Some((pid, id)) = rest.split_once('-') else { return false };
        let Ok(pid) = pid.parse::<u32>() else { return false };
        id.len() == 12 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) && !alive(pid) && std::fs::remove_dir_all(entry.path()).is_ok()
    }).count()
}

fn wall_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🎯️ Whether a unit is a linked primary native executable, which needs physical headroom.
pub fn strict_native_link(request: &AdmitRequest) -> bool {
    request.primary && request.crate_name != "build_script_build" && request.crate_types.iter().any(|kind| kind == "bin") && request.emits_link && !wasm_target(&request.target)
}

/// 🎯️ Whether a unit is a linked primary WebAssembly component final, which needs full custody.
pub fn strict_wasm_link(request: &AdmitRequest) -> bool {
    request.primary && request.crate_name != "build_script_build" && request.crate_types.iter().any(|kind| kind == "cdylib") && request.emits_link && wasm_target(&request.target)
}

fn wasm_target(target: &str) -> bool {
    ["wasm32", "wasm64"].iter().any(|prefix| target.strip_prefix(prefix).is_some_and(|rest| rest.is_empty() || rest.starts_with('-')))
}

/// 🌡️ The inputs of the availability law.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Availability {
    pub predicted_bytes: u64,
    pub available_bytes: Option<u64>,
    pub total_bytes: u64,
    pub running_unrealized_bytes: u64,
    pub running_units: usize,
    pub waited_milliseconds: u64,
    pub require_physical_room: bool,
    pub strict_physical_room: bool,
    pub forced: bool,
    pub granted: bool,
    pub alone: bool,
    pub warden_level: Option<String>,
    pub warden_trigger: Option<String>,
    pub warden_shedding: bool,
    pub swap_out_bytes_per_second: Option<u64>,
    pub cancelled: bool,
}

/// 💧 The physical headroom used by the admission decision.
pub fn spendable_bytes(input: &Availability) -> Option<i128> {
    let margin = (input.total_bytes as f64 * NATIVE["definitions"]["Admission"]["const"]["available"]["marginBasisPoints"].as_f64().expect("margin") / 10000.0).floor() as i128;
    input.available_bytes.map(|available| available as i128 - margin - input.running_unrealized_bytes as i128)
}

/// 🌡️ Holds compilation at warden guard or danger and during swap growth, and lets a unit start only where measured free memory carries its estimate, on unknown availability or after the idle wait bound.
pub fn available_admission(input: &Availability) -> (bool, &'static str) {
    let policy = &NATIVE["definitions"]["Admission"]["const"]["available"];
    let level = input.warden_level.as_deref();
    let shed = level == Some("danger") || (level == Some("guard") && input.warden_shedding);
    let granted = !input.strict_physical_room && input.granted && input.running_units == 0 && (!shed || input.forced);
    let own_overrun = input.alone && input.running_units == 0 && level == Some("guard") && input.warden_trigger.as_deref() == Some("grant");
    if !granted && !own_overrun && matches!(level, Some("guard" | "danger")) { return (false, "warden"); }
    if input.swap_out_bytes_per_second.is_some_and(|rate| rate as f64 > number("swapOutBytesPerSecond")) { return (false, "swap"); }
    if granted { return (true, "granted"); }
    if input.alone && input.running_units == 0 && (level == Some("calm") || own_overrun) { return (true, "alone"); }
    let Some(available) = input.available_bytes else { return if input.require_physical_room || input.strict_physical_room { (false, "available") } else { (true, "unknown") } };
    if input.predicted_bytes as i128 <= spendable_bytes(input).expect("available bytes") { return (true, "fits"); }
    let wait = policy["waitMilliseconds"].as_f64().expect("wait") * if input.cancelled { 2.0 } else { 1.0 };
    let waited_out = !input.strict_physical_room && (!input.require_physical_room || input.forced) && level == Some("calm") && input.running_units == 0 && (!input.forced || available >= input.predicted_bytes) && input.waited_milliseconds as f64 >= wait;
    if waited_out { (true, "waited-out") } else { (false, "available") }
}

/// 💽️ The memory the host has available for new work right now, by the platform's own call through plain FFI.
pub fn host_available_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        return text.lines().find_map(|line| line.strip_prefix("MemAvailable:")).and_then(|rest| rest.split_whitespace().next()?.parse::<u64>().ok()).map(|kib| kib * 1024);
    }
    #[cfg(target_os = "macos")]
    {
        #[repr(C)]
        #[derive(Default)]
        struct Vm { free: u32, active: u32, inactive: u32, wire: u32, zero_fill: u64, reactivations: u64, pageins: u64, pageouts: u64, faults: u64, cow_faults: u64, lookups: u64, hits: u64, purges: u64, purgeable: u32, speculative: u32, decompressions: u64, compressions: u64, swapins: u64, swapouts: u64, compressor: u32, throttled: u32, external: u32, internal: u32, uncompressed: u64 }
        unsafe extern "C" {
            fn mach_host_self() -> u32;
            fn host_statistics64(host: u32, flavor: i32, info: *mut Vm, count: *mut u32) -> i32;
            fn sysconf(name: i32) -> i64;
        }
        let mut vm = Vm::default();
        let mut count = (std::mem::size_of::<Vm>() / 4) as u32;
        if unsafe { host_statistics64(mach_host_self(), 4, &mut vm, &mut count) } != 0 { return None; }
        let page = u64::try_from(unsafe { sysconf(29) }).ok()?;
        let cooling = u64::from(vm.inactive) + u64::from(vm.speculative);
        let cache = u64::from(vm.external) + u64::from(vm.purgeable);
        return Some((u64::from(vm.free) + cooling.max(cache)) * page);
    }
    #[cfg(windows)]
    {
        return memory_status().map(|status| status.1);
    }
    #[allow(unreachable_code)]
    None
}

/// 🧠️ The physical memory of the host, by the platform's own call through plain FFI.
pub fn host_total_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        return text.lines().find_map(|line| line.strip_prefix("MemTotal:")).and_then(|rest| rest.split_whitespace().next()?.parse::<u64>().ok()).map(|kib| kib * 1024);
    }
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" { fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, length: *mut usize, new: *mut std::ffi::c_void, size: usize) -> i32; }
        let (mut bytes, mut length) = (0u64, 8usize);
        return (unsafe { sysctlbyname(c"hw.memsize".as_ptr(), (&mut bytes as *mut u64).cast(), &mut length, std::ptr::null_mut(), 0) } == 0).then_some(bytes);
    }
    #[cfg(windows)]
    {
        return memory_status().map(|status| status.0);
    }
    #[allow(unreachable_code)]
    None
}

#[cfg(windows)]
fn memory_status() -> Option<(u64, u64)> {
    #[repr(C)]
    struct Status { length: u32, load: u32, total: u64, available: u64, page_total: u64, page_available: u64, virtual_total: u64, virtual_available: u64, extended: u64 }
    unsafe extern "system" { fn GlobalMemoryStatusEx(status: *mut Status) -> i32; }
    let mut status = Status { length: std::mem::size_of::<Status>() as u32, load: 0, total: 0, available: 0, page_total: 0, page_available: 0, virtual_total: 0, virtual_available: 0, extended: 0 };
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some((status.total, status.available))
}

fn warden_policy() -> &'static Value { &WARDEN["definitions"]["Policy"]["const"] }

fn warden_pressure(directory: &Path) -> Option<warden::Pressure> {
    let path = directory.join(warden_policy()["stateFile"].as_str()?);
    let maximum = NATIVE["definitions"]["WardenObservation"]["const"]["maximumStateBytes"].as_u64()?;
    let version = WARDEN["definitions"]["State"]["properties"]["version"]["const"].as_u64()?;
    warden::read_pressure(&path, maximum, version)
}

/// 📨️ The admission request of the scheduler wrapper (`AdmitRequestV1`), the fields the broker reads.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdmitRequest {
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub package: String,
    pub version: String,
    pub target: String,
    pub crate_types: Vec<String>,
    pub out_dir: String,
    pub extra_filename: String,
    pub source: String,
    pub primary: bool,
    pub emits_link: bool,
    pub codegen_units: Option<u32>,
    pub lto: Option<String>,
    #[serde(default)]
    pub alone: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rss { charged_bytes: u64 }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Done { exit: i64, peak_rss_bytes: u64, user_ms: u64, sys_ms: u64, start_ms: u64, end_ms: u64 }

struct Entry {
    waiter: Waiter,
    predicted_bytes: u64,
    charged_bytes: u64,
    expected_end_ms: Option<u64>,
    running: bool,
    heavy: bool,
    request_ms: u64,
    strict: bool,
    require_room: bool,
    held: Option<&'static str>,
    grown: Option<growth::Grown>,
    owned_extra: Option<u64>,
}

#[derive(Default)]
struct Book { entries: BTreeMap<u64, Entry>, next: u64, frozen: bool, completed: u64, warden: warden::Monitor, unit_pressure: Option<warden::Pressure> }

/// ⚙️ What a broker needs to start.
pub struct Config {
    pub endpoint: PathBuf,
    pub physical_bytes: u64,
    pub parent_allowance_bytes: Option<u64>,
    pub store: PathBuf,
    pub profile: String,
    pub warden_directory: Option<PathBuf>,
    pub holds: bool,
    pub growth: Option<growth::Growth>,
    /// 📝 The capacity directory a refused or grown unit leaves its peak hint in (`cargo::write_peak_hint`).
    pub hint_directory: Option<PathBuf>,
}

enum Schedule { Settled(bool), ObserveWarden }

struct Shared {
    book: Mutex<Book>,
    warden_read: Mutex<()>,
    changed: Condvar,
    config: Config,
    history: Mutex<BTreeMap<String, Vec<Observation>>>,
    sizes: Mutex<std::collections::HashMap<String, u64>>,
    stop: Arc<AtomicBool>,
    account: Arc<growth::Account>,
    attempts: attempt::Attempts,
    owned_growth: attempt::growth::Pending,
    owned_port: OnceLock<(attempt::ParentBook, Arc<dyn attempt::growth::ParentPort>)>,
}

impl Shared {
    fn new(config: Config) -> Arc<Self> {
        let history = read_history(&history_path(&config.store));
        let stop = Arc::new(AtomicBool::new(false));
        let account = growth::Account::new(config.parent_allowance_bytes, config.growth.clone(), stop.clone());
        Arc::new(Self { book: Mutex::new(Book::default()), warden_read: Mutex::new(()), changed: Condvar::new(), config, history: Mutex::new(history), sizes: Mutex::new(Default::default()), owned_growth: attempt::growth::Pending::new(stop.clone()), owned_port: OnceLock::new(), stop, account, attempts: attempt::Attempts::default() })
    }

    fn allowance(&self) -> Option<u64> { self.account.allowance() }

    fn discard(&self, book: &mut Book, id: u64) -> Option<growth::Grown> {
        let grown = book.entries.remove(&id)?.grown?;
        self.account.shrink(grown.extra_bytes);
        Some(grown)
    }

    fn budget(&self) -> u64 { budget_bytes(self.config.physical_bytes, reserve_bytes(self.config.physical_bytes), self.allowance(), 0) }

    fn schedule<'a>(&'a self, book: std::sync::MutexGuard<'a, Book>) -> bool {
        let (_book, started) = self.reschedule(book);
        self.changed.notify_all();
        started
    }

    fn reschedule<'a>(&'a self, mut book: std::sync::MutexGuard<'a, Book>) -> (std::sync::MutexGuard<'a, Book>, bool) {
        if let Schedule::Settled(started) = self.reschedule_locked(&mut book, None) { return (book, started); }
        drop(book);
        let _reader = self.warden_read.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(directory) = self.config.warden_directory.as_deref() else { return (self.lock(), false); };
        let pressure = warden_pressure(directory);
        let mut book = self.lock();
        let maximum_age = warden_policy()["staleMilliseconds"].as_u64().expect("warden freshness");
        let signal = book.warden.observe(wall_ms(), maximum_age, pressure.as_ref().map(|sample| sample.at_ms));
        book.unit_pressure = if matches!(&signal, warden::Signal::Observed) { pressure } else { None };
        let result = self.reschedule_locked(&mut book, Some((signal, pressure.as_ref())));
        (book, matches!(result, Schedule::Settled(true)))
    }

    fn reschedule_locked(&self, book: &mut Book, warden: Option<(warden::Signal, Option<&warden::Pressure>)>) -> Schedule {
        let owned = book.entries.iter().find_map(|(&id, entry)| Some((id, entry.owned_extra?)));
        let blocked = match owned {
            Some(_) => book.entries.values().any(|entry| entry.running),
            None => self.owned_port.get().is_some() && self.attempts.has_live_funding(),
        };
        if blocked {
            return Schedule::Settled(false);
        }
        let allowance = if let Some((_, extra)) = owned {
            self.config.parent_allowance_bytes.map(|base| base.saturating_add(extra))
        } else {
            self.allowance()
        };
        let budget = budget_bytes(self.config.physical_bytes, reserve_bytes(self.config.physical_bytes), allowance, 0);
        let charged: u64 = book.entries.values().filter(|entry| entry.running).map(|entry| entry.charged_bytes).sum();
        book.frozen = admission_frozen(book.frozen, charged, budget, None);
        let now = wall_ms();
        let state = State {
            budget_bytes: budget,
            parent_memory_allowance_bytes: allowance,
            frozen: book.frozen,
            now_ms: now,
            running: book.entries.values().filter(|entry| entry.running).map(|entry| Running { predicted_bytes: entry.predicted_bytes.max(entry.charged_bytes), expected_end_ms: entry.expected_end_ms, heavy: entry.heavy }).collect(),
        };
        let waiting: Vec<(u64, Waiter)> = book.entries.iter().filter(|(id, entry)| !entry.running && owned.is_none_or(|(exact, _)| exact == **id)).map(|(&id, entry)| (id, entry.waiter)).collect();
        let waiters: Vec<Waiter> = waiting.iter().map(|row| row.1).collect();
        let order = admission_order(&waiters);
        let ordered: Vec<Waiter> = order.iter().map(|&index| waiters[index]).collect();
        let candidates = admit_waiters(&state, &ordered);
        if candidates.is_empty() { return Schedule::Settled(false); }
        if self.config.holds && self.config.warden_directory.is_some() && warden.is_none() { return Schedule::ObserveWarden; }
        let available = if self.config.holds { host_available_bytes() } else { None };
        let mut running_units = state.running.len();
        let mut started = false;
        let mut unrealized: u64 = book.entries.values().filter(|entry| entry.running).map(|entry| entry.predicted_bytes.saturating_sub(entry.charged_bytes)).sum();
        for position in candidates {
            let id = waiting[order[position]].0;
            let Some(entry) = book.entries.get_mut(&id) else { continue };
            let granted = allowance.is_some() && !entry.require_room && running_units == 0 && (entry.waiter.serial || allowance.is_some_and(|bytes| entry.predicted_bytes <= bytes));
            let alone = allowance.is_some_and(|bytes| running_units == 0 && entry.predicted_bytes <= bytes);
            let verdict = if matches!(&warden, Some((warden::Signal::Lost, _))) { (false, "warden") } else if self.config.holds {
                let sample = match &warden { Some((warden::Signal::Observed, sample)) => *sample, _ => None };
                available_admission(&Availability {
                    predicted_bytes: entry.predicted_bytes, available_bytes: available, total_bytes: self.config.physical_bytes, running_unrealized_bytes: unrealized, running_units,
                    waited_milliseconds: now.saturating_sub(entry.request_ms), require_physical_room: entry.require_room, strict_physical_room: entry.strict && allowance.is_some(),
                    forced: false, granted, alone, warden_level: warden.as_ref().map(|_| sample.map_or("calm", |sample| sample.level).to_owned()), warden_trigger: sample.and_then(|sample| sample.trigger).map(str::to_owned),
                    warden_shedding: sample.is_some_and(|sample| sample.shedding), swap_out_bytes_per_second: sample.and_then(|sample| sample.swap_out_bytes_per_second), cancelled: false,
                })
            } else { (true, "fits") };
            if !verdict.0 { entry.held = Some(verdict.1); continue; }
            entry.held = None;
            entry.running = true;
            started = true;
            entry.expected_end_ms = entry.waiter.expected_wall_ms.map(|wall| now + wall);
            running_units += 1;
            unrealized += entry.predicted_bytes;
        }
        if started { self.changed.notify_all(); }
        Schedule::Settled(started)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Book> { self.book.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }

    fn lines_of(&self, source: &str) -> u64 {
        if let Some(lines) = self.sizes.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(source) { return *lines; }
        let lines = source_lines(source);
        self.sizes.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(source.to_owned(), lines);
        lines
    }
}

/// 🛰️ A running broker: it answers admission requests on its socket until dropped.
pub struct Broker { shared: Arc<Shared>, listener: Option<std::thread::JoinHandle<()>> }

fn say(stream: &mut impl Write, line: &str) -> bool { stream.write_all(line.as_bytes()).and_then(|()| stream.write_all(b"\n")).is_ok() }

fn estimate(shared: &Shared, request: &AdmitRequest) -> (String, Waiter, u64, bool) {
    let key = unit_key(&request.package, &request.crate_name, &request.version, &request.target, &request.crate_types, &shared.config.profile, request.codegen_units, request.lto.as_deref(), request.emits_link);
    let lines = shared.lines_of(&request.source);
    let history = shared.history.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
    let exact = forecast_history(history.get(&key).map_or(&[][..], Vec::as_slice), lines);
    let component_final = request.emits_link && request.crate_types.iter().any(|kind| kind == "cdylib") && request.target != "host";
    let external = external_source(&request.source);
    let sibling = if !exact.is_empty() || component_final { Vec::new() } else { sibling_history(&key, lines, &history, external) };
    let profile = key_parts(&key).map_or("", |parts| parts[2]).to_owned();
    let component = component_final.then(|| component_final_peaks(&history, &profile, Some(&request.target)));
    let own = if component_final && exact.is_empty() { history.get(&key).cloned().unwrap_or_default() } else { Vec::new() };
    let used = if !exact.is_empty() { &exact } else if !sibling.is_empty() { &sibling } else { &own };
    let peaks: Vec<f64> = used.iter().map(|row| row.peak_rss_bytes as f64).collect();
    let cold_unit = exact.is_empty() && sibling.is_empty() && !component_final;
    let lean = key_parts(&key).and_then(|parts| lto_of_profile(parts[2])).is_some_and(|name| name == "off" || name == "false");
    let predicted = predict_peak_bytes(&peaks, &Cold { kloc: if cold_unit { lines as f64 / 1000.0 } else { 0.0 }, component: component.as_deref(), external, budget_bytes: if cold_unit { unit_ceiling::budget_bytes(&key).map(|bytes| bytes as f64) } else { None }, lean });
    let predicted = if cold_unit { class_ceiling_bytes(&key, predicted, &history) } else { predicted };
    let predicted = if exact.is_empty() && strict_native_link(request) {
        let recorded = semio_framework_capacity_run_request::cargo::recorded_peak_megabytes(&request.package, &request.crate_name, &request.crate_types).map(|megabytes| (megabytes << 20) as f64);
        predicted.max(recorded.map_or_else(|| unit_ceiling::budget_bytes(&key).unwrap_or(0), |peak| predict_peak_bytes(&[peak], &Cold::default())))
    } else { predicted };
    let heavy = key_parts(&key).is_some_and(|parts| parts[0].split_once('@').is_some_and(|(_, name)| unit_ceiling::carved(name, parts[1])));
    let walls: Vec<f64> = used.iter().map(|row| row.wall_ms as f64).collect();
    (key, Waiter { predicted_bytes: predicted, expected_wall_ms: expected_wall_ms(&walls), remaining_ms: used.last().map_or(0, |row| row.remaining_ms), arrival: 0, serial: false, heavy }, lines, cold_unit)
}

type Reading = Box<dyn std::io::Read + Send>;
type Writing = Box<dyn ConnectedWriter>;

trait ConnectedWriter: Write + Send {
    fn abort(&self);
}

#[cfg(unix)]
impl ConnectedWriter for std::os::unix::net::UnixStream {
    fn abort(&self) { peer::abort_unix(self); }
}

#[cfg(windows)]
impl ConnectedWriter for std::fs::File {
    fn abort(&self) { peer::abort_local_pipe(self); }
}

struct Connection {
    read: Reading,
    writer: Writing,
    peer: Option<peer::PeerProcess>,
}

/// 🛑️ The wire refusal of a unit: `retryable:false` marks a parent-memory refusal no growth round could have lifted (`RefusalV1.retryable`), so the caller reports it as final instead of queueing it again.
fn refuse(writer: &mut Writing, reason: &str, predicted: u64, allowance: u64, final_refusal: bool) {
    let tail = if final_refusal && reason == "parent-memory" { r#","retryable":false"# } else { "" };
    say(writer, &format!(r#"{{"v":1,"op":"refused","reason":"{reason}","predictedBytes":{predicted},"allowanceBytes":{allowance}{tail}}}"#));
}

fn read_frame(reader: &mut impl BufRead, maximum: u64) -> Option<String> {
    let mut bytes = Vec::new();
    reader.take(maximum).read_until(b'\n', &mut bytes).ok()?;
    if bytes.last() != Some(&b'\n') { return None; }
    String::from_utf8(bytes).ok()
}

fn listen(shared: &Arc<Shared>, read: Reading) -> (mpsc::Receiver<String>, Arc<AtomicBool>) {
    let (sender, lines) = mpsc::sync_channel(broker_rule("maximumPendingFrames") as usize);
    let gone = Arc::new(AtomicBool::new(false));
    let (flag, shared) = (gone.clone(), shared.clone());
    let maximum = broker_rule("maximumFrameBytes");
    std::thread::spawn(move || {
        let mut reader = BufReader::new(read);
        while let Some(line) = read_frame(&mut reader, maximum) {
            if sender.send(line).is_err() { break; }
        }
        flag.store(true, Ordering::Release);
        drop(shared.lock());
        shared.changed.notify_all();
    });
    (lines, gone)
}

fn read_owned_growth_frame(line: &str) -> Option<attempt::wire::Frame> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    struct Raw {
        v: u8,
        op: String,
        attempt: u64,
        source_digest: String,
        local_input_key: String,
    }
    if line.len() > 512 { return None; }
    let raw: Raw = serde_json::from_str(line).ok()?;
    attempt::wire::Frame::verified_shape(raw.v, &raw.op, raw.attempt, raw.source_digest, raw.local_input_key)
}

fn admit_owned_connection(
    shared: &Shared, peer: Option<peer::PeerProcess>, first: &str,
    lines: &mpsc::Receiver<String>, writer: &mut Writing, gone: &AtomicBool,
) -> Option<(String, attempt::AdmittedPeer)> {
    let connected = || !gone.load(Ordering::Acquire) && !shared.stop.load(Ordering::Acquire);
    let result = (|| {
        connected().then_some(())?;
        let frame = read_owned_growth_frame(first)?;
        let attached = shared.attempts.authorize(&frame, peer?)?;
        attached.exchange(&frame, connected, |ack| say(writer, ack), || lines.recv_timeout(Duration::from_secs(5)).ok())
    })();
    if result.is_none() && connected() { say(writer, attempt::wire::REFUSAL); }
    result
}

fn serve(shared: Arc<Shared>, connection: Connection) {
    let Connection { read, mut writer, peer } = connection;
    let (lines, gone) = listen(&shared, read);
    let Ok(first) = lines.recv() else { return };
    let Ok(request) = serde_json::from_str::<Value>(&first) else { return };
    let (request, owned) = match request["op"].as_str() {
        Some("admit") => (request, None),
        Some("growth-attach" | "growth-detach") => {
            let Some((line, owner)) = admit_owned_connection(&shared, peer, &first, &lines, &mut writer, &gone) else { return; };
            let Ok(admit) = serde_json::from_str::<Value>(&line) else { return };
            (admit, Some(owner))
        }
        _ => { writer.abort(); return; }
    };
    let owned_live = || owned.as_ref().is_none_or(attempt::AdmittedPeer::current);
    let measured_peer = peer.map(peer::PeerProcess::process).filter(|process| request["pid"].as_u64() == Some(process.pid));
    let Ok(admit) = serde_json::from_value::<AdmitRequest>(request) else { return };
    let (key, mut waiter, lines_of, cold) = estimate(&shared, &admit);
    let strict = strict_native_link(&admit) || strict_wasm_link(&admit);
    let unit = if admit.crate_name == "build_script_build" { key.clone() } else { admit.crate_name.clone() };
    let mut stage = growth::Stage::new(waiter.predicted_bytes);
    stage.offered = admit.alone;
    let mut owned_funding = None;
    let heartbeat = Duration::from_millis(broker_rule("heartbeatMilliseconds"));
    if let Some(owner) = owned.as_ref() {
        if !owned_live() { say(&mut writer, attempt::wire::REFUSAL); return; }
        let Some(base) = shared.config.parent_allowance_bytes else { say(&mut writer, attempt::wire::GROWTH_UNAVAILABLE); return; };
        if waiter.predicted_bytes > base {
            let Some((parent, port)) = shared.owned_port.get().filter(|_| waiter.predicted_bytes <= shared.config.physical_bytes) else {
                say(&mut writer, attempt::wire::GROWTH_UNAVAILABLE);
                return;
            };
            let extra_megabytes = (waiter.predicted_bytes - base).div_ceil(1 << 20);
            let Some(extra_bytes) = extra_megabytes.checked_mul(1 << 20) else { say(&mut writer, attempt::wire::GROWTH_UNAVAILABLE); return; };
            let request = attempt::growth::Request {
                parent, peer: owner, unit: &key, predicted_bytes: waiter.predicted_bytes, extra_megabytes,
                wait: growth::Policy::default().wait, pulse: heartbeat, gone: gone.clone(),
            };
            let result = shared.owned_growth.acquire(request, port.clone(), |frame| say(&mut writer, frame), |wait| match lines.recv_timeout(wait) {
                Ok(line) => attempt::growth::Read::Frame(read_owned_growth_frame(&line)),
                Err(mpsc::RecvTimeoutError::Timeout) => attempt::growth::Read::Idle,
                Err(mpsc::RecvTimeoutError::Disconnected) => attempt::growth::Read::Closed,
            });
            let attempt::growth::Verdict::Funded(revoked) = result else { return; };
            owned_funding = Some((extra_bytes, revoked));
        }
    } else {
        let mut queued = || say(&mut writer, r#"{"v":1,"op":"verdict","admitted":false}"#);
        if !stage.settle(&shared.account, &unit, strict, cold, &gone, &mut queued) {
            if let Some(directory) = shared.config.hint_directory.as_deref().filter(|_| shared.allowance().is_some_and(|allowance| stage.predicted > allowance)) {
                semio_framework_capacity_run_request::cargo::write_peak_hint(directory, semio_framework_capacity_run_request::cargo::UnitKind::of_unit(admit.emits_link), &admit.package, stage.predicted.div_ceil(1 << 20));
            }
            shared.account.give_back(stage.grown.take());
            return;
        }
    }
    let owned_extra = owned_funding.as_ref().map(|(extra, _)| *extra);
    let allowance = if let Some(extra) = owned_extra {
        shared.config.parent_allowance_bytes.map(|base| base.saturating_add(extra))
    } else {
        shared.allowance()
    };
    let (predicted, total) = (stage.predicted, shared.config.physical_bytes);
    let leave_hint = || if let Some(directory) = &shared.config.hint_directory { semio_framework_capacity_run_request::cargo::write_peak_hint(directory, semio_framework_capacity_run_request::cargo::UnitKind::of_unit(admit.emits_link), &admit.package, predicted.div_ceil(1 << 20)); };
    if stage.grown.is_some() || owned_extra.is_some() { leave_hint(); }
    if stage.refusal.is_none() && predicted > total {
        shared.account.give_back(stage.grown.take());
        refuse(&mut writer, "beyond-host", predicted, total, false);
        return;
    }
    let named = stage.refusal.map(|denied| denied.allowance_bytes).or(allowance);
    if let Some(named) = named.filter(|&named| stage.refusal.is_some() || predicted > named) {
        leave_hint();
        shared.account.give_back(stage.grown.take());
        refuse(&mut writer, stage.refusal.map_or("parent-memory", |denied| denied.reason), predicted, named, stage.refusal.is_none());
        return;
    }
    waiter.predicted_bytes = predicted;
    waiter.serial = stage.serial;
    let require_room = owned_extra.is_some() || strict || (allowance.is_some() && admit.target != "host" && admit.crate_types.iter().any(|kind| kind == "cdylib"));
    let id = {
        let mut book = shared.lock();
        let id = book.next;
        book.next += 1;
        book.entries.insert(id, Entry { waiter: Waiter { arrival: id, ..waiter }, predicted_bytes: waiter.predicted_bytes, charged_bytes: 0, expected_end_ms: None, running: false, heavy: waiter.heavy, request_ms: wall_ms(), strict, require_room, held: None, grown: stage.grown.take(), owned_extra });
        shared.schedule(book);
        id
    };
    let leave = |shared: &Shared| {
        let grown = { let mut book = shared.lock(); let grown = shared.discard(&mut book, id); shared.schedule(book); grown };
        if let Some(grown) = grown { grown.release(); }
    };
    let funded_live = || owned_funding.as_ref().is_none_or(|(_, revoked)| matches!(revoked.try_recv(), Err(mpsc::TryRecvError::Empty)));
    let mut book = shared.lock();
    loop {
        if book.entries.get(&id).is_some_and(|entry| entry.running) { break; }
        if shared.stop.load(Ordering::Acquire) || gone.load(Ordering::Acquire) {
            let grown = shared.discard(&mut book, id);
            shared.schedule(book);
            if let Some(grown) = grown { grown.release(); }
            return;
        }
        if !say(&mut writer, r#"{"v":1,"op":"verdict","admitted":false}"#) {
            let grown = shared.discard(&mut book, id);
            shared.schedule(book);
            if let Some(grown) = grown { grown.release(); }
            return;
        }
        book = shared.changed.wait_timeout(book, heartbeat).unwrap_or_else(|poisoned| poisoned.into_inner()).0;
        if owned.is_some() {
            drop(book);
            if !owned_live() || !funded_live() {
                leave(&shared);
                say(&mut writer, attempt::wire::REFUSAL);
                return;
            }
            book = shared.lock();
        }
        if shared.config.holds || shared.owned_port.get().is_some() { book = shared.reschedule(book).0; }
    }
    drop(book);
    if !owned_live() || !funded_live() {
        leave(&shared);
        say(&mut writer, attempt::wire::REFUSAL);
        return;
    }
    let admitted_at = wall_ms();
    if !say(&mut writer, r#"{"v":1,"op":"verdict","admitted":true}"#) { leave(&shared); return; }
    let started = Instant::now();
    let elapsed = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let mut measurements = tree_peak::Measurement::default();
    #[cfg(target_os = "macos")]
    let mut tree = semio_framework_process_identity::OwnedChildTree::default();
    #[cfg(target_os = "macos")]
    let (tree_process_limit, tree_deadline) = {
        let limits = &NATIVE["definitions"]["UnitTreePolicy"]["const"];
        (limits["maximumProcesses"].as_u64().expect("unit tree process limit") as usize,
            Duration::from_millis(limits["sampleDeadlineMilliseconds"].as_u64().expect("unit tree deadline")))
    };
    loop {
        let line = if owned.is_some() {
            if !owned_live() || !funded_live() || shared.stop.load(Ordering::Acquire) {
                writer.abort();
                leave(&shared);
                return;
            }
            match lines.recv_timeout(heartbeat) {
                Ok(line) => line,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => { leave(&shared); return; }
            }
        } else {
            let Ok(line) = lines.recv() else { leave(&shared); return };
            line
        };
        let Ok(message) = serde_json::from_str::<Value>(&line) else { leave(&shared); return };
        match message["op"].as_str() {
            Some("heartbeat") => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Heartbeat { v: f64, op: String }
                if !matches!(serde_json::from_str::<Heartbeat>(&line), Ok(heartbeat) if heartbeat.v == 1.0 && heartbeat.op == "heartbeat") { leave(&shared); return; }
            },
            Some("rss") => if let Ok(sample) = serde_json::from_value::<Rss>(message) {
                let mut book = shared.lock();
                if let Some(entry) = book.entries.get_mut(&id) { entry.charged_bytes = sample.charged_bytes; }
                shared.schedule(book);
            },
            Some("done") => {
                let done = serde_json::from_value::<Done>(message).ok();
                if let Some(done) = done.as_ref().filter(|done| done.exit == 0) {
                    record(&shared, &admit, &key, lines_of, done);
                }
                let grown = {
                    let mut book = shared.lock();
                    let grown = shared.discard(&mut book, id);
                    book.completed += 1;
                    shared.schedule(book);
                    grown
                };
                if let Some(grown) = grown { grown.release(); }
                if let (Some(peer), Some(_), Some(_)) = (owned.as_ref(), done.as_ref(), owned_extra) {
                    peer.release_funding();
                    shared.schedule(shared.lock());
                }
                if let Some(done) = done.filter(|done| done.exit == 0) {
                    tree_peak::publish(&history_path(&shared.config.store), &key, done.end_ms, &measurements.finish(elapsed()));
                }
                return;
            }
            _ => { leave(&shared); return; }
        }
        if let Some(process) = measured_peer {
            measurements.observe(elapsed(), || {
                classify_unit_pressure(shared.lock().unit_pressure, admitted_at, wall_ms())
            }, cfg!(target_os = "macos"), || {
                #[cfg(target_os = "macos")]
                return tree.observe(process, admitted_at, tree_process_limit, tree_deadline,
                    || shared.stop.load(Ordering::Acquire) || gone.load(Ordering::Acquire));
                #[cfg(not(target_os = "macos"))]
                {
                    let _ = process;
                    None
                }
            });
        }
    }
}

fn classify_unit_pressure(sample: Option<warden::Pressure>, admitted_at: u64, now: u64) -> tree_peak::Pressure {
    use tree_peak::Pressure;
    let maximum_age = warden_policy()["staleMilliseconds"].as_u64().expect("warden freshness");
    let Some(sample) = sample.filter(|sample| sample.at_ms >= admitted_at &&
        now.checked_sub(sample.at_ms).is_some_and(|age| age <= maximum_age)) else { return Pressure::Unavailable };
    if sample.level != "calm" || sample.shedding || sample.host_pressure == Some("pressure") ||
        sample.swap_out_bytes_per_second.is_some_and(|rate| rate >= number("swapOutBytesPerSecond") as u64) {
        Pressure::PressureObserved
    } else if sample.host_pressure == Some("normal") {
        Pressure::NormalObserved
    } else {
        Pressure::Unavailable
    }
}

fn record(shared: &Shared, request: &AdmitRequest, key: &str, lines: u64, done: &Done) {
    let artifact = format!("{}/{}{}", request.out_dir.trim_end_matches(['/', '\\']), request.crate_name, request.extra_filename);
    let entries: Vec<String> = std::fs::read_dir(&request.out_dir).map(|list| list.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect()).unwrap_or_default();
    let output = unit_output_bytes(&artifact, &entries, &|name| std::fs::metadata(Path::new(&request.out_dir).join(name)).map_or(0, |meta| meta.len()));
    let wall = done.end_ms.saturating_sub(done.start_ms);
    let row = Observation { v: 1, key: key.to_owned(), peak_rss_bytes: done.peak_rss_bytes, output_bytes: output, wall_ms: wall, cpu_ms: done.user_ms + done.sys_ms, remaining_ms: wall, at_ms: done.end_ms, lines: Some(lines) };
    append_observation(&history_path(&shared.config.store), &row);
    let mut history = shared.history.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let rows = history.entry(key.to_owned()).or_default();
    rows.push(row);
    let window = number("window") as usize;
    if rows.len() > window { rows.remove(0); }
}

/// 📊️ What a broker holds right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats { pub running: usize, pub waiting: usize, pub completed: u64, pub budget_bytes: u64 }

impl Broker {
    /// 🚀️ Starts a broker on `config.endpoint`, a Unix socket.
    #[cfg(unix)]
    pub fn start(config: Config) -> std::io::Result<Self> {
        let _ = std::fs::remove_file(&config.endpoint);
        let listener = std::os::unix::net::UnixListener::bind(&config.endpoint)?;
        listener.set_nonblocking(true)?;
        let shared = Shared::new(config);
        let poll = Duration::from_millis(broker_rule("listenerPollMilliseconds"));
        let accepting = shared.clone();
        let handle = std::thread::spawn(move || {
            while !accepting.stop.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let shared = accepting.clone();
                        let _ = stream.set_nonblocking(false);
                        if let Ok(writer) = stream.try_clone() {
                            std::thread::spawn(move || {
                                let peer = peer::observe_unix(&stream);
                                serve(shared, Connection { read: Box::new(stream), writer: Box::new(writer), peer });
                            });
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(poll),
                    Err(_) => std::thread::sleep(poll),
                }
            }
        });
        Ok(Self { shared, listener: Some(handle) })
    }

    /// 🚀️ Starts a broker on `config.endpoint`, a named pipe (`\\.\pipe\name`).
    #[cfg(windows)]
    pub fn start(config: Config) -> std::io::Result<Self> {
        use std::os::windows::ffi::OsStrExt;
        use std::os::windows::io::FromRawHandle;
        unsafe extern "system" {
            fn CreateNamedPipeW(name: *const u16, open_mode: u32, pipe_mode: u32, instances: u32, output: u32, input: u32, timeout: u32, attributes: *mut std::ffi::c_void) -> isize;
            fn ConnectNamedPipe(pipe: isize, overlapped: *mut std::ffi::c_void) -> i32;
        }
        let name: Vec<u16> = config.endpoint.as_os_str().encode_wide().chain([0]).collect();
        let shared = Shared::new(config);
        let first = unsafe { CreateNamedPipeW(name.as_ptr(), 0x0000_0003 | 0x0008_0000, peer::LOCAL_PIPE_MODE, 255, 65536, 65536, 0, std::ptr::null_mut()) };
        if first == -1 { return Err(std::io::Error::last_os_error()); }
        let accepting = shared.clone();
        let handle = std::thread::spawn(move || {
            let mut pipe = first;
            while !accepting.stop.load(Ordering::Acquire) {
                let connected = unsafe { ConnectNamedPipe(pipe, std::ptr::null_mut()) } != 0 || std::io::Error::last_os_error().raw_os_error() == Some(535);
                let file = unsafe { std::fs::File::from_raw_handle(pipe as *mut std::ffi::c_void) };
                if accepting.stop.load(Ordering::Acquire) { return; }
                if connected {
                    if let Ok(writer) = file.try_clone() {
                        let shared = accepting.clone();
                        std::thread::spawn(move || {
                            let peer = peer::observe_local_pipe(&file);
                            serve(shared, Connection { read: Box::new(file), writer: Box::new(writer), peer });
                        });
                    }
                }
                pipe = unsafe { CreateNamedPipeW(name.as_ptr(), 0x0000_0003, peer::LOCAL_PIPE_MODE, 255, 65536, 65536, 0, std::ptr::null_mut()) };
                if pipe == -1 { return; }
            }
        });
        Ok(Self { shared, listener: Some(handle) })
    }

    /// 🚀️ Brokers need Unix sockets or named pipes, which this platform does not provide.
    #[cfg(not(any(unix, windows)))]
    pub fn start(_config: Config) -> std::io::Result<Self> { Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "Compiler broker needs sockets or pipes")) }

    /// 🔌️ The endpoint the scheduler connects to.
    pub fn endpoint(&self) -> &Path { &self.shared.config.endpoint }

    /// 🪪️ Reserves one broker attempt for the owning Cargo launch before its child starts.
    pub fn reserve_owned_attempt(&self, source_digest: &str, parent: attempt::ParentBook, current: attempt::BookObserver) -> Option<attempt::OwnedAttempt> {
        self.shared.attempts.reserve(source_digest, parent, current)
    }

    /// 🎟️ Issues one compiler unit from the owned wrapper handle and its exact verified plan.
    pub fn issue_owned_compiler_unit(
        &self, attempt: &attempt::OwnedAttempt, wrapper: semio_framework_process_identity::OwnerObservation, local_input_key: &str, expected_admit: &str,
    ) -> Option<attempt::CompilerUnitCapability> {
        if !self.shared.attempts.owns(attempt) || expected_admit.len() >= broker_rule("maximumFrameBytes") as usize { return None; }
        let expected = expected_admit.strip_suffix('\n')?;
        if expected.contains(['\n', '\r']) { return None; }
        let request: Value = serde_json::from_str(expected).ok()?;
        if request["v"].as_u64() != Some(1) || request["op"].as_str() != Some("admit")
            || request["pid"].as_u64() != Some(wrapper.pid)
            || request["localInputKey"].as_str() != Some(local_input_key)
        { return None; }
        serde_json::from_value::<AdmitRequest>(request).ok()?;
        attempt.issue_unit(wrapper, local_input_key, expected.to_owned())
    }

    /// 🔌 Mounts the retained owner's supplemental capacity port for its checked parent book.
    pub fn bind_owned_growth(&self, parent: attempt::ParentBook, port: Arc<dyn attempt::growth::ParentPort>) -> bool {
        self.shared.config.holds
            && self.shared.config.parent_allowance_bytes.is_some_and(|allowance| allowance > 0)
            && self.shared.owned_port.set((parent, port)).is_ok()
    }

    /// ⏳️ The units that wait for the growth of their memory grant right now.
    pub fn growth_waits(&self) -> Vec<growth::Waiting> { self.shared.account.waiting() }

    /// 📊️ What the broker holds now.
    pub fn stats(&self) -> Stats {
        let book = self.shared.lock();
        Stats { running: book.entries.values().filter(|entry| entry.running).count(), waiting: book.entries.values().filter(|entry| !entry.running).count(), completed: book.completed, budget_bytes: self.shared.budget() }
    }
}

impl Drop for Broker {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        self.shared.changed.notify_all();
        #[cfg(windows)]
        let _ = std::fs::OpenOptions::new().read(true).write(true).open(&self.shared.config.endpoint);
        if let Some(handle) = self.listener.take() { let _ = handle.join(); }
        let grown: Vec<growth::Grown> = self.shared.lock().entries.values_mut().filter_map(|entry| entry.grown.take()).collect();
        for grown in grown { grown.release(); }
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.shared.config.endpoint);
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
