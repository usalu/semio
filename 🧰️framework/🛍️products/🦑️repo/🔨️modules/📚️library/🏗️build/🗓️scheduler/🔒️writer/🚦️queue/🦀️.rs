//! 🚦️ Holder record and first-come wait queue of the scheduler lock: the same rules and files as the TypeScript store.

use super::super::{number, policy, store_protocol, text, warden_pause};
use super::physical::PhysicalLock;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct Holder { pub pid: u64, pub operation: String, pub command: String, pub since: u64, pub heartbeat: u64, pub alive: bool, pub token: String }

pub struct Decision { pub action: &'static str, pub key: Option<&'static str>, pub values: Value }

/// 🚨️ A live holder that has shown no sign of life for longer than the silence bound; it is never stopped.
#[derive(Debug)]
pub(crate) struct Silent { pub(crate) values: Value }

impl std::fmt::Display for Silent {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(formatter, "scheduler lock holder silent: {}", self.values) }
}
impl std::error::Error for Silent {}

static PROBES: LazyLock<Mutex<HashMap<u64, (Instant, Option<String>)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static COMMAND: LazyLock<String> = LazyLock::new(|| {
    let rule = store_protocol();
    let words: Vec<String> = std::env::args().skip(1).take(number(&rule["commandWords"]) as usize).collect();
    words.join(" ").chars().take(number(&rule["commandLength"]) as usize).collect()
});
static COUNTER: AtomicU64 = AtomicU64::new(0);
static OWN: LazyLock<String> = LazyLock::new(|| start_token(u64::from(std::process::id())).unwrap_or_else(|| "unknown".into()));

/// 🎟️ The scheduler ticket uses the Warden birth token; the lock queue has its own platform token.
pub fn own_start()->Option<&'static str>{
    static TICKET:LazyLock<Option<String>>=LazyLock::new(||ticket_start(u64::from(std::process::id())));
    TICKET.as_deref()
}

fn ticket_start(pid:u64)->Option<String>{
    #[cfg(any(target_os="macos",target_os="linux"))]
    {
        let locale=if cfg!(target_os="macos"){"en_US.UTF-8"}else{"C.UTF-8"};
        let output=Command::new("ps").env("LC_ALL",locale).args(["-o","lstart=","-p",&pid.to_string()]).output().ok()?;
        let token=std::str::from_utf8(&output.stdout).ok()?.trim();
        (output.status.success()&&!token.is_empty()).then(||token.to_owned())
    }
    #[cfg(windows)]
    { semio_framework_process_identity::observe(pid).map(|owner|owner.start_ms.to_string()) }
    #[cfg(not(any(target_os="macos",target_os="linux",windows)))]
    { let _=pid; None }
}

pub fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

fn start_token(pid: u64) -> Option<String> {
    if cfg!(target_os = "linux") {
        return match fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => Some(stat.rsplit_once(')').and_then(|(_, rest)| rest.split_whitespace().nth(19)).unwrap_or("unknown").to_owned()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(_) => Some("unknown".into()),
        };
    }
    let mut command = if cfg!(windows) {
        let mut command = Command::new("powershell");
        command.args(["-NoProfile", "-Command", &format!("(Get-Process -Id {pid}).StartTime.ToFileTimeUtc()")]);
        command
    } else {
        let mut command = Command::new("ps");
        command.args(["-o", "lstart=", "-p", &pid.to_string()]).env("LC_ALL", "C");
        command
    };
    let Ok(output) = command.output() else { return Some("unknown".into()); };
    let token = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!token.is_empty()).then_some(token)
}

fn probe(pid: u64) -> Option<String> {
    let mut probes = PROBES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((at, token)) = probes.get(&pid) {
        if at.elapsed() < Duration::from_millis(number(&store_protocol()["probeTtlMs"])) { return token.clone(); }
    }
    let token = start_token(pid);
    probes.insert(pid, (Instant::now(), token.clone()));
    token
}

/// 🧬️ Whether the process a record names is still the same process: no process is dead, a different start token is a reused pid.
pub fn owner_alive(record: &str, probe: Option<&str>) -> bool {
    probe.is_some_and(|token| token == record || token == "unknown" || record == "unknown")
}

fn alive(pid: u64, token: &str) -> bool {
    (pid == u64::from(std::process::id()) && token == *OWN) || owner_alive(token, probe(pid).as_deref())
}

/// 🚶️ First come, first served: the names to drop (dead waiters) and the position of `own` among the living ones.
pub fn plan_queue(entries: &[(String, bool)], own: &str) -> (Vec<String>, usize) {
    let mut sorted = entries.to_vec();
    sorted.sort();
    let drop = sorted.iter().filter(|(name, alive)| !alive && name != own).map(|(name, _)| name.clone()).collect();
    let position = sorted.iter().filter(|(name, alive)| *alive || name == own).position(|(name, _)| name == own).map_or(0, |index| index + 1);
    (drop, position)
}

/// ⚖️ What a waiter does after it tried the lock: take it (reclaiming a record a dead holder left), wait with a progress line, or report a live holder that is silent.
pub fn decide(now: u64, silence: u64, locked: bool, position: usize, holder: Option<&Holder>, pause: Option<warden_pause::Pause>) -> Decision {
    let mut values = json!({
        "pid": holder.map_or(json!("?"), |row| json!(row.pid)),
        "operation": holder.map_or("?", |row| row.operation.as_str()),
        "command": holder.map_or("?", |row| row.command.as_str()),
        "seconds": holder.map_or(0, |row| now.saturating_sub(row.since) / 1000),
        "position": position,
    });
    if locked { return Decision { action: "take", key: holder.map(|_| "lockReclaimed"), values }; }
    if let Some(row) = holder.filter(|row| row.alive) {
        let elapsed = warden_pause::elapsed(row.heartbeat, now, silence.saturating_add(1), pause);
        if elapsed > silence {
            values["seconds"] = json!(elapsed / 1000);
            return Decision { action: "silent", key: Some("lockHolderSilent"), values };
        }
    }
    Decision { action: "wait", key: Some(if holder.is_some() { "lockWaiting" } else { "lockWaitingNoHolder" }), values }
}

fn read_holder(directory: &Path) -> Option<Holder> {
    let row: Value = serde_json::from_slice(&fs::read(directory.join(text(&store_protocol()["holder"]))).ok()?).ok()?;
    let (pid, token) = (row["pid"].as_u64()?, row["token"].as_str()?);
    Some(Holder { pid, operation: row["operation"].as_str()?.to_owned(), command: row["command"].as_str()?.to_owned(), since: row["since"].as_u64()?, heartbeat: row["heartbeat"].as_u64()?, alive: alive(pid, token), token: token.to_owned() })
}

fn publish(path: &Path, row: &Value) -> io::Result<()> {
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, serde_json::to_vec(row)?)?;
    fs::rename(&temporary, path)
}

fn list(directory: &Path) -> io::Result<Vec<(String, bool)>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(directory.join(text(&store_protocol()["queue"])))? {
        let name = item?.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") { continue; }
        match fs::read(directory.join(text(&store_protocol()["queue"])).join(&name)) {
            Ok(bytes) => {
                let row: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                entries.push((name, row["pid"].as_u64().zip(row["token"].as_str()).is_some_and(|(pid, token)| alive(pid, token))));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => entries.push((name, false)),
        }
    }
    Ok(entries)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn queued_ticket_owners(directory: &Path) -> std::collections::HashSet<u64> {
    let Ok(entries) = fs::read_dir(directory.join(text(&store_protocol()["queue"]))) else { return Default::default(); };
    entries.filter_map(|entry| {
        let entry = entry.ok()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") { return None; }
        let pid = name.split("-").nth(1)?.parse::<u64>().ok()?;
        let row: Value = serde_json::from_slice(&fs::read(entry.path()).ok()?).ok()?;
        let token = row["token"].as_str()?;
        (row["pid"].as_u64() == Some(pid) && token != "unknown" && probe(pid).as_deref() == Some(token)).then_some(pid)
    }).collect()
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn queued_ticket_owners(_: &Path) -> std::collections::HashSet<u64> { Default::default() }

pub fn ticket_owner(queued: &std::collections::HashSet<u64>, subject: &Value) -> super::super::tick::Owner {
    use super::super::tick::Owner;
    let Some(pid) = subject["pid"].as_u64().filter(|pid| *pid > 0 && *pid <= u32::MAX as u64) else { return Owner::Unknown; };
    let Some(expected) = subject["start"].as_str().filter(|start| !start.is_empty()) else { return Owner::Unknown; };
    let classify=|actual:&str|{
        if actual!=expected{Owner::Gone}else if queued.contains(&pid){Owner::Queued}else if pid!=u64::from(std::process::id())&&process_stopped(pid){Owner::Stopped}else{Owner::Alive}
    };
    if pid==u64::from(std::process::id()){return own_start().map_or(Owner::Unknown,classify);}
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
        if pid > i32::MAX as u64 { return Owner::Unknown; }
        if unsafe { kill(pid as i32, 0) } != 0 {
            match io::Error::last_os_error().raw_os_error() { Some(3) => return Owner::Gone, Some(1) => {}, _ => return Owner::Unknown }
        }
    }
    ticket_start(pid).as_deref().map_or(Owner::Unknown,classify)
}

/// ⏸️ Whether the kernel reports the process as stopped (a Warden suspension): a stopped process cannot heartbeat, so its silence is not death.
fn process_stopped(pid:u64)->bool{
    #[cfg(any(target_os="macos",target_os="linux"))]
    {
        let locale=if cfg!(target_os="macos"){"en_US.UTF-8"}else{"C.UTF-8"};
        Command::new("ps").env("LC_ALL",locale).args(["-o","state=","-p",&pid.to_string()]).output()
            .is_ok_and(|output|output.status.success()&&output.stdout.trim_ascii_start().starts_with(b"T"))
    }
    #[cfg(not(any(target_os="macos",target_os="linux")))]
    { let _=pid; false }
}

fn leave(directory: &Path, name: &str) { let _ = fs::remove_file(directory.join(text(&store_protocol()["queue"])).join(name)); }

pub struct Entry<'a> { directory: &'a Path, name: String }

impl<'a> Entry<'a> {
    pub fn join(directory: &'a Path, operation: &str) -> io::Result<Self> {
        fs::create_dir_all(directory.join(text(&store_protocol()["queue"])))?;
        let pid = u64::from(std::process::id());
        let name = format!("{:013}-{:010}-{:06}.json", now_ms(), pid, COUNTER.fetch_add(1, Ordering::Relaxed));
        publish(&directory.join(text(&store_protocol()["queue"])).join(&name), &json!({"pid":pid,"token":*OWN,"operation":operation,"command":*COMMAND}))?;
        Ok(Self { directory, name })
    }
}

impl Drop for Entry<'_> { fn drop(&mut self) { leave(self.directory, &self.name); } }

/// 🪪️ The holder record of this process while it holds the lock; dropping it removes the record.
pub(super) struct Held<'a> { directory: &'a Path, since: u64, operation: String }

impl Held<'_> {
    pub(super) fn beat(&self) -> io::Result<()> { write_holder(self.directory, &self.operation, self.since, now_ms()) }
}

impl Drop for Held<'_> { fn drop(&mut self) { let _ = fs::remove_file(self.directory.join(text(&store_protocol()["holder"]))); } }

fn write_holder(directory: &Path, operation: &str, since: u64, heartbeat: u64) -> io::Result<()> {
    publish(&directory.join(text(&store_protocol()["holder"])), &json!({"pid":std::process::id(),"token":*OWN,"operation":operation,"command":*COMMAND,"since":since,"heartbeat":heartbeat}))
}

/// 🧑‍🤝‍🧑️ Waits in line, cancellable and without a time limit, until this process holds `lock`; samples the host (outside the lock) once first in line and reports the wait.
pub(super) fn wait_turn<'a>(directory: &'a Path, lock: &PhysicalLock, operation: &str, check: &mut dyn FnMut() -> io::Result<()>,
    sample: &mut dyn FnMut() -> io::Result<()>, waiting: &mut dyn FnMut(&str, &Value), pause_for: &impl Fn(u64, u64) -> Option<warden_pause::Pause>) -> io::Result<Held<'a>> {
    let rule = store_protocol();
    let silence = number(&policy()["heartbeatTimeoutMs"]) / number(&rule["holderSilenceDivisor"]).max(1);
    let entry = Entry::join(directory, operation)?;
    let (mut sampled, mut reported, mut previous) = (None::<Instant>, None::<Instant>, 0);
    let joined = Instant::now();
    loop {
        check()?;
        let (dead, position) = plan_queue(&list(directory)?, &entry.name);
        for name in &dead { leave(directory, name); }
        let mut locked = false;
        if position == 1 {
            if sampled.is_none_or(|at| at.elapsed() >= Duration::from_millis(number(&policy()["pollMs"]))) {
                sample()?;
                sampled = Some(Instant::now());
                check()?;
            }
            locked = lock.try_take(super::physical::PhysicalLockMode::Exclusive)?;
        }
        let at = now_ms();
        let holder = read_holder(directory);
        let pause = holder.as_ref().filter(|row| cfg!(any(target_os = "linux", target_os = "macos"))
            && !locked && row.alive && at.saturating_sub(row.heartbeat) > silence
            && row.token != "unknown" && start_token(row.pid).as_deref() == Some(row.token.as_str()))
            .and_then(|row| pause_for(row.pid, at));
        let decision = decide(at, silence, locked, position, holder.as_ref(), pause);
        match decision.action {
            "silent" => return Err(io::Error::new(io::ErrorKind::TimedOut, Silent { values: decision.values })),
            "take" => {
                check()?;
                if let Some(key) = decision.key { waiting(key, &decision.values); }
                write_holder(directory, operation, at, at)?;
                return Ok(Held { directory, since: at, operation: operation.to_owned() });
            }
            _ => {
                let grace = Duration::from_millis(number(&rule["lockProgressMs"]));
                if joined.elapsed() >= grace && (position != previous || reported.is_none_or(|last| last.elapsed() >= grace)) {
                    previous = position;
                    reported = Some(Instant::now());
                    waiting(decision.key.expect("wait decision has a message"), &decision.values);
                }
                let step = number(&rule["lockPollMs"]).saturating_mul(position.max(1) as u64).min(number(&rule["lockPollMaxMs"]));
                std::thread::sleep(Duration::from_millis(step));
            }
        }
    }
}
