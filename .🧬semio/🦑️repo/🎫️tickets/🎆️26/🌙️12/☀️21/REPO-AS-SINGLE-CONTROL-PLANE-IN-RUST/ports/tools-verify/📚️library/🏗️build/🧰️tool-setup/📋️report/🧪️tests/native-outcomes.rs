use super::{bounded, native_probe, native_version, Observation, VersionProbe, TABLE};
use serde_json::Value;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn cases() -> Value { serde_json::from_str(include_str!("native-outcomes.json")).unwrap() }

fn limit(cases: &Value, row: &Value) -> Duration {
    let key = if row["timeout"] == true { "timeoutLimitMilliseconds" } else { "limitMilliseconds" };
    Duration::from_millis(cases[key].as_u64().unwrap())
}

fn shell(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    command
}

#[test]
fn every_probe_outcome_follows_the_shared_cases() {
    let cases = cases();
    for (group, hook) in [("versions", false), ("hooks", true)] {
        for row in cases[group].as_array().unwrap() {
            let probe = VersionProbe::select(&TABLE, row["id"].as_str().unwrap()).unwrap();
            let pin = row["pin"].as_str().unwrap();
            let report = match row["script"].as_str() {
                None => probe.observe(Observation::Missing { pin }),
                Some(script) if hook => native_probe::observe_script(&probe, shell(script), &[], pin, limit(&cases, row), "en", &|| false),
                Some(script) => native_probe::observe_within(&probe, shell(script), &[], pin, std::path::Path::new("/bin/sh"), limit(&cases, row), "en", &|| false),
            };
            assert_eq!(report.0["status"], row["status"], "{}: {}", row["name"], report.0);
            assert_eq!(report.0.get("found").unwrap_or(&Value::Null), &row["found"], "{}", row["name"]);
        }
    }
}

#[test]
fn bounded_runs_keep_table_order_and_their_width() {
    for row in cases()["bounded"].as_array().unwrap() {
        let delays: Vec<u64> = serde_json::from_value(row["delaysMilliseconds"].clone()).unwrap();
        let width = row["width"].as_u64().unwrap() as usize;
        let (running, peak) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let jobs = delays.iter().enumerate().map(|(index, delay)| {
            let (running, peak, delay) = (&running, &peak, *delay);
            Box::new(move || {
                peak.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(delay));
                running.fetch_sub(1, Ordering::SeqCst);
                index
            }) as bounded::Job<'_, usize>
        }).collect();
        let mut counted = Vec::new();
        let results = bounded::run(jobs, width, &|| false, |done, _| counted.push(done)).unwrap();
        assert_eq!(results, (0..delays.len()).collect::<Vec<_>>(), "{}", row["name"]);
        assert_eq!(counted, (1..=delays.len()).collect::<Vec<_>>(), "{}", row["name"]);
        assert!(peak.load(Ordering::SeqCst) <= width, "{}", row["name"]);
    }
}

#[test]
fn a_probe_ends_before_the_warden_would_refuse_it() {
    let warden: Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json")).unwrap();
    let claim = warden["definitions"]["Policy"]["const"]["unadmittedClaimSeconds"].as_u64().unwrap();
    assert!(native_version()["probeTimeoutMilliseconds"].as_u64().unwrap() < claim * 1000);
}
