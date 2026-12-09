//! 🧯️ The helper daemons of the repos on this machine: every `git fsmonitor--daemon run` is attributed to the repo it serves by evidence of the daemon itself, its memory is listed under that repo, and an idle daemon above the declared bound is retired through git's own stop after a verified idle check, with a record of why.
//! @see ./🧬️schema/🔣️.json

use crate::fsmonitor;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io, path::{Path, PathBuf}, sync::LazyLock};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("daemons schema")["definitions"].clone());

fn bound_of(key: &str) -> u64 { SCHEMA["Bounds"]["const"][key].as_u64().expect("daemons bound") }

/// 📐️ The declared memory bound of a helper daemon in bytes.
pub fn maximum_bytes() -> u64 { bound_of("maximumBytes") }

/// 📐️ The declared idle window in milliseconds.
pub fn idle_window_milliseconds() -> u64 { bound_of("idleWindowMilliseconds") }

/// 🗣️ The languages of the status lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { En, De }

/// 🧯️ One helper daemon: its process id, the repo it serves and the bytes it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Daemon { pub pid: u64, pub repo: Option<String>, pub bytes: Option<u64> }

/// 😴️ What one reading of a daemon process says: whether it sleeps and the processor time it has used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Activity { pub sleeping: bool, pub cpu_milliseconds: u64 }

/// 🔬️ One idle-check reading: the clients of the socket and the activity, `None` where a part could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sample { pub clients: Option<u64>, pub activity: Option<Activity> }

/// 🧾️ One retirement of a helper daemon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retirement { pub at_ms: u64, pub repo: String, pub pid: u64, pub bytes: u64, pub bound_bytes: u64, pub idle_ms: u64, pub reason: String }

impl Retirement {
    /// 🧾️ The record row as JSON, in the key order of the TypeScript twin.
    pub fn to_value(&self) -> Value { json!({"atMs": self.at_ms, "kind": "git-fsmonitor", "repo": self.repo, "pid": self.pid, "bytes": self.bytes, "boundBytes": self.bound_bytes, "idleMs": self.idle_ms, "reason": self.reason}) }
}

/// 🏷️ The verdict of an idle check or the reason a daemon was kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep { Unattributed, NotRunning, Client, Busy, Unverified }

impl Keep {
    /// 🔤️ The schema name of the reason.
    pub fn name(self) -> &'static str { match self { Self::Unattributed => "unattributed", Self::NotRunning => "not-running", Self::Client => "client", Self::Busy => "busy", Self::Unverified => "unverified" } }
}

/// 📋️ What one retirement pass found.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Pass { pub retired: Vec<Retirement>, pub kept: Vec<(u64, Option<String>, Keep)> }

/// 🔌️ What the daemons need of the machine.
pub trait Ports {
    /// 🧯️ The helper daemons with repo and bytes.
    fn daemons(&self) -> Result<Vec<Daemon>, String>;
    /// 🔬️ One sample of a daemon that has a repo.
    fn sample(&self, pid: u64, repo: &str) -> Result<Sample, String>;
    /// 👂️ Whether git says a daemon runs for the repo.
    fn runs(&self, repo: &str) -> bool;
    /// ✋️ Git's stop of the daemon of a repo.
    fn stop(&self, repo: &str) -> Result<bool, String>;
    /// ⏰️ The wall clock in epoch milliseconds.
    fn now(&self) -> u64;
    /// 💤️ Sleeps `milliseconds`, returning early when `cancelled` says so.
    fn sleep(&self, milliseconds: u64, cancelled: &dyn Fn() -> bool);
}

/// 👥️ The clients that hold a connection to the socket of a daemon, from `lsof -a -p <pid> -U -Fn`; `None` when the listener is not listed.
pub fn clients(lsof: &str) -> Option<u64> {
    const SUFFIX: &str = "/.git/fsmonitor--daemon.ipc";
    let paths = lsof.lines().filter(|line| line.starts_with("n/") && line.ends_with(SUFFIX)).count() as u64;
    (paths > 0).then(|| paths - 1)
}

fn digits(text: &str) -> bool { !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) }

fn seconds_of(text: &str) -> Option<f64> {
    let (whole, fraction) = text.split_once('.').map_or((text, None), |(whole, fraction)| (whole, Some(fraction)));
    if !digits(whole) || fraction.is_some_and(|fraction| !digits(fraction)) { return None; }
    text.parse().ok()
}

/// 😴️ The state and total processor time of a process, from `ps -o stat=,time= -p <pid>`; `None` when the text is no reading.
pub fn activity(ps: &str) -> Option<Activity> {
    let mut words = ps.split_whitespace();
    let (state, time) = (words.next()?, words.next()?);
    if words.next().is_some() { return None; }
    let (days, rest) = match time.split_once('-') { Some((days, rest)) if digits(days) => (days.parse::<f64>().ok()?, rest), Some(_) => return None, None => (0.0, time) };
    let parts: Vec<&str> = rest.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [minutes, seconds] => (0.0, *minutes, *seconds),
        [hours, minutes, seconds] if digits(hours) => (hours.parse::<f64>().ok()?, *minutes, *seconds),
        _ => return None,
    };
    if !digits(minutes) { return None; }
    let total = 1000.0 * (seconds_of(seconds)? + 60.0 * minutes.parse::<f64>().ok()? + 3600.0 * hours + 86400.0 * days);
    Some(Activity { sleeping: state.starts_with(['S', 'I']), cpu_milliseconds: total.round() as u64 })
}

/// 🔎️ The verdict of one idle check over its two readings: `client`, `unverified`, `busy` or `idle` (`None`).
pub fn idle_verdict(before: Sample, after: Sample) -> Option<Keep> {
    let samples = [before, after];
    if samples.iter().any(|sample| sample.clients.unwrap_or(0) > 0) { return Some(Keep::Client); }
    if samples.iter().any(|sample| sample.clients.is_none() || sample.activity.is_none()) { return Some(Keep::Unverified); }
    let (first, second) = (before.activity?, after.activity?);
    if first.sleeping && second.sleeping && second.cpu_milliseconds == first.cpu_milliseconds { None } else { Some(Keep::Busy) }
}

/// 🔬️ One sample from the texts of `lsof -a -p <pid> -U -Fn` and `ps -o stat=,time=`.
pub fn sample_from_texts(sockets: Option<&str>, activity_text: Option<&str>) -> Sample { Sample { clients: sockets.and_then(clients), activity: activity_text.and_then(activity) } }

fn sample_of(ports: &dyn Ports, pid: u64, repo: &str) -> Sample { ports.sample(pid, repo).unwrap_or_default() }

/// 🧯️ Lists the helper daemons of the machine, the largest first; empty when the listing fails.
pub fn census(ports: &dyn Ports) -> Vec<Daemon> {
    let mut found = ports.daemons().unwrap_or_default();
    found.sort_by(|left, right| right.bytes.map_or(-1, |bytes| bytes as i128).cmp(&left.bytes.map_or(-1, |bytes| bytes as i128)).then(left.pid.cmp(&right.pid)));
    found
}

/// ✋️ Retires the idle helper daemons above `maximum` bytes through git's stop: only when git reports the daemon running, no client holds its socket, it sleeps and used no processor time over `window_milliseconds`, and no client holds its socket right before the stop. Never kills a process, ends without a stop when `cancelled` says so.
pub fn retire_idle(maximum: u64, window_milliseconds: u64, ports: &dyn Ports, record: &dyn Fn(&Retirement) -> io::Result<()>, cancelled: &dyn Fn() -> bool) -> Pass {
    let mut pass = Pass::default();
    for daemon in census(ports).into_iter().filter(|daemon| daemon.bytes.is_some_and(|bytes| bytes > maximum)) {
        let mut keep = |reason: Keep| pass.kept.push((daemon.pid, daemon.repo.clone(), reason));
        let Some(repo) = daemon.repo.clone() else { keep(Keep::Unattributed); continue };
        if !ports.runs(&repo) { keep(Keep::NotRunning); continue; }
        let before = sample_of(ports, daemon.pid, &repo);
        if before.clients.unwrap_or(0) > 0 { keep(Keep::Client); continue; }
        ports.sleep(window_milliseconds, cancelled);
        if cancelled() { return pass; }
        if let Some(reason) = idle_verdict(before, sample_of(ports, daemon.pid, &repo)) { keep(reason); continue; }
        let last = sample_of(ports, daemon.pid, &repo);
        if last.clients != Some(0) { keep(if last.clients.is_none() { Keep::Unverified } else { Keep::Client }); continue; }
        let stopped = ports.stop(&repo).unwrap_or(false);
        let row = Retirement { at_ms: ports.now(), repo, pid: daemon.pid, bytes: daemon.bytes.unwrap_or(0), bound_bytes: maximum, idle_ms: window_milliseconds, reason: (if stopped { "idle-above-bound" } else { "stop-refused" }).to_owned() };
        let _ = record(&row);
        if stopped { pass.retired.push(row); } else { keep(Keep::NotRunning); }
    }
    pass.retired.sort_by_key(|row| row.pid);
    pass.kept.sort_by_key(|row| row.0);
    pass
}

fn integer(value: &Value) -> Option<i64> { value.as_i64().or_else(|| value.as_f64().filter(|number| number.fract() == 0.0 && number.abs() < 9007199254740992.0).map(|number| number as i64)) }

fn count(value: Option<&Value>) -> Option<u64> { value?.as_f64().filter(|number| number.is_finite() && *number >= 0.0).map(|number| number as u64) }

fn windows_normal(path: &str) -> String {
    let slashed = path.replace('/', "\\");
    let bytes = slashed.as_bytes();
    if (bytes.len() == 2 || bytes.len() == 3) && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes.len() == 2 || bytes[2] == b'\\') || slashed == "\\" { slashed } else { slashed.trim_end_matches('\\').to_owned() }
}

fn windows_key(path: &str) -> String { windows_normal(path).to_lowercase() }

fn windows_inside(path: &str, repo: &str) -> bool {
    let (inner, outer) = (windows_key(path), windows_key(repo));
    inner == outer || inner.starts_with(&if outer.ends_with('\\') { outer.clone() } else { format!("{outer}\\") })
}

fn windows_names(command: &str, repo: &str) -> bool {
    let text = command.replace('/', "\\").to_lowercase();
    let outer = windows_key(repo);
    let mut from = 0;
    while let Some(found) = text[from..].find(&outer) {
        let at = from + found;
        let next = text[at + outer.len()..].chars().next();
        if next.is_none_or(|next| !(next.is_ascii_lowercase() || next.is_ascii_digit() || matches!(next, '_' | '.' | '-'))) { return true; }
        from = at + text[at..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

struct Row { pid: u64, command: String, cwd: Option<String>, owner: Option<i64>, cpu: Option<u64>, private: Option<u64>, working: Option<u64>, sleeping: Option<bool> }

/// 🪟️ The typed table of one run of the Windows collector: the daemons with the repo each serves and its bytes, and the sample of each daemon that has a repo.
pub fn windows_table(text: &str) -> (Vec<Daemon>, BTreeMap<u64, Sample>) {
    let Ok(parsed) = serde_json::from_str::<Value>(text) else { return (Vec::new(), BTreeMap::new()) };
    let source: Vec<&Value> = match parsed.get("git") { Some(Value::Array(list)) => list.iter().collect(), Some(Value::Null) | None => Vec::new(), Some(single) => vec![single] };
    let rows: Vec<Row> = source.into_iter().filter_map(|item| {
        let pid = integer(item.get("pid")?).filter(|pid| *pid >= 2)?;
        let command = item.get("command")?.as_str()?.to_owned();
        Some(Row { pid: pid as u64, command, cwd: item.get("cwd").and_then(Value::as_str).filter(|cwd| !cwd.is_empty()).map(str::to_owned), owner: item.get("owner").and_then(integer), cpu: count(item.get("cpuMilliseconds")), private: count(item.get("privateBytes")), working: count(item.get("workingSetBytes")), sleeping: item.get("sleeping").and_then(Value::as_bool) })
    }).collect();
    let listing = rows.iter().map(|row| format!("{} {}", row.pid, row.command)).collect::<Vec<_>>().join("\n");
    let pids = fsmonitor::pids(&listing);
    let others: Vec<&Row> = rows.iter().filter(|row| !pids.contains(&row.pid)).collect();
    let (mut daemons, mut samples) = (Vec::new(), BTreeMap::new());
    for row in rows.iter().filter(|row| pids.contains(&row.pid)) {
        let repo = row.cwd.as_ref().filter(|_| row.owner == Some(row.pid as i64)).map(|cwd| windows_normal(cwd));
        daemons.push(Daemon { pid: row.pid, repo: repo.clone(), bytes: row.private.or(row.working) });
        let Some(repo) = repo else { continue };
        let known = others.iter().filter(|other| other.cwd.as_ref().is_some_and(|cwd| windows_inside(cwd, &repo)) || windows_names(&other.command, &repo)).count() as u64;
        let unknown = others.iter().any(|other| other.cwd.is_none() && !windows_names(&other.command, &repo));
        let activity = row.sleeping.zip(row.cpu).map(|(sleeping, cpu_milliseconds)| Activity { sleeping, cpu_milliseconds });
        samples.insert(row.pid, Sample { clients: if known > 0 { Some(known) } else if unknown { None } else { Some(0) }, activity });
    }
    (daemons, samples)
}

fn record_path(directory: &Path) -> PathBuf { directory.join("helpers").join(SCHEMA["Bounds"]["const"]["recordFile"].as_str().expect("record file")) }

/// 🧾️ The retirement a record row states, projected to the declared fields; `None` when a field is missing or has the wrong type.
pub fn retirement_of(value: &Value) -> Option<Retirement> {
    let int = |key: &str, minimum: i64| value.get(key).and_then(integer).filter(|number| *number >= minimum).map(|number| number as u64);
    if value.get("kind")?.as_str()? != "git-fsmonitor" { return None; }
    let repo = value.get("repo")?.as_str().filter(|repo| !repo.is_empty())?.to_owned();
    let reason = value.get("reason")?.as_str().filter(|reason| SCHEMA["Reasons"]["enum"].as_array().is_some_and(|names| names.iter().any(|name| name == reason)))?.to_owned();
    Some(Retirement { at_ms: int("atMs", 0)?, repo, pid: int("pid", 2)?, bytes: int("bytes", 0)?, bound_bytes: int("boundBytes", 0)?, idle_ms: int("idleMs", 0)?, reason })
}

/// 📖️ Reads the record of retirements under `directory`, oldest first; a missing or damaged row is skipped.
pub fn read_retirements(directory: &Path) -> Vec<Retirement> {
    fs::read_to_string(record_path(directory)).unwrap_or_default().lines().filter(|line| !line.is_empty()).filter_map(|line| retirement_of(&serde_json::from_str(line).ok()?)).collect()
}

/// 🧾️ Appends one retirement to the record under `directory`, keeping the last `recordLimit` rows; the file is replaced atomically.
pub fn record_retirement(directory: &Path, row: &Retirement) -> io::Result<()> {
    let path = record_path(directory);
    let mut rows = read_retirements(directory);
    rows.push(row.clone());
    let keep = bound_of("recordLimit") as usize;
    let rows = &rows[rows.len().saturating_sub(keep)..];
    fs::create_dir_all(directory.join("helpers"))?;
    let temporary = path.with_extension(format!("jsonl.{}.tmp", std::process::id()));
    fs::write(&temporary, rows.iter().map(|item| item.to_value().to_string() + "\n").collect::<String>())?;
    fs::rename(temporary, path)
}

/// 📏️ Says a byte count as the capacity status does: tenths of gigabytes from one gigabyte up, else whole megabytes, rounded half up on exact integers.
pub fn memory_text(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        let tenths = (u128::from(bytes) * 20 + 1_073_741_824) / 2_147_483_648;
        return format!("{}.{} GB", tenths / 10, tenths % 10);
    }
    format!("{} MB", (bytes + 524_288) / 1_048_576)
}

fn fill(text: &str, values: &[(&str, String)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        match rest.find('}') {
            Some(close) if rest[1..close].bytes().all(|byte| byte.is_ascii_lowercase()) && values.iter().any(|(key, _)| *key == &rest[1..close]) => { out.push_str(&values.iter().find(|(key, _)| *key == &rest[1..close]).map_or("", |(_, value)| value.as_str()).to_owned()); rest = &rest[close + 1..]; }
            _ => { out.push('{'); rest = &rest[1..]; }
        }
    }
    out + rest
}

fn texts(language: Language) -> &'static Value { &SCHEMA["Messages"]["const"][match language { Language::En => "en", Language::De => "de" }] }

/// 🗣️ Says one helper daemon in the chosen language.
pub fn format_daemon(language: Language, daemon: &Daemon) -> String {
    let words = texts(language);
    let memory = daemon.bytes.map_or_else(|| "?".to_owned(), memory_text);
    fill(words[if daemon.repo.is_some() { "daemon" } else { "unattributed" }].as_str().unwrap_or(""), &[("repo", daemon.repo.clone().unwrap_or_default()), ("memory", memory), ("pid", daemon.pid.to_string())])
}

/// 🗣️ Says one retirement in the chosen language.
pub fn format_retirement(language: Language, row: &Retirement) -> String {
    let words = texts(language);
    let reason = words["reasons"][row.reason.as_str()].as_str().unwrap_or("").to_owned();
    fill(words["retired"].as_str().unwrap_or(""), &[("repo", row.repo.clone()), ("memory", memory_text(row.bytes)), ("bound", memory_text(row.bound_bytes)), ("idle", ((row.idle_ms as f64 / 1000.0).round() as u64).to_string()), ("reason", reason)])
}
