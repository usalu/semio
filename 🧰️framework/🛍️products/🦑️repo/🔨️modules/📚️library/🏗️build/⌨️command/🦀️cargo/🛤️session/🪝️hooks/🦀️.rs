//! 🪝️ Runs the hooks of the lane lifecycle around the native Cargo child: generated sources, lock check, host guard, lane retention, capacity verdict and the retries of a full disk.

use super::{place, Placed, PLATFORM};
use semio_framework_repo_cargo_capture::CapacityObserver;
use semio_framework_repo_cargo_generated_sources as generated;
use semio_framework_repo_cargo_image_shards::lane_growth as images;
use semio_framework_repo_cargo_out_of_space as space;
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_lock as lock;
use semio_framework_repo_cargo_unit_hashes as unit_hashes;
use semio_framework_repo_cargo_unit_hashes_policy as unit_policy;
use semio_framework_repo_cargo_base::message;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn incremental_environment(subcommand: Option<&str>) -> (&'static str, &'static str) {
    static SCHEMA: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    let rules = &SCHEMA.get_or_init(|| serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json")).expect("unit cache schema"))["definitions"]["Policy"]["const"]["incremental"];
    let purpose = subcommand.and_then(|word| rules["subcommands"][word].as_str()).unwrap_or_else(|| rules["defaultPurpose"].as_str().expect("incremental default purpose"));
    let mode = rules["purposes"][purpose].as_str().or_else(|| rules["default"].as_str()).expect("incremental mode");
    (rules["variable"].as_str().expect("incremental variable"), rules["values"][mode].as_str().expect("incremental value"))
}

/// 🌱️ Applies the authored lane purpose even when the caller supplied a Cargo override.
pub(in super::super) fn install_incremental(subcommand: Option<&str>) {
    let (name, value) = incremental_environment(subcommand);
    std::env::set_var(name, value);
}

/// 🧾️ What the hooks need to know about one launch.
pub(in super::super) struct Context<'a> {
    pub root: &'a Path,
    pub source: &'a Path,
    pub cwd: &'a Path,
    pub words: &'a [String],
    pub fresh: bool,
    pub configuration: &'a str,
    pub shared: bool,
    pub compile: bool,
    pub hold: bool,
    pub stop: &'a (dyn Fn() -> bool + Sync),
}

/// 🔄️ One run of the Cargo child: its exit status and whether the output said that the disk is full.
struct Run { code: i32, full: bool }

impl space::Execution for Run { fn full(&self) -> bool { self.full } }

#[derive(Default)]
struct Watch { capacity: CapacityObserver, full: bool, tempfail: bool, foreign: bool, track_owned: bool, owned: super::attempt::evidence::Evidence }

/// 🔁️ What one run tells the retry loop: whether it ended only on units that waited for admission or memory.
#[derive(Default)]
struct Round { tempfail: std::sync::atomic::AtomicBool, owned: Mutex<super::attempt::evidence::Evidence> }

/// ⏱️ The bounds of the compiler admission (`Policy.bounds`): the tag a waiting wrapper leaves, the pauses between the runs and the budget of all of them.
/// @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json
fn admission_bounds() -> &'static serde_json::Value {
    static SCHEMA: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    &SCHEMA.get_or_init(|| serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json")).expect("admission schema"))["definitions"]["Policy"]["const"]["bounds"]
}

fn bound(name: &str) -> u64 { admission_bounds()[name].as_u64().expect("admission bound") }

/// 🔎️ What one output line of Cargo says about the failure: `Some(true)` a compiler wrapper that ended `EX_TEMPFAIL` after waiting for admission, `Some(false)` any other failed unit (a process that exited with another status, a compiler error), `None` nothing about it.
fn failure_line(text: &str) -> Option<bool> {
    let tag = |name: &str| admission_bounds()[name].as_str().expect("admission tag").trim_end();
    if text.contains(tag("parentMemoryFinalTag")) { return Some(false); }
    if text.contains(tag("tempfailTag")) || text.contains(tag("parentMemoryTag")) { return Some(true); }
    let other = (text.contains("process didn't exit successfully") && !text.contains("(exit status: 75)")) || text.starts_with("error[") || (text.starts_with("error: could not compile") && text.contains("previous error"));
    other.then_some(false)
}

/// ⏳️ The pause before run `round` (1 based) after a run that failed only on units that waited too long: doubles from `tempfailPauseMilliseconds` up to `tempfailPauseMaximumMilliseconds`.
fn tempfail_pause(round: u32) -> std::time::Duration {
    std::time::Duration::from_millis(bound("tempfailPauseMilliseconds").saturating_mul(1u64 << round.saturating_sub(1).min(16)).min(bound("tempfailPauseMaximumMilliseconds")))
}

fn observer(watch: Arc<Mutex<Watch>>) -> crate::repo_cli::owned_child::OutputObserver {
    let mut pending = Vec::new();
    Box::new(move |bytes| {
        pending.extend_from_slice(bytes);
        while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let text = String::from_utf8_lossy(&line);
            let text = text.trim_end_matches(['\n', '\r']);
            let mut seen = watch.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            seen.capacity.line(text);
            if !seen.full && space::disk_full_text(text) { seen.full = true; }
            let failure = failure_line(text);
            match failure {
                Some(true) => seen.tempfail = true,
                Some(false) => seen.foreign = true,
                None => {}
            }
            if seen.track_owned {
                let structured = if text.starts_with('{') && text.len() <= 1 << 20 {
                    serde_json::from_str::<serde_json::Value>(text).ok()
                } else { None };
                let compiler_error = structured.is_some_and(|row| row["reason"] == "compiler-message" && row["message"]["level"] == "error");
                if compiler_error || super::attempt::evidence::plain_foreign(text) || text.len() > 1 << 20 {
                    seen.owned = super::attempt::evidence::Evidence::Ambiguous;
                } else if failure == Some(true) {
                    seen.owned.observe(text, true);
                }
            }
        }
        if pending.len() > 1 << 20 { pending.clear(); }
    })
}

fn manifest_of(words: &[String], cwd: &Path) -> PathBuf {
    let head = &words[..words.iter().position(|word| word == "--").unwrap_or(words.len())];
    let explicit = head.iter().position(|word| word == "--manifest-path").and_then(|at| head.get(at + 1).cloned()).or_else(|| head.iter().find_map(|word| word.strip_prefix("--manifest-path=").map(str::to_owned)));
    lanes::normalize(&cwd.join(explicit.unwrap_or_else(|| "Cargo.toml".to_owned())))
}

/// 📸️ The variable that names the receipt of the source snapshot a launch runs inside.
const SNAPSHOT_RECEIPT: &str = "SEMIO_SOURCE_SNAPSHOT_RECEIPT";

/// 📸️ The root whose files a launch reads: the overlay a landing gate or `repo stage cargo` compiles (`SEMIO_LAND_OVERLAY_ROOT`) when the manifest lies strictly inside it, else the live workspace.
pub(in super::super) fn source_root(root: &Path, manifest: &Path, overlay: Option<&str>) -> PathBuf {
    let inside = |base: &Path| manifest.strip_prefix(base).is_ok_and(|rest| !rest.as_os_str().is_empty());
    overlay.map(str::trim).filter(|text| !text.is_empty()).map(|text| lanes::normalize(Path::new(text))).filter(|base| inside(base)).unwrap_or_else(|| root.to_path_buf())
}

/// 📸️ The snapshot root a launch inside a source snapshot reads, resolved from the snapshot identity, never from a worktree path: the receipt the snapshot declares (`SEMIO_SOURCE_SNAPSHOT_RECEIPT`) must be a version 1 root receipt that names `root` as its live root, lie beside its snapshot root under the receipt suffix, and the launch must run inside that snapshot root.
/// @see ../../../../📸️snapshot/🧷️origin/🧬️schema/🔣️.json
pub(in super::super) fn snapshot_root(root: &Path, cwd: &Path, receipt: Option<&str>) -> Option<PathBuf> {
    let origin: serde_json::Value = serde_json::from_str(include_str!("../../../../📸️snapshot/🧷️origin/🧬️schema/🔣️.json")).ok()?;
    let policy = &origin["definitions"]["Policy"]["const"];
    let path = Path::new(receipt?.trim());
    let bytes = std::fs::read(path).ok().filter(|bytes| bytes.len() as u64 <= policy["maximumReceiptBytes"].as_u64().unwrap_or(0))?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let snapshot = lanes::normalize(Path::new(value["snapshotRoot"].as_str()?));
    let mut named = snapshot.file_name()?.to_os_string();
    named.push(policy["receiptSuffix"].as_str()?);
    let beside = path.parent() == snapshot.parent() && path.file_name() == Some(named.as_os_str());
    let genuine = value["version"] == 1 && value["mode"] == "root" && lanes::normalize(Path::new(value["liveRoot"].as_str()?)) == lanes::normalize(root);
    (genuine && beside && snapshot.is_absolute() && snapshot.is_dir() && cwd.starts_with(&snapshot)).then_some(snapshot)
}

pub(in super::super) fn source_of(root: &Path, cwd: &Path, words: &[String]) -> PathBuf {
    let receipt = std::env::var(SNAPSHOT_RECEIPT).ok();
    snapshot_root(root, cwd, receipt.as_deref())
        .unwrap_or_else(|| source_root(root, &manifest_of(words, cwd), std::env::var(semio_framework_repo_cargo_request::land_overlay_variable()).ok().as_deref()))
}

fn cargo_tool(context: &Context<'_>) -> Option<std::process::Command> { crate::repo_cli::tools::prepare_owned_cargo(context.root, context.cwd) }

fn refusal(en: &str, de: &str, context: &Context<'_>) -> i32 {
    eprintln!("{en} / {de}");
    if (context.stop)() { 130 } else { 2 }
}

/// 🏭️ Runs the generated-source producers of the scope of the command before Cargo reads their outputs: only those whose declared outputs the compiled packages consume and whose up-to-date record does not hold, each as the plain `repo ./<script> <args>` command of its target in its owner directory, without the `repo run` task door.
fn generated_sources(context: &Context<'_>, store: &Path) -> Result<(), i32> {
    let Ok(executable) = std::env::current_exe() else { return Ok(()) };
    let manifest = manifest_of(context.words, context.cwd);
    let source = context.source.to_path_buf();
    let environment: Vec<(String, String)> = std::env::vars().collect();
    let failed = |failure: generated::Failure| refusal(&failure.en, &failure.de, context);
    let contracts = generated::read_contracts(&source).map_err(|error| refusal(&error, &error, context))?;
    let records = generated::record_directory(store);
    let runner = generated::ProcessRunner { cancelled: context.stop };
    generated::prepare(&source, &manifest, &environment, Some(&executable), Some(&contracts), &generated::scope_of(context.words), Some(&records), &runner, context.stop, &|why| eprintln!("[repo cargo] {why}")).map(|_| ()).map_err(failed)
}

fn lock_preparation(words: &[String], barred: bool) -> (bool, bool) {
    let (mut refresh, mut registry) = (true, barred);
    for word in words.iter().take_while(|word| word.as_str() != "--") {
        match word.as_str() {
            "--locked" => refresh = false,
            "--offline" => registry = true,
            "--frozen" => { refresh = false; registry = true; }
            _ => {}
        }
    }
    (refresh, registry)
}

/// 🔒️ Leaves an explicit lock constraint to Cargo and prepares the registry when the child runs offline.
fn ensure_lock(context: &Context<'_>, store: &Path) -> Result<(), i32> {
    let barred = std::env::var("CARGO_NET_OFFLINE").is_ok_and(|value| value == "true");
    let (refresh, registry) = lock_preparation(context.words, barred);
    if refresh { ensure_mutable_lock(context, store, barred)?; }
    if registry { ensure_registry(context, store) } else { Ok(()) }
}

fn ensure_mutable_lock(context: &Context<'_>, store: &Path, barred: bool) -> Result<(), i32> {
    let Some(command) = cargo_tool(context) else { eprintln!("{}", super::super::unadmitted("cargo.hooks.ensure_lock")); return Err(2) };
    let program = command.get_program().to_string_lossy().into_owned();
    let environment: Vec<(String, String)> = command.get_envs().filter_map(|(name, value)| Some((name.to_string_lossy().into_owned(), value?.to_string_lossy().into_owned()))).collect();
    let manifest = manifest_of(context.words, context.cwd);
    let directory = store.join("u").join("lock");
    let leases = directory.join("leases");
    let _ = std::fs::create_dir_all(&leases);
    let request = lock::Request { workspace_root: context.source, manifest: &manifest, receipt_directory: Some(&directory), offline: barred, force: false, refresh: false };
    let sink = |line: &str| eprintln!("{line}");
    let home = registry_home(&environment, store);
    let port = lock::ProcessPort { home: Some(&home), program: &program, prefix: &[], cwd: context.cwd, environment: &environment, lease_directory: &leases, cancelled: context.stop, sink: &sink };
    let refused = |refused: lock::Refused| refusal(&refused.en, &refused.de, context);
    match lock::ensure(&request, &port) {
        Ok(_) => Ok(()),
        Err(lock::Failure::Cancelled) => Err(130),
        Err(lock::Failure::Refused(error)) => Err(refused(*error)),
    }
}

/// 🏠️ The Cargo home the child reads: its own `CARGO_HOME`, else the ambient one, else the home of the store.
fn registry_home(environment: &[(String, String)], store: &Path) -> PathBuf {
    environment.iter().find(|(name, _)| name == "CARGO_HOME").map(|(_, home)| PathBuf::from(home)).or_else(|| std::env::var_os("CARGO_HOME").map(PathBuf::from)).unwrap_or_else(|| super::cargo_home(store))
}

/// 📥️ Prepares the locked registry without changing the source workspace or its lockfile.
pub(in super::super) fn ensure_registry(context: &Context<'_>, store: &Path) -> Result<(), i32> {
    let Some(command) = cargo_tool(context) else { eprintln!("{}", super::super::unadmitted("cargo.hooks.ensure_registry")); return Err(2) };
    let program = command.get_program().to_string_lossy().into_owned();
    let environment: Vec<(String, String)> = command.get_envs().filter_map(|(name, value)| Some((name.to_string_lossy().into_owned(), value?.to_string_lossy().into_owned()))).collect();
    let manifest = manifest_of(context.words, context.cwd);
    let leases = store.join("u").join("lock").join("leases");
    let _ = std::fs::create_dir_all(&leases);
    let barred = environment.iter().find(|(name, _)| name == "CARGO_NET_OFFLINE").map(|(_, value)| value == "true").unwrap_or_else(|| std::env::var("CARGO_NET_OFFLINE").is_ok_and(|value| value == "true"));
    let sink = |line: &str| eprintln!("{line}");
    let port = lock::ProcessPort { home: None, program: &program, prefix: &[], cwd: context.cwd, environment: &environment, lease_directory: &leases, cancelled: context.stop, sink: &sink };
    let refused = |refused: lock::Refused| refusal(&refused.en, &refused.de, context);
    let home = registry_home(&environment, store);
    match lock::ensure_registry(&lock::Registry { manifest: &manifest, home: &home, offline: barred }, &port) {
        Ok(_) => Ok(()),
        Err(lock::Failure::Cancelled) => Err(130),
        Err(lock::Failure::Refused(error)) => Err(refused(*error)),
    }
}

/// 💽️ The free bytes the admission gate judges: those of the volume under the cache root.
fn free_bytes(cache: &Path) -> u64 { lanes::volume_bytes(cache).map_or(u64::MAX, |(_, free)| free) }

/// 🗑️ Removes the compiler temporaries no running compiler reads (the idle and holder rules apply: the volume is short of space) and says in both languages what went.
fn reclaim_temporaries(cache: &Path, gate: u64, cancelled: &dyn Fn() -> bool) {
    let report = unit_hashes::reclaim_temporaries(cache, true, &|| free_bytes(cache) >= gate, &unit_hashes::Options { dry_run: false, now_ms: lanes::now_ms(), cancelled, progress: &|_, _, _| {} });
    if report.files > 0 || report.cancelled { eprintln!("{}", unit_hashes::render_temporaries(&report, "both")); }
}

/// 🪓️ Collects the stale unit hashes of every idle lane and says in both languages what it reclaimed.
fn reclaim_hashes(cache: &Path, cancelled: &dyn Fn() -> bool) {
    let report = unit_hashes::reclaim(cache, &unit_hashes::Options { dry_run: false, now_ms: lanes::now_ms(), cancelled, progress: &|_, _, _| {} });
    if report.removed + report.sessions > 0 || report.cancelled { eprintln!("{}", unit_hashes::render(&report, "both")); }
}

/// 🧵️ Removes the lanes idle for over half an hour, oldest first, until the volume holds `gate` free bytes, and says in both languages what went.
fn reclaim_lanes(cache: &Path, gate: u64, cancelled: &dyn Fn() -> bool) {
    let report = unit_hashes::reclaim_idle_lanes(cache, gate, &mut || free_bytes(cache), &unit_hashes::Options { dry_run: false, now_ms: lanes::now_ms(), cancelled, progress: &|_, _, _| {} });
    if !report.lanes.is_empty() || report.cancelled { eprintln!("{}", unit_hashes::render_lanes(&report, "both")); }
}

/// 🧟️ Reaps the orphaned lanes (no `lane.json`, no holder, past the grace) and holds every workspace to its lane cap, saying in both languages what went; a lane a live process holds is never touched.
fn shed_lanes(cache: &Path) {
    let now = lanes::now_ms();
    for text in lanes::reap_orphan_lanes(cache, now).said.into_iter().chain(lanes::enforce_workspace_cap(cache, now, &[]).said) { eprintln!("{text}"); }
}

/// ♻️ Reclaims before the gate refuses, cheapest and safest first: the compiler temporaries, then the stale unit hashes of every idle lane, then the orphaned lanes, the lanes beyond the cap of their workspace and the idle lanes the pool must retire, then the budget collection (the pool trim under pressure, then the least recently used units of idle lanes, then as the last resort the idle lanes least recently used first, never one a live process holds); stops as soon as the volume holds `gate` free bytes and says in both languages what each step freed.
fn collect(cache: &Path, gate: u64, cancelled: &dyn Fn() -> bool) {
    let bounds = lanes::pool_bounds(lanes::pool_quota_bytes(lanes::capacity_of(cache), None));
    let mut temporaries = || reclaim_temporaries(cache, gate, cancelled);
    let mut hashes = || reclaim_hashes(cache, cancelled);
    let mut retire = || { reclaim_lanes(cache, gate, cancelled); shed_lanes(cache); lanes::trim_pool(cache, &bounds, lanes::now_ms(), &[], None, false); };
    let mut budget = || {
        let (count, bytes) = lanes::trim_pool(cache, &bounds, lanes::now_ms(), &[], None, true);
        if count > 0 { eprintln!("{}", message("collected", &[("lanes", count.to_string()), ("gib", format!("{:.1}", bytes as f64 / (1u64 << 30) as f64))])); }
        let report = unit_hashes::reclaim_budget(cache, gate.saturating_sub(free_bytes(cache)), &unit_hashes::Options { dry_run: false, now_ms: lanes::now_ms(), cancelled, progress: &|_, _, _| {} });
        if report.removed > 0 || report.cancelled { eprintln!("{}", unit_hashes::render_budget(&report, "both")); }
        let mut free = || free_bytes(cache);
        for text in lanes::evict_idle_for_space(cache, lanes::now_ms(), &[], gate, &mut free).said { eprintln!("{text}"); }
    };
    unit_hashes::ladder(gate, &mut || free_bytes(cache), &mut [("compiler-temporaries", &mut temporaries), ("unit-hashes", &mut hashes), ("idle-lanes", &mut retire), ("budget", &mut budget)], &mut |line| eprintln!("{line}"));
}

/// 🚏️ Heading toward the gate: below the approach mark the stale unit hashes are reclaimed first, before any build is refused.
fn approach(store: &Path, cancelled: &dyn Fn() -> bool) {
    let cache = store.join("u");
    let free = lanes::volume_bytes(&lane_volume(store)).map_or(u64::MAX, |(_, free)| free);
    if free >= unit_policy::approach_bytes() { return; }
    eprintln!("{}", unit_policy::say("approach", "both", &[("free", unit_policy::size(free)), ("gate", unit_policy::size(space::critical_host_free_bytes()))]));
    reclaim_hashes(&cache, cancelled);
    reclaim_lanes(&cache, unit_policy::approach_bytes(), cancelled);
}

/// 💽️ The volume whose free bytes the critical gate judges: the host volume that would hold the image of a new lane while every lane gets one of its own (the home image no longer fills, so its free bytes say nothing about room for a new lane), else the volume of the store.
/// @see ../../../../../📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards/🌱️lane-growth/🦀️.rs
fn lane_volume(store: &Path) -> PathBuf { images::lane_host_volume(store, PLATFORM).unwrap_or_else(|| store.to_path_buf()) }

/// 🌍️ The world of the critical-watermark guard: collection is the pool trim and the host free bytes are those of the volume under the store.
struct World<'a> { store: &'a Path, stop: &'a (dyn Fn() -> bool + Sync) }

impl space::CriticalPorts for World<'_> {
    fn host_free(&mut self) -> i64 { lanes::volume_bytes(&lane_volume(self.store)).map_or(i64::MAX, |(_, free)| i64::try_from(free).unwrap_or(i64::MAX)) }
    fn collect(&mut self) -> Result<(), String> {
        collect(&self.store.join("u"), space::critical_host_free_bytes(), &|| (self.stop)());
        if (self.stop)() { Err("cancelled".to_owned()) } else { Ok(()) }
    }
}

pub(in super::super) fn host_guard(context: &Context<'_>, store: &Path) -> Result<(), i32> {
    let partition = store.display().to_string();
    approach(store, context.stop);
    space::require_host_above_critical(&partition, &mut World { store, stop: context.stop }).map(|_| ()).map_err(|critical| { eprintln!("{critical}"); 75 })
}

fn shared_build(store: &Path, configuration: &str) -> PathBuf { store.join("b").join(if configuration == "release" { "r" } else { "p" }) }

/// 🈵️ The exit status of a launch whose lane ran out of space after every collection and retry: the lane id and the bytes are named in both languages (a cache-capacity fault, never a compile error), the capacity the lane reached is recorded as the peak of its crate set so the next lane of it is born larger, and the status is `75` (temporary failure) like the critical host guard.
fn capacity_fault(cache: &Path, id: &str, placed: &Placed, store: &Path) -> i32 {
    let (capacity, free) = lanes::volume_bytes(&placed.build).unwrap_or((0, 0));
    let host = lanes::volume_bytes(store).map_or(0, |(_, free)| free);
    lanes::record_lane_peak(cache, id, capacity);
    let gib = |bytes: u64| format!("{:.1}", bytes as f64 / (1u64 << 30) as f64);
    eprintln!("{}", message("laneCapacityFault", &[("lane", id.to_owned()), ("usedGib", gib(capacity.saturating_sub(free))), ("capacityGib", gib(capacity)), ("freeGib", gib(host))]));
    75
}

#[path = "🤝️hold/🦀️.rs"]
mod hold_decision;

/// ▶️ Runs the Cargo child once in a held lane: the lock check, the child, the capacity verdict; the lane outputs are retained before the lane is released.
fn attempt(context: &Context<'_>, store: &Path, owned: Option<&super::OwnedRounds>, invocation: &(dyn Fn() -> Option<i32> + Sync), round: &Round) -> Run {
    let held = if context.shared { place(store, context.root, context.words, context.fresh, context.configuration, context.stop) } else { None };
    if held.is_none() && (context.shared || (context.stop)()) { return Run { code: if (context.stop)() { 130 } else { 75 }, full: false }; }
    let lane = held.as_ref().map(|held| held.id().to_owned());
    let placed = held.as_ref().map(|held| held.placed());
    let verify_source = || -> Result<(), i32> {
        if let Some(owned) = owned {
            owned.source().recheck(context.stop).map_err(|error| {
                eprintln!("{}", semio_framework_repo_cargo_request::message("retainedSource", &[("detail", error.to_string())]));
                if (context.stop)() { 130 } else { 2 }
            })?;
        }
        Ok(())
    };
    let body = || -> Result<Run, ()> {
        if let Err(code) = verify_source() { return Ok(Run { code, full: false }); }
        if context.compile { if let Err(code) = ensure_lock(context, store) { return Ok(Run { code, full: false }); } }
        let tries = Cell::new(0);
        let run = || {
            if let Err(code) = verify_source() { round.tempfail.store(false, std::sync::atomic::Ordering::Relaxed); return Run { code, full: false }; }
            if let Some(owned) = owned { owned.clear(); }
            let watch = Arc::new(Mutex::new(Watch { track_owned: owned.is_some(), ..Watch::default() }));
            crate::repo_cli::owned_child::observe_output(observer(watch.clone()));
            let code = invocation().unwrap_or(2);
            if let Err(code) = verify_source() { round.tempfail.store(false, std::sync::atomic::Ordering::Relaxed); return Run { code, full: false }; }
            let mut seen = watch.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let (code, notice) = seen.capacity.settle(code, context.words.first().map_or("cargo", String::as_str));
            if let Some(notice) = notice { eprintln!("{notice}"); }
            round.tempfail.store(code != 0 && seen.tempfail && !seen.foreign, std::sync::atomic::Ordering::Relaxed);
            if owned.is_some() {
                let evidence = if seen.full { super::attempt::evidence::Evidence::None } else { std::mem::take(&mut seen.owned) };
                *round.owned.lock().unwrap_or_else(|error| error.into_inner()) = evidence;
            }
            Run { code, full: code != 0 && seen.full }
        };
        let result = space::retry_when_full(run, |failed| {
            collect(&store.join("u"), space::critical_host_free_bytes(), context.stop);
            if (context.stop)() { return Err(Run { code: 130, full: false }); }
            if context.compile {
                if let Some(placed) = placed.as_ref() {
                    let required = space::critical_host_free_bytes();
                    for (kind, path) in [("target", &placed.target), ("build", &placed.build), ("temporary", &placed.temporaries)] {
                        match lanes::volume_bytes(path) {
                            Some((_, free)) if free >= required => {},
                            Some((_, free)) => { eprintln!("{}", message("retryVolumeShort", &[("kind", kind.to_owned()), ("free", free.to_string()), ("required", required.to_string())])); return Err(failed); },
                            None => { eprintln!("{}", message("retryVolumeUnknown", &[("kind", kind.to_owned())])); return Err(failed); },
                        }
                    }
                }
            }
            if (context.stop)() { return Err(Run { code: 130, full: false }); }
            Ok(())
        }, || { tries.set(tries.get() + 1); eprintln!("{}", message("fullRetry", &[("attempt", tries.get().to_string())])); }, None);
        if let Err(code) = verify_source() { return Ok(Run { code, full: false }); }
        if hold_decision::serve(context.hold, result.full, round.tempfail.load(std::sync::atomic::Ordering::Relaxed)) { super::hold(result.code, lane.as_deref(), store, context.stop); }
        if result.full { if let (Some(id), Some(placed)) = (lane.as_deref(), placed.as_ref()) { return Ok(Run { code: capacity_fault(&store.join("u"), id, placed, store), full: true }); } }
        Ok(result)
    };
    let Some(held) = held else { return body().unwrap_or(Run { code: 2, full: false }) };
    let placed = placed.as_ref().expect("held lane placement");
    std::env::set_var("CARGO_TARGET_DIR", &placed.target);
    std::env::set_var("CARGO_BUILD_BUILD_DIR", &placed.build);
    for name in ["TMPDIR", "TMP", "TEMP"] { std::env::set_var(name, &placed.temporaries); }
    let (id, shared, root) = (held.id().to_owned(), shared_build(store, context.configuration), held.root.clone());
    let mut report = |line: &str| eprintln!("{line}");
    match lanes::retention::with_lane_retention(&placed.target, &placed.build, &id, &shared, &mut report, || held.release(false), body) {
        Ok(run) => {
            if run.code == 0 { lanes::release_superseded_pins(&root, &id); }
            run
        }
        Err(lanes::retention::Failure::Body(())) => Run { code: 2, full: false },
        Err(lanes::retention::Failure::Retention(error) | lanes::retention::Failure::Both((), error)) => {
            eprintln!("{}", message("retentionFailed", &[("lane", id), ("reason", error.to_string())]));
            Run { code: 1, full: false }
        }
    }
}

fn retry_round_status(code: i32, tempfail: bool, cancelled: bool) -> Option<i32> {
    match (code, cancelled, tempfail) {
        (0, _, _) => Some(0),
        (_, true, _) => Some(130),
        (_, false, true) => None,
        _ => Some(code),
    }
}

/// 🪝️ Runs the whole Cargo launch with its hooks and answers the exit status: `invocation` starts the registered Cargo child and answers its status.
pub(in super::super) fn drive(context: &Context<'_>, store: &Path, invocation: &(dyn Fn() -> Option<i32> + Sync)) -> i32 {
    drive_with_owned(context, store, None, invocation)
}

pub(in super::super) fn drive_with_owned(context: &Context<'_>, store: &Path, owned: Option<&super::OwnedRounds>, invocation: &(dyn Fn() -> Option<i32> + Sync)) -> i32 {
    if (context.stop)() { return 130; }
    if context.compile {
        install_incremental(context.words.first().map(String::as_str));
        if owned.is_none() {
            if let Err(code) = generated_sources(context, store) { return code; }
        }
        if let Err(code) = host_guard(context, store) { return code; }
    }
    let (round_state, mut round) = (Round::default(), 0u32);
    loop {
        if (context.stop)() { return 130; }
        round_state.tempfail.store(false, std::sync::atomic::Ordering::Relaxed);
        let code = attempt(context, store, owned, invocation, &round_state).code;
        let tempfail = round_state.tempfail.load(std::sync::atomic::Ordering::Relaxed);
        let decision = retry_round_status(code, tempfail, code != 0 && (context.stop)());
        if let Some(owned) = owned {
            let evidence = std::mem::take(&mut *round_state.owned.lock().unwrap_or_else(|error| error.into_inner()));
            owned.complete(code, decision.is_none(), context.stop, &evidence);
        }
        if let Some(status) = decision { return status; }
        round += 1;
        let pause = tempfail_pause(round);
        eprintln!("{}", message("tempfailRetry", &[("round", round.to_string()), ("seconds", pause.as_secs().to_string())]));
        let until = std::time::Instant::now() + pause;
        loop {
            let remaining = until.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() { break; }
            if (context.stop)() { return 130; }
            std::thread::sleep(remaining.min(std::time::Duration::from_millis(250)));
        }
    }
}

#[cfg(test)]
#[test]
fn cargo_retry_round_has_one_terminal_verdict() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/cargo-retry-round.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let status = retry_round_status(row["code"].as_i64().unwrap() as i32, row["tempfail"].as_bool().unwrap(), row["cancelled"].as_bool().unwrap());
        assert_eq!(status.map(i64::from), row["status"].as_i64(), "{}", row["name"]);
    }
}

#[cfg(test)]
#[test]
fn explicit_cargo_lock_flags_follow_the_shared_preparation_cases() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/lock-preparation.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let words: Vec<String> = serde_json::from_value(row["words"].clone()).unwrap();
        let expected = (row["refresh"].as_bool().unwrap(), row["registry"].as_bool().unwrap());
        assert_eq!(lock_preparation(&words, row["barred"].as_bool().unwrap()), expected, "{}", row["name"]);
    }
}

#[cfg(test)]
#[test]
fn the_source_root_is_the_overlay_only_for_manifests_inside_it() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/source-root.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let got = source_root(Path::new(row["root"].as_str().unwrap()), Path::new(row["manifest"].as_str().unwrap()), row["overlay"].as_str());
        assert_eq!(got, Path::new(row["expected"].as_str().unwrap()), "{}", row["name"]);
    }
}

#[cfg(test)]
#[test]
fn a_snapshot_manifest_selects_the_snapshot_root_and_a_live_one_the_live_root() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/snapshot-root.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let words: Vec<String> = row["words"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let manifest = manifest_of(&words, Path::new(row["cwd"].as_str().unwrap()));
        assert_eq!(manifest, Path::new(row["manifest"].as_str().unwrap()), "{}", row["name"]);
        let source = source_root(Path::new(row["root"].as_str().unwrap()), &manifest, row["overlay"].as_str());
        assert_eq!(source, Path::new(row["source"].as_str().unwrap()), "{}", row["name"]);
    }
    let vectors = std::env::temp_dir().join(format!("snapshot-root-{}.json", std::process::id()));
    std::fs::write(&vectors, include_str!("../🧪️tests/snapshot-root.json")).unwrap();
    let ran = ["python3", "python"].iter().find_map(|name| std::process::Command::new(name).arg("-I").arg("-c").arg(include_str!("../🧪️tests/🐍️snapshot-root.py")).arg(&vectors).output().ok());
    let _ = std::fs::remove_file(&vectors);
    let output = ran.expect("The Python oracle needs a Python interpreter (python3 or python) on PATH: run `repo tools setup` to provision it, then run this test again / Das Python-Orakel braucht einen Python-Interpreter (python3 oder python) im PATH: `repo tools setup` ausführen, dann den Test erneut starten");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[cfg(test)]
#[test]
fn a_snapshot_receipt_selects_the_snapshot_root_only_when_it_is_genuine() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/snapshot-identity.json")).unwrap();
    let base = std::env::temp_dir().join(format!("snapshot-identity-{}", std::process::id()));
    for row in cases.as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (snapshot, receipt) = (base.join("s").join("repo-1"), base.join("s").join(row["receipt"].as_str().unwrap()));
        std::fs::create_dir_all(&snapshot).unwrap();
        let body = serde_json::json!({"version": row["version"], "digest": "sha256:".to_owned() + &"0".repeat(64), "liveRoot": row["liveRoot"], "snapshotRoot": snapshot.to_string_lossy(), "mode": row["mode"]});
        std::fs::write(&receipt, body.to_string()).unwrap();
        let cwd = if row["inside"] == true { snapshot.join("pkg") } else { base.join("elsewhere") };
        let got = snapshot_root(Path::new(row["root"].as_str().unwrap()), &cwd, Some(&receipt.to_string_lossy()));
        assert_eq!(got.is_some(), row["selected"] == true, "{name}");
        if let Some(found) = got { assert_eq!(found, snapshot, "{name}"); }
    }
    assert!(snapshot_root(Path::new("/live"), Path::new("/live"), None).is_none());
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(test)]
#[test]
fn incremental_matches_authored_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📈️lane-growth/🔣️.json")).unwrap();
    for row in fixture["incrementalModeVectors"].as_array().unwrap() {
        let (name, value) = incremental_environment(row["subcommand"].as_str());
        assert_eq!(name, "CARGO_INCREMENTAL");
        assert_eq!(value, row["value"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[cfg(test)]
#[test]
fn a_run_that_failed_only_on_waiting_units_is_run_again_without_a_limit() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/tempfail.json")).unwrap();
    for row in cases["runs"].as_array().unwrap() {
        let (mut tempfail, mut foreign) = (false, false);
        for line in row["lines"].as_array().unwrap() { match failure_line(line.as_str().unwrap()) { Some(true) => tempfail = true, Some(false) => foreign = true, None => {} } }
        assert_eq!(tempfail && !foreign, row["onlyTempfail"].as_bool().unwrap(), "{}", row["name"]);
    }
    for row in cases["pauses"].as_array().unwrap() { assert_eq!(tempfail_pause(row["round"].as_u64().unwrap() as u32).as_millis() as u64, row["milliseconds"].as_u64().unwrap()); }
    assert!(admission_bounds().get("tempfailStalledRuns").is_none(), "no count of runs ends the retries");
    assert_eq!(tempfail_pause(u32::MAX).as_millis() as u64, bound("tempfailPauseMaximumMilliseconds"), "the pause stays bounded however many runs wait");
}
