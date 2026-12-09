//! 📈️ The fill-rate telemetry: how fast the image fills, recorded as samples and reported in a line.
//! @see ../🧬️schema/🔣️.json

use super::{policy, say};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

fn number(name: &str) -> u64 { policy()["fill"][name].as_u64().expect("fill policy number") }

/// 📍️ One measurement: the free bytes of the image and, when a unit scan ran, the allocated bytes of every build profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub at_ms: u64,
    pub free_bytes: u64,
    pub volume_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profiles: Option<BTreeMap<String, u64>>,
}

/// 📈️ Bytes per hour (positive = the free space shrinks, the profile grows) over the samples inside the window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Rates {
    pub span_ms: u64,
    pub free_bytes_per_hour: i64,
    pub profile_bytes_per_hour: BTreeMap<String, i64>,
}

fn per_hour(delta: i128, span: u64) -> i64 { let (top, bottom) = (delta * 3_600_000, span as i128); (2 * top + bottom).div_euclid(2 * bottom) as i64 }

/// 🧮️ The rates over the samples inside `windowMilliseconds` before `now_ms`: the free-space rate between the first and last sample, a profile's rate between its first and last scan; fewer than two samples or a span below the minimum give a zero rate. Pure and deterministic.
pub fn rates(samples: &[Sample], now_ms: u64) -> Rates {
    let mut inside: Vec<&Sample> = samples.iter().filter(|row| row.at_ms <= now_ms && now_ms - row.at_ms <= number("windowMilliseconds")).collect();
    inside.sort_by_key(|row| row.at_ms);
    let (Some(first), Some(last)) = (inside.first(), inside.last()) else { return Rates::default() };
    let span = last.at_ms - first.at_ms;
    if span < number("minimumSpanMilliseconds") { return Rates { span_ms: span, ..Rates::default() } }
    let scans: Vec<&&Sample> = inside.iter().filter(|row| row.profiles.is_some()).collect();
    let mut profiles = BTreeMap::new();
    if let (Some(from), Some(to)) = (scans.first(), scans.last()) {
        let scan_span = to.at_ms - from.at_ms;
        if scan_span >= number("minimumSpanMilliseconds") {
            for (name, bytes) in to.profiles.as_ref().expect("scan") { profiles.insert(name.clone(), per_hour(*bytes as i128 - from.profiles.as_ref().expect("scan").get(name).copied().unwrap_or(0) as i128, scan_span)); }
        }
    }
    Rates { span_ms: span, free_bytes_per_hour: per_hour(first.free_bytes as i128 - last.free_bytes as i128, span), profile_bytes_per_hour: profiles }
}

/// 📚️ Appends one sample to the telemetry file of a cache root; a file above its maximum keeps its newest rows. Never fails.
pub fn record(root: &Path, sample: &Sample) {
    let file = root.join(policy()["fill"]["file"].as_str().expect("fill file"));
    let write = || -> std::io::Result<()> {
        let mut handle = std::fs::OpenOptions::new().create(true).append(true).open(&file)?;
        writeln!(handle, "{}", serde_json::to_string(sample).expect("sample"))?;
        drop(handle);
        if std::fs::metadata(&file)?.len() > number("maximumBytes") {
            let text = std::fs::read_to_string(&file)?;
            let rows: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
            std::fs::write(&file, rows[rows.len().saturating_sub(number("keepRows") as usize)..].join("\n") + "\n")?;
        }
        Ok(())
    };
    let _ = write();
}

/// 📖️ The samples of a cache root, skipping rows that do not parse.
pub fn read(root: &Path) -> Vec<Sample> {
    let Ok(text) = std::fs::read_to_string(root.join(policy()["fill"]["file"].as_str().expect("fill file"))) else { return Vec::new() };
    text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect()
}

fn tenths(bytes: i64) -> String {
    let magnitude = (bytes.unsigned_abs() as u128 * 10 + (1 << 29)) >> 30;
    format!("{}{}.{}", if bytes < 0 && magnitude > 0 { "-" } else { "" }, magnitude / 10, magnitude % 10)
}

/// 💬️ The one-line report of the current rates in `en`, `de` or both, naming the three profiles that grew fastest.
pub fn report(rates: &Rates, free_bytes: u64, language: &str) -> String {
    if rates.span_ms == 0 { return say("fillNone", language, &[]) }
    let mut ordered: Vec<(&String, &i64)> = rates.profile_bytes_per_hour.iter().collect();
    ordered.sort_by(|left, right| right.1.cmp(left.1).then_with(|| left.0.cmp(right.0)));
    let top: Vec<String> = ordered.into_iter().take(3).filter(|row| *row.1 > 0).map(|row| format!("{} {}", row.0, tenths(*row.1))).collect();
    say("fillRate", language, &[("minutes", ((rates.span_ms + 30_000) / 60_000).to_string()), ("rate", tenths(rates.free_bytes_per_hour)), ("free", tenths(free_bytes as i64)), ("profiles", if top.is_empty() { "-".to_owned() } else { top.join(", ") })])
}

fn tree_bytes(path: &Path) -> u64 {
    let (mut total, mut stack) = (0u64, vec![path.to_path_buf()]);
    while let Some(next) = stack.pop() {
        let Ok(facts) = std::fs::symlink_metadata(&next) else { continue };
        #[cfg(unix)]
        { total += std::os::unix::fs::MetadataExt::blocks(&facts) * 512; }
        #[cfg(not(unix))]
        { total += facts.len(); }
        if facts.is_dir() { stack.extend(std::fs::read_dir(&next).into_iter().flatten().flatten().map(|entry| entry.path())); }
    }
    total
}

/// 🔬️ The allocated bytes of every build profile of the store, by its path relative to the store.
pub fn profiles(u_root: &Path) -> BTreeMap<String, u64> {
    let store = u_root.parent().unwrap_or(u_root);
    let mut totals = BTreeMap::new();
    for pattern in super::words("bases") {
        for base in super::expand(store, pattern) {
            for profile in super::profiles(&base, &[]) {
                let name = profile.strip_prefix(store).unwrap_or(&profile).to_string_lossy().replace('\\', "/");
                totals.entry(name).or_insert_with(|| tree_bytes(&profile));
            }
        }
    }
    totals
}

/// 📍️ Records one sample of the volume of the store `u_root` now, with the allocated bytes of every profile when `scan` is set. Never fails.
pub fn sample(u_root: &Path, scan: bool) {
    let Some((volume, free)) = super::lanes::volume_bytes(u_root) else { return };
    record(u_root, &Sample { at_ms: super::lanes::now_ms(), free_bytes: free, volume_bytes: volume.max(1), profiles: scan.then(|| profiles(u_root)) });
}
