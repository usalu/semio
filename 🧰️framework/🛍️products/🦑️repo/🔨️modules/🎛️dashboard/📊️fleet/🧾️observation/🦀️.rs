//! 🧾️ Local replay of the last complete observation from the configured fleet source.

use crate::model::{Freshness, Policy, Request, Snapshot, StoreState};
use crate::store::read_record;
use semio_framework_repo_fleet_readiness::read_record_until;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    version: u8,
    source: String,
    snapshot: Snapshot,
}

fn name(request: &Request) -> &'static str {
    if request.origin.is_some() { "detail.json" } else { "overview.json" }
}

/// ⏳️ Tests whether the observed projection is recent enough to replay as stale.
pub fn recent(snapshot: &Snapshot, now: u64) -> bool {
    now.checked_sub(snapshot.at_ms).is_some_and(|age| age < Policy::get().saved_observation_milliseconds)
}

/// 🔎️ Replays the local projection only for the same source, range, size and origin.
pub fn load(directory: &Path, source: &Path, request: &Request, now: u64, cancelled: &dyn Fn() -> bool) -> Option<Snapshot> {
    let source = source.to_str()?;
    let data = read_record_until(&directory.join(name(request)), Policy::get().maximum_observation_bytes, cancelled)?;
    let saved: Observation = serde_json::from_slice(&data).ok()?;
    let snapshot = saved.snapshot;
    (!cancelled() && saved.version == 1 && saved.source == source && snapshot.store == StoreState::Available
        && snapshot.answers(request) && recent(&snapshot, now)).then_some(snapshot)
}

/// 📥️ Persists a complete local read projection through an atomic replacement.
pub fn save(directory: &Path, source: &Path, request: &Request, snapshot: &Snapshot) -> io::Result<()> {
    static NONCE: AtomicU64 = AtomicU64::new(0);
    if snapshot.store != StoreState::Available || !snapshot.answers(request) { return Ok(()); }
    let Some(source) = source.to_str() else { return Ok(()) };
    let bytes = serde_json::to_vec(&Observation { version: 1, source: source.into(), snapshot: snapshot.clone() })?;
    if bytes.len() as u64 > Policy::get().maximum_observation_bytes { return Ok(()); }
    static SAVE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _locked = SAVE_LOCK.lock().map_err(|_| io::Error::other("fleet observation lock"))?;
    let file = directory.join(name(request));
    if read_record(&file, Policy::get().maximum_observation_bytes)
        .and_then(|current| serde_json::from_slice::<Observation>(&current).ok())
        .is_some_and(|current| current.snapshot.at_ms >= snapshot.at_ms) { return Ok(()); }
    fs::create_dir_all(directory)?;
    let temporary = directory.join(format!(".{}-{}.tmp",std::process::id(),NONCE.fetch_add(1,Ordering::Relaxed)));
    let mut temporary_file = OpenOptions::new().write(true).create_new(true).open(&temporary)?;
    let result = (|| {
        temporary_file.write_all(&bytes)?;
        temporary_file.sync_all()?;
        drop(temporary_file);
        fs::rename(&temporary, file)
    })();
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

/// 🎚️ Marks old values as stale while preserving their original observation time.
pub fn replay(mut snapshot: Snapshot, store: StoreState) -> Snapshot {
    snapshot.store = store;
    for row in &mut snapshot.rows {
        if row.freshness == Freshness::Live { row.freshness = Freshness::Stale; }
    }
    snapshot
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Range;
    use serde_json::Value;

    #[test]
    fn saved_observations_require_the_exact_scope_and_freshness() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/observation.json")).unwrap();
        let authored = &cases["observation"];
        let snapshot: Snapshot = serde_json::from_value(authored["snapshot"].clone()).unwrap();
        let request = Request { range: Range::Minutes5, columns: 16, origin: None };
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        let store = Path::new(&parent).join(format!("fleet-observation-{}", std::process::id()));
        save(&store, Path::new(authored["source"].as_str().unwrap()), &request, &snapshot).unwrap();
        let disk: Value = serde_json::from_slice(&fs::read(store.join("overview.json")).unwrap()).unwrap();
        assert_eq!(&disk, authored);
        let mut progress: Snapshot = serde_json::from_value(cases["progress"].clone()).unwrap();
        progress.at_ms += 1;
        for state in [StoreState::Observing, StoreState::Partial] {
            progress.store = state;
            save(&store, Path::new(authored["source"].as_str().unwrap()), &request, &progress).unwrap();
        }
        assert_eq!(serde_json::from_slice::<Value>(&fs::read(store.join("overview.json")).unwrap()).unwrap(), disk);
        for case in cases["cases"].as_array().unwrap() {
            let when = snapshot.at_ms.checked_add_signed(case["ageMs"].as_i64().unwrap()).unwrap();
            let request = Request { columns: case["columns"].as_u64().unwrap() as u16, ..request.clone() };
            let saved = load(&store, Path::new(case["source"].as_str().unwrap()), &request, when, &|| false);
            assert_eq!(saved.is_some(), case["visible"].as_bool().unwrap(), "{case}");
            if let Some(saved) = saved {
                let stale = replay(saved, StoreState::SavedRefreshing);
                assert_eq!(stale.rows[0].freshness, Freshness::Stale);
                assert_eq!(stale.at_ms, snapshot.at_ms);
            }
        }
        for case in cases["cancellation"].as_array().unwrap() {
            let checks = std::cell::Cell::new(0);
            let stop_on_check = case["stopOnCheck"].as_u64();
            let cancelled = || {
                checks.set(checks.get() + 1);
                stop_on_check.is_some_and(|stop| checks.get() >= stop)
            };
            let saved = load(&store, Path::new(authored["source"].as_str().unwrap()), &request, snapshot.at_ms, &cancelled);
            assert_eq!(saved.is_some(), case["visible"].as_bool().unwrap(), "{case}");
            if let Some(stop) = stop_on_check { assert_eq!(checks.get(), stop, "{case}"); }
        }
        let _ = fs::remove_dir_all(store);
    }
}
