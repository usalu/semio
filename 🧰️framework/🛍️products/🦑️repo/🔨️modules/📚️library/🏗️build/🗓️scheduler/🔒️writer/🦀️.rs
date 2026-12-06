//! 🔒️ Commits a scheduler transition under the same kernel lock as script writers.

use crate::repo_cli::host_capacity;
use semio_framework_physical_lock as physical;
#[path = "📌️priority/🦀️.rs"]
pub(super) mod priority;
#[path = "🚦️queue/🦀️.rs"]
pub(super) mod queue;

use super::{host_budget, memory, number, policy, rank, session_store, store, store_protocol, text, tick, Environment, HOST};
use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Write};
use std::path::Path;

fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "Original scheduler state required") }

fn durable_replace(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let nonce = RandomState::new().hash_one(std::process::id());
    let temporary = target.with_extension(format!("tmp-{nonce:016x}"));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temporary)?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(&temporary, target));
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result?;
    #[cfg(unix)]
    File::open(target.parent().ok_or_else(invalid)?)?.sync_all()?;
    Ok(())
}

fn open_log(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).write(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os = "macos")]
        const NOFOLLOW: i32 = 0x0100;
        #[cfg(all(target_os="linux",target_arch="aarch64"))]
        const NOFOLLOW:i32=0x8000;
        #[cfg(not(any(target_os="macos",all(target_os="linux",target_arch="aarch64"))))]
        const NOFOLLOW:i32=0x20000;
        options.mode(0o600).custom_flags(NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() || !path.symlink_metadata()?.is_file() { return Err(invalid()); }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let opened = file.metadata()?;
        let named = path.symlink_metadata()?;
        if opened.nlink() != 1 || opened.dev() != named.dev() || opened.ino() != named.ino() { return Err(invalid()); }
    }
    Ok(file)
}

fn load_per_core() -> Option<f64> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        unsafe extern "C" { fn getloadavg(loadavg: *mut f64, nelem: i32) -> i32; }
        let mut load = 0.0;
        if unsafe { getloadavg(&mut load, 1) } != 1 || !load.is_finite() { return None; }
        Some(load / std::thread::available_parallelism().ok()?.get() as f64)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    { None }
}

struct Host { budget: u64, available: u64, shedding: bool }

fn host(env: Environment<'_>) -> Option<Host> {
    let (total, available) = memory()?;
    let total = total >> 20;
    let key = text(&HOST["definitions"]["Protocol"]["const"]["totalEnvironment"]);
    let declared = env(key).filter(|value| (4..=9).contains(&value.len()) && !value.starts_with('0') && value.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|value| value.parse::<u64>().ok()).unwrap_or(total);
    let directory = host_capacity::directory(env)?;
    let state = host_capacity::warden_state(&directory, session_store::now());
    let shedding = state.is_some_and(|row| row["hold"] == true && (row["level"] == "danger"
        || row["suspended"].as_array().is_some_and(|processes| !processes.is_empty())));
    Some(Host { budget: host_budget(total)?, available: available.map_or(total, |bytes| (bytes >> 20).min(total.min(declared))), shedding })
}

fn read_pause(env: Environment<'_>, pid: u64, expected_start: Option<&str>, at: u64) -> Option<super::warden_pause::Pause> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let key = text(&HOST["definitions"]["Protocol"]["const"]["directoryEnvironment"]);
        let root = env(key).filter(|path| !path.is_empty()).map(std::path::PathBuf::from)
            .or_else(|| store::cache_base(env).map(|path| path.join("semio/host-capacity")))?;
        super::warden_pause::read(&root, pid, expected_start, at.max(session_store::now()))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    { let _ = (env,pid,expected_start,at); None }
}

fn evaluate<T>(directory:&Path,env:Environment<'_>,host:Host,state:&mut Value,at:u64,written:&mut Vec<Value>,
    body:impl FnOnce(&mut Value,&mut Vec<Value>,u64)->Option<T>)->io::Result<T>{
    let load = load_per_core();
    let queued = queue::queued_ticket_owners(&directory);
    let owners = std::cell::RefCell::new(std::collections::HashMap::new());
    let ticket_owner = |subject: &Value| {
        let Some(key) = subject["pid"].as_u64().zip(subject["start"].as_str()).map(|(pid, start)| (pid, start.to_owned())) else { return tick::Owner::Unknown; };
        if let Some(owner) = owners.borrow().get(&key).copied() { return owner; }
        let owner = queue::ticket_owner(&queued, subject);
        owners.borrow_mut().insert(key, owner);
        owner
    };
    let ticket_pause = |subject: &Value| read_pause(env,subject["pid"].as_u64()?,Some(subject["start"].as_str()?),at);
    tick::apply(policy(), state, written, at, host.budget, host.available, host.shedding, &ticket_pause, &ticket_owner, load).ok_or_else(invalid)?;
    let result = body(state, written, at).ok_or_else(invalid)?;
    tick::apply(policy(), state, written, at, host.budget, host.available, host.shedding, &ticket_pause, &ticket_owner, load).ok_or_else(invalid)?;
    Ok(result)
}

fn optimistic<T>(directory:&Path,env:Environment<'_>,check:&dyn Fn()->io::Result<()>,
    body:impl FnOnce(&mut Value,&mut Vec<Value>,u64)->Option<T>)->io::Result<Option<T>>{
    check()?;
    let Some(host)=host(env) else{return Ok(None);};
    let Some(mut view)=store::load_journal(directory) else{return Ok(None);};
    let mut written=Vec::new();
    let result=evaluate(directory,env,host,&mut view.state,session_store::now(),&mut written,body)?;
    check()?;
    Ok(written.is_empty().then_some(result))
}

pub(super) fn transact<T>(directory: &Path, env: Environment<'_>, operation: &str, mut check: impl FnMut() -> io::Result<()>,
    mut waiting: impl FnMut(&str, &Value),
    body: impl FnOnce(&mut Value, &mut Vec<Value>, u64) -> Option<T>,
    committed: impl FnOnce(&mut T) -> io::Result<()>,
) -> io::Result<T> {
    check()?;
    let directory = std::path::absolute(directory)?;
    fs::create_dir_all(&directory)?;
    let lock = physical::PhysicalLock::open(&directory.join(text(&store_protocol()["lock"])))?;
    let mut sampled = None;
    let held = queue::wait_turn(&directory, &lock, operation, &mut check, &mut || { sampled = Some(host(env).ok_or_else(invalid)?); Ok(()) }, &mut waiting, &|pid,at| read_pause(env,pid,None,at))?;
    let host = sampled.ok_or_else(invalid)?;
    check()?;
    let mut journal = store::load_journal(&directory).ok_or_else(invalid)?;
    let at = session_store::now();
    held.beat()?;
    let mut written = Vec::new();
    let mut result = evaluate(directory.as_path(),env,host,&mut journal.state,at,&mut written,body)?;
    lock.verify()?;
    check()?;
    let path = directory.join(text(&store_protocol()["journal"]));
    if !written.is_empty() {
        let mut bytes = Vec::new();
        if journal.separator { bytes.push(b'\n'); }
        for event in &written {
            journal.sequence = journal.sequence.checked_add(1).ok_or_else(invalid)?;
            serde_json::to_writer(&mut bytes, &json!({"n":journal.sequence,"e":event}))?;
            bytes.push(b'\n');
        }
        let mut log = open_log(&path)?;
        if journal.torn { log.set_len(journal.prefix as u64)?; }
        log.write_all(&bytes)?;
        log.sync_data()?;
    }
    if journal.rows.saturating_add(written.len()) >= number(&policy()["compactEveryEvents"]) as usize {
        let target = directory.join(text(&store_protocol()["checkpoint"]));
        let bytes = serde_json::to_vec(&json!({"n":journal.sequence,"state":journal.state}))?;
        if durable_replace(&target, &bytes).is_ok() {
            if let Ok(log) = open_log(&path) {
                let _ = log.set_len(0).and_then(|()| log.sync_data());
            }
        }
    }
    drop(held);
    drop(lock);
    committed(&mut result)?;
    Ok(result)
}

pub(super) fn cancel(state: &mut Value, events: &mut Vec<Value>, at: u64, ticket: &str) -> Option<bool> {
    let Some(id) = state["ticketJob"][ticket].as_str() else { return Some(false); };
    if state["jobs"][id]["tickets"][ticket]["state"] == "live" {
        tick::record(policy(), state, events, json!({"type":"cancelled","at":at,"ticket":ticket}))?;
    }
    Some(true)
}

pub(super) fn prioritize(state: &mut Value, events: &mut Vec<Value>, at: u64, target: &str, priority: &str) -> Option<Option<String>> {
    if priority != "top" && rank(priority) < rank("background") { return None; }
    let id = state["ticketJob"][target].as_str().or_else(|| state["keyJob"][target].as_str()).map(str::to_owned);
    if let Some(id) = &id {
        let job = &state["jobs"][id];
        let current = if job["top"] == true { "top" } else { text(&job["priority"]) };
        if current != priority { tick::record(policy(), state, events, json!({"type":"prioritized","at":at,"jobId":id,"priority":priority}))?; }
    }
    Some(id)
}

#[path="ticket.rs"]
pub(super) mod ticket;
