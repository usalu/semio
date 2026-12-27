//! 🛰️ Checks account mesh readiness in a detached helper, so that no command ever touches the shared store on its way in: a silent store is named and the command goes on locally. The helper checks readiness using the rules shared with `🟨️.mjs` and starts detached enrolment from the newest hash-verified source snapshot when due. The native entrypoint runs this after workspace consent for routes that reach mesh startup. An interval stamp bounds retries, and notices go to the adjacent log.
//! @see ../🧬️schema/🔣️.json `Policy.ensure`
//! @see https://doc.rust-lang.org/std/net/struct.TcpStream.html#method.connect_timeout

#[path = "../../../../../📚️library/🎛️commands/🧬️schema/🔏️atomic-write/🦀️.rs"]
mod atomic_write;
use atomic_write::write_text_atomic;
use semio_framework_hash::sha256_hex;
use semio_framework_physical_lock::{PhysicalLock, PhysicalLockMode};
use serde_json::{json, Value};
use std::borrow::Borrow;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("mesh schema"));

/// 📐️ The mesh policy (`Policy` of the schema).
pub fn policy() -> &'static Value { &ROOT["definitions"]["Policy"]["const"] }

/// 🔢️ The gate version a `mesh.mjs` text declares, exactly as `meshEnsureGateVersionV1`; 0 without one.
pub fn gate_version(text: &str, policy: &Value) -> i64 {
    let key = policy["ensure"]["gateVersionPattern"].as_str().unwrap_or("");
    let Some(at) = text.find(key) else { return 0 };
    let digits: String = text[at + key.len()..].chars().take_while(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

/// 🚦️ What the machine does about its mesh, exactly as `meshEnsureDecisionV1`: `unknown`, `ready`, `running`, `recent` or `run`.
pub fn decision(facts: &Value, policy: &Value) -> &'static str {
    let rule = &policy["ensure"];
    if facts["machine"] != json!(true) { return "unknown"; }
    if facts["listening"] == json!(true) && facts["roster"] == json!(true) && facts["installedVersion"].as_i64().unwrap_or(0) >= policy["gateVersion"].as_i64().unwrap_or(0) { return "ready"; }
    let stamp = &facts["stamp"];
    let age = stamp["atMs"].as_i64().map(|at| facts["nowMs"].as_i64().unwrap_or(0) - at);
    match age {
        Some(age) if age >= 0 && stamp["alive"] == json!(true) && age < rule["runningMilliseconds"].as_i64().unwrap_or(0) => "running",
        Some(age) if age >= 0 && age < rule["intervalMilliseconds"].as_i64().unwrap_or(0) => "recent",
        _ => "run",
    }
}

fn retry_liveness(facts: &mut Value, policy: &Value, probe: impl FnOnce() -> bool) -> Option<bool> {
    if decision(facts, policy) != "run" { return None; }
    if !probe() { return Some(false); }
    facts["stamp"]["alive"] = json!(true);
    (decision(facts, policy) == "run").then_some(true)
}

/// 🧲️ The digest of the source snapshot, exactly as `meshEnsurePickV1`: the newest candidate whose program, required prefixes and file hashes all hold, ties by the smaller digest.
pub fn pick(candidates: &[Value], policy: &Value) -> Option<String> {
    pick_from(candidates.iter(), policy)
}

fn pick_from(candidates: impl Iterator<Item = impl Borrow<Value>>, policy: &Value) -> Option<String> {
    let rule = &policy["ensure"];
    let strings = |key: &str| -> Vec<&str> { rule[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect() };
    let (required, excluded, program) = (strings("required"), strings("excluded"), rule["program"].as_str().unwrap_or(""));
    let sound = |candidate: &Value| {
        let rows: Vec<&Value> = candidate["files"].as_array().into_iter().flatten().filter(|row| { let path = row["path"].as_str().unwrap_or(""); !excluded.iter().any(|part| path.contains(part)) }).collect();
        rows.iter().any(|row| row["path"] == program) && required.iter().all(|prefix| rows.iter().any(|row| row["path"].as_str().is_some_and(|path| path.starts_with(prefix)))) && rows.iter().all(|row| !row["actual"].is_null() && row["actual"] == row["sealed"])
    };
    candidates.filter_map(|candidate| {
        let candidate = candidate.borrow();
        sound(candidate).then(|| (candidate["createdMs"].as_i64(), candidate["digest"].as_str().map(String::from)))
    }).min_by(|(left_time, left_digest), (right_time, right_digest)| {
        right_time.cmp(left_time).then_with(|| left_digest.cmp(right_digest))
    }).and_then(|(_, digest)| digest)
}

/// 🗣️ A typed notice with both texts, as `meshNoticeV1`.
pub fn notice(key: &str, params: &[(&str, String)]) -> Value {
    let row = &ROOT["definitions"]["Messages"]["const"][key];
    let fill = |language: &str| params.iter().fold(row[language].as_str().unwrap_or("").to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value));
    json!({"key": key, "params": params.iter().map(|(name, value)| (name.to_string(), json!(value))).collect::<serde_json::Map<_, _>>(), "en": fill("en"), "de": fill("de")})
}

fn now_ms() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64) }
fn platform() -> &'static str { if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "macos" } else { "linux" } }
fn text_list(value: &Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(|row| row.as_str().map(String::from)).collect() }
fn join(base: &Path, parts: &[String]) -> PathBuf { parts.iter().fold(base.to_path_buf(), |path, part| path.join(part)) }
fn read_json(path: &Path) -> Option<Value> { serde_json::from_slice(&fs::read(path).ok()?).ok() }

fn alive(pid: i64) -> bool {
    let arguments = if cfg!(windows) { vec!["/NH".to_string(), "/FI".into(), format!("PID eq {pid}")] } else { vec!["-0".to_string(), pid.to_string()] };
    let program = if cfg!(windows) { "tasklist" } else { "kill" };
    Command::new(program).args(&arguments).stdin(Stdio::null()).stderr(Stdio::null()).output().is_ok_and(|out| out.status.success() && (!cfg!(windows) || String::from_utf8_lossy(&out.stdout).contains(&pid.to_string())))
}

fn terminate(pid: i64) {
    let _ = if cfg!(windows) { Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output() } else { Command::new("kill").args(["-9", &pid.to_string()]).output() };
}

/// 🧰️ The first runtime of the platform found in the search directories (below the home directory when relative) or on the PATH.
pub fn find_runtime(home: &Path, path_variable: Option<&str>, policy: &Value) -> Option<PathBuf> {
    let rule = &policy["ensure"];
    let mut directories: Vec<PathBuf> = text_list(&rule["searchDirectories"][platform()]).iter().map(|dir| if Path::new(dir).is_absolute() { PathBuf::from(dir) } else { join(home, &dir.split(['/', '\\']).map(String::from).collect::<Vec<_>>()) }).collect();
    directories.extend(path_variable.map(|text| std::env::split_paths(text).collect::<Vec<_>>()).unwrap_or_default());
    text_list(&rule["runtimes"][platform()]).iter().find_map(|name| directories.iter().map(|dir| dir.join(name)).find(|file| file.is_file()))
}

fn newest_snapshots(entries: impl Iterator<Item = (SystemTime, PathBuf)>, limit: usize) -> Vec<PathBuf> {
    if limit == 0 { return Vec::new(); }
    let mut newest = BinaryHeap::new();
    for (index, (modified, path)) in entries.enumerate() {
        let entry = Reverse((modified, Reverse(index), path));
        if newest.len() < limit {
            newest.push(entry);
        } else if let Some(mut worst) = newest.peek_mut() {
            if entry < *worst { *worst = entry; }
        }
    }
    newest.into_sorted_vec().into_iter().map(|Reverse((_, _, path))| path).collect()
}

fn read_bounded(source: impl Read, maximum: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let read = source.take(maximum.checked_add(1)?).read_to_end(&mut bytes).ok()?;
    ((read as u64) <= maximum).then_some(bytes)
}

/// 📦️ Streams candidate documents from the newest snapshot window with bounded file reads.
fn candidates<'a>(store: &Path, policy: &'a Value) -> impl Iterator<Item = Value> + 'a {
    let rule = &policy["ensure"];
    let directory = join(store, &text_list(&rule["snapshotDirectory"]));
    let dirs = fs::read_dir(directory).into_iter().flatten().flatten().filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())));
    let dirs = newest_snapshots(dirs, rule["snapshotLimit"].as_u64().unwrap_or(0) as usize);
    let (required, limit) = (text_list(&rule["required"]), rule["maximumSealedBytes"].as_u64().unwrap_or(0));
    let maximum = rule["maximumFileBytes"].as_u64().unwrap_or(0);
    dirs.into_iter().filter_map(move |dir| {
        let sealed_path = dir.join(rule["sealedFile"].as_str()?);
        let read = |file: &Path, maximum| {
            let file = fs::File::open(file).ok()?;
            if file.metadata().ok()?.len() > maximum { return None; }
            read_bounded(file, maximum)
        };
        let sealed: Value = serde_json::from_slice(&read(&sealed_path, limit)?).ok()?;
        let files: Vec<Value> = sealed["files"].as_array()?.iter().filter_map(|row| {
            let path = row["path"].as_str()?;
            if !required.iter().any(|prefix| path.starts_with(prefix.as_str())) { return None; }
            let file = join(&dir.join(rule["filesDirectory"].as_str()?), &path.split('/').map(String::from).collect::<Vec<_>>());
            let actual = read(&file, maximum).map(|bytes| sha256_hex(&bytes));
            Some(json!({"path": path, "sealed": row["sha256"], "actual": actual}))
        }).collect();
        Some(json!({"digest": sealed["digest"], "createdMs": sealed["createdMs"], "files": files}))
    })
}

fn append(log: &Path, line: &Value) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log) { let _ = writeln!(file, "{line}"); }
}

fn spawn(runtime: &Path, program: &Path, arguments: &[String], home: &Path, log: &Path) -> std::io::Result<u32> {
    let output = OpenOptions::new().create(true).append(true).open(log)?;
    let mut command = Command::new(runtime);
    command.arg(program).args(arguments).current_dir(home).stdin(Stdio::null()).stdout(output.try_clone()?).stderr(output);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0208);
    command.spawn().map(|child| child.id())
}

const HELPER_ROOT: &str = "SEMIO_MESH_ENSURE_HELPER";
const HELPER_ANSWERED: &str = "SEMIO_MESH_ENSURE_ANSWERED";

/// 🚪️ The step on the way into a command: it opens nothing on the shared store itself. A detached copy of this program does the whole step; when the store does not answer it within the deadline, both languages say so, the store counts as closed for a while and the command goes on.
pub fn ensure(root: &Path) -> Option<Value> {
    let program = std::env::current_exe().ok()?;
    ensure_through(root, |answered| {
        let mut command = Command::new(&program);
        command.env(HELPER_ROOT, root).env(HELPER_ANSWERED, answered);
        command
    })
}

/// 🧵️ `ensure` with the helper of the caller, which creates the file it is given once the store answered it.
pub fn ensure_through(root: &Path, helper: impl FnOnce(&Path) -> Command) -> Option<Value> {
    let rule = &policy()["ensure"];
    let closed = join(root, &text_list(&rule["closedFile"]));
    let silent = || {
        let notice = notice("mesh.ensure-store-silent", &[]);
        let chosen = std::env::var("SEMIO_LANGUAGE").ok();
        for language in ["en", "de"] {
            if chosen.as_deref().is_none_or(|chosen| chosen == language || !["en", "de"].contains(&chosen)) { eprintln!("{}", notice[language].as_str().unwrap_or_default()); }
        }
        notice
    };
    read_json(&join(root, &text_list(&rule["machineFile"])))?;
    let since = read_json(&closed).and_then(|row| row["atMs"].as_i64()).map(|at| now_ms() - at);
    if since.is_some_and(|since| since >= 0 && since < rule["storeClosedMilliseconds"].as_i64().unwrap_or(0)) { return Some(silent()); }
    fs::create_dir_all(closed.parent()?).ok()?;
    let answered = closed.with_extension(format!("{}.answered", std::process::id()));
    let _ = fs::remove_file(&answered);
    let mut command = helper(&answered);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0208);
    command.spawn().ok()?;
    let started = std::time::Instant::now();
    while !answered.is_file() {
        if started.elapsed() >= Duration::from_millis(rule["storeDeadlineMilliseconds"].as_u64().unwrap_or(0)) {
            let _ = write_text_atomic(&closed, &json!({"atMs": now_ms()}).to_string(), &|| false);
            return Some(silent());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let _ = fs::remove_file(&answered);
    None
}

/// 🧵️ Runs this process as the helper of `ensure` when it was started as one: the store is asked first and the answer is recorded, then the whole step runs, for as long as the store takes. `false` for every other process.
pub fn run_helper() -> bool {
    let (Some(root), Some(answered)) = (std::env::var_os(HELPER_ROOT), std::env::var_os(HELPER_ANSWERED)) else { return false };
    let root = PathBuf::from(root);
    let rule = &policy()["ensure"];
    if let Some(store) = read_json(&join(&root, &text_list(&rule["machineFile"]))).and_then(|machine| machine["storeRoot"].as_str().map(PathBuf::from)) {
        let _ = fs::metadata(join(&store, &text_list(&rule["rosterDirectory"])));
        let _ = fs::write(PathBuf::from(answered), b"");
        std::env::remove_var(HELPER_ROOT);
        ensure_now(&root);
    }
    true
}

/// 🛰️ The whole step for the checkout `root`: facts, decision and, on `run`, the stamped detached enrolment from the source snapshot. Returns the notice it logged, if any. Never panics on missing files and never waits for the enrolment. It reads the shared store, so only the helper of `ensure` calls it.
pub fn ensure_now(root: &Path) -> Option<Value> {
    let policy = policy();
    let rule = &policy["ensure"];
    let machine = read_json(&join(root, &text_list(&rule["machineFile"])))?;
    let (origin, store) = (machine["originId"].as_str()?, PathBuf::from(machine["storeRoot"].as_str()?));
    let home = PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?);
    let directory = std::env::var_os("SEMIO_FLEET_MESH_DIR").map(PathBuf::from).unwrap_or_else(|| join(&home, &policy["directory"][platform()].as_str().unwrap_or("").split(['/', '\\']).map(String::from).collect::<Vec<_>>()));
    let (fleet, now) = (directory.parent()?.to_path_buf(), now_ms());
    let (stamp_file, log) = (fleet.join(rule["stampFile"].as_str()?), fleet.join(rule["logFile"].as_str()?));
    let address = SocketAddr::new(rule["loopback"].as_str()?.parse().ok()?, policy["port"].as_u64()? as u16);
    let listening = TcpStream::connect_timeout(&address, Duration::from_millis(rule["connectMilliseconds"].as_u64()?)).is_ok();
    let installed = if listening { fs::read_to_string(directory.join("mesh.mjs")).map_or(0, |text| gate_version(&text, policy)) } else { 0 };
    let roster = join(&store, &text_list(&rule["rosterDirectory"])).join(format!("{origin}.json")).is_file();
    let mut facts = json!({
        "machine": true, "listening": listening, "roster": roster,
        "installedVersion": installed, "nowMs": now,
    });
    let refresh_stamp = |facts: &mut Value| {
        let stamp = read_json(&stamp_file).filter(|row| row["atMs"].is_i64());
        facts["stamp"] = stamp.as_ref().map_or(Value::Null, |row| json!({"atMs": row["atMs"], "alive": false}));
        stamp.and_then(|row| row["pid"].as_i64()).filter(|&pid| pid > 0 && pid <= i64::from(u32::MAX))
    };
    let _ = refresh_stamp(&mut facts);
    if decision(&facts, policy) != "run" { return None; }
    fs::create_dir_all(&fleet).ok()?;
    let lock_path = std::path::absolute(fleet.join(rule["lockFile"].as_str()?)).ok()?;
    let flight = PhysicalLock::open(&lock_path).ok()?;
    if !flight.try_take(PhysicalLockMode::Exclusive).ok()? { return None; }
    let pid = refresh_stamp(&mut facts);
    facts["nowMs"] = json!(now_ms());
    let stale_process_alive = retry_liveness(&mut facts, policy, || pid.is_some_and(alive))?;
    let publish_attempt = |child: Option<(u32, &str)>| {
        let at_ms = now_ms();
        let row = match child {
            Some((pid, digest)) => json!({"version": 1, "atMs": at_ms, "pid": pid, "digest": digest}),
            None => json!({"version": 1, "atMs": at_ms}),
        };
        write_text_atomic(&stamp_file, &row.to_string(), &|| false)
    };
    if !publish_attempt(None).ok()? { return None; }
    if let Some(pid) = pid.filter(|_| stale_process_alive) { terminate(pid); }
    let minutes = (rule["intervalMilliseconds"].as_i64()? / 60_000).to_string();
    let said = |notice: Value| { append(&log, &json!({"atMs": now_ms(), "notice": notice})); notice };
    let Some(digest) = pick_from(candidates(&store, policy), policy) else {
        return Some(said(notice("mesh.ensure-no-source", &[("origin", origin.into()), ("store", store.display().to_string()), ("minutes", minutes)])));
    };
    let Some(runtime) = find_runtime(&home, std::env::var("PATH").ok().as_deref(), policy) else {
        return Some(said(notice("mesh.ensure-no-runtime", &[("origin", origin.into()), ("candidates", text_list(&rule["runtimes"][platform()]).join(", ")), ("minutes", minutes)])));
    };
    let program = join(&store.join("v1").join("bootstrap").join("code").join(&digest).join(rule["filesDirectory"].as_str()?), &rule["program"].as_str()?.split('/').map(String::from).collect::<Vec<_>>());
    let mut arguments = text_list(&rule["arguments"]);
    arguments.extend(["--origin".into(), origin.into(), "--store".into(), store.display().to_string(), "--worktree".into(), root.display().to_string()]);
    flight.verify().ok()?;
    match spawn(&runtime, &program, &arguments, &home, &log) {
        Ok(child) => {
            let _ = publish_attempt(Some((child, &digest)));
            Some(said(notice("mesh.ensure-started", &[
                ("origin", origin.into()), ("digest", digest[..12.min(digest.len())].into()),
                ("runtime", runtime.display().to_string()), ("log", log.display().to_string()),
            ])))
        }
        Err(error) => Some(said(notice("mesh.ensure-failed", &[("origin", origin.into()), ("error", error.to_string()), ("minutes", minutes)]))),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
