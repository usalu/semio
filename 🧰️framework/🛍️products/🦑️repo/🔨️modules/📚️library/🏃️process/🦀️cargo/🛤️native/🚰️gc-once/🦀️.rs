//! 🚰️ One native collection at a time per cache root: the collector claim is taken first, so a second caller finds it taken and reports `Running` instead of racing the first; the holder retires the stale units, prunes the entries that lost an object, collects the stages and the lanes under the need of the volume, the host and the caller, records the eviction and prunes the admission memos. The native counterpart of `collectGarbageSingleFlightV1`.
//! @see ../🗑️unit-hashes/🌊️watch/🦀️.rs

use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_unit_hashes as hashes;
use semio_framework_repo_cargo_unit_hashes::{apply, lease, prune, retire, watch, Collection, Options};
use semio_framework_repo_cargo_unit_hashes_policy::policy;
use semio_framework_repo_cargo_unit_hashes_relief as relief;
use semio_framework_repo_cas_reclaim::Store;
use semio_framework_repo_cargo_spill as spill;
use std::collections::HashSet;
use std::path::Path;

#[path = "🖼️images/🦀️.rs"]
pub mod images;

/// 📥️ What one collection is asked: the cache root `u`, the capacity of its image, the bytes the caller needs free on top of the volume's own need, the clock, the synchronized tree the retirement judges against (none skips it), its mode (`enforce`, `dry-run`, `off`) and the host store of objects.
pub struct Ask<'a> {
    pub u_root: &'a Path,
    pub capacity_bytes: u64,
    pub demand_bytes: u64,
    pub now_ms: u64,
    pub workspace: Option<&'a Path>,
    pub mode: &'a str,
    pub store: &'a Store,
    pub cancelled: &'a (dyn Fn() -> bool + Sync),
    pub progress: &'a dyn Fn(usize, usize, &str),
}

/// 🧺️ What the holder of the claim did.
#[derive(Debug)]
pub struct Done { pub retired: usize, pub spill: spill::Pruned, pub images: Vec<String>, pub pruned: prune::Pruned, pub need_bytes: u64, pub collection: Collection, pub admissions: apply::Retention }

/// 🚦️ Another collector holds the claim, or this call collected.
#[derive(Debug)]
pub enum Once { Running, Done(Box<Done>) }

/// 🌊️ The bytes this collection must free: the need of the volume, of the image the measure found full, of the host volume under the images, and the caller's demand, whichever is largest.
pub fn need_bytes(u_root: &Path, capacity_bytes: u64, demand_bytes: u64) -> u64 {
    let Some(measured) = lease::measure_full(u_root, capacity_bytes) else { return demand_bytes };
    watch::need_bytes(measured.facts.volume_bytes, measured.facts.free_bytes).max(measured.image_need_bytes).max(watch::host_need_bytes(measured.host_free_bytes)).max(demand_bytes)
}

/// 🚰️ Collects once under the collector claim of the root.
pub fn collect_once(ask: &Ask<'_>) -> Once {
    let locks = ask.u_root.join(policy()["headroom"]["locksDirectory"].as_str().expect("locks directory"));
    let claim_name = policy()["watch"]["collectorClaim"].as_str().expect("collector claim");
    let claimed = lanes::try_claim(&locks, claim_name, None).or_else(|| if !lanes::claim_held(&locks, claim_name) && relief::release_ballast(ask.u_root) { lanes::try_claim(&locks, claim_name, None) } else { None });
    let Some(claim) = claimed else { return Once::Running };
    let skipped = |_: u64| ();
    let retired = retire::local(ask.u_root, ask.now_ms, ask.workspace, ask.store, ask.mode, ask.cancelled, &skipped);
    let pruned = prune::entries(ask.u_root, ask.store, ask.now_ms);
    let spilled = spill::prune(ask.u_root, &spill::Options { now_ms: ask.now_ms, keep_keys: Some(&spooled_keys(ask.u_root)), ..Default::default() });
    let need = need_bytes(ask.u_root, ask.capacity_bytes, ask.demand_bytes);
    let collection = hashes::collect(ask.u_root, need, ask.capacity_bytes, &Options { dry_run: false, now_ms: ask.now_ms, cancelled: ask.cancelled, progress: ask.progress });
    let sessions = collection.lanes.as_ref().map_or(0, |sweep| sweep.applied.incremental);
    let images = if collection.lanes.as_ref().is_some_and(|sweep| sweep.applied.lanes > 0) { images::retire_idle(ask.u_root, ask.now_ms, ask.cancelled) } else { Vec::new() };
    apply::record_eviction(ask.u_root, &[("sessions", sessions), ("retired", retired as u64)]);
    let capacity = ask.capacity_bytes as f64;
    let admissions = apply::prune_admissions(ask.u_root, ask.now_ms, number_of("admissionRetentionMilliseconds"), number_of("admissionTemporaryMilliseconds"),
        (capacity * policy()["apply"]["admissionShare"].as_f64().expect("admission share")) as u64, ask.cancelled);
    claim.release();
    relief::ensure_ballast(ask.u_root, lanes::volume_bytes(ask.u_root).map(|(_, free)| free));
    Once::Done(Box::new(Done { retired, spill: spilled, images, pruned, need_bytes: need, collection, admissions }))
}

fn number_of(name: &str) -> u64 { policy()["apply"][name].as_u64().expect("apply policy number") }


/// 📌️ The local keys of the units that wait in the upload spool: what no pruning of the spill folder may remove while the unit waits.
pub fn spooled_keys(u_root: &Path) -> HashSet<String> {
    let directory = u_root.join(policy()["retire"]["spoolDirectory"].as_str().expect("spool directory"));
    std::fs::read_dir(directory).into_iter().flatten().flatten().filter(|row| row.file_name().to_string_lossy().ends_with(".json"))
        .filter_map(|row| serde_json::from_slice::<serde_json::Value>(&std::fs::read(row.path()).ok()?).ok()?["localKey"].as_str().map(str::to_owned)).collect()
}

/// 📨️ The machine line of a collection that found another collector at work.
pub const RUNNING_LINE: &str = "running=1";

/// 📨️ The machine line of what a collection did, for a caller that reads the answer of `repo cache gc --bytes`: `applied=` and one JSON object of the lanes and incremental sets removed, the stale units retired, the lane images retired and the bytes the spill folder gave back.
pub fn applied_line(done: &Done) -> String {
    let (lanes, incremental) = done.collection.lanes.as_ref().map_or((0, 0), |sweep| (sweep.applied.lanes, sweep.applied.incremental));
    format!("applied={}", serde_json::json!({ "lanes": lanes, "incremental": incremental, "retired": done.retired, "images": done.images.len(), "spillBytes": done.spill.removed_bytes }))
}
