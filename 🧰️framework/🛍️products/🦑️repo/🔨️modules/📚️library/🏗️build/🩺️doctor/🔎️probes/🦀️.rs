//! 🔎️ The doctor probes: each reads the live state of one area through the ports and never changes it; the repairs are the declared safe fixes the findings point at.
//! @see ../🔎️probes/🟦️.ts

use super::ports::{self, DiskImages};
use crate::repo_cli::{capacity_observation, lease_status, session_store, tools};
use semio_framework_repo_doctor::{capture::capture, redact_command, Json, Q, BUDGET};
use std::{collections::{HashMap, HashSet}, fs, path::{Path, PathBuf}, sync::Arc, time::Duration};

/// 🎛️ What every probe may touch: the checkout, the cancellation and the progress sink.
pub struct Ctx { pub root: PathBuf, pub cancelled: Arc<dyn Fn() -> bool + Send + Sync>, pub progress: Arc<dyn Fn(&str) + Send + Sync>, pub images: Arc<dyn DiskImages> }

/// 🎚️ What a probe knows besides the context: the processes earlier probes found, when it must stop and the areas the request named.
pub struct Input { pub known: Vec<u64>, pub deadline_ms: u64, pub requested: Option<Vec<String>> }

/// 📥️ What a probe returns: facts, or the reason there is nothing to read here.
pub enum Outcome { Sections(Vec<(&'static str, Json)>), Unavailable(String) }

/// 🛠️ What a safe repair did, or would do in a dry run.
pub struct RepairRun { pub removed: u64, pub bytes: u64, pub status: Option<&'static str>, pub reason: Option<String> }

/// 🔧️ One declared safe repair.
pub struct Repair { pub id: &'static str, pub area: &'static str, pub run: fn(&Ctx, bool) -> Result<RepairRun, String> }

/// 🔎️ One probe.
#[derive(Clone, Copy)]
pub struct Probe { pub area: &'static str, pub phase: u8, pub read: fn(&Ctx, &Input) -> Result<Outcome, String> }

type Read = Result<Outcome, String>;

fn env(name: &str) -> Option<String> { std::env::var(name).ok() }
fn f(value: impl Into<f64>) -> Json { Json::Float(value.into()) }
fn opt(value: Option<f64>) -> Json { value.map_or(Json::Null, Json::Float) }
fn cancelled(ctx: &Ctx) -> impl Fn() -> bool + Sync + '_ { move || (ctx.cancelled)() }
fn seconds(from_ms: u64, to_ms: f64) -> f64 { ((to_ms - from_ms as f64) / 1000.0).floor().max(0.0) }
fn millis(time: std::time::SystemTime) -> f64 { time.duration_since(std::time::UNIX_EPOCH).map_or(0.0, |span| span.as_secs_f64() * 1000.0) }

fn read_json(path: &Path, maximum: u64) -> Option<Json> {
    let facts = fs::metadata(path).ok()?;
    if facts.len() > maximum { return None; }
    Json::parse(&fs::read_to_string(path).ok()?)
}

fn pid_of(value: &Json) -> u64 { value.n() as u64 }

/// 📜️ Every probe in the order the report lists them; phase 2 needs the pids phase 1 found.
pub fn probes() -> Vec<Probe> {
    vec![Probe { area: "replica", phase: 1, read: replica_probe }, Probe { area: "tools", phase: 2, read: tools_probe }, Probe { area: "storage", phase: 2, read: storage_probe }, Probe { area: "leases", phase: 1, read: leases_probe }, Probe { area: "capacity", phase: 1, read: capacity_probe }, Probe { area: "host", phase: 2, read: disk_arbitration_probe }, Probe { area: "sessions", phase: 2, read: sessions_probe }, Probe { area: "graph", phase: 2, read: graph_probe }, Probe { area: "dependencies", phase: 2, read: dependencies_probe }, Probe { area: "caches", phase: 2, read: caches_probe }, Probe { area: "processes", phase: 2, read: processes_probe }, Probe { area: "typecheck", phase: 2, read: typecheck_probe }]
}

/// 🧰️ Every declared repair by id.
pub fn repairs() -> Vec<Repair> {
    vec![Repair { id: "leases-registry", area: "leases", run: repair_leases }, Repair { id: "host-leaked-images", area: "host", run: repair_leaked_images }, Repair { id: "agent-sessions", area: "sessions", run: repair_sessions }, Repair { id: "caches-dead-publications", area: "caches", run: repair_caches }, Repair { id: "storage-images", area: "storage", run: repair_images }, Repair { id: "storage-grow", area: "storage", run: repair_grow }]
}

// 🔧️ tools

/// 💽️ The worktree root and the file system type of the volume that holds it; `None` when the platform cannot tell.
fn worktree_volume(root: &Path, cancel: &(dyn Fn() -> bool + Sync)) -> Option<Json> {
    let platform = ports::platform();
    let path = root.to_string_lossy().into_owned();
    let text = match platform {
        "darwin" => ports::run("mount", &[], Duration::from_secs(5), cancel).ok()?,
        "linux" => fs::read_to_string("/proc/self/mountinfo").ok()?,
        _ => {
            let letter = path.chars().next().filter(char::is_ascii_alphabetic)?;
            let command = format!("(Get-Volume -DriveLetter {letter}).FileSystem");
            ports::run("powershell", &["-NoProfile", "-Command", command.as_str()], Duration::from_secs(10), cancel).ok()?
        }
    };
    let volume = ports::volume_of_mounts(platform, &text, &path)?;
    Some(Json::obj().with("path", Json::Str(path)).with("volume", Json::Str(volume)))
}

fn tools_probe(ctx: &Ctx, input: &Input) -> Read {
    let Some(entries) = tools::doctor_tools(&ctx.root, ports::platform()) else { return Ok(Outcome::Unavailable("The tool registry is not installed in this checkout".into())) };
    let parallelism = semio_framework_repo_doctor::POLICY.g("probe").g("toolParallelism").n().max(1.0) as usize;
    let entries = Arc::new(entries);
    let rows: Arc<std::sync::Mutex<Vec<Option<Json>>>> = Arc::new(std::sync::Mutex::new(vec![None; entries.len()]));
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let deadline = input.deadline_ms;
    let remembered = Arc::new(read_json(&tool_memory_path(&ctx.root), 1 << 20).unwrap_or(Json::Null));
    let learned: Arc<std::sync::Mutex<Vec<(String, Json)>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let handles: Vec<_> = (0..parallelism.min(entries.len())).map(|_| {
        let (entries, rows, next, cancel, root, remembered, learned) = (entries.clone(), rows.clone(), next.clone(), ctx.cancelled.clone(), ctx.root.clone(), remembered.clone(), learned.clone());
        std::thread::spawn(move || loop {
            let at = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let Some(entry) = entries.get(at) else { return };
            let row = |state: &str, found: Option<String>| Json::obj().with("id", Json::str(&entry.id)).with("state", Json::str(state)).with("pin", entry.pin_version.clone().into()).with("found", found.into());
            let value = if cancel() || ports::now() >= deadline { row("unprobed", None).with("pin", Json::Null) } else if let Some((path, prefix, suffix)) = &entry.command {
                let found = entry.probe.as_ref().and_then(|(arguments, pattern)| {
                    let words: Vec<&str> = prefix.iter().map(String::as_str).chain(arguments.iter().map(String::as_str)).chain(suffix.iter().map(String::as_str)).collect();
                    let stamp = tool_stamp(&root, path, &words, pattern);
                    if let Some(hit) = stamp.as_deref().and_then(|stamp| tool_recall(&remembered, &entry.id, stamp)) { return hit; }
                    let _span = semio_framework_repo_profile::enter("doctor.tool", Some(&entry.id));
                    let mut command = std::process::Command::new(path);
                    command.args(&words).current_dir(&root);
                    let result = crate::repo_cli::owned_child::capture_output_scoped(command, Duration::from_secs(10), 1 << 20, Some(&*cancel), || {}).ok()?;
                    let found = (result.exit == Some(0)).then(|| capture(pattern, &format!("{}\n{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr)))).flatten();
                    if let Some(stamp) = stamp { learned.lock().expect("tool memory").push((entry.id.clone(), Json::obj().with("stamp", Json::str(&stamp)).with("found", found.clone().into()).with("atMs", Json::Int(ports::now() as i64)))); }
                    found
                });
                let drift = entry.pin_state == "pinned" && found.as_ref().zip(entry.pin_version.as_ref()).is_some_and(|(found, pin)| numeric_pin(pin) && !pin.starts_with(found.as_str()) && !found.starts_with(pin.as_str()));
                row(if drift { "drift" } else { "ok" }, found)
            } else { row("missing", None) };
            rows.lock().expect("tool rows")[at] = Some(value);
        })
    }).collect();
    for handle in handles { let _ = handle.join(); }
    tool_remember(&ctx.root, &remembered, &learned.lock().expect("tool memory"));
    let rows: Vec<Json> = rows.lock().expect("tool rows").iter().flatten().cloned().collect();
    let mut tools_facts = Json::obj().with("rows", Json::Arr(rows));
    let locks = wasm_locks(&ctx.root);
    if !locks.is_empty() { tools_facts.set("wasmLocks", Json::Arr(locks)); }
    let shadows = path_shadows(&ctx.root, &entries, ctx.cancelled.as_ref(), deadline);
    if !shadows.is_empty() { tools_facts.set("pathShadows", Json::Arr(shadows)); }
    if let Some(volume) = worktree_volume(&ctx.root, ctx.cancelled.as_ref()) { tools_facts.set("worktreeVolume", volume); }
    Ok(Outcome::Sections(vec![("tools", tools_facts)]))
}

/// 🪞️ The tools of the policy list whose first match on the PATH is not the registered pinned executable and answers another version than the pin: a plain `bun` typed in a shell then starts the wrong runtime.
fn path_shadows(root: &Path, entries: &[tools::DoctorTool], cancel: &(dyn Fn() -> bool + Sync), deadline: u64) -> Vec<Json> {
    let listed: Vec<String> = semio_framework_repo_doctor::POLICY.g("tools").g("pathShadowed").as_array().iter().map(|row| row.s().to_owned()).collect();
    entries.iter().filter(|entry| listed.contains(&entry.id)).filter_map(|entry| {
        let ((pinned_path, _, _), (arguments, pattern), pin) = (entry.command.as_ref()?, entry.probe.as_ref()?, entry.pin_version.as_ref()?);
        let first = locate(&entry.id)?;
        let same = fs::canonicalize(&first).ok().zip(fs::canonicalize(pinned_path).ok()).is_some_and(|(left, right)| left == right);
        if same || cancel() || ports::now() >= deadline { return None; }
        let mut command = std::process::Command::new(&first);
        command.args(arguments).current_dir(root);
        let result = crate::repo_cli::owned_child::capture_output_scoped(command, Duration::from_secs(10), 1 << 20, Some(cancel), || {}).ok();
        let found = result.filter(|result| result.exit == Some(0)).and_then(|result| capture(pattern, &format!("{}\n{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr))));
        if found.as_ref().is_some_and(|found| pin.starts_with(found.as_str()) || found.starts_with(pin.as_str())) { return None; }
        Some(Json::obj().with("tool", Json::str(&entry.id)).with("path", Json::str(first.to_string_lossy().into_owned())).with("version", found.into()).with("pinned", Json::str(pin)))
    }).collect()
}

/// 🧠️ Where the doctor remembers the version a tool answered, so a warm run spawns nothing for a tool whose files did not change.
fn tool_memory_path(root: &Path) -> PathBuf { machine_state::path(root, [".cache", "f", "doctor-tools.json"], &env) }

fn locate(program: &str) -> Option<PathBuf> {
    let direct = Path::new(program);
    if direct.components().count() > 1 { return Some(direct.to_path_buf()); }
    let extensions: &[&str] = if cfg!(windows) { &["", ".exe", ".cmd", ".bat"] } else { &[""] };
    std::env::split_paths(&std::env::var_os("PATH")?).flat_map(|directory| extensions.iter().map(move |extension| directory.join(format!("{program}{extension}")))).find(|candidate| candidate.is_file())
}

fn file_stamp(path: &Path) -> Option<String> {
    let real = fs::canonicalize(path).ok()?;
    let facts = fs::metadata(&real).ok()?;
    let modified = facts.modified().ok()?;
    facts.is_file().then(|| format!("{}:{}:{}", real.display(), facts.len(), millis(modified) as u64))
}

fn tool_stamp(root: &Path, program: &str, words: &[&str], pattern: &str) -> Option<String> {
    let mut parts = vec![file_stamp(&locate(program)?)?, pattern.to_owned(), words.join("\u{1f}")];
    parts.extend(words.iter().filter_map(|word| file_stamp(&root.join(word))));
    parts.extend(["rust-toolchain.toml", "rust-toolchain"].iter().filter_map(|name| file_stamp(&root.join(name))));
    Some(parts.join("\u{1e}"))
}

fn tool_recall(memory: &Json, id: &str, stamp: &str) -> Option<Option<String>> {
    let row = memory.g("tools").g(id);
    let fresh = (ports::now() as f64 - row.g("atMs").n()) < semio_framework_repo_doctor::POLICY.g("probe").g("toolMemoryMilliseconds").n();
    (row.g("stamp").as_str() == Some(stamp) && fresh).then(|| row.g("found").as_str().map(str::to_owned))
}

fn tool_remember(root: &Path, memory: &Json, learned: &[(String, Json)]) {
    if learned.is_empty() { return; }
    let mut rows = Json::obj();
    for (id, row) in memory.g("tools").entries().iter().map(|(id, row)| (id.clone(), row.clone())).chain(learned.iter().cloned()) { rows.set(&id, row); }
    let path = tool_memory_path(root);
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    if path.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temporary, Json::obj().with("version", Json::Int(1)).with("tools", rows).pretty()).is_ok() && fs::rename(&temporary, &path).is_err() { let _ = fs::remove_file(&temporary); }
}

fn numeric_pin(pin: &str) -> bool { let parts: Vec<&str> = pin.split('.').collect(); (1..=3).contains(&parts.len()) && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())) }

fn lock_version(text: &str) -> Option<String> {
    let at = text.find("name = \"wasm-bindgen\"\n")?;
    let rest = &text[at..];
    let version = rest.lines().nth(1)?.strip_prefix("version = \"")?;
    Some(version.trim_end_matches('"').to_owned())
}

fn wasm_locks(root: &Path) -> Vec<Json> {
    let Some(pinned) = fs::read_to_string(root.join("Cargo.lock")).ok().and_then(|text| lock_version(&text)) else { return Vec::new() };
    let policy = Json::parse(include_str!("../../../⚡️caching/🦀️cargo/🕸️wasm-bindgen/🔣️.json")).unwrap_or(Json::Null);
    policy.g("locks").as_array().iter().filter(|path| root.join(path.s()).exists()).map(|path| Json::obj().with("path", path.clone()).with("version", fs::read_to_string(root.join(path.s())).ok().and_then(|text| lock_version(&text)).into()).with("pinned", Json::str(&pinned))).collect()
}

// 💾️ storage

fn entry(path: &Path) -> Option<fs::Metadata> { fs::symlink_metadata(path).ok() }

#[cfg(unix)]
fn device(facts: &fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::dev(facts) }
#[cfg(not(unix))]
fn device(_: &fs::Metadata) -> u64 { 0 }

fn partition_directory(root: &Path, relative: &str) -> PathBuf { machine_state::path(root, relative.split('/'), &env) }

fn partition(ctx: &Ctx, id: &str, row: &Json, inventory: Option<&Json>) -> Json {
    let directory = partition_directory(&ctx.root, row.g("directory").s());
    let platform = ports::platform();
    let Some(outer) = entry(&directory) else { return Json::obj().with("id", Json::str(id)).with("state", Json::str("absent")).with("capacityBytes", Json::Null).with("freeBytes", Json::Null).with("imageBytes", Json::Null).with("backing", Json::str("none")).with("publication", Json::str("none")).with("publicationAgeSeconds", Json::Null).with("image", Json::str("none")) };
    let receipt_path = directory.join("image.json");
    let image = match entry(&receipt_path) { None => "none", Some(_) => if read_json(&receipt_path, 65536).is_some_and(|value| value.g("version").n() == 1.0) { "ok" } else { "damaged" } };
    let mount = directory.join("m");
    let backing_path = directory.join("fixed.dmg");
    let backing = entry(&backing_path);
    let directory_host = platform != "darwin";
    let inner = entry(&mount);
    let (mut state, mut capacity, mut free) = ("absent", None, None);
    if directory_host { state = if inner.as_ref().is_some_and(fs::Metadata::is_dir) { "directory" } else { "absent" }; }
    else if inner.as_ref().is_some_and(|inner| inner.is_dir() && device(inner) != device(&outer)) {
        match ports::free_space(&mount, &cancelled(ctx)) { Some((total, available)) => { state = "mounted"; capacity = Some(total as f64); free = Some(available as f64); } None => state = "detached" }
    } else if backing.is_some() { state = "detached"; }
    let mut stranded = None;
    if state == "detached" {
        if let (Some(inventory), Ok(real)) = (inventory, fs::canonicalize(&directory)) {
            if let Some((mounts, device)) = ports::attached(inventory, &real.join("fixed.dmg").to_string_lossy()) {
                if !mounts.iter().any(|at| *at == real.join("m").to_string_lossy()) { state = "misplaced"; stranded = Some((mounts.join(", "), device)); }
            }
        }
    }
    let residue = ["intent", "receipt"].into_iter().find(|name| directory.join(".publication").join(format!("{name}.json")).exists());
    let age = residue.map(|name| fs::metadata(directory.join(".publication").join(format!("{name}.json"))).ok().and_then(|facts| facts.modified().ok()).map_or(0.0, |time| ((ports::now() as f64 - millis(time)) / 1000.0).floor().max(0.0)));
    let mut facts = Json::obj().with("id", Json::str(id)).with("state", Json::str(state));
    if let Some((at, device)) = stranded { facts.set("attachedAt", if at.is_empty() { Json::Null } else { Json::str(at) }); facts.set("device", Json::str(device)); }
    facts.with("capacityBytes", opt(capacity)).with("freeBytes", opt(free)).with("imageBytes", backing.as_ref().map_or(Json::Null, |facts| f(facts.len() as f64))).with("backing", Json::str(if directory_host { "none" } else if backing.is_some() { "present" } else { "missing" })).with("publication", Json::str(residue.unwrap_or("none"))).with("publicationAgeSeconds", opt(age)).with("image", Json::str(image))
        .with("needBytes", if directory_host { Json::Null } else { row.g("needBytes").g(platform).clone() })
}

fn inventory(ctx: &Ctx) -> Option<Json> { if ctx.images.available() { ctx.images.inventory(&cancelled(ctx)).ok() } else { None } }

fn read_storage(ctx: &Ctx) -> Json {
    let inventory = inventory(ctx);
    let rows: Vec<Json> = BUDGET.g("partitions").entries().iter().map(|(id, row)| partition(ctx, id, row, inventory.as_ref())).collect();
    let mut host = machine_state::path(&ctx.root, [".cache"], &env);
    while !host.exists() && host.parent().is_some() { host = host.parent().unwrap().to_path_buf(); }
    let space = ports::free_space(&host, &cancelled(ctx));
    let link = ctx.root.join("node_modules");
    let blocked = entry(&link).is_some_and(|facts| facts.file_type().is_symlink()) && !link.exists();
    Json::obj().with("hostFreeBytes", opt(space.map(|row| row.1 as f64))).with("hostTotalBytes", opt(space.map(|row| row.0 as f64))).with("loaderBlocked", Json::Bool(blocked)).with("partitions", Json::Arr(rows))
}

fn storage_probe(ctx: &Ctx, _: &Input) -> Read { Ok(Outcome::Sections(vec![("storage", read_storage(ctx))])) }

fn image_plan(storage: &Json) -> Vec<(String, bool)> {
    let mut plan: Vec<(String, bool)> = storage.g("partitions").as_array().iter().filter(|row| row.g("image").s() != "damaged" && matches!(row.g("state").s(), "misplaced" | "detached")).map(|row| (row.g("id").s().to_owned(), row.g("state").s() == "misplaced")).collect();
    plan.sort_by_key(|(id, _)| id != "leases");
    plan
}

fn repair_images(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    if !ctx.images.available() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: Some(format!("Not applicable on {}: its partitions are plain directories with no image to attach, so no image can be detached or misplaced / Nicht anwendbar auf {}: Die Partitionen sind gewöhnliche Verzeichnisse ohne einzuhängendes Image, daher kann kein Image ausgehängt oder fehlplatziert sein", ports::platform(), ports::platform())) }); }
    let plan = image_plan(&read_storage(ctx));
    if plan.is_empty() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None }); }
    if dry { return Ok(RepairRun { removed: plan.len() as u64, bytes: 0, status: None, reason: None }); }
    let (mut repaired, mut notes, mut failures) = (0u64, Vec::<String>::new(), Vec::<String>::new());
    let stop = cancelled(ctx);
    for (id, _) in &plan {
        if stop() { return Err("cancelled".into()); }
        let result = (|| -> Result<&'static str, String> {
            let real = fs::canonicalize(partition_directory(&ctx.root, BUDGET.g("partitions").g(id).g("directory").s())).map_err(|error| error.to_string())?;
            if image_held(ctx, &real) { return Ok("busy"); }
            let (image, mount) = (real.join("fixed.dmg"), real.join("m"));
            let inventory = ctx.images.inventory(&stop)?;
            if let Some((mounts, device)) = ports::attached(&inventory, &image.to_string_lossy()) {
                if mounts.iter().any(|at| *at == mount.to_string_lossy()) { return Ok("settled"); }
                ctx.images.detach(&image.to_string_lossy(), &device, false, &stop)?;
            }
            let (inner, outer) = (fs::symlink_metadata(&mount).map_err(|error| error.to_string())?, fs::symlink_metadata(&real).map_err(|error| error.to_string())?);
            if !inner.is_dir() || device(&inner) != device(&outer) { return Err(format!("The mount point {} is not a plain, unmounted directory / Der Einhängepunkt {} ist kein gewöhnliches, nicht eingehängtes Verzeichnis", mount.display(), mount.display())); }
            if let Some(names) = fs::read_dir(&mount).ok().map(|rows| rows.flatten().map(|row| row.file_name()).collect::<Vec<_>>()).filter(|names| !names.is_empty()) {
                let stranded = real.join(format!("m-stranded-{}", ports::now()));
                fs::create_dir_all(&stranded).map_err(|error| error.to_string())?;
                for name in names { fs::rename(mount.join(&name), stranded.join(&name)).map_err(|error| error.to_string())?; }
                notes.push(format!("{id}: content found in the bare mount point moved to {} / {id}: Inhalt im leeren Einhängepunkt nach {} verschoben", stranded.display(), stranded.display()));
            }
            ctx.images.attach(&image.to_string_lossy(), &mount.to_string_lossy(), &stop)?;
            let after = ctx.images.inventory(&stop)?;
            let mounted = fs::metadata(&mount).map(|facts| device(&facts) != device(&outer)).unwrap_or(false) && ports::attached(&after, &image.to_string_lossy()).is_some_and(|(mounts, _)| mounts.iter().any(|at| *at == mount.to_string_lossy()));
            if mounted { Ok("done") } else { Err(format!("The image did not attach at {} / Das Image wurde nicht unter {} eingehängt", mount.display(), mount.display())) }
        })();
        match result {
            Ok("done") => repaired += 1,
            Ok("busy") => notes.push(format!("{id}: a reclaim or an opener holds the image / {id}: ein Reclaim oder eine Öffnung hält das Image")),
            Ok(_) => {}
            Err(error) => failures.push(format!("{id}: {}", error.lines().next().unwrap_or("").chars().take(200).collect::<String>())),
        }
    }
    if !failures.is_empty() { let both = failures.join("; "); return Err(format!("{repaired} of {} images repaired, not repaired: {both} / {repaired} von {} Images repariert, nicht repariert: {both}", plan.len(), plan.len())); }
    if repaired == 0 && !notes.is_empty() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: Some(notes.join("; ")) }); }
    Ok(RepairRun { removed: repaired, bytes: 0, status: None, reason: (!notes.is_empty()).then(|| notes.join("; ")) })
}

/// 🔒️ Whether a live process holds the image under a lease; the doctor never races a retirement, regrow or opener.
fn image_held(ctx: &Ctx, directory: &Path) -> bool {
    let lease = machine_state::path(&ctx.root, [".cache", "b", "l", "m", "data"], &env);
    let Some(report) = lease_report(&lease, &cancelled(ctx)) else { return false };
    let resource = format!("native-fixed-image:{}", directory.display());
    report.g("holders").as_array().iter().chain(report.g("waiters").as_array()).any(|row| row.g("resource").s() == resource && session_store::alive(pid_of(row.g("pid"))))
}

fn repair_grow(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    let rows = grow::images(ctx, dry)?;
    if rows.is_empty() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None }); }
    if dry { return Ok(RepairRun { removed: rows.len() as u64, bytes: 0, status: None, reason: None }); }
    let notes: Vec<String> = rows.iter().filter_map(|row| match row { grow::Row::Skipped { note, .. } | grow::Row::Failed { note, .. } => Some(note.clone()), grow::Row::Grown { .. } => None }).collect();
    let (count, bytes) = rows.iter().fold((0u64, 0u64), |(count, bytes), row| match row { grow::Row::Grown { added_bytes, .. } => (count + 1, bytes + added_bytes), _ => (count, bytes) });
    if count == 0 {
        if let Some(grow::Row::Failed { note, .. }) = rows.iter().find(|row| matches!(row, grow::Row::Failed { .. })) { return Err(note.clone()); }
        return Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: Some(notes.join("; ")) });
    }
    Ok(RepairRun { removed: count, bytes, status: None, reason: (!notes.is_empty()).then(|| notes.join("; ")) })
}

// 🔒️ leases

fn lease_report(directory: &Path, stop: &(dyn Fn() -> bool + Sync)) -> Option<Json> {
    let environment: &dyn Fn(&str) -> Option<String> = &env;
    let registry = lease_status::snapshot::registry_root(environment);
    let limit = semio_framework_repo_doctor::POLICY.g("leases").g("violationsLimit").n() as usize;
    let snapshot = lease_status::snapshot::read(&registry, &directory.to_string_lossy(), environment, ports::now(), limit, stop)?;
    lease_status::report(&snapshot, &lease_status::POLICY, stop).map(|value| Json::from_value(&value))
}

fn owner_of(class: &str) -> String {
    let rows = Json::parse(include_str!("../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json")).unwrap_or(Json::Null);
    let owner = rows.g("classes").as_array().iter().find(|row| row.g("id").s() == class).map(|row| row.g("owner").s().to_owned()).unwrap_or_default();
    if owner.is_empty() || owner == "unclassified" { "leases".to_owned() } else { owner }
}

struct Folder { path: PathBuf, directory: String, names: Vec<String> }

fn registry_folders(root: &Path) -> Vec<Folder> {
    let mut folders = Vec::new();
    for item in fs::read_dir(root).into_iter().flatten().flatten() {
        let path = item.path();
        let Some(directory) = read_json(&path.join("directory.json"), 4096).and_then(|value| value.g("directory").as_str().map(str::to_owned)) else { continue };
        let names = fs::read_dir(&path).into_iter().flatten().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).filter(|name| entry_name(name).is_some()).collect();
        folders.push(Folder { path, directory, names });
    }
    folders
}

fn entry_name(name: &str) -> Option<u64> {
    let stem = name.strip_suffix(".json")?;
    let (pid, started) = stem.split_once('-')?;
    (!started.is_empty() && started.bytes().all(|b| b.is_ascii_digit()) && !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())).then(|| pid.parse().ok()).flatten()
}

fn gone(directory: &str, root: &Path) -> bool { !Path::new(directory).starts_with(root) && !Path::new(directory).exists() }

fn dead_tickets(directory: &Path) -> usize {
    let hex = |name: &str| name.strip_suffix(".queue").is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f')));
    let mut dead = 0;
    for queue in fs::read_dir(directory).into_iter().flatten().flatten().filter(|row| hex(&row.file_name().to_string_lossy())) {
        if !entry(&queue.path()).is_some_and(|facts| facts.is_dir()) { continue; }
        for ticket in fs::read_dir(queue.path()).into_iter().flatten().flatten() {
            let Some(row) = read_json(&ticket.path(), 4096) else { continue };
            if matches!(row.g("mode").s(), "shared" | "exclusive") && row.g("pid").as_f64().is_some_and(|pid| !session_store::alive(pid as u64)) { dead += 1; }
        }
    }
    dead
}

fn leases_probe(ctx: &Ctx, _: &Input) -> Read {
    let directory = machine_state::path(&ctx.root, [".cache", "b", "l", "m", "data"], &env);
    if !directory.exists() { return Ok(Outcome::Unavailable("The lease directory does not exist yet; the leases image was never attached".into())); }
    let stop = cancelled(ctx);
    let Some(report) = lease_report(&directory, &stop) else { return Err("The lease observation did not finish".into()) };
    let name = |row: &Json| { let resource = row.g("resource").s(); if resource.is_empty() { format!("hash:{}", row.g("hash").s().chars().take(12).collect::<String>()) } else { resource.to_owned() } };
    let dead: Vec<u64> = { let mut rows: Vec<u64> = report.g("holders").as_array().iter().map(|row| pid_of(row.g("pid"))).filter(|pid| !session_store::alive(*pid)).collect(); rows.sort_unstable(); rows.dedup(); rows };
    let holders: Vec<Json> = report.g("holders").as_array().iter().filter(|row| session_store::alive(pid_of(row.g("pid")))).map(|row| Json::obj().with("resource", Json::Str(name(row))).with("hash", row.g("hash").clone()).with("mode", row.g("mode").clone()).with("pid", row.g("pid").clone()).with("heldSeconds", row.g("heldSeconds").clone()).with("class", row.g("class").clone()).with("owner", Json::Str(owner_of(row.g("class").s()))).with("command", Json::Str(redact_command(row.g("command").s())))).collect();
    let waiters: Vec<Json> = report.g("waiters").as_array().iter().filter(|row| session_store::alive(pid_of(row.g("pid")))).map(|row| {
        let mut blockers: Vec<f64> = Vec::new();
        for blocker in row.g("blockers").as_array() { let text = blocker.display().unwrap_or_default(); let digits: String = text.chars().take_while(char::is_ascii_digit).collect(); if let Some(pid) = digits.parse::<f64>().ok().filter(|pid| *pid > 0.0) { if !blockers.contains(&pid) { blockers.push(pid); } } }
        Json::obj().with("resource", Json::Str(name(row))).with("hash", row.g("hash").clone()).with("mode", row.g("mode").clone()).with("pid", row.g("pid").clone()).with("waitedSeconds", row.g("waitedSeconds").clone()).with("class", row.g("class").clone()).with("owner", Json::Str(owner_of(row.g("class").s()))).with("position", row.g("position").clone()).with("queued", row.g("queued").clone()).with("blockers", Json::Arr(blockers.into_iter().map(Json::Float).collect())).with("command", Json::Str(redact_command(row.g("command").s())))
    }).collect();
    let registry_root = lease_status::snapshot::registry_root(&env);
    let (mut folders, mut orphans, mut dead_entries, mut live_entries) = (0u64, 0u64, 0u64, 0u64);
    for folder in registry_folders(&registry_root) {
        let live = folder.names.iter().filter(|name| entry_name(name).is_some_and(session_store::alive)).count() as u64;
        folders += 1; live_entries += live; dead_entries += folder.names.len() as u64 - live;
        if gone(&folder.directory, &ctx.root) && live == 0 { orphans += 1; }
    }
    let violations: Vec<Json> = report.g("violations").as_array().iter().map(|row| Json::obj().with("kind", row.g("kind").clone()).with("held", Json::Str(row.g("held").s().chars().take(200).collect())).with("requested", Json::Str(row.g("requested").s().chars().take(200).collect()))).collect();
    let cycles: Vec<Json> = report.g("cycles").as_array().iter().map(|row| Json::obj().with("members", row.g("members").clone()).with("victim", Json::Str(row.g("victim").display().unwrap_or_default()))).collect();
    let facts = Json::obj().with("holders", Json::Arr(holders)).with("waiters", Json::Arr(waiters)).with("cycles", Json::Arr(cycles)).with("violations", Json::Arr(violations)).with("registry", Json::obj().with("folders", f(folders as f64)).with("orphanFolders", f(orphans as f64)).with("deadEntries", f(dead_entries as f64)).with("liveEntries", f(live_entries as f64))).with("deadTickets", f(dead_tickets(&directory) as f64)).with("deadHolders", Json::Arr(dead.into_iter().map(|pid| f(pid as f64)).collect()));
    Ok(Outcome::Sections(vec![("leases", facts)]))
}

fn repair_leases(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    let root = lease_status::snapshot::registry_root(&env);
    if !root.exists() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: Some("The lease registry does not exist.".into()) }); }
    let (mut removed, mut bytes) = (0u64, 0u64);
    let size = |path: &Path| fs::metadata(path).map_or(0, |facts| facts.len());
    for folder in registry_folders(&root) {
        if (ctx.cancelled)() { return Err("cancelled".into()); }
        let (live, dead): (Vec<&String>, Vec<&String>) = folder.names.iter().partition(|name| entry_name(name).is_some_and(session_store::alive));
        if gone(&folder.directory, &ctx.root) && live.is_empty() {
            for name in folder.names.iter().map(String::as_str).chain(["directory.json", "violations.jsonl"]) { bytes += size(&folder.path.join(name)); }
            removed += dead.len() as u64 + 1;
            if !dry { let _ = fs::remove_dir_all(&folder.path); }
            continue;
        }
        for name in dead { bytes += size(&folder.path.join(name)); removed += 1; if !dry { let _ = fs::remove_file(folder.path.join(name)); } }
    }
    Ok(if removed == 0 { RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None } } else { RepairRun { removed, bytes, status: None, reason: None } })
}

// 🎫️ capacity and host

fn capacity_probe(ctx: &Ctx, _: &Input) -> Read {
    let stop = cancelled(ctx);
    let observation = match capacity_observation::observe(&ctx.root, &env, &stop) { Ok(Some(value)) => value, Ok(None) => return Ok(Outcome::Unavailable("The machine capacity gate is not readable".into())), Err(code) => return Err(format!("The capacity observation ended with {code}")) };
    let snapshot = observation.snapshot;
    let (host, evaluation) = (Json::from_value(&snapshot["host"]), Json::from_value(&snapshot["evaluation"]));
    let grants: Vec<Json> = snapshot["grants"].as_array().into_iter().flatten().map(Json::from_value).collect();
    let waiters: Vec<Json> = snapshot["waiters"].as_array().into_iter().flatten().map(Json::from_value).collect();
    let now = ports::now();
    let mut holders: Vec<(&Json, f64)> = grants.iter().filter(|grant| grant.get("lentSinceMs").is_none_or(Json::is_null)).map(|grant| (grant, grant.g("reservedMegabytes").n().max(grant.g("observedMegabytes").on().unwrap_or(0.0)))).collect();
    holders.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.g("pid").n().partial_cmp(&b.0.g("pid").n()).unwrap()));
    let blocker = |id: &str| match holders.first() { None => ("-".to_owned(), "none"), Some((grant, megabytes)) => (format!("{} (pid {}, {} MB)", grant.g("label").as_str().unwrap_or(grant.g("operation").s()), semio_framework_repo_doctor::num(grant.g("pid").n()), semio_framework_repo_doctor::num(*megabytes)), if grant.g("id").s() == id { "self" } else { "other" }) };
    let reasons: HashMap<&str, &str> = evaluation.g("decisions").as_array().iter().map(|row| (row.g("id").s(), row.g("reason").s())).collect();
    let host_facts = Json::obj().with("cores", host.g("cores").clone()).with("totalMegabytes", host.g("totalMegabytes").clone()).with("availableMegabytes", host.g("availableMegabytes").clone()).with("floorMegabytes", evaluation.g("floorMegabytes").clone()).with("pressure", host.g("pressure").clone()).with("swapUsedMegabytes", host.g("swapUsedMegabytes").clone()).with("swapOutMegabytesPerSecond", host.g("swapOutMegabytesPerSecond").clone()).with("load", host.g("load").clone()).with("openFiles", host.g("openFiles").clone()).with("openFilesMaximum", host.g("openFilesMaximum").clone()).with("attachedImages", host.g("attachedImages").clone()).with("governor", Json::str(if env("SEMIO_HOST_CAPACITY").as_deref() == Some("off") { "off" } else { "on" }));
    let grant_rows: Vec<Json> = snapshot["grants"].as_array().into_iter().flatten().zip(&grants).map(|(raw, grant)| {
        let mut row = Json::obj().with("operation", grant.g("operation").clone()).with("pid", grant.g("pid").clone()).with("jobs", grant.g("jobs").clone()).with("reservedMegabytes", grant.g("reservedMegabytes").clone()).with("observedMegabytes", grant.g("observedMegabytes").clone()).with("heldSeconds", f(seconds(grant.g("admittedAtMs").n() as u64, now as f64)));
        if let Some(idle) = capacity_observation::idle(&ctx.root, raw, now).map(|value| Json::from_value(&value)).filter(|idle| idle.g("kind").s() == "orphaned") { row.set("orphaned", Json::obj().with("idleSeconds", f((idle.g("idleMilliseconds").n() / 1000.0).floor())).with("chargedMegabytes", idle.g("chargedMegabytes").clone())); }
        row
    }).collect();
    let waiter_rows: Vec<Json> = waiters.iter().map(|waiter| { let request = waiter.g("request"); let (text, holder) = blocker(request.g("id").s()); Json::obj().with("operation", request.g("operation").clone()).with("pid", waiter.g("pid").clone()).with("needMegabytes", f(request.g("fixedMegabytes").n() + request.g("minimumJobs").n() * request.g("perJobMegabytes").n())).with("waitedSeconds", f(seconds(waiter.g("arrivedAtMs").n() as u64, now as f64))).with("reason", Json::str(reasons.get(request.g("id").s()).copied().unwrap_or("queue-order"))).with("blocker", Json::Str(text)).with("holder", Json::str(holder)) }).collect();
    Ok(Outcome::Sections(vec![("host", host_facts), ("capacity", Json::obj().with("headroomMegabytes", evaluation.g("headroomMegabytes").clone()).with("grants", Json::Arr(grant_rows)).with("waiters", Json::Arr(waiter_rows)))]))
}

fn repair_leaked_images(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    if !ctx.images.available() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None }); }
    let stop = cancelled(ctx);
    let parent = machine_state::path(&ctx.root, [".cache", "test-sandbox"], &env);
    let inventory = ctx.images.inventory(&stop)?;
    let prefix = parent.to_string_lossy().into_owned();
    let leaked: Vec<(String, String)> = inventory.g("images").as_array().iter().filter(|row| row.g("image-path").s().starts_with(&prefix)).filter_map(|row| {
        let path = row.g("image-path").s();
        let owner = Path::new(path).strip_prefix(&parent).ok()?.components().next()?.as_os_str().to_string_lossy().into_owned();
        let pid = owner.split('-').next()?.parse::<u64>().ok()?;
        if session_store::alive(pid) { return None; }
        ports::attached(&inventory, path).map(|row| (path.to_owned(), row.1))
    }).collect();
    if leaked.is_empty() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None }); }
    if dry { return Ok(RepairRun { removed: leaked.len() as u64, bytes: 0, status: None, reason: None }); }
    let mut detached = 0;
    for (path, device) in &leaked { if stop() { return Err("cancelled".into()); } if ctx.images.detach(path, device, false, &stop).is_ok() { detached += 1; } }
    Ok(if detached == 0 { RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None } } else { RepairRun { removed: detached, bytes: 0, status: None, reason: None } })
}

// 🪪️ sessions

fn session_store_directory(ctx: &Ctx) -> (PathBuf, String) { (session_store::registry(&env), session_store::worktree(&ctx.root)) }

fn sessions_probe(ctx: &Ctx, _: &Input) -> Read {
    let (registry, tree) = session_store_directory(ctx);
    let directory = registry.join(&tree);
    if !directory.exists() { return Ok(Outcome::Sections(vec![("sessions", Json::obj().with("live", f(0.0)).with("idle", f(0.0)).with("gone", f(0.0)).with("damaged", f(0.0)))])); }
    let rows = session_store::list(&registry, &tree, ports::now(), session_store::alive);
    let count = |state: &str| rows.iter().filter(|row| row["state"] == state).count() as f64;
    let records = fs::read_dir(&directory).map_or(0, |rows| rows.flatten().filter(|row| row.file_name().to_string_lossy().ends_with(".json")).count());
    Ok(Outcome::Sections(vec![("sessions", Json::obj().with("live", f(count("live"))).with("idle", f(count("idle"))).with("gone", f(count("gone"))).with("damaged", f(records.saturating_sub(rows.len()) as f64)))]))
}

fn repair_sessions(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    let (registry, tree) = session_store_directory(ctx);
    let now = ports::now();
    let gone: Vec<String> = session_store::list(&registry, &tree, now, session_store::alive).iter().filter(|row| row["state"] == "gone").filter_map(|row| row["session"]["id"].as_str().map(str::to_owned)).collect();
    if dry { return Ok(RepairRun { removed: gone.len() as u64, bytes: 0, status: if gone.is_empty() { Some("nothing") } else { None }, reason: None }); }
    let removed = gone.iter().filter(|id| session_store::close(&registry, &tree, id, now, false, true, session_store::alive, |_| (0, 0)).is_ok_and(|outcome| matches!(outcome, session_store::Close::Complete { closed: true, .. }))).count() as u64;
    Ok(if removed == 0 { RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None } } else { RepairRun { removed, bytes: 0, status: None, reason: None } })
}

// 🕸️ graph

fn library_root(ctx: &Ctx) -> PathBuf { ctx.root.join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library") }

fn newest_implementation(ctx: &Ctx) -> Option<f64> {
    let policy = semio_framework_repo_doctor::POLICY.g("graph");
    let skip: Vec<&str> = policy.g("implementationSkip").as_array().iter().map(|row| row.s()).collect();
    let mut stack: Vec<PathBuf> = policy.g("implementationRoots").as_array().iter().map(|row| row.s().split('/').fold(library_root(ctx), |path, part| path.join(part))).collect();
    let (mut newest, mut seen, limit) = (None::<f64>, 0usize, policy.g("walkEntries").n() as usize);
    while let Some(directory) = stack.pop() {
        if seen >= limit { break; }
        let Ok(names) = fs::read_dir(&directory) else { continue };
        for item in names.flatten() {
            seen += 1;
            if seen > limit { break; }
            let (path, name) = (item.path(), item.file_name().to_string_lossy().into_owned());
            let Ok(kind) = item.file_type() else { continue };
            if kind.is_dir() { if !skip.contains(&name.as_str()) { stack.push(path); } continue; }
            if !kind.is_file() || !["ts", "mjs", "js", "json"].iter().any(|ending| name.ends_with(&format!(".{ending}"))) { continue; }
            if let Some(time) = fs::metadata(&path).ok().and_then(|facts| facts.modified().ok()).map(millis) { newest = Some(newest.map_or(time, |old| old.max(time))); }
        }
    }
    newest
}

fn graph_probe(ctx: &Ctx, _: &Input) -> Read {
    let mount = BUDGET.g("partitions").g("graph").g("directory").s().split('/').fold(ctx.root.clone(), |path, part| path.join(part)).join("m");
    if !mount.exists() { return Ok(Outcome::Unavailable("The graph image is not attached or was never created".into())); }
    let (store, now) = (mount.join("generations"), ports::now() as f64);
    let pointer_path = store.join("current.json");
    let Some(stat) = entry(&pointer_path) else { return Ok(Outcome::Sections(vec![("graph", Json::obj().with("pointer", Json::str("absent")).with("generation", Json::Null).with("manifest", Json::str("none")).with("owners", Json::Null).with("publishedAgeSeconds", Json::Null).with("implementationNewerSeconds", Json::Null))])) };
    let published = stat.modified().map(millis).unwrap_or(now);
    let age = ((now - published) / 1000.0).floor().max(0.0);
    let pointer = read_json(&pointer_path, 65536);
    let valid = pointer.as_ref().is_some_and(|row| row.g("version").n() == 1.0 && row.g("generation").on().is_some_and(|generation| generation.fract() == 0.0) && (row.g("manifest").is_null() || row.g("manifest").as_str().is_some_and(|name| name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))));
    if !valid { return Ok(Outcome::Sections(vec![("graph", Json::obj().with("pointer", Json::str("damaged")).with("generation", Json::Null).with("manifest", Json::str("none")).with("owners", Json::Null).with("publishedAgeSeconds", f(age)).with("implementationNewerSeconds", Json::Null))])); }
    let pointer = pointer.expect("valid pointer");
    let (mut manifest, mut owners) = ("none", Json::Null);
    if let Some(name) = pointer.g("manifest").as_str() {
        let path = store.join("m").join(format!("{name}.json"));
        if !path.exists() { manifest = "missing"; } else if let Some(count) = read_json(&path, 268_435_456).filter(|value| matches!(value.g("owners"), Json::Obj(_))).map(|value| value.g("owners").entries().len()) { manifest = "present"; owners = f(count as f64); } else { manifest = "damaged"; }
    }
    let newer = newest_implementation(ctx).map(|newest| ((newest - published) / 1000.0).floor().max(0.0));
    Ok(Outcome::Sections(vec![("graph", Json::obj().with("pointer", Json::str("present")).with("generation", pointer.g("generation").clone()).with("manifest", Json::str(manifest)).with("owners", owners).with("publishedAgeSeconds", f(age)).with("implementationNewerSeconds", opt(newer)))]))
}

// 📦️ dependencies

fn dependencies_probe(ctx: &Ctx, _: &Input) -> Read {
    let mount = partition_directory(&ctx.root, BUDGET.g("partitions").g("dependencies").g("directory").s()).join("m");
    if !mount.exists() { return Ok(Outcome::Unavailable("The dependency image is not attached or was never created".into())); }
    let request = serde_json::json!({"version": 1, "checkout": ctx.root.to_string_lossy(), "mount": mount.to_string_lossy(), "manager": null, "now": ports::now()});
    let stop = cancelled(ctx);
    let found = semio_framework_repo_dependency_facts::observe(&request, &stop)?;
    let facts = Json::from_value(&found);
    let scopes: Vec<Json> = facts.g("scopes").as_array().iter().map(|row| Json::obj().with("scope", row.g("scope").clone()).with("generation", row.g("generation").clone()).with("directory", row.g("directory").clone()).with("inputsNewer", row.g("inputsNewer").clone())).collect();
    Ok(Outcome::Sections(vec![("dependencies", Json::obj().with("pointers", facts.g("pointers").clone()).with("scopes", Json::Arr(scopes)).with("orphans", facts.g("orphans").clone()).with("orphanEstimatedBytes", facts.g("orphanEstimatedBytes").clone()).with("unready", facts.g("unready").clone()).with("unreadyOldestSeconds", facts.g("unreadyOldestSeconds").clone()))]))
}

// ⚡️ caches

struct Dead { path: PathBuf, pid: u64, partition: String }

fn expand(base: &Path, pattern: &[&str]) -> Vec<PathBuf> {
    let mut current = vec![base.to_path_buf()];
    for segment in pattern {
        current = if *segment == "*" { current.iter().flat_map(|path| fs::read_dir(path).into_iter().flatten().flatten().filter(|row| row.file_type().is_ok_and(|kind| kind.is_dir())).map(|row| row.path())).collect() } else { current.iter().map(|path| path.join(segment)).collect() };
    }
    current.into_iter().filter(|path| path.exists()).collect()
}

fn dead_publications(ctx: &Ctx) -> Vec<Dead> {
    let policy = semio_framework_repo_doctor::POLICY.g("caches");
    let mut found = Vec::new();
    for declaration in policy.g("deadPublications").as_array() {
        let partition = declaration.g("partition").s();
        let row = BUDGET.g("partitions").g(partition);
        if row.is_null() { continue; }
        let base = row.g("directory").s().split('/').fold(ctx.root.clone(), |path, part| path.join(part));
        let Ok(boundary) = fs::canonicalize(&base) else { continue };
        let (prefix, quiet) = (declaration.g("prefix").s(), policy.g("deadPublicationQuietSeconds").n() * 1000.0);
        let pattern: Vec<&str> = declaration.g("path").as_array().iter().map(|row| row.s()).collect();
        for folder in expand(&base, &pattern) {
            let Ok(real) = fs::canonicalize(&folder) else { continue };
            if real != boundary && !real.starts_with(&boundary) { continue; }
            for item in fs::read_dir(&folder).into_iter().flatten().flatten() {
                let name = item.file_name().to_string_lossy().into_owned();
                let Some(pid) = name.strip_prefix(prefix).filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).and_then(|digits| digits.parse::<u64>().ok()) else { continue };
                let path = item.path();
                let Some(info) = entry(&path) else { continue };
                if !info.is_dir() || info.file_type().is_symlink() || session_store::alive(pid) || ports::now() as f64 - info.modified().map(millis).unwrap_or(0.0) < quiet { continue; }
                found.push(Dead { path, pid, partition: partition.to_owned() });
            }
        }
    }
    found
}

#[cfg(unix)]
fn allocated(facts: &fs::Metadata) -> u64 { let blocks = std::os::unix::fs::MetadataExt::blocks(facts); if blocks > 0 { blocks * 512 } else { facts.len() } }
#[cfg(not(unix))]
fn allocated(facts: &fs::Metadata) -> u64 { facts.len() }

fn allocated_bytes(path: &Path, limit: usize) -> (u64, bool, usize) {
    let (mut bytes, mut seen, mut stack) = (0u64, 0usize, vec![path.to_path_buf()]);
    while let Some(directory) = stack.pop() {
        for item in fs::read_dir(&directory).into_iter().flatten().flatten() {
            seen += 1;
            if seen > limit { return (bytes, true, seen - 1); }
            let child = item.path();
            let Ok(kind) = item.file_type() else { continue };
            if kind.is_dir() { stack.push(child); } else if let Ok(facts) = fs::symlink_metadata(&child) { bytes += allocated(&facts); }
        }
    }
    (bytes, false, seen)
}

fn cache_names(ctx: &Ctx, area: &str) -> Vec<Json> {
    let Some(home) = std::env::home_dir() else { return Vec::new() };
    let Some(Ok(request)) = semio_framework_repo_cache_status::parse(&["status".to_owned(), "--json".to_owned(), format!("--area={area}")]) else { return Vec::new() };
    let stop = cancelled(ctx);
    match semio_framework_repo_cache_status::run(&ctx.root, &home, &request, "en", &stop) {
        semio_framework_repo_cache_status::Outcome::Output(text) => Json::parse(&text).map(|report| report.g(area).as_array().iter().map(|row| row.g("path").clone()).collect()).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn caches_probe(ctx: &Ctx, _: &Input) -> Read {
    let dead = dead_publications(ctx);
    let (mut bytes, mut partial, mut left) = (0u64, false, semio_framework_repo_doctor::POLICY.g("caches").g("walkEntries").n() as usize);
    for target in &dead {
        if (ctx.cancelled)() { return Err("cancelled".into()); }
        let (size, cut, entries) = allocated_bytes(&target.path, left.max(1));
        bytes += size; partial |= cut; left = left.saturating_sub(entries);
    }
    let mut facts = Json::obj().with("deadPublications", f(dead.len() as f64)).with("deadPublicationBytes", f(bytes as f64)).with("deadPublicationPartial", Json::Bool(partial)).with("retired", Json::Arr(cache_names(ctx, "retired"))).with("undeclared", Json::Arr(cache_names(ctx, "undeclared")));
    if let Some(retention) = remote_retention(ctx) { facts.set("remoteRetention", retention); }
    let stale = sidecar_code(ctx);
    if !stale.is_empty() { facts.set("sidecarCode", Json::Arr(stale)); }
    Ok(Outcome::Sections(vec![("caches", facts)]))
}

static BUILD_POLICY: std::sync::LazyLock<Json> = std::sync::LazyLock::new(|| Json::parse(include_str!("../../🔣️policy.json")).expect("authored build policy"));

/// 📐 Whether a retention record has exactly the closed key sets of the remote-cache `RetentionRecord` schema.
fn retention_shape(record: &Json) -> bool {
    const TOP: [&str; 3] = ["version", "atMs", "retained"];
    const KEPT: [&str; 14] = ["windowSeconds", "puts", "putBytes", "present", "presentShare", "drops", "medianAgeMilliseconds", "minimumAgeSeconds", "bytesPerHour", "targetHours", "needBytes", "boundBytes", "fundedHours", "fundedBelowMinimum"];
    let exact = |value: &Json, keys: &[&str]| matches!(value, Json::Obj(_)) && value.entries().len() == keys.len() && keys.iter().all(|key| value.entries().iter().any(|(name, _)| name == key));
    exact(record, &TOP) && record.g("version").as_f64() == Some(1.0) && exact(record.g("retained"), &KEPT)
}

static LEDGER: std::sync::LazyLock<Json> = std::sync::LazyLock::new(|| Json::parse(include_str!("../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json")).expect("authored cache ledger"));

/// 🏠️ The home of a nested cache area of the ledger: its directory inside the mounted root of its partition; nothing for an unknown area or, where a partition is an attached image, while that image is not attached.
fn fleet_area_home(ctx: &Ctx, id: &str) -> Option<PathBuf> {
    let area = LEDGER.g("areas").as_array().iter().find(|row| row.g("id").s() == id)?;
    if area.g("kind").s() != "nested" { return None; }
    let parent = partition_directory(&ctx.root, BUDGET.g("partitions").g(area.g("partition").s()).g("directory").as_str()?);
    let mount = parent.join("m");
    if ports::platform() == "darwin" && entry(&mount).zip(entry(&parent)).is_none_or(|(inner, outer)| device(&inner) == device(&outer)) { return None; }
    Some(area.g("directory").as_str().map_or(mount.clone(), |relative| relative.split('/').fold(mount, |path, part| path.join(part))))
}

/// 🌐️ The retained share of the puts of the last 24 h that the remote cache server recorded after its last collection; nothing when no server left a fresh, closed record.
fn remote_retention(ctx: &Ctx) -> Option<Json> {
    let server = BUILD_POLICY.g("remoteCache").g("server");
    let machine = read_json(&machine_state::path(&ctx.root, [".cache", "f", "machine.json"], &env), 1 << 20);
    let grouped = machine.as_ref().is_some_and(|row| row.g("storeRoot").as_str().is_some() && row.g("originId").s() == format!("{}-server", row.g("group").s()));
    let directory = if grouped { fleet_area_home(ctx, server.g("fleetArea").s())? } else {
        let directory = Path::new(server.g("directory").s());
        if directory.is_absolute() { directory.to_path_buf() } else { ctx.root.join(directory) }
    };
    let record = read_json(&directory.join(".retention").join("status.json"), 65536)?;
    let retained = record.g("retained");
    if !retention_shape(&record) { return None; }
    let (at, share, window, puts) = (record.g("atMs").on()?, retained.g("presentShare").on()?, retained.g("windowSeconds").on()?, retained.g("puts").on()?);
    if ports::now() as f64 - at > window * 1000.0 { return None; }
    let policy = server.g("retention");
    let mut facts = Json::obj().with("puts", f(puts)).with("retainedPercent", f(semio_framework_repo_doctor::round(share * 1000.0) / 10.0)).with("warnBelowPercent", policy.g("warnBelowPercent").clone()).with("warnMinimumPuts", policy.g("warnMinimumPuts").clone());
    if let (Some(true), Some(hours)) = (retained.g("fundedBelowMinimum").as_bool(), retained.g("fundedHours").on()) { facts.set("fundedBelowMinimum", Json::Bool(true)); facts.set("fundedHours", f(hours)); facts.set("minimumHours", f(semio_framework_repo_doctor::round(retained.g("minimumAgeSeconds").n() / 3600.0))); }
    Some(facts)
}

static SIDECAR: std::sync::LazyLock<Json> = std::sync::LazyLock::new(|| Json::parse(include_str!("../../🌐️remote-execution/🛰️sidecar/🧬️schema/🔣️.json")).expect("authored sidecar schema"));

/// 🕰️ The sidecar roles that run older code than the tree has for longer than the reload bound of the restart schema.
fn sidecar_code(ctx: &Ctx) -> Vec<Json> {
    let bound = SIDECAR.g("definitions").g("Restart").g("const").g("reloadWithinMilliseconds").n();
    let now = ports::now() as f64;
    let directory = machine_state::path(&ctx.root, [".cache", "f", "sidecars"], &env);
    let mut names: Vec<String> = fs::read_dir(&directory).into_iter().flatten().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names.iter().filter_map(|name| {
        let role = name.strip_prefix("code-")?.strip_suffix(".json")?;
        if role.is_empty() || !role.bytes().all(|b| b.is_ascii_lowercase()) { return None; }
        let row = read_json(&directory.join(name), 1 << 20)?;
        if row.g("version").n() != 1.0 || row.g("role").s() != role || row.g("pid").as_f64().is_none() || row.g("running").as_str().is_none() || row.g("disk").as_str().is_none() { return None; }
        let since = row.g("staleSinceMs").on()?;
        if row.g("current").as_bool() == Some(true) || now - row.g("atMs").n() >= 120_000.0 || now - since <= bound { return None; }
        Some(Json::obj().with("role", Json::str(role)).with("staleMinutes", f(((now - since) / 60000.0).floor())))
    }).collect()
}

fn repair_caches(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    let (mut removed, mut bytes, mut left) = (0u64, 0u64, semio_framework_repo_doctor::POLICY.g("caches").g("walkEntries").n() as usize);
    for target in dead_publications(ctx) {
        if (ctx.cancelled)() { return Err("cancelled".into()); }
        let row = BUDGET.g("partitions").g(&target.partition);
        let Ok(boundary) = fs::canonicalize(row.g("directory").s().split('/').fold(ctx.root.clone(), |path, part| path.join(part))) else { continue };
        let Ok(real) = fs::canonicalize(&target.path) else { continue };
        if !real.starts_with(&boundary) || real == boundary || session_store::alive(target.pid) || entry(&target.path).is_none_or(|facts| facts.file_type().is_symlink()) { continue; }
        let (size, _, entries) = allocated_bytes(&target.path, left.max(1));
        bytes += size; left = left.saturating_sub(entries); removed += 1;
        if !dry { fs::remove_dir_all(&target.path).map_err(|error| error.to_string())?; }
    }
    Ok(if removed == 0 { RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None } } else { RepairRun { removed, bytes, status: None, reason: None } })
}

// 🏃️ processes

fn processes_probe(ctx: &Ctx, input: &Input) -> Read {
    let table: Vec<Json> = ports::processes(&cancelled(ctx))?.into_iter().map(|row| { let command = redact_command(row.g("command").s()); row.with("command", Json::Str(command)) }).collect();
    let mut children: HashMap<u64, Vec<usize>> = HashMap::new();
    for (at, row) in table.iter().enumerate() { children.entry(pid_of(row.g("parent"))).or_default().push(at); }
    let known: HashSet<u64> = input.known.iter().copied().collect();
    let mut keep: HashSet<usize> = HashSet::new();
    let own = std::process::id() as u64;
    for (at, row) in table.iter().enumerate() {
        let pid = pid_of(row.g("pid"));
        if pid == own || !(known.contains(&pid) || semio_framework_repo_doctor::command_relevant(row.g("command").s())) { continue; }
        let mut stack = vec![at];
        while let Some(current) = stack.pop() { if keep.insert(current) { stack.extend(children.get(&pid_of(table[current].g("pid"))).cloned().unwrap_or_default()); } }
    }
    let mut rows: Vec<&Json> = keep.into_iter().map(|at| &table[at]).collect();
    rows.sort_by(|a, b| a.g("pid").n().partial_cmp(&b.g("pid").n()).unwrap());
    Ok(Outcome::Sections(vec![("processes", Json::Arr(rows.into_iter().cloned().collect()))]))
}

// 💿️ disk arbitration and 🔔️ event daemons (one process table, one host probe)

fn disk_arbitration_probe(ctx: &Ctx, _: &Input) -> Read {
    if ports::platform() != "darwin" { return Ok(Outcome::Sections(Vec::new())); }
    let stop = cancelled(ctx);
    let table = ports::processes(&stop)?;
    let platform = ports::platform();
    let mut sections = Vec::new();
    if let Some(facts) = disk_arbitration::observe(platform, &ports::System, &table, &stop) { sections.push(("diskArbitration", facts)); }
    if let Some(facts) = event_daemons::observe(platform, &table) { sections.push(("eventDaemons", facts)); }
    Ok(Outcome::Sections(sections))
}

// 🔬️ typecheck

fn typecheck_probe(ctx: &Ctx, input: &Input) -> Read {
    use crate::repo_cli::typecheck::library;
    let root = std::fs::canonicalize(&ctx.root).unwrap_or_else(|_| ctx.root.clone());
    let Some(directory) = library::cache_directory(&root, &env) else { return Ok(Outcome::Unavailable("The type check cache directory is not resolvable on this machine".into())) };
    let stored = || library::read_report(&directory).and_then(|value| Json::parse(&value.to_string()));
    let age = |report: &Option<Json>| report.as_ref().map_or(f64::INFINITY, |row| ((ports::now() as f64 - row.g("atMs").n()) / 1000.0).floor().max(0.0));
    let mut report = stored();
    if input.requested.as_ref().is_some_and(|areas| areas.iter().any(|area| area == "typecheck")) && age(&report) >= semio_framework_repo_doctor::POLICY.g("typecheck").g("freshSeconds").n() {
        let timeout = Duration::from_millis(input.deadline_ms.saturating_sub(ports::now()).max(1000));
        let (stop, progress) = (cancelled(ctx), |line: &str| (ctx.progress)(line));
        library::run(&root, timeout, &stop, &progress)?;
        report = stored();
    }
    let Some(report) = report else { return Ok(Outcome::Unavailable("No whole-library type check was measured on this machine yet; run repo doctor --only=typecheck".into())) };
    let age = age(&Some(report.clone()));
    Ok(Outcome::Sections(vec![("typecheck", Json::obj().with("errors", report.g("errors").clone()).with("product", report.g("product").clone()).with("tests", report.g("tests").clone()).with("ageSeconds", f(age)).with("areas", report.g("areas").clone()))]))
}

// 🌊️ replica

fn replica_probe(ctx: &Ctx, input: &Input) -> Read {
    let root = env("SEMIO_FLEET_STORE_ROOT").filter(|value| !value.is_empty()).or_else(|| read_json(&machine_state::path(&ctx.root, [".cache", "f", "machine.json"], &env), 1 << 20).and_then(|value| value.g("storeRoot").as_str().filter(|value| !value.is_empty()).map(str::to_owned)));
    let Some(root) = root else { return Ok(Outcome::Unavailable("This checkout shares no group store".into())) };
    let access = crate::repo_cli::store_gate::probe(Path::new(&root));
    if access != "ok" { let skip = crate::repo_cli::store_gate::skip(access); return Ok(Outcome::Unavailable(format!("{} / {}", skip["en"].as_str().unwrap_or(""), skip["de"].as_str().unwrap_or("")))); }
    match replica::read(ctx, input, Path::new(&root)) {
        Err(error) if error.contains("No such file") && !(ctx.cancelled)() => replica::read(ctx, input, Path::new(&root)),
        other => other,
    }
}

#[path = "🌊️replica/🦀️.rs"]
mod replica;
#[path = "💿️disk-arbitration/🦀️.rs"]
pub mod disk_arbitration;

#[path = "🔔️event-daemons/🦀️.rs"]
pub mod event_daemons;
#[path = "💾️storage/📈️grow/🦀️.rs"]
pub mod grow;
#[cfg(test)]
#[path = "💾️storage/🧪️tests/🦀️.rs"]
mod storage_tests;

#[cfg(test)]
#[path = "../🧪️tests/🔎️probes/🦀️.rs"]
mod tests;
