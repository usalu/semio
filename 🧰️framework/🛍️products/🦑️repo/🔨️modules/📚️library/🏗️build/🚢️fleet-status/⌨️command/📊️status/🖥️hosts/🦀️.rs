//! 🖥️ The totals of the machines the summary of `repo fleet status` ends with: the host records of the origins of the fleet store, summed over the machines that report.
//!
//! @see ../../../🖥️hosts/📇️summary/🟦️.ts the TypeScript twin, ../../../🖥️hosts/🧪️tests/🧫️summary.json the shared cases

use super::{policy, readers, session_store};
use semio_framework_repo_fleet_status::text::fill;
use readers::native::store_gate::read_bounded;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 📇️ The totals over the machines of the store.
#[derive(Debug, PartialEq)]
pub struct Totals { pub workers: usize, pub reporting: usize, pub silent: usize, pub used: f64, pub cores: u64, pub available: f64, pub total: f64, pub watts: f64 }

fn round(value: f64) -> f64 { (value * 10.0).round() / 10.0 }

fn fixed(value: f64) -> String { format!("{:.1}", (value * 10.0 + 0.5).floor() / 10.0) }

fn number(value: &Value, path: &[&str]) -> Option<f64> { path.iter().try_fold(value, |at, key| at.get(*key))?.as_f64() }

fn valid(record: &Value) -> bool {
    record["version"] == 1 && number(record, &["atMs"]).is_some() && number(record, &["cpu", "cores"]).is_some()
        && number(record, &["memory", "totalMegabytes"]).is_some() && number(record, &["memory", "availableMegabytes"]).is_some() && record["power"].is_object()
}

/// 📇️ Totals over the host records: a machine reports while its record is at most `live_seconds` old; busy cores come from the CPU share, else from the one-minute load (at most the cores); memory and watts are summed over the reporting machines. Pure.
pub fn totals(origins: usize, records: &[Value], now: f64, live_seconds: f64) -> Totals {
    let live: Vec<&Value> = records.iter().filter(|record| valid(record) && ((now - number(record, &["atMs"]).unwrap_or(0.0)).max(0.0) / 1000.0).floor() <= live_seconds).collect();
    let used: f64 = live.iter().map(|record| {
        let cores = number(record, &["cpu", "cores"]).unwrap_or(0.0);
        match number(record, &["cpu", "busyPercent"]) {
            Some(busy) => cores * busy / 100.0,
            None => cores.min(record["cpu"]["load"].get(0).and_then(Value::as_f64).unwrap_or(0.0)),
        }
    }).sum();
    let sum = |path: &[&str]| live.iter().map(|record| number(record, path).unwrap_or(0.0)).sum::<f64>();
    Totals { workers: origins, reporting: live.len(), silent: origins.saturating_sub(live.len()), used: round(used), cores: sum(&["cpu", "cores"]) as u64, available: sum(&["memory", "availableMegabytes"]), total: sum(&["memory", "totalMegabytes"]), watts: round(sum(&["power", "watts"])) }
}

/// 🖨️ The summary line of the totals in a language.
pub fn line(language: &str, totals: &Totals) -> String {
    fill(language, "hosts.summary", &[
        ("reporting", totals.reporting.to_string()), ("workers", totals.workers.to_string()), ("silent", totals.silent.to_string()), ("used", fixed(totals.used)),
        ("total", totals.cores.to_string()), ("available", fixed(totals.available / 1024.0)), ("capacity", fixed(totals.total / 1024.0)), ("watts", fixed(totals.watts)),
    ])
}

/// 🧷️ The hand-written twin of `Policy.summary.hostsSummary.originPattern` (`^g[0-9]+-(server|m[0-9]+)$`; a test compares the two).
fn origin_pattern(name: &str) -> bool {
    let Some(rest) = name.strip_prefix('g') else { return false };
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 { return false; }
    match rest[digits..].strip_prefix('-') {
        Some("server") => true,
        Some(machine) => machine.strip_prefix('m').is_some_and(|number| !number.is_empty() && number.chars().all(|digit| digit.is_ascii_digit())),
        None => false,
    }
}

/// 🧵️ How many host records are read at once from the store: its round trips overlap instead of adding up.
const PARALLEL_READS: usize = 8;

fn record_of(base: &Path, name: &str, record: &str, maximum: u64) -> Option<Value> {
    let file = base.join(name).join(record);
    if !std::fs::metadata(&file).is_ok_and(|meta| meta.is_file() && meta.len() <= maximum) { return None; }
    serde_json::from_slice::<Value>(&std::fs::read(file).ok()?).ok()
}

/// 📥️ The host records of the origins of the store, read concurrently and returned in the sorted order of the origins.
fn records(store: PathBuf, record: String, origins: String, maximum: u64) -> Option<(usize, Vec<Value>)> {
    let base = store.join(origins);
    let mut names: Vec<String> = std::fs::read_dir(&base).ok()?.filter_map(Result::ok).filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| origin_pattern(name)).collect();
    names.sort();
    let next = AtomicUsize::new(0);
    let found: Mutex<Vec<(usize, Value)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..PARALLEL_READS.min(names.len()) {
            scope.spawn(|| while let Some(index) = Some(next.fetch_add(1, Ordering::Relaxed)).filter(|index| *index < names.len()) {
                if let Some(value) = record_of(&base, &names[index], &record, maximum) { found.lock().expect("host records").push((index, value)); }
            });
        }
    });
    let mut found = found.into_inner().expect("host records");
    found.sort_by_key(|(index, _)| *index);
    Some((names.len(), found.into_iter().map(|(_, value)| value).collect()))
}

/// 🖥️ The line of the totals of the machines of the fleet store (`readers::native::store_root`), or none when the store is absent, does not answer within the store gate or holds no machine.
pub fn lines(root: &Path, language: &str, now: u64, env: session_store::Environment<'_>) -> Vec<String> {
    let Some(store) = readers::native::store_root(root, env) else { return Vec::new() };
    let source = &policy()["summary"]["hostsSummary"];
    let text = |key: &str| source[key].as_str().unwrap_or_default().to_owned();
    let (record, origins) = (text("record"), text("origins"));
    let (maximum, live) = (source["maximumRecordBytes"].as_u64().unwrap_or(1_048_576), source["liveSeconds"].as_f64().unwrap_or(120.0));
    match read_bounded(move || records(store, record, origins, maximum)) {
        Some(Some((count, rows))) if count > 0 => vec![line(language, &totals(count, &rows, now as f64, live))],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_totals_equal_the_shared_cases_of_the_typescript_twin() {
        let cases: Value = serde_json::from_str(include_str!("../../../🖥️hosts/🧪️tests/🧫️summary.json")).expect("shared cases");
        let live = policy()["summary"]["hostsSummary"]["liveSeconds"].as_f64().expect("live seconds");
        for case in cases["cases"].as_array().expect("cases") {
            let records: Vec<Value> = case["records"].as_array().expect("records").clone();
            let got = totals(case["origins"].as_u64().expect("origins") as usize, &records, case["nowMs"].as_f64().expect("now"), live);
            let want = &case["expected"];
            assert_eq!((got.workers as u64, got.reporting as u64, got.silent as u64, got.cores), (want["workers"].as_u64().unwrap(), want["reporting"].as_u64().unwrap(), want["silent"].as_u64().unwrap(), want["totalCores"].as_u64().unwrap()), "{}", case["name"]);
            assert_eq!((got.used, got.available, got.total, got.watts), (want["usedCores"].as_f64().unwrap(), want["availableMegabytes"].as_f64().unwrap(), want["totalMegabytes"].as_f64().unwrap(), want["watts"].as_f64().unwrap()), "{}", case["name"]);
            assert_eq!(line("en", &got), want["en"].as_str().unwrap(), "{}", case["name"]);
            assert_eq!(line("de", &got), want["de"].as_str().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn origin_names_follow_the_pattern_of_the_policy() {
        assert_eq!(policy()["summary"]["hostsSummary"]["originPattern"], "^g[0-9]+-(server|m[0-9]+)$");
        for name in ["g1-m01", "g1-server", "g12-m7"] { assert!(origin_pattern(name), "{name}"); }
        for name in ["g1", "m01", "g1-m", "g1-mx", "g-m1", "g1-servers", ".cache"] { assert!(!origin_pattern(name), "{name}"); }
    }

    #[test]
    fn concurrent_reads_keep_the_sorted_order_and_skip_unusable_records() {
        let store = std::env::temp_dir().join(format!("semio-hosts-{}", std::process::id()));
        let origins = store.join("v1/origins");
        for index in (0..20).rev() {
            let directory = origins.join(format!("g1-m{index:02}"));
            std::fs::create_dir_all(&directory).unwrap();
            if index % 5 != 0 { std::fs::write(directory.join("host.json"), format!("{{\"index\":{index}}}")).unwrap(); }
        }
        std::fs::create_dir_all(origins.join("not-an-origin")).unwrap();
        let (count, rows) = records(store.clone(), "host.json".into(), "v1/origins".into(), 1 << 20).unwrap();
        std::fs::remove_dir_all(&store).unwrap();
        let wanted: Vec<u64> = (0..20).filter(|index| index % 5 != 0).collect();
        assert_eq!(count, 20);
        assert_eq!(rows.iter().map(|row| row["index"].as_u64().unwrap()).collect::<Vec<_>>(), wanted);
    }
}
