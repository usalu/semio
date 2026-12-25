//! 🩺️ Publishes worker readiness and recent results through the native fleet reader.

use super::readiness::{limit, observe, observe_named, recent_of, unanswered, valid_origin, Worker};
use super::store::{origin_names, read_parallel_within};
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

/// 🩺️ Confirms current setup through the same exact worker projection used by named admission.
pub fn confirms_named_setup(base: &std::path::Path, origin: &str, now: u64, updated: Option<u64>) -> bool {
    observe_named(base, origin, now).is_ok_and(|row| row.recorded.as_deref() == Some("ready")
        && row.liveness == super::readiness::Liveness::Ready
        && row.record_updated_ms.is_some() && row.record_updated_ms == updated
        && row.refusal.is_none() && row.degraded.is_none())
}

#[path = "🪪️enrichment/🦀️.rs"]
mod enrichment;
pub use enrichment::Policy as EnrichmentPolicy;

fn patience() -> Duration { Duration::from_millis(limit("originMilliseconds") as u64) }

fn rows(names: Vec<String>, now: u64, patience: Duration, observe: impl Fn(&str) -> Worker + Send + Sync + 'static) -> impl Iterator<Item = (Worker, bool)> {
    read_parallel_within(names, limit("parallelism"), patience, move |name: &String| observe(name))
        .map(move |(name, row)| row.map_or_else(|| (unanswered(&name, now), false), |row| (row, true)))
}

/// 📡️ Streams the physical worker observations and exact completion marker.
pub fn collect(base: PathBuf, now: u64, origin: Option<String>, origin_only: bool, enrich: Option<(PathBuf, EnrichmentPolicy)>, send: mpsc::Sender<Value>) -> io::Result<()> {
    if origin_only {
        let name = origin.as_deref().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "exact worker origin required"))?;
        let row=observe_named(&base,name,now)?;
        if send.send(json!({"type":"row","row":row})).is_ok()
            && send.send(json!({"type":"readiness","complete":true})).is_ok()
        {
            let _=send.send(json!({"type":"complete","complete":true}));
        }
        return Ok(());
    }
    let (mut names, listed) = match origin_names(&base, limit("maximumEntries"), valid_origin) {
        Ok(observed) => observed,
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), true),
        Err(error) => return Err(error),
    };
    let mut complete = listed && names.len() <= limit("maximumOrigins");
    names.truncate(limit("maximumOrigins"));
    let mut selected: Option<Vec<String>> = enrich.as_ref().map(|_| names.iter().filter(|name| origin.as_ref().is_none_or(|selected| selected == *name)).cloned().collect());
    let observation = base.clone();
    let mut stages = Vec::new();
    for (row, answered) in rows(names, now, patience(), move |name| observe(&observation.join(name), name, now)) {
        if let Some(selected) = selected.as_mut().filter(|_| !answered) { selected.retain(|name| name != &row.origin); }
        if let Some(stage) = row.stage.as_ref().filter(|_| origin.as_ref().is_none_or(|selected| selected == &row.origin)) {
            stages.push((row.origin.clone(), stage.clone()));
        }
        if send.send(json!({"type":"row","row":row})).is_err() { return Ok(()); }
    }
    if send.send(json!({"type":"readiness","complete":complete})).is_err() { return Ok(()); }
    let enrichment = enrich.zip(selected).map(|((root,policy),selected)| {
        let (base, send) = (base.clone(), send.clone());
        std::thread::spawn(move || enrichment::project(&root, &base, selected, now, policy, &send))
    });
    for (_, row) in read_parallel_within(stages, limit("parallelism"), patience(), move |(name, stage): &(String, String)| {
        json!({"type":"recent","origin":name,"recent":recent_of(&base.join(name), stage, now)})
    }) {
        if row.is_some_and(|row| send.send(row).is_err()) { return Ok(()); }
    }
    if let Some(task) = enrichment {
        complete &= task.join().map_err(|_| io::Error::other("worker enrichment failed"))??;
    }
    let _ = send.send(json!({"type":"complete","complete":complete}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, sync::{Arc, atomic::{AtomicUsize, Ordering}}, time::{Instant, UNIX_EPOCH}};

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn slow_origins_overlap_and_a_hanging_origin_holds_back_no_row() {
        let vectors: Value = serde_json::from_str(include_str!("🧪️tests/slow-origins.json")).unwrap();
        let milliseconds = |key: &str| Duration::from_millis(vectors[key].as_u64().unwrap());
        let (slow, patience) = (milliseconds("readMilliseconds"), milliseconds("patienceMilliseconds"));
        for case in vectors["cases"].as_array().unwrap() {
            let names: Vec<String> = (0..case["origins"].as_u64().unwrap()).map(|index| format!("origin-{index:02}")).collect();
            let hanging: Vec<String> = case["hanging"].as_array().unwrap().iter().map(|index| names[index.as_u64().unwrap() as usize].clone()).collect();
            let (running, peak) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
            let (held, counted, most) = (hanging.clone(), running.clone(), peak.clone());
            let started = Instant::now();
            let found: Vec<(Worker, bool)> = rows(names.clone(), 0, patience, move |name| {
                if held.iter().any(|hung| hung == name) { std::thread::sleep(Duration::from_secs(3600)); }
                most.fetch_max(counted.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                std::thread::sleep(slow);
                counted.fetch_sub(1, Ordering::SeqCst);
                unanswered(name, 0)
            }).collect();
            let elapsed = started.elapsed();
            assert_eq!(found.len(), names.len(), "{case}");
            assert!(peak.load(Ordering::SeqCst) <= limit("parallelism"), "{case}");
            let steps = case["steps"].as_u64().unwrap() as u32;
            assert!(elapsed >= slow * steps, "{case}: {elapsed:?}");
            assert!(elapsed < slow * (steps + 3) + if hanging.is_empty() { Duration::ZERO } else { patience }, "{case}: {elapsed:?}");
            let silent: Vec<String> = found.iter().filter(|(_, answered)| !answered).map(|(row, _)| row.origin.clone()).collect();
            assert_eq!(silent, hanging, "{case}");
            assert!(found.iter().filter(|(_, answered)| !answered).all(|(row, _)| row.fault.is_some()), "{case}");
            assert!(found[..names.len() - hanging.len()].iter().all(|(_, answered)| *answered), "{case}");
        }
    }

    #[test]
    fn exact_origin_reads_physical_selected_files() {
        let directory = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
        let fixture = Fixture(directory.join(format!("fleet-named-{}", std::process::id())));
        fs::create_dir_all(&fixture.0).unwrap();
        let policy: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
        let policy = &policy["definitions"]["Policy"]["const"];
        let status_name = policy["statusName"].as_str().unwrap();
        let heartbeat_name = policy["heartbeatNames"][0].as_str().unwrap();
        let vectors: Value = serde_json::from_str(include_str!("🧪️tests/named-observations.json")).unwrap();
        let now = vectors["nowMs"].as_u64().unwrap();
        fs::create_dir(fixture.0.join("decoy")).unwrap();
        fs::write(fixture.0.join("decoy").join(status_name), b"decoy unreadable status").unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            if let Some(origin) = case["origin"].as_str() {
                let directory = fixture.0.join(name);
                fs::create_dir(&directory).unwrap();
                let status = directory.join(status_name);
                fs::write(&status, json!({"version":1,"origin":origin,"platform":"macos","ready":true,"state":"ready",
                    "updatedMs":now-case["age"].as_u64().unwrap()}).to_string()).unwrap();
                if case["linkedStatus"] == true { fs::hard_link(status, directory.join("link-status")).unwrap(); }
                if let Some(age) = case["heartbeat"].as_u64() {
                    let heartbeat = directory.join(heartbeat_name);
                    fs::File::create(&heartbeat).unwrap()
                        .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_millis(now-age))).unwrap();
                    if case["linkedHeartbeat"] == true { fs::hard_link(heartbeat, directory.join("link-beat")).unwrap(); }
                }
            }
            let (send, receive) = mpsc::channel();
            let result = collect(fixture.0.clone(), now, Some(name.into()), true, None, send);
            let output: Vec<_> = receive.into_iter().collect();
            if case["expect"] == "refusal" {
                assert!(result.is_err() && output.is_empty(), "{name}");
                continue;
            }
            result.unwrap();
            assert_eq!(output.len(), 3, "{name}");
            assert_eq!(output[0]["row"]["origin"], name);
            assert_eq!(output[0]["row"]["liveness"], case["expect"], "{name}");
            assert_eq!(output[1], json!({"type":"readiness","complete":true}));
            assert_eq!(output[2], json!({"type":"complete","complete":true}));
        }
    }

    #[test]
    fn exact_origin_reads_only_the_requested_worker_and_reports_absence() {
        let base = std::env::current_exe().unwrap();
        let (send, receive) = mpsc::channel();
        let missing=base.with_file_name(format!("missing-fleet-{}",std::process::id()));
        collect(missing, 0, Some("missing".into()), true, None, send).unwrap();
        let frames: Vec<_> = receive.into_iter().collect();
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0]["row"]["origin"], "missing");
        assert_eq!(frames[0]["row"]["liveness"], "absent");
        assert_eq!(frames[1], json!({"type":"readiness","complete":true}));
        assert_eq!(frames[2], json!({"type":"complete","complete":true}));
        let (send, _) = mpsc::channel();
        assert!(collect(base.clone(), 0, None, false, None, send).is_err());
        let (send, _) = mpsc::channel();
        assert_eq!(collect(base.clone(), 0, Some("../other".into()), true, None, send).unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
}

