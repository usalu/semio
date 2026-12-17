//! 🛰️ The ensure step of the fleet mesh, byte-compatible with `🟨️.mjs` in its rules: every `repo` invocation of the native binary asks whether this account has a mesh (sshd listening, a current gate program, the own roster entry) and, when not, starts the enrolment from the newest hash-verified store snapshot that carries the mesh program, so a machine whose daemon and worktree are stale still gets its mesh. Bounded by an interval stamp, never waits, never fails the command; its notices go to the log next to the stamp.
//! @see ../🧬️schema/🔣️.json `Policy.ensure`
//! @see https://doc.rust-lang.org/std/net/struct.TcpStream.html#method.connect_timeout

use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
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

/// 🧲️ The digest of the source snapshot, exactly as `meshEnsurePickV1`: the newest candidate whose program, required prefixes and file hashes all hold, ties by the smaller digest.
pub fn pick(candidates: &[Value], policy: &Value) -> Option<String> {
    let rule = &policy["ensure"];
    let strings = |key: &str| -> Vec<&str> { rule[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect() };
    let (required, excluded, program) = (strings("required"), strings("excluded"), rule["program"].as_str().unwrap_or(""));
    let sound = |candidate: &Value| {
        let rows: Vec<&Value> = candidate["files"].as_array().into_iter().flatten().filter(|row| { let path = row["path"].as_str().unwrap_or(""); !excluded.iter().any(|part| path.contains(part)) }).collect();
        rows.iter().any(|row| row["path"] == program) && required.iter().all(|prefix| rows.iter().any(|row| row["path"].as_str().is_some_and(|path| path.starts_with(prefix)))) && rows.iter().all(|row| !row["actual"].is_null() && row["actual"] == row["sealed"])
    };
    let mut good: Vec<&Value> = candidates.iter().filter(|candidate| sound(candidate)).collect();
    good.sort_by(|left, right| right["createdMs"].as_i64().cmp(&left["createdMs"].as_i64()).then_with(|| left["digest"].as_str().cmp(&right["digest"].as_str())));
    good.first().and_then(|candidate| candidate["digest"].as_str().map(String::from))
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

/// 📦️ The candidates of the store: the newest snapshots with their sealed rows under the required prefixes and the hashes of the files on disk.
pub fn candidates(store: &Path, policy: &Value) -> Vec<Value> {
    let rule = &policy["ensure"];
    let directory = join(store, &text_list(&rule["snapshotDirectory"]));
    let mut dirs: Vec<(SystemTime, PathBuf)> = fs::read_dir(&directory).into_iter().flatten().flatten().filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path()))).collect();
    dirs.sort_by(|left, right| right.0.cmp(&left.0));
    let (required, limit) = (text_list(&rule["required"]), rule["maximumSealedBytes"].as_u64().unwrap_or(0));
    let maximum = rule["maximumFileBytes"].as_u64().unwrap_or(0);
    dirs.iter().take(rule["snapshotLimit"].as_u64().unwrap_or(0) as usize).filter_map(|(_, dir)| {
        let sealed_path = dir.join(rule["sealedFile"].as_str()?);
        if fs::metadata(&sealed_path).ok()?.len() > limit { return None; }
        let sealed = read_json(&sealed_path)?;
        let files: Vec<Value> = sealed["files"].as_array()?.iter().filter_map(|row| {
            let path = row["path"].as_str()?;
            if !required.iter().any(|prefix| path.starts_with(prefix.as_str())) { return None; }
            let file = join(&dir.join(rule["filesDirectory"].as_str()?), &path.split('/').map(String::from).collect::<Vec<_>>());
            let actual = fs::metadata(&file).ok().filter(|meta| meta.len() <= maximum).and_then(|_| fs::read(&file).ok()).map(|bytes| sha256_hex(&bytes));
            Some(json!({"path": path, "sealed": row["sha256"], "actual": actual}))
        }).collect();
        Some(json!({"digest": sealed["digest"], "createdMs": sealed["createdMs"], "files": files}))
    }).collect()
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

/// 🛰️ The whole step for the checkout `root`: facts, decision and, on `run`, the stamped detached enrolment from the source snapshot. Returns the notice it logged, if any. Never panics on missing files and never waits for the enrolment.
pub fn ensure(root: &Path) -> Option<Value> {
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
    let stamp = read_json(&stamp_file).filter(|row| row["atMs"].is_i64());
    let pid = stamp.as_ref().and_then(|row| row["pid"].as_i64());
    let facts = json!({"machine": true, "listening": listening, "roster": join(&store, &text_list(&rule["rosterDirectory"])).join(format!("{origin}.json")).is_file(), "installedVersion": installed, "nowMs": now, "stamp": stamp.as_ref().map(|row| json!({"atMs": row["atMs"], "alive": pid.is_some_and(alive)}))});
    if decision(&facts, policy) != "run" { return None; }
    if let Some(pid) = pid.filter(|_| facts["stamp"]["alive"] == json!(true)) { terminate(pid); }
    let minutes = (rule["intervalMilliseconds"].as_i64()? / 60_000).to_string();
    let write_stamp = |extra: Value| { let _ = fs::create_dir_all(&fleet); let mut row = json!({"version": 1, "atMs": now}); row.as_object_mut().unwrap().extend(extra.as_object().cloned().unwrap_or_default()); let _ = fs::write(&stamp_file, row.to_string()); };
    let said = |notice: Value| { append(&log, &json!({"atMs": now, "notice": notice})); notice };
    let Some(digest) = pick(&candidates(&store, policy), policy) else { write_stamp(json!({})); return Some(said(notice("mesh.ensure-no-source", &[("origin", origin.into()), ("store", store.display().to_string()), ("minutes", minutes)]))); };
    let Some(runtime) = find_runtime(&home, std::env::var("PATH").ok().as_deref(), policy) else {
        write_stamp(json!({}));
        return Some(said(notice("mesh.ensure-no-runtime", &[("origin", origin.into()), ("candidates", text_list(&rule["runtimes"][platform()]).join(", ")), ("minutes", minutes)])));
    };
    let program = join(&store.join("v1").join("bootstrap").join("code").join(&digest).join(rule["filesDirectory"].as_str()?), &rule["program"].as_str()?.split('/').map(String::from).collect::<Vec<_>>());
    let mut arguments = text_list(&rule["arguments"]);
    arguments.extend(["--origin".into(), origin.into(), "--store".into(), store.display().to_string(), "--worktree".into(), root.display().to_string()]);
    match spawn(&runtime, &program, &arguments, &home, &log) {
        Ok(child) => { write_stamp(json!({"pid": child, "digest": digest})); Some(said(notice("mesh.ensure-started", &[("origin", origin.into()), ("digest", digest[..12.min(digest.len())].into()), ("runtime", runtime.display().to_string()), ("log", log.display().to_string())]))) }
        Err(error) => { write_stamp(json!({})); Some(said(notice("mesh.ensure-failed", &[("origin", origin.into()), ("error", error.to_string()), ("minutes", minutes)]))) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
