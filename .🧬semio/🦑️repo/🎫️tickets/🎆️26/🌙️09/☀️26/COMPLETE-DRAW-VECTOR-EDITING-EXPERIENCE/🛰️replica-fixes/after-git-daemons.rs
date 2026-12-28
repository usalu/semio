//! 🧯️ The helper daemons of the repos on this machine: every `git fsmonitor--daemon run` is attributed to the repo it serves by evidence of the daemon itself, its memory is listed under that repo, and an idle daemon above the declared bound is retired through git's own stop after a verified idle check, with a record of why.
//! @see ./🧬️schema/🔣️.json

use crate::fsmonitor;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io, path::{Path, PathBuf}, process::Command, sync::LazyLock};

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

/// 📐️ The declared reaping rule: the check interval, the settle window, the confirmation delay and the grace of a termination, all in milliseconds.
pub fn reaping_milliseconds(key: &str) -> u64 { SCHEMA["Reaping"]["const"][key].as_u64().expect("daemons reaping") }

/// 🏷️ Why a daemon is reaped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reap { Superseded, Orphan }

impl Reap {
    /// 🔤️ The schema name of the reason.
    pub fn name(self) -> &'static str { match self { Self::Superseded => "superseded", Self::Orphan => "orphan" } }
}

/// 🏷️ Why a group of daemons of one repo is left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defer { Settling, Unverified, Single }

impl Defer {
    /// 🔤️ The schema name of the reason.
    pub fn name(self) -> &'static str { match self { Self::Settling => "settling", Self::Unverified => "unverified", Self::Single => "single" } }
}

/// 🧹️ The judgement over one group: the daemon that stays, the daemons to reap with the reason and why the group is left alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReapPlan { pub keep: Option<u64>, pub reap: Vec<(u64, Reap)>, pub defer: Option<Defer> }

/// ⏱️ The age in milliseconds a `ps -o etime=` text states (`[[dd-]hh:]mm:ss`); `None` when the text is no reading.
pub fn age(etime: &str) -> Option<u64> {
    let text = etime.trim();
    let (days, rest) = match text.split_once('-') { Some((days, rest)) if digits(days) => (days.parse::<u64>().ok()?, rest), Some(_) => return None, None => (0, text) };
    let parts: Vec<&str> = rest.split(':').collect();
    if !parts.iter().all(|part| digits(part)) { return None; }
    let numbers: Vec<u64> = parts.iter().map(|part| part.parse().ok()).collect::<Option<_>>()?;
    let (hours, minutes, seconds) = match numbers.as_slice() { [minutes, seconds] => (0, *minutes, *seconds), [hours, minutes, seconds] => (*hours, *minutes, *seconds), _ => return None };
    Some(1000 * (seconds + 60 * minutes + 3600 * hours + 86400 * days))
}

/// 🧹️ Judges the daemons of one repo (`(pid, age in ms)` each, `None` when unreadable) with git's word whether a daemon runs: a group stays untouched while its newest daemon is younger than `settle_milliseconds` or an age is unreadable; when git says none runs every daemon is an orphan; otherwise the newest (the highest pid among equals) stays and every older one is superseded, and a single daemon stays.
pub fn reap_plan(runs: Option<bool>, daemons: &[(u64, Option<u64>)], settle_milliseconds: u64) -> ReapPlan {
    let idle = |defer| ReapPlan { keep: None, reap: Vec::new(), defer: Some(defer) };
    if runs.is_none() || daemons.iter().any(|daemon| daemon.1.is_none()) { return idle(Defer::Unverified); }
    let mut ordered: Vec<(u64, u64)> = daemons.iter().map(|daemon| (daemon.0, daemon.1.unwrap_or(0))).collect();
    ordered.sort_by(|left, right| left.1.cmp(&right.1).then(right.0.cmp(&left.0)));
    let Some(newest) = ordered.first().copied() else { return idle(Defer::Single) };
    if newest.1 < settle_milliseconds { return idle(Defer::Settling); }
    let mut by_pid: Vec<u64> = ordered.iter().map(|daemon| daemon.0).collect();
    by_pid.sort_unstable();
    if runs == Some(false) { return ReapPlan { keep: None, reap: by_pid.into_iter().map(|pid| (pid, Reap::Orphan)).collect(), defer: None }; }
    if ordered.len() == 1 { return ReapPlan { keep: Some(newest.0), reap: Vec::new(), defer: Some(Defer::Single) }; }
    ReapPlan { keep: Some(newest.0), reap: by_pid.into_iter().filter(|pid| *pid != newest.0).map(|pid| (pid, Reap::Superseded)).collect(), defer: None }
}

/// 🔌️ What the reaping needs of the machine: the daemons with their repo, git's word whether a daemon runs for a repo (`None` when git cannot say), the age of a process, its termination pinned by the age it was judged at, and an abortable sleep.
pub trait ReapPorts {
    /// 🧯️ The helper daemons with the repo each serves.
    fn daemons(&self) -> Result<Vec<Daemon>, String>;
    /// 👂️ Whether git says a daemon runs for the repo.
    fn runs(&self, repo: &str) -> Option<bool>;
    /// ⏱️ The age of a process in milliseconds, `None` when it is gone or unreadable.
    fn age(&self, pid: u64) -> Option<u64>;
    /// ✋️ Ends a process that still has at least `age_ms` (SIGTERM, then SIGKILL after `grace_milliseconds`); true when it is gone afterwards.
    fn terminate(&self, pid: u64, age_ms: u64, grace_milliseconds: u64) -> bool;
    /// 💤️ Sleeps `milliseconds`, returning early when `cancelled` says so.
    fn sleep(&self, milliseconds: u64, cancelled: &dyn Fn() -> bool);
}

/// 📋️ What one reaping pass did: the daemons it ended with the reason, the ones that survived and the groups it left alone.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ReapPass { pub reaped: Vec<(String, u64, Reap)>, pub failed: Vec<(String, u64)>, pub deferred: Vec<(String, Defer)> }

/// 🧹️ Ends the daemons that do not serve and the ones git started twice for one repo (`reap_plan` per repo; a daemon whose repo is unknown is never touched); an orphan verdict is confirmed after `confirm_milliseconds` with fresh readings.
pub fn reap(ports: &dyn ReapPorts, settle_milliseconds: u64, confirm_milliseconds: u64, grace_milliseconds: u64, cancelled: &dyn Fn() -> bool) -> ReapPass {
    let mut pass = ReapPass::default();
    let mut groups: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for daemon in ports.daemons().unwrap_or_default() { if let Some(repo) = daemon.repo { groups.entry(repo).or_default().push(daemon.pid); } }
    let read = |pids: &[u64], repo: &str| -> (Option<bool>, Vec<(u64, Option<u64>)>) { (ports.runs(repo), pids.iter().map(|pid| (*pid, ports.age(*pid))).collect()) };
    for (repo, pids) in groups {
        if cancelled() { return pass; }
        let (mut runs, mut ages) = read(&pids, &repo);
        let mut plan = reap_plan(runs, &ages, settle_milliseconds);
        if plan.reap.iter().any(|(_, reason)| *reason == Reap::Orphan) {
            ports.sleep(confirm_milliseconds, cancelled);
            if cancelled() { return pass; }
            (runs, ages) = read(&pids, &repo);
            plan = reap_plan(runs, &ages, settle_milliseconds);
        }
        if let Some(defer) = plan.defer { pass.deferred.push((repo.clone(), defer)); }
        for (pid, reason) in plan.reap {
            if cancelled() { return pass; }
            let Some(age_ms) = ages.iter().find(|row| row.0 == pid).and_then(|row| row.1) else { continue };
            if ports.terminate(pid, age_ms, grace_milliseconds) { pass.reaped.push((repo.clone(), pid, reason)); } else { pass.failed.push((repo.clone(), pid)); }
        }
    }
    pass.reaped.sort_by_key(|row| row.1);
    pass.failed.sort_by_key(|row| row.1);
    pass
}

/// 🖥️ The reaping ports of this machine (macOS and Linux; on Windows no age is readable and nothing is reaped): `ps` and `lsof` for the census (a socket named relative to its directory falls back to the first numbered directory the daemon holds, when it holds a `.git`), git's own `fsmonitor--daemon status`, `ps -o etime=` for the age and `kill` for the termination.
pub struct SystemReapPorts;

fn output(program: &str, arguments: &[&str]) -> Option<String> {
    let done = Command::new(program).args(arguments).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok()?;
    done.status.success().then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

fn real(path: &str) -> String { fs::canonicalize(path).map_or_else(|_| path.to_owned(), |found| found.to_string_lossy().into_owned()) }

impl ReapPorts for SystemReapPorts {
    fn daemons(&self) -> Result<Vec<Daemon>, String> {
        if cfg!(windows) { return Ok(Vec::new()); }
        let listing = output("ps", &["-axo", "pid=,command="]).ok_or("ps failed")?;
        Ok(fsmonitor::pids(&listing).into_iter().map(|pid| {
            let id = pid.to_string();
            let socket = output("lsof", &["-a", "-p", &id, "-U", "-Fn"]).and_then(|text| fsmonitor::worktree_of(&text)).map(|path| real(&path));
            let repo = socket.or_else(|| output("lsof", &["-a", "-p", &id, "-Fftn"]).and_then(|text| fsmonitor::worktree_of_dirs(&text)).filter(|path| Path::new(path).join(".git").exists()).map(|path| real(&path)));
            Daemon { pid, repo, bytes: None }
        }).collect())
    }
    fn runs(&self, repo: &str) -> Option<bool> {
        Command::new("git").args(["-C", repo, "fsmonitor--daemon", "status"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().ok().map(|status| status.success())
    }
    fn age(&self, pid: u64) -> Option<u64> {
        if cfg!(windows) { return None; }
        output("ps", &["-o", "etime=", "-p", &pid.to_string()]).and_then(|text| age(&text))
    }
    fn terminate(&self, pid: u64, age_ms: u64, grace_milliseconds: u64) -> bool {
        let Some(current) = self.age(pid) else { return true };
        if current < age_ms { return false; }
        let signal = |name: &str| Command::new("kill").args([name, &pid.to_string()]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok();
        let gone = |until: u64| { let mut waited = 0; loop { if self.age(pid).is_none() { return true; } if waited >= until { return false; } std::thread::sleep(std::time::Duration::from_millis(100)); waited += 100; } };
        if !signal("-TERM") { return self.age(pid).is_none(); }
        if gone(grace_milliseconds) { return true; }
        if !signal("-KILL") { return self.age(pid).is_none(); }
        gone(2000)
    }
    fn sleep(&self, milliseconds: u64, cancelled: &dyn Fn() -> bool) {
        let mut waited = 0;
        while waited < milliseconds && !cancelled() { std::thread::sleep(std::time::Duration::from_millis(100.min(milliseconds - waited))); waited += 100; }
    }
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
