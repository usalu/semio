//! 🛤️ Joins one native `repo cargo` launch to its lane, job tokens, memory broker and phase ledger.
//! The child gets the session once the capacity grant is known; the session ends with the launch.
//! @see ../../../../../🏃️process/🦀️cargo/🛤️native/🧬️schema/🔣️.json

use semio_framework_capacity_run_request::cargo::{install_session, take_session, Session};
use semio_framework_repo_cargo_base::{message, process_alive};
use semio_framework_repo_cargo_broker as broker;
use semio_framework_repo_cargo_capture as capture;
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_jobserver::Jobserver;
use semio_framework_repo_cargo_ledger::Ledger;
use semio_framework_repo_cargo_receipts as receipts;
use std::collections::BTreeMap;
use semio_framework_repo_cargo_request as request;
use std::io::{BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const STORE: &str = ".cache/b/r/m";

/// 🏠 The Cargo home of the repository's Rust backing, `<store>/cargo/home`: the carried registry every Cargo of the repository resolves offline against, as the TypeScript compiler layout names it (`homeDirectory`).
/// @see ../../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json
pub(super) fn cargo_home(root: &Path) -> PathBuf { store_of(root).join("cargo").join("home") }

/// 🏠 Binds every Cargo, nextest and metadata child of this launch to {@link cargo_home}, whatever the caller's environment carries.
pub(super) fn bind_cargo_home(root: &Path) { std::env::set_var("CARGO_HOME", cargo_home(root)); }

#[cfg(test)]
#[test]
fn cargo_home_lies_in_the_rust_backing() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/cargo-home.json")).unwrap();
    for row in cases.as_array().unwrap() {
        assert_eq!(cargo_home(Path::new(row["root"].as_str().unwrap())), Path::new(row["expected"].as_str().unwrap()), "{}", row["name"]);
    }
}

#[path = "🪝️hooks/🦀️.rs"]
pub(super) mod hooks;
#[path = "🔌️store/🦀️.rs"]
pub(super) mod store;
#[path = "🔗️unit-cache/🦀️.rs"]
mod unit_cache;
const SOCKET_BYTES: usize = 100;

fn nonce() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    format!("{:012x}", (nanos ^ (u128::from(std::process::id()) << 24)) & 0xffff_ffff_ffff)
}

fn physical_for_allowance(allowance: u64) -> u64 {
    let limit = (broker::reserve_bytes(u64::MAX / 4)).max(1);
    let share = allowance as f64 / 0.75;
    if share * 0.25 <= limit as f64 { share.ceil() as u64 } else { allowance + limit }
}

/// 🗂️ The environment of a launch as its child will see it, with the capacity directory the gate resolves (`SEMIO_HOST_CAPACITY_DIRECTORY`, else the `host-capacity` folder of the user cache) where the launch does not name one: a launch admitted without an override still has a gate directory, so its broker can grow a grant and read the warden.
/// @see ../../../../🌡️host-capacity/⌨️command/🦀️.rs
fn launch_environment(raw: &dyn Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    let declared = crate::repo_cli::host_capacity::SCHEMA["definitions"]["Protocol"]["const"]["directoryEnvironment"].as_str();
    raw(name).or_else(|| if declared == Some(name) { crate::repo_cli::host_capacity::directory(raw).map(|path| path.to_string_lossy().into_owned()) } else { None })
}

fn child_environment(child: &Command, name: &str) -> Option<String> {
    child.get_envs().find(|(key, _)| *key == name).map_or_else(|| std::env::var(name).ok(), |(_, value)| value.map(|text| text.to_string_lossy().into_owned()))
}

/// 🌱️ The growth wiring of a launch: the native port over the registered `repo` executable and the environment the child will run in, so a unit above the grant grows it through the capacity gate. The policy is the one of the bound checkout, else the one this binary was built with: a launch from an unpaired root, a snapshot or a checkout whose policy this binary does not admit yet still has a port (the ledger-less one grows on this machine's free memory), never none. Only a missing executable is an internal fault (`no-executable`).
fn growth_of(child: &Command) -> Result<broker::growth::Growth, &'static str> { growth_for(child, crate::repo_cli::capacity_observation::checkout::bound()) }

fn growth_for(child: &Command, bound: Option<std::sync::Arc<serde_json::Value>>) -> Result<broker::growth::Growth, &'static str> {
    let raw = |name: &str| child_environment(child, name);
    let environment = |name: &str| launch_environment(&raw, name);
    let policy = bound.unwrap_or_else(crate::repo_cli::capacity_observation::checkout::embedded);
    let executable = std::env::current_exe().map_err(|_| "no-executable")?;
    let facts: broker::growth::native::Facts = std::sync::Arc::new(|| (broker::host_total_bytes(), broker::host_available_bytes()));
    Ok(match broker::growth::native::Native::from_environment(&*policy, executable, &environment, facts.clone()) {
        Some(port) => broker::growth::Growth::new(std::sync::Arc::new(port)),
        None => broker::growth::Growth::new(std::sync::Arc::new(broker::growth::native::Unbooked::new(&policy, facts))),
    })
}

#[cfg(test)]
#[test]
fn a_launch_from_any_root_has_a_growth_port_even_when_no_checkout_policy_is_bound() {
    let child = Command::new("cargo");
    assert!(growth_for(&child, None).is_ok(), "an unbound checkout falls back to the policy this binary was built with");
    assert!(growth_for(&child, Some(crate::repo_cli::capacity_observation::checkout::embedded())).is_ok());
}

#[cfg(test)]
#[test]
fn a_launch_without_a_capacity_directory_override_gets_the_gate_default_and_an_override_wins() {
    let name = crate::repo_cli::host_capacity::SCHEMA["definitions"]["Protocol"]["const"]["directoryEnvironment"].as_str().unwrap();
    let bare = |_: &str| None::<String>;
    let defaulted = launch_environment(&bare, name).expect("the gate default directory");
    assert!(defaulted.ends_with("host-capacity"), "{defaulted}");
    let named = |key: &str| (key == name).then(|| "/tmp/semio-named-capacity".to_owned());
    assert_eq!(launch_environment(&named, name).as_deref(), Some("/tmp/semio-named-capacity"));
    assert_eq!(launch_environment(&bare, "SEMIO_UNRELATED"), None);
}

/// 📸 What the request asked of a launch beyond Cargo itself: the capture file and whether to hold the lane for the caller.
pub(super) struct Options<'a> { pub capture: Option<&'a str>, pub hold: bool }

/// 📸 The capture one launch writes: the observer reading the child's JSON stream and the files it publishes.
struct Capture {
    path: PathBuf,
    command: Vec<String>,
    injected: bool,
    observer: Arc<Mutex<capture::Observer>>,
    readers: Vec<std::thread::JoinHandle<()>>,
    template: Option<Template>,
    reply: Option<(receipts::Request, String)>,
}

/// 🧬 The prepared Cargo child as the session saw it: the program, the working directory and every variable the launch set or removed, so planning probes run in the same toolchain and store.
struct Template { program: std::ffi::OsString, directory: Option<PathBuf>, variables: Vec<(std::ffi::OsString, Option<std::ffi::OsString>)> }

impl Template {
    fn of(child: &Command) -> Self { Self { program: child.get_program().to_owned(), directory: child.get_current_dir().map(Path::to_path_buf), variables: child.get_envs().map(|(name, value)| (name.to_owned(), value.map(std::ffi::OsStr::to_owned))).collect() } }

    fn command(&self, tool: &str, tail: &[String]) -> Command {
        let sibling = Path::new(&self.program).parent().map(|parent| parent.join(if cfg!(windows) { format!("{tool}.exe") } else { tool.to_owned() })).filter(|path| path.is_file());
        let mut command = Command::new(if tool == "cargo" { self.program.clone() } else { sibling.map_or_else(|| tool.into(), Into::into) });
        command.args(tail);
        if let Some(directory) = &self.directory { command.current_dir(directory); }
        for (name, value) in &self.variables { match value { Some(value) => { command.env(name, value); } None => { command.env_remove(name); } } }
        if std::env::var_os("RUSTC_BOOTSTRAP").is_none() { command.env("RUSTC_BOOTSTRAP", "1"); }
        command
    }
}

fn relay(reader: std::io::PipeReader, observer: Arc<Mutex<capture::Observer>>, injected: bool) {
    let mut reader = std::io::BufReader::new(reader);
    let (mut line, mut stdout) = (Vec::new(), std::io::stdout());
    while reader.read_until(b'\n', &mut line).map(|read| read > 0).unwrap_or(false) {
        let text = String::from_utf8_lossy(&line).trim_end_matches(['\n', '\r']).to_owned();
        let rendered = observer.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).line(&text, true);
        if let Some(rendered) = rendered.filter(|_| injected) { eprint!("{rendered}"); }
        if !injected || !(text.starts_with('{') && text.contains("\"reason\"")) { let _ = writeln!(stdout, "{text}"); let _ = stdout.flush(); }
        line.clear();
    }
}

/// 🔌 What planning needs from the machine, answered by the registered Cargo and rustc tools.
struct Machine<'a> { template: &'a Template, cancelled: &'a (dyn Fn() -> bool + Sync) }

impl Machine<'_> {
    fn probe(&self, tool: &str, tail: &[String]) -> Result<(String, std::ffi::OsString), String> {
        let command = self.template.command(tool, tail);
        let program = command.get_program().to_owned();
        let result = crate::repo_cli::owned_child::capture_output_scoped(command, std::time::Duration::from_secs(600), 256 << 20, Some(self.cancelled), || {}).map_err(|error| error.to_string())?;
        if result.overflow || result.timed_out { return Err(format!("{tool} output exceeded its bounds")); }
        if result.exit != Some(0) { return Err(String::from_utf8_lossy(&result.stderr).into_owned()); }
        Ok((String::from_utf8_lossy(&result.stdout).into_owned(), program))
    }
}

impl capture::graph::Port for Machine<'_> {
    fn capture(&self, args: &[String]) -> Result<String, String> { self.probe("cargo", args).map(|(text, _)| text) }

    fn cfg(&self, target: Option<&str>) -> Result<Vec<String>, String> {
        let mut tail = vec!["--print".to_owned(), "cfg".to_owned()];
        if let Some(target) = target { tail.extend(["--target".to_owned(), target.to_owned()]); }
        Ok(self.probe("rustc", &tail)?.0.lines().map(str::to_owned).collect())
    }

    fn compiler(&self) -> Result<capture::graph::Compiler, String> {
        let (text, program) = self.probe("rustc", &["-vV".to_owned()])?;
        let host_triple = text.lines().find_map(|line| line.strip_prefix("host: ")).unwrap_or("").trim().to_owned();
        let digest = std::fs::read(&program).map_or_else(|_| receipts::sha256(&text), |bytes| semio_framework_hash::sha256_hex(&bytes));
        let cargo_program = self.probe("cargo", &["--version".to_owned()])?.1;
        Ok(capture::graph::Compiler { program: program.to_string_lossy().into_owned(), digest, host_triple, cargo_program: cargo_program.to_string_lossy().into_owned() })
    }

    fn source_inputs(&self, manifest: &str) -> Result<Vec<serde_json::Value>, String> {
        capture::graph::foreign_source_inventory(Path::new(manifest).parent().ok_or("Foreign Cargo manifest directory required")?)
    }
}

/// 🧠️ Plans the request, or serves the remembered plan while every input Cargo derived it from still answers the same.
fn remembered_plan(request: &capture::graph::Request<'_>, machine: &Machine<'_>, directory: &Path, cwd: &Path) -> Result<capture::graph::Plan, String> {
    use capture::graph::Port;
    let started = std::time::SystemTime::now();
    let compiler = machine.compiler()?;
    let program = machine.template.program.to_string_lossy();
    let (cwd, digest) = (cwd.to_string_lossy(), capture::memo::configuration_digest(cwd));
    let key = capture::memo::key(&capture::memo::Material { program: &program, prefix: &[], args: request.args, cwd: &cwd, workspace_root: request.workspace_root, configuration_digest: &digest, compiler: &compiler.digest, cargo: &compiler.cargo_program, environment: request.environment });
    if let Some((graph, metadata)) = capture::memo::recall(directory, &key) { return Ok(capture::graph::Plan { graph, metadata }); }
    let plan = capture::graph::plan(request, machine)?;
    capture::memo::remember(directory, &key, &plan.graph, &plan.metadata, started);
    Ok(plan)
}

/// 🧾️ The [profile] text of the checked-in Cargo configuration that decides every unit's profile hash, in file order (a comment or an edit outside the sections changes nothing).
fn profile_text(root: &Path) -> Option<(String, PathBuf)> {
    let path = root.join(".cargo").join("config.toml");
    let text = std::fs::read_to_string(&path).ok()?;
    let mut inside = false;
    let kept: Vec<&str> = text.lines().map(str::trim_end).filter(|line| {
        let head = line.trim_start();
        if head.starts_with('[') { inside = head.starts_with("[profile"); }
        inside && !head.starts_with('#') && !head.is_empty()
    }).collect();
    Some((kept.join("\n"), path))
}

/// 🛡️ Reports a change of the profile configuration while warm lanes exist: it invalidates every unit of every lane (the profile hash is part of each unit), so the first launch that sees it says what changed, when and which journal origin last put the file (the quarantine audit of the replica names stale republishes).
/// The digest of the last launch is kept in `<store>/profile-guard.json`.
fn profile_guard(root: &Path, store: &Path) {
    use std::hash::{Hash, Hasher};
    let Some((text, path)) = profile_text(root) else { return };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    let digest = format!("{:012x}", hasher.finish() & 0xffff_ffff_ffff);
    let record = store.join("profile-guard.json");
    let before = std::fs::read_to_string(&record).ok().and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok()).and_then(|value| value["digest"].as_str().map(str::to_owned));
    if before.as_deref() == Some(digest.as_str()) { return; }
    let temporary = store.join(format!("profile-guard.{}.tmp", std::process::id()));
    if std::fs::write(&temporary, serde_json::json!({"version": 1, "digest": digest}).to_string()).is_ok() && std::fs::rename(&temporary, &record).is_err() { let _ = std::fs::remove_file(&temporary); }
    let Some(before) = before else { return };
    let lanes = std::fs::read_dir(store.join("u").join("l")).map_or(0, |entries| entries.flatten().filter(|entry| entry.path().join("lane.json").is_file()).count());
    let seconds = std::fs::metadata(&path).and_then(|meta| meta.modified()).ok().and_then(|at| at.elapsed().ok()).map_or(0, |age| age.as_secs());
    let relative = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().into_owned();
    let origin = std::fs::read_to_string(root.join(".cache").join("f").join("quarantine.jsonl")).ok().and_then(|audit| audit.lines().rev().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok()).find(|row| row["path"].as_str() == Some(relative.as_str())).and_then(|row| row["origin"].as_str().map(str::to_owned))).unwrap_or_else(|| "none recorded".to_owned());
    eprintln!("{}", message("profileChanged", &[("before", before), ("after", digest), ("file", relative), ("seconds", seconds.to_string()), ("origin", origin), ("lanes", lanes.to_string())]));
}

#[cfg(test)]
#[test]
fn an_explicit_job_limit_is_what_the_run_asks_for_else_the_cores() {
    let words = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(preferred_jobs(&words("check -p x -j 3")), 3);
    assert_eq!(preferred_jobs(&words("check --jobs=5 -p x")), 5);
    assert_eq!(preferred_jobs(&words("check -j2 -p x")), 2);
    assert_eq!(preferred_jobs(&words("test -p x -- --jobs 9")), std::thread::available_parallelism().unwrap().get() as u64);
}

#[cfg(test)]
#[test]
fn only_the_profile_sections_decide_the_profile_digest() {
    let root = std::env::temp_dir().join(format!("semio-profile-guard-{}", std::process::id()));
    std::fs::create_dir_all(root.join(".cargo")).unwrap();
    let write = |text: &str| std::fs::write(root.join(".cargo").join("config.toml"), text).unwrap();
    write("[build]\nrustc = \"a\"\n# note\n[profile.dev]\ndebug = \"line-tables-only\"\n\n[unstable]\nx = true\n");
    let first = profile_text(&root).unwrap().0;
    write("[build]\nrustc = \"b\"\n[profile.dev]\n# other note\ndebug = \"line-tables-only\"\n[unstable]\ny = true\n");
    assert_eq!(profile_text(&root).unwrap().0, first, "edits outside [profile] and comments change nothing");
    write("[profile.dev]\ndebug = false\n");
    assert_ne!(profile_text(&root).unwrap().0, first);
    let _ = std::fs::remove_dir_all(&root);
}

/// 🪙️ The jobs a Cargo command asks for: an explicit `-j`/`--jobs` limit, else the cores of the host.
fn preferred_jobs(cargo: &[String]) -> u64 {
    let end = cargo.iter().position(|word| word == "--").unwrap_or(cargo.len());
    let words = &cargo[..end];
    let explicit = words.iter().enumerate().find_map(|(at, word)| match word.as_str() {
        "-j" | "--jobs" => words.get(at + 1).and_then(|value| value.parse::<u64>().ok()),
        other => other.strip_prefix("--jobs=").or_else(|| other.strip_prefix("-j")).and_then(|value| value.parse::<u64>().ok()),
    });
    explicit.filter(|jobs| *jobs > 0).unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |cores| cores.get() as u64))
}

/// 🌱️ Lets a run that was admitted with fewer jobs than it asked for use the cores the host leaves free: every few seconds the pool is resized to the answer of `job_tokens` (the observed busy cores against `perCoreCeiling` x cores), never under the booked jobs and never over the asked ones; the session ends the thread with the launch.
/// @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🪙️job-tokens/🦀️.rs
fn grow_tokens(pool: Arc<Jobserver>, booked: u64, preferred: u64) -> Option<(Arc<std::sync::atomic::AtomicBool>, std::thread::JoinHandle<()>)> {
    use std::sync::atomic::{AtomicBool, Ordering};
    let policy = crate::repo_cli::capacity_observation::checkout::bound().unwrap_or_else(crate::repo_cli::capacity_observation::checkout::embedded);
    let per_core = policy["load"]["perCoreCeiling"].as_f64()?;
    let cores = semio_framework_capacity_sampling::profile::cpu_count()? as f64;
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let thread = std::thread::spawn(move || {
        let ceiling = per_core * cores;
        while !flag.load(Ordering::Relaxed) {
            for _ in 0..50 { if flag.load(Ordering::Relaxed) { return; } std::thread::sleep(std::time::Duration::from_millis(100)); }
            let Some(busy) = semio_framework_capacity_sampling::profile::busy_cores() else { continue };
            let current = pool.tokens() as u64;
            let target = semio_framework_capacity_decision::job_tokens(booked, preferred, current, busy, ceiling, 1.);
            if target == current || pool.resize(target as usize).is_err() { continue; }
            let name = if target > current { "tokensGrown" } else { "tokensShrunk" };
            eprintln!("{}", message(name, &[("from", current.to_string()), ("to", target.to_string()), ("preferred", preferred.to_string()), ("busy", format!("{busy:.1}")), ("ceiling", format!("{ceiling:.0}"))]));
        }
    });
    Some((stop, thread))
}

/// 🛤️ What a launch holds while Cargo runs.
pub(super) struct Launch {
    ledger: Ledger,
    store: PathBuf,
    directory: Option<PathBuf>,
    jobserver: Option<Arc<Jobserver>>,
    preferred: u64,
    grower: Option<(Arc<std::sync::atomic::AtomicBool>, std::thread::JoinHandle<()>)>,
    broker: Option<broker::Broker>,
    profile: String,
    compile: bool,
    temporary: PathBuf,
    root: PathBuf,
    capture: Option<Capture>,
}

/// 🛤️ The lane a launch compiles in: its target, build and temporary directories.
pub(super) struct Placed { pub target: PathBuf, pub build: PathBuf, pub temporaries: PathBuf }

/// 🔐️ A lane held for one run: the claim, where the pool lives and whether the lane dies with the run.
pub(super) struct LaneHold { lane: lanes::PooledLane, root: PathBuf, fresh: bool }

impl LaneHold {
    pub(super) fn id(&self) -> &str { &self.lane.paths.id }

    pub(super) fn placed(&self) -> Placed {
        let temporaries = self.lane.paths.base.join("z");
        let _ = std::fs::create_dir_all(&temporaries);
        Placed { target: self.lane.paths.target.clone(), build: self.lane.paths.build.clone(), temporaries }
    }

    pub(super) fn root(&self) -> &Path { &self.root }

    pub(super) fn is_fresh(&self) -> bool { self.fresh }

    /// 🔓️ Records the size of the lane, gives it back and removes it when it was built for one run only; `retire` removes it as well.
    pub(super) fn release(self, retire: bool) {
        let (root, id, fresh) = (self.root, self.lane.paths.id.clone(), self.fresh);
        lanes::record_lane_size(&root, &id);
        self.lane.release();
        if fresh || retire { lanes::remove_lane(&root, &id); }
    }
}

/// 💽️ The free bytes of the host disk and the floor of the disk recovery, from the publication of the disk warden of the capacity directory; `None` while there is none or it is stale, then the pool judges by the volume of its own image.
/// @see ../../../../🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json
fn host_disk() -> Option<lanes::HostDisk> {
    let directory = crate::repo_cli::host_capacity::directory(&|name| std::env::var(name).ok())?;
    lanes::host_disk_in(&crate::repo_cli::host_capacity::warden_directory(&directory), lanes::now_ms())
}

/// 🧵 Takes a pooled lane for the command, waiting while every lane is held; `None` when cancelled or when the pool cannot open.
pub(super) fn place(store: &Path, root: &Path, cargo: &[String], fresh: bool, configuration: &str, cancelled: &dyn Fn() -> bool) -> Option<LaneHold> {
    let cache = store.join("u");
    let crates = semio_framework_repo_cargo_base::focus(cargo);
    let share = lanes::incremental_environment(cargo.first().map(String::as_str)).1 == "0";
    let request = lanes::Acquire { share, workspace: Some(root), crates: &crates, quota_bytes: lanes::pool_quota_bytes(lanes::capacity_of(&cache), None), capacity_bytes: lanes::capacity_of(&cache), ledger: Some(store.join("timing").join("cargo-phases.jsonl")), owner: lanes::owner_from_environment(), flavour: lanes::flavour_of_mode(configuration), fresh, host: host_disk() };
    let mut report = |fact: lanes::Report<'_>| match fact {
        lanes::Report::Chose { lane, choice, live, maximum } => eprintln!("{}", message("lane", &[("lane", lane.to_owned()), ("choice", choice.to_owned()), ("live", live.to_string()), ("maximum", maximum.to_string())])),
        lanes::Report::Waiting { holders } => eprintln!("{}", message("laneWaiting", &[("holders", holders.to_owned())])),
        lanes::Report::Pool { text } => eprintln!("{text}"),
    };
    let platform = if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" };
    let mut prepare = |id: &str| {
        let outcome = semio_framework_repo_cargo_image_shards::lane_growth::ensure_lane_image(&cache, id, platform, 15_000, &mut semio_framework_repo_cargo_image_shards::lane_growth::Host { cancelled });
        if let Some(text) = semio_framework_repo_cargo_image_shards::lane_growth::report_text(id, &outcome) { eprintln!("{text}"); }
    };
    let (mut waited, mut reported): (Option<Instant>, Option<Instant>) = (None, None);
    loop {
        match lanes::acquire_pooled_lane_prepared(&cache, &request, &mut prepare, cancelled, &mut report) {
            Ok(Some(lane)) => return Some(LaneHold { lane, root: cache, fresh }),
            Ok(None) => return None,
            Err(error) if error.kind() == std::io::ErrorKind::StorageFull => {
                if waited.is_none() { eprintln!("{}", message("laneRefused", &[("reason", error.to_string())])); }
                let began = *waited.get_or_insert(Instant::now());
                if cancelled() { return None; }
                if reported.is_none_or(|at| at.elapsed() >= std::time::Duration::from_secs(30)) && began.elapsed().as_secs() > 0 { eprintln!("{}", message("laneRefusedWaiting", &[("seconds", began.elapsed().as_secs().to_string())])); reported = Some(Instant::now()); }
                std::thread::sleep(std::time::Duration::from_millis(lanes::protocol("waitMaximumMilliseconds").as_u64().expect("maximum wait")));
            }
            Err(error) => { eprintln!("{}", message("laneUnavailable", &[("root", cache.display().to_string()), ("reason", error.to_string())])); return None; }
        }
    }
}

impl Launch {
    /// 🆕 Starts the ledger of a launch and sweeps the session directories of ended builds.
    pub(super) fn begin(root: &Path, cargo: &[String], compile: bool) -> Result<Self, String> { Self::begin_at(root, cargo, compile, &store::System, cfg!(target_os = "macos")) }

    /// 🔒️ {@link Launch::begin} against explicit host effects: the store gate runs first, so no ledger, profile record or lane is written below the bare mount point of a detached or missing image, whichever command (`cargo`, `test-rust`) starts the launch.
    /// @see ./🔌️store/🦀️.rs
    pub(super) fn begin_at(root: &Path, cargo: &[String], compile: bool, host: &dyn store::Host, images: bool) -> Result<Self, String> {
        store::require_at(&root.join(STORE).parent().map(Path::to_path_buf).unwrap_or_default(), host, images)?;
        let store = store_of(root);
        let mut ledger = Ledger::begin(cargo);
        ledger.mark("store", "begin");
        ledger.open(&store);
        ledger.mark("store", "ready");
        if compile { profile_guard(root, &store); }
        let temporary = std::env::temp_dir();
        let swept = [temporary.clone(), PathBuf::from("/tmp")].iter().filter(|place| place.is_dir()).map(|place| broker::sweep_sessions(place, &process_alive)).sum::<usize>();
        if swept > 0 { eprintln!("{}", message("swept", &[("count", swept.to_string())])); }
        Ok(Self { ledger, store, directory: None, jobserver: None, preferred: preferred_jobs(cargo), grower: None, broker: None, profile: semio_framework_repo_cargo_base::profile_of(cargo), compile, temporary, root: root.to_path_buf(), capture: None })
    }

    /// 📸 Applies a requested capture or receipt to the Cargo words: its JSON stream must attest the units, so the message format is added once; a refusal comes back as the message to print.
    pub(super) fn arguments(&mut self, words: &mut Vec<String>, options: &Options<'_>) -> Result<(), String> {
        let variables: BTreeMap<String, String> = std::env::vars().collect();
        let reply = receipts::launch(&variables).map_err(|reason| request::message("receiptRefused", &[("reason", reason)]))?;
        std::env::remove_var(receipts::request_variable());
        if options.hold && !self.compile { return Err(request::message("holdNeedsCompile", &[])); }
        if reply.is_some() && !self.compile { return Err(request::message("receiptNeedsCompile", &[])); }
        if options.hold && std::io::stdin().is_terminal() { return Err(request::message("holdNeedsInput", &[])); }
        let path = match (options.capture, &reply) {
            (Some(path), _) => PathBuf::from(path),
            (None, Some(_)) => self.directory().map_err(|error| error.to_string())?.join("capture.json"),
            (None, None) => return Ok(()),
        };
        if !self.compile { return Err(capture::message("captureUnsupported", &[])); }
        let attesting = capture::attesting_command(words, "json-render-diagnostics")?;
        let injected = attesting.len() != words.len();
        self.capture = Some(Capture { path, command: words.clone(), injected, observer: Arc::new(Mutex::new(capture::Observer::new())), readers: Vec::new(), template: None, reply });
        *words = attesting;
        Ok(())
    }

    /// 🔌 Registers the launch so the child joins it when its grant is known.
    pub(super) fn install(mut self) { self.ledger.mark("capacity", "begin"); install_session(Box::new(self)); }

    fn directory(&mut self) -> std::io::Result<PathBuf> {
        if let Some(directory) = &self.directory { return Ok(directory.clone()); }
        let mut base = self.temporary.clone();
        let name = format!("semio-cargo-{}-{}", std::process::id(), nonce());
        if base.join(&name).join("broker.sock").as_os_str().len() >= SOCKET_BYTES { base = PathBuf::from("/tmp"); }
        let directory = base.join(name);
        std::fs::create_dir_all(&directory)?;
        self.directory = Some(directory.clone());
        Ok(directory)
    }

    fn write_capture(&mut self, status: i32) -> Option<PathBuf> {
        let mut capture = self.capture.take()?;
        for reader in capture.readers.drain(..) { let _ = reader.join(); }
        let cancelled = crate::repo_cli::script_runtime::observe_cancellation();
        let stop = || cancelled.as_ref().is_some_and(|check| check());
        let cwd = std::env::current_dir().unwrap_or_else(|_| self.root.clone());
        let environment: BTreeMap<String, String> = std::env::vars().collect();
        let request = capture::graph::Request { workspace_root: &self.root.to_string_lossy(), args: &capture.command, environment: &environment };
        let planned = match capture.template.as_ref() {
            Some(template) => remembered_plan(&request, &Machine { template, cancelled: &stop }, &self.store.join("u").join("p"), &cwd),
            None => Err("no Cargo child was prepared".to_owned()),
        };
        let mut diagnostics = capture.observer.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let rows = diagnostics.diagnostics(0);
        let observed = diagnostics.finish(status);
        drop(diagnostics);
        let (graph, metadata) = match planned {
            Ok(plan) => (Some(plan.graph), Some(plan.metadata)),
            Err(reason) => { eprintln!("{}", capture::message("planUnavailable", &[("reason", reason)])); (None, None) }
        };
        let counts = observed.as_ref().ok().map(|seen| (seen.units.len(), seen.build_scripts.len()));
        let mut receipt = None;
        match &observed {
            Ok(seen) => {
                let manifest = metadata.as_ref().and_then(|facts| facts["workspace_root"].as_str()).map_or_else(|| cwd.join("Cargo.toml"), |root| Path::new(root).join("Cargo.toml"));
                let now = receipts::now_ms();
                let header = receipts::header(&manifest.to_string_lossy(), &cwd.to_string_lossy(), &capture.command, std::env::var("CARGO_TARGET_DIR").ok(), status, now);
                let document = receipts::observe(header, seen, now);
                let mut name = capture.path.file_name().map(|name| name.to_os_string()).unwrap_or_default();
                name.push(".receipt.json");
                let path = capture.path.with_file_name(name);
                match receipts::write(&path, &document) {
                    Ok(digest) => {
                        if let (Some((request, directory)), 0) = (&capture.reply, status) {
                            if let Err(reason) = receipts::write_reply(request, directory, &path) { eprintln!("{}", request::message("receiptRefused", &[("reason", reason)])); }
                        }
                        receipt = Some((path.to_string_lossy().into_owned(), digest));
                    }
                    Err(reason) => eprintln!("{}", receipts::message("receiptUnavailable", &[("path", path.display().to_string()), ("reason", reason)])),
                }
            }
            Err(reason) => eprintln!("{}", capture::message("observationRefused", &[("reason", reason.clone())])),
        }
        let value = capture::result(&capture.command, status, None, "none", counts, graph, rows, receipt.as_ref().map(|(path, digest)| (path.as_str(), digest.as_str())));
        match capture::write(&capture.path, &value) {
            Ok(()) => eprintln!("{}", capture::message("captureWritten", &[("path", capture.path.display().to_string()), ("units", counts.map_or(0, |(units, _)| units).to_string()), ("status", status.to_string())])),
            Err(reason) => eprintln!("{}", capture::message("captureUnavailable", &[("path", capture.path.display().to_string()), ("reason", reason)])),
        }
        Some(capture.path)
    }

    /// 🏁 Ends the launch: writes the requested capture, stops the broker and the job pool.
    pub(super) fn finish(self) { self.finish_with(0); }

    /// 🏁 Ends the launch whose Cargo child exited with `status`.
    pub(super) fn finish_with(mut self, status: i32) -> Option<PathBuf> {
        self.ledger.mark("child", "end");
        let written = self.write_capture(status);
        if let Some((stop, thread)) = self.grower.take() { stop.store(true, std::sync::atomic::Ordering::Relaxed); let _ = thread.join(); }
        self.broker = None;
        self.jobserver = None;
        if let Some(directory) = self.directory.take() { let _ = std::fs::remove_dir_all(directory); }
        written
    }
}

/// 🏁 Ends the registered launch, if any.
pub(super) fn finish() { finish_with(0); }

/// 🏁 Ends the registered launch whose Cargo child exited with `status`.
pub(super) fn finish_with(status: i32) -> Option<PathBuf> {
    let launch: Box<dyn std::any::Any> = take_session()?.into_any();
    launch.downcast::<Launch>().ok()?.finish_with(status)
}

/// 🧭 The path with every link resolved (the path itself when it cannot be resolved), without the `\\?\` prefix Windows adds: a snapshot lane reaches the machine store through a link, and every consumer of a held record checks containment against the directory the record names, so the record names the real one.
/// @see ../📥️request/🧬️schema/🔣️.json the `Hold` definition
/// 🏠 The machine store of a checkout root with every link resolved: the one spelling every site that reaches the store, the held record and the lanes below it uses, so a snapshot lane and the machine name the same directory.
/// @see ../📥️request/🧬️schema/🔣️.json the `Hold` definition
pub(super) fn store_of(root: &Path) -> PathBuf { canonical(&root.join(STORE)) }

pub(super) fn canonical(path: &Path) -> PathBuf {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let plain = real.to_str().and_then(|text| text.strip_prefix(r"\\?\")).map(PathBuf::from);
    if cfg!(windows) { plain.unwrap_or(real) } else { real }
}

/// 🏷️ The record a held launch prints: the store and the lane directories below it, as given by the launch (canonical because the store is).
/// @see ../📥️request/🧬️schema/🔣️.json the `Hold` definition
pub(super) fn held_record(status: i32, lane: Option<&str>, store: &Path, variable: &dyn Fn(&str) -> Option<String>, capture: Option<PathBuf>) -> serde_json::Value {
    serde_json::json!({ "reason": request::hold_reason(), "version": 1, "status": status, "store": store.to_string_lossy(), "target": variable("CARGO_TARGET_DIR"), "build": variable("CARGO_BUILD_BUILD_DIR"), "temporary": variable("TMPDIR"), "lane": lane, "capture": capture.map(|path| path.to_string_lossy().into_owned()) })
}

/// 🤝 Holds the finished build for its caller: the capture is written and the session ended, then one `semio-cargo-held` line names the lane directories and the launch waits until the standard input of the caller closes, so the caller consumes the result while the lane and store stay held.
pub(super) fn hold(status: i32, lane: Option<&str>, store: &Path, stop: &dyn Fn() -> bool) {
    let capture = finish_with(status);
    let record = held_record(status, lane, store, &|name| std::env::var(name).ok(), capture);
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{record}");
    let _ = stdout.flush();
    drop(stdout);
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let mut sink = [0u8; 256]; let mut input = std::io::stdin().lock(); while input.read(&mut sink).is_ok_and(|read| read > 0) {} let _ = sender.send(()); });
    while receiver.recv_timeout(std::time::Duration::from_millis(100)) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) && !stop() {}
}

impl Launch {
    /// 🔗️ The unit-cache chain of this launch (the wrapper of the unit cache in front of the scheduler, the key and the restore path of the other session), empty when the cache is off or cannot be made: the lane is the one the target directory of the child lives in, the units of a leaf pass are all served from the cache.
    /// @see ./🔗️unit-cache/🦀️.rs
    fn unit_cache(&self, child: &Command, scheduler: &Path, tokens: usize) -> Vec<(String, String)> {
        let environment = |name: &str| child_environment(child, name);
        let Some(target) = environment("CARGO_TARGET_DIR").map(PathBuf::from) else { return Vec::new() };
        let Some(lane_root) = target.parent() else { return Vec::new() };
        let Some(lane) = lane_root.file_name().map(|name| name.to_string_lossy().into_owned()) else { return Vec::new() };
        let (compiler, toolchain) = (environment("RUSTC").unwrap_or_else(|| "rustc".to_owned()), environment("RUSTUP_TOOLCHAIN").unwrap_or_else(|| "native".to_owned()));
        let (cache_root, entry) = (self.store.join("u"), self.root.join(unit_cache::ENTRY));
        let chain = unit_cache::Chain { cache_root: &cache_root, lane: &lane, lane_root, scheduler, compiler: &compiler, toolchain: &toolchain, focus: &[], slots: tokens as u64, workspace_root: &self.root };
        unit_cache::block(&chain, &entry).unwrap_or_default()
    }
}

impl Session for Launch {
    fn attach(&mut self, child: &mut Command, jobs: u64, memory_megabytes: u64) -> std::io::Result<()> {
        self.ledger.mark("capacity", "end");
        if let Some(capture) = self.capture.as_mut() {
            let (reader, writer) = std::io::pipe()?;
            capture.template = Some(Template::of(child));
            child.stdout(Stdio::from(writer));
            *capture.observer.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = capture::Observer::new();
            let (observer, injected) = (capture.observer.clone(), capture.injected);
            capture.readers.push(std::thread::spawn(move || relay(reader, observer, injected)));
        }
        if !self.compile { self.ledger.mark("child", "begin"); return Ok(()); }
        self.ledger.mark("scheduler", "begin");
        let directory = self.directory()?;
        let tokens = jobs.max(1) as usize;
        match &self.jobserver {
            Some(pool) => { let _ = pool.resize(tokens); }
            None => match Jobserver::create(tokens, &directory) {
                Ok(pool) => self.jobserver = Some(Arc::new(pool)),
                Err(error) => eprintln!("{}", message("poolUnavailable", &[("reason", error.to_string())])),
            },
        }
        if let Some(pool) = &self.jobserver { for (name, value) in pool.environment() { child.env(name, value); } }
        if self.grower.is_none() && self.preferred > tokens as u64 {
            if let Some(pool) = self.jobserver.clone() { self.grower = grow_tokens(pool, tokens as u64, self.preferred); }
        }
        if self.broker.is_none() && memory_megabytes > 0 {
            let allowance = memory_megabytes.saturating_mul(1 << 20);
            let capacity = launch_environment(&|name: &str| child_environment(child, name), "SEMIO_HOST_CAPACITY_DIRECTORY").map(PathBuf::from);
            let warden = capacity.as_ref().map(|directory| directory.join("warden"));
            let growth = growth_of(child).map_err(|reason| std::io::Error::other(message("growthUnavailable", &[("reason", reason.to_owned())])))?;
            let config = broker::Config { endpoint: if cfg!(windows) { PathBuf::from(format!(r"\\.\pipe\{}", directory.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned()))) } else { directory.join("broker.sock") }, physical_bytes: broker::host_total_bytes().unwrap_or_else(|| physical_for_allowance(allowance)), parent_allowance_bytes: Some(allowance), store: self.store.clone(), profile: self.profile.clone(), warden_directory: warden, holds: true, growth: Some(growth), hint_directory: capacity };
            match broker::Broker::start(config) {
                Ok(started) => {
                    eprintln!("{}", message("pool", &[("tokens", tokens.to_string()), ("budget", format!("{:.1}", started.stats().budget_bytes as f64 / (1u64 << 30) as f64))]));
                    self.broker = Some(started);
                }
                Err(error) => eprintln!("{}", message("poolUnavailable", &[("reason", error.to_string())])),
            }
        }
        if let (Some(started), Ok(wrapper)) = (&self.broker, std::env::current_exe()) {
            child.env("RUSTC_WRAPPER", &wrapper).env("SEMIO_CARGO_WRAPPER", "1").env("SEMIO_BUILD_BROKER", started.endpoint()).env("SEMIO_BUILD_PASS", "cargo").env("SEMIO_COMPILER_PARALLELISM", tokens.to_string());
            for (name, value) in self.unit_cache(child, &wrapper, tokens) { child.env(name, value); }
        }
        self.ledger.mark("scheduler", "ready");
        self.ledger.mark("child", "begin");
        Ok(())
    }

    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}

#[cfg(test)]
#[test]
fn a_launch_refuses_an_unmounted_store_before_anything_is_written_below_it() {
    use store::Host;
    use std::cell::Cell;
    struct Fake { mounted: Cell<bool>, works: bool }
    impl Host for Fake {
        fn mounted(&self, _: &Path, _: &Path) -> bool { self.mounted.get() }
        fn attach(&self, _: &Path, _: &Path) -> Result<(), String> { self.mounted.set(self.works); Ok(()) }
    }
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/unmounted-launch.json")).unwrap();
    for (index, row) in cases.as_array().unwrap().iter().enumerate() {
        let root = std::env::temp_dir().join(format!("semio-launch-gate-{}-{index}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let partition = root.join(".cache").join("b").join("r");
        std::fs::create_dir_all(&partition).unwrap();
        if row["image"].as_bool().unwrap() { std::fs::write(partition.join("fixed.dmg"), "image").unwrap(); }
        match row["mount"].as_str().unwrap() {
            "stray" => { std::fs::create_dir_all(partition.join("m").join("timing")).unwrap(); std::fs::write(partition.join("m").join("profile-guard.json"), "{}").unwrap(); }
            "empty" => std::fs::create_dir_all(partition.join("m")).unwrap(),
            _ => {}
        }
        let before: Vec<String> = std::fs::read_dir(partition.join("m")).map(|rows| rows.flatten().map(|row| row.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
        let host = Fake { mounted: Cell::new(row["mounted"].as_bool().unwrap()), works: row["attachWorks"].as_bool().unwrap() };
        let outcome = Launch::begin_at(&root, &["test".to_owned()], false, &host, row["images"].as_bool().unwrap());
        assert_eq!(outcome.is_err(), row["refused"].as_bool().unwrap(), "{}", row["name"]);
        if row["refused"].as_bool().unwrap() {
            let mut after: Vec<String> = std::fs::read_dir(partition.join("m")).map(|rows| rows.flatten().map(|row| row.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
            let mut expected = before.clone();
            after.sort();
            expected.sort();
            assert_eq!(after, expected, "{}: nothing is written below an unmounted store", row["name"]);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(all(test, unix))]
#[test]
fn a_launch_in_a_lane_whose_store_is_a_link_holds_and_reports_the_real_store() {
    use store::Host;
    struct Mounted;
    impl Host for Mounted {
        fn mounted(&self, _: &Path, _: &Path) -> bool { true }
        fn attach(&self, _: &Path, _: &Path) -> Result<(), String> { Ok(()) }
    }
    let base = std::env::temp_dir().join(format!("semio-held-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (machine, lane) = (base.join("machine").join("m"), base.join("lane"));
    std::fs::create_dir_all(&machine).unwrap();
    std::fs::create_dir_all(lane.join(".cache").join("b").join("r")).unwrap();
    std::os::unix::fs::symlink(&machine, lane.join(STORE)).unwrap();
    let launch = Launch::begin_at(&lane, &["check".to_owned()], false, &Mounted, false).unwrap();
    let real = std::fs::canonicalize(&machine).unwrap();
    assert_eq!(launch.store, real);
    assert_eq!(store_of(&lane), real);
    let record = held_record(0, Some("l1"), &launch.store, &|name| (name == "CARGO_TARGET_DIR").then(|| launch.store.join("u").join("l1").join("t").to_string_lossy().into_owned()), None);
    assert_eq!(record["store"], real.to_string_lossy().as_ref());
    assert!(record["target"].as_str().unwrap().starts_with(real.to_string_lossy().as_ref()), "{record}");
    assert!(!record["store"].as_str().unwrap().starts_with(lane.to_string_lossy().as_ref()), "{record}");
    let _ = std::fs::remove_dir_all(&base);
}
