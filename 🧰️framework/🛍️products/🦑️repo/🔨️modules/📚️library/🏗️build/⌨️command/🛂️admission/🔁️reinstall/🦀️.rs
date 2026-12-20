//! 🔁 Never makes a caller wait for an install: a `repo` whose contract or schema version the checkout outgrew refuses at once and names why, while one background flight (`repo run repo-mcp:install`, one per machine through the lock of the installation root) replaces it; the flight does not start while another one holds the lock, nor again on a source snapshot whose install already ran, only once the sources changed. A call that finds the installation already activated another generation hands off to it.
//! @see ../🧬️schema/🔁️reinstall.json
//! @see ../🧪️tests/🔁️reinstall/🔣️.json

use semio_framework_repo_installation::{active_installation, installation_root};
use semio_framework_process_owned_child::Observed;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex};

const POLICY_TEXT: &str = include_str!("../🧬️schema/🔁️reinstall.json");
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(POLICY_TEXT).expect("reinstall policy"));

const WAITING: &str = "Waiting for the repo install, {seconds} s elapsed (Ctrl-C cancels). / Warte auf die repo-Installation, {seconds} s vergangen (Strg-C bricht ab).";
const STALLED: &str = "The repo install (process {pid}) has made no progress for {seconds} s: its process tree used no CPU, whatever it prints; it may be stuck, and every caller waits behind it. / Die repo-Installation (Prozess {pid}) macht seit {seconds} s keinen Fortschritt: ihr Prozessbaum hat keine CPU verbraucht, was immer sie ausgibt; sie hängt möglicherweise, und jeder Aufrufer wartet auf sie.";
const QUEUED: &str = "The repo install (process {pid}) has used no CPU for {seconds} s because it waits for machine capacity in the queue of the host capacity gate; it is not stuck. / Die repo-Installation (Prozess {pid}) hat seit {seconds} s keine CPU verbraucht, weil sie in der Warteschlange des Host-Kapazitäts-Gates auf Maschinenkapazität wartet; sie hängt nicht.";
const ANCESTOR: &str = "The repo install is held by process {pid}, which is an ancestor of this call: this call runs inside that install, so waiting for it can never end. It is refused at once; an install must not start another install. / Die repo-Installation wird von Prozess {pid} gehalten, einem Vorfahren dieses Aufrufs: dieser Aufruf läuft innerhalb jener Installation, das Warten darauf könnte nie enden. Er wird sofort abgelehnt; eine Installation darf keine weitere Installation starten.";
const GONE: &str = "The repo install lock is held, but its holder (process {pid}) no longer exists: a process that outlived it keeps the lock. Waiting would never end; it is refused at once. Stop the processes that still run from that install and retry. / Die Sperre der repo-Installation ist belegt, aber ihr Halter (Prozess {pid}) existiert nicht mehr: ein Prozess, der ihn überlebt hat, hält die Sperre. Das Warten würde nie enden; der Aufruf wird sofort abgelehnt. Die noch laufenden Prozesse dieser Installation beenden und erneut versuchen.";
const STUCK: &str = "The repo install (process {pid}) has made no progress for {seconds} s (its process tree used no CPU), so it is stuck; waiting longer is refused. Stop process {pid} and retry. / Die repo-Installation (Prozess {pid}) macht seit {seconds} s keinen Fortschritt (ihr Prozessbaum hat keine CPU verbraucht) und hängt; weiteres Warten wird abgelehnt. Prozess {pid} beenden und erneut versuchen.";
const MOVED: &str = "The installation already activates another repo generation; handing off to it. / Die Installation aktiviert bereits eine andere repo-Generation; Übergabe an sie.";
const FAILED: &str = "The repo install failed ({status}); its last output follows. Fix it and retry, or set {variable}=off for the plain refusal. / Die Installation von repo ist fehlgeschlagen ({status}); ihre letzte Ausgabe folgt. Beheben und erneut versuchen, oder {variable}=off für die einfache Ablehnung.";
const CANCELLED: &str = "The repo install was cancelled. / Die Installation von repo wurde abgebrochen.";
const TIMED_OUT: &str = "Gave up waiting for the repo install after {seconds} s: waited for `repo run repo-mcp:install` to activate a generation other than {generation}, and none was activated. Retry later or run the install yourself. / Das Warten auf die repo-Installation wurde nach {seconds} s aufgegeben: gewartet wurde darauf, dass `repo run repo-mcp:install` eine andere Generation als {generation} aktiviert; keine wurde aktiviert. Später erneut versuchen oder die Installation selbst ausführen.";
const NOT_STARTED: &str = "The repo install could not be started: {reason}. / Die Installation von repo konnte nicht gestartet werden: {reason}.";
const NOT_REEXECUTED: &str = "The new repo could not be started: {reason}. / Das neue repo konnte nicht gestartet werden: {reason}.";
const BACKGROUND_STARTED: &str = "The installed repo does not match the checkout's contract or schema version; this call is served with the contract the installed repo embeds. A reinstall now runs in the background (one per machine; log {log}). / Das installierte repo passt nicht zu Vertrag oder Schemaversion des Checkouts und dieser Aufruf wird mit dem Vertrag bedient, den das installierte repo einbettet. Eine Neuinstallation läuft jetzt im Hintergrund (eine pro Maschine; Protokoll {log}).";
const BACKGROUND_RUNNING: &str = "The installed repo does not match the checkout's contract or schema version; this call is served with the contract the installed repo embeds. A reinstall is already running in the background (log {log}). / Das installierte repo passt nicht zu Vertrag oder Schemaversion des Checkouts und dieser Aufruf wird mit dem Vertrag bedient, den das installierte repo einbettet. Eine Neuinstallation läuft bereits im Hintergrund (Protokoll {log}).";
const BACKGROUND_SETTLED: &str = "The installed repo does not match the checkout's contract or schema version; this call is served with the contract the installed repo embeds. The reinstall for this exact source snapshot already ran ({outcome}; log {log}) and does not start again until the sources change. / Das installierte repo passt nicht zu Vertrag oder Schemaversion des Checkouts und dieser Aufruf wird mit dem Vertrag bedient, den das installierte repo einbettet. Die Neuinstallation für genau diesen Quellstand lief bereits ({outcome}; Protokoll {log}) und startet erst nach einer Änderung der Quellen erneut.";
const BACKGROUND_DEBOUNCED: &str = "The installed repo does not match the checkout's contract or schema version; this call is served with the contract the installed repo embeds. There is at most one automatic reinstall per interval and the last one is too recent (log {log}); flights install code on demand. / Das installierte repo passt nicht zu Vertrag oder Schemaversion des Checkouts und dieser Aufruf wird mit dem Vertrag bedient, den das installierte repo einbettet. Es gibt höchstens eine automatische Neuinstallation pro Zeitraum und die letzte ist zu frisch (Protokoll {log}); Flüge installieren Code auf Abruf.";
const SETTLED_OK: &str = "succeeded / erfolgreich";
const SETTLED_FAILED: &str = "failed / fehlgeschlagen";
#[path = "✈️flight/🦀️.rs"]
mod flight;
#[path = "📜️diagnostics/🦀️.rs"]
mod diagnostics;

const QUIET: &str = "Waiting for a quiet source tree before the install captures it ({path} changed within {seconds} s; a peer's edit may be half done). / Warte auf einen ruhigen Quellbaum, bevor die Installation ihn erfasst ({path} änderte sich innerhalb von {seconds} s; eine Änderung eines Kollegen ist womöglich unfertig).";
const RECAPTURE: &str = "Attempt {attempt} of {maximum}: waiting for the source tree to settle, then capturing it again and rebuilding the affected crates. / Versuch {attempt} von {maximum}: es wird auf einen ruhigen Quellbaum gewartet, dann wird er erneut erfasst und die betroffenen Crates werden neu gebaut.";
const INSTALL_STAGE: &str = "repo install";
const CHANGED: &str = "The compile error is in {file}, a source in flux (still changing: {changing}); gave up after {attempts} recaptures. / Der Compilerfehler liegt in {file}, einer Quelle im Fluss (ändert sich noch: {changing}); nach {attempts} Neuerfassungen aufgegeben.";
const TRANSIENT: &str = "The repo install ended transiently ({status}: preempted for memory or stopped by a signal); running it again in {seconds} s ({attempt} of {maximum}). / Die Installation von repo endete vorübergehend ({status}: für Speicher verdrängt oder durch ein Signal gestoppt); sie läuft in {seconds} s erneut ({attempt} von {maximum}).";
const NO_GENERATION: &str = "none";

fn text(key: &str) -> &'static str { POLICY[key].as_str().expect("reinstall policy text") }
fn number(key: &str) -> u64 { POLICY[key].as_u64().expect("reinstall policy number") }

/// 🏁 What one install run came to; `Installed` carries the binary the call continues in.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome { Installed(PathBuf), Failed(String), Cancelled, TimedOut(String), Refused(String) }

/// 📣 Publishes the original command line to every child of this process (the TypeScript client among them) in the argv variable, so a child that meets a stale binary can re-exec exactly like the native door; an argv already published by an outer process stays.
pub fn publish_argv(args: &[String]) {
    let name = text("argvEnvironment");
    if std::env::var_os(name).is_none() { if let Ok(json) = serde_json::to_string(args) { std::env::set_var(name, json); } }
}

/// 🔢 How many hand-offs this call already went through: the value of the hand-off variable, none when unset or not a number.
pub(super) fn handoffs(env: &dyn Fn(&str) -> Option<String>) -> u64 { env(text("attempted")).and_then(|value| value.parse().ok()).unwrap_or(0) }

/// 🔓 Whether a stale call may reinstall: the opt-out variable is not `off` and the call has not used up its declared hand-offs.
pub(super) fn enabled(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env(text("optOut")).is_none_or(|value| value != text("optOutValue")) && handoffs(env) < number("maximumHandoffs")
}

/// 👁 One look at a waiter of the flight lock: seconds elapsed, the generation the installation activates now, and the caller's cancellation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Observation { pub elapsed: u64, pub active: Option<String>, pub cancelled: bool }

/// 🚦 What the waiter does after one look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step { Wait, Handoff, Cancelled, TimedOut }

/// 🧮 The one rule of a flight waiter: cancellation first; then any generation other than the one the wait began on (the waiter is released the moment an installation completes, whichever process ran it); then the declared maximum.
pub(super) fn step(baseline: &Option<String>, maximum: u64, look: &Observation) -> Step {
    if look.cancelled { return Step::Cancelled; }
    if look.active.is_some() && look.active != *baseline { return Step::Handoff; }
    if look.elapsed >= maximum { Step::TimedOut } else { Step::Wait }
}

/// 🛤 What a call that the installed binary cannot serve does, decided before anything starts: refuse plainly (opted out), follow an installation that already activated another generation, leave the running background flight alone, stay quiet about a source snapshot whose install already ran, or start the one background flight.
#[derive(Debug, PartialEq, Eq)]
enum Route { Off, Handoff(PathBuf), Running, Debounced, Settled { ok: bool }, Start }

#[derive(Clone, Copy, PartialEq, Eq)]
enum HealMode { #[cfg(test)] Follow, Background }

fn initial_route(mode: HealMode, enabled: bool, moved: impl FnOnce() -> Option<PathBuf>) -> Route {
    if !enabled { return Route::Off; }
    if let Some(binary) = moved() { return Route::Handoff(binary); }
    if mode == HealMode::Background { Route::Start } else { Route::Off }
}

/// 🧭 The route of one stale call: a running flight is left alone first (a flight that holds the lock always wins), then at most one automatic reinstall per `automaticMinimumIntervalSeconds` whatever the sources did meanwhile, then a snapshot whose install already ran stays settled however old it is; only a call that passes all three starts, and it never waits.
fn route(enabled: bool, moved: Option<PathBuf>, held: bool, record: Option<&flight::Record>, snapshot: impl FnOnce() -> Option<String>, now: u64) -> Route {
    if !enabled { return Route::Off; }
    if let Some(binary) = moved { return Route::Handoff(binary); }
    if held { return Route::Running; }
    if record.is_some_and(|last| now.saturating_sub(last.at_ms) < number("automaticMinimumIntervalSeconds") * 1000) { return Route::Debounced; }
    let Some(snapshot) = snapshot() else { return Route::Off };
    match record.filter(|last| last.snapshot == snapshot) { Some(last) => Route::Settled { ok: last.ok }, None => Route::Start }
}

/// 🔧 Starts the background flight and returns at once; the real one detaches `repo run repo-mcp:install`, a test supplies a fake.
trait Background { fn start(&mut self) -> Result<(), String>; }

/// 🩹 Acts on a route without waiting: `Some(binary)` is a hand-off, `None` the plain refusal after one line that says which of the three it is (started now, already running, or settled until the sources change); a start that fails is said and refused too.
fn act(route: Route, background: &mut dyn Background, log: &Path, say: &mut dyn FnMut(&str)) -> Option<PathBuf> {
    let log = log.display().to_string();
    match route {
        Route::Off => {}
        Route::Handoff(binary) => { say(MOVED); return Some(binary); }
        Route::Running => say(&BACKGROUND_RUNNING.replace("{log}", &log)),
        Route::Debounced => say(&BACKGROUND_DEBOUNCED.replace("{log}", &log)),
        Route::Settled { ok } => say(&BACKGROUND_SETTLED.replace("{outcome}", if ok { SETTLED_OK } else { SETTLED_FAILED }).replace("{log}", &log)),
        Route::Start => match background.start() { Ok(()) => say(&BACKGROUND_STARTED.replace("{log}", &log)), Err(reason) => say(&NOT_STARTED.replace("{reason}", &reason)) },
    }
    None
}

/// 🧭 Whether the active generation is the one this process runs from.
fn running(own: &Path, frontend: &Path) -> bool {
    match (own.canonicalize(), frontend.canonicalize()) { (Ok(left), Ok(right)) => left == right, _ => own == frontend }
}

/// 🧹 Removes the build mode of the caller from the environment of an install: the install builds its own fixed configuration, so a waiting `repo cargo --configuration=prototype` call that triggered it must not make the install conflict with it.
fn strip_caller_build(command: &mut Command) {
    for name in POLICY["callerBuildEnvironment"].as_array().expect("caller build environment").iter().filter_map(Value::as_str) { command.env_remove(name); }
}

/// 🛠 The command of the background flight: the machine-wide install of the installed binary with the hand-off count at its maximum (so the install never heals itself again) and the install source `heal` (the install takes a newer green generation of the fleet that the checkout's contracts admit before it compiles anything, and never the installed binary it replaces), detached from the caller's terminal, session and signals, with no input.
fn background_command(binary: &Path) -> Command {
    let words: Vec<&str> = POLICY["install"].as_array().expect("install words").iter().filter_map(Value::as_str).collect();
    let mut command = Command::new(binary);
    strip_caller_build(&mut command);
    command.args(&words).env(text("attempted"), number("maximumHandoffs").to_string()).env(text("installSource"), text("installSourceHeal")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    { use std::os::unix::process::CommandExt; command.process_group(0); }
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; command.creation_flags(0x0000_0008 | 0x0000_0200); }
    command
}

/// 🛰 Starts the detached flight whose lock owner drains the child diagnostics.
struct Detached { binary: PathBuf }

impl Background for Detached {
    fn start(&mut self) -> Result<(), String> {
        background_command(&self.binary).spawn().map(drop).map_err(|error| error.to_string())
    }
}

type SharedLog = Arc<Mutex<Option<diagnostics::Log>>>;

fn write_log(log: &SharedLog, bytes: &[u8]) {
    let Ok(mut writer) = log.lock() else { return };
    if writer.as_mut().is_some_and(|writer| writer.write(bytes).is_err()) { *writer = None; }
}

fn install_note(log: Option<&SharedLog>, line: &str) {
    if let Some(log) = log { write_log(log, format!("{line}\n").as_bytes()); }
    else { eprintln!("{line}"); }
}

/// 🛬 Carries the nonce of the live flight holder to its own install child, so that child runs the install instead of taking the lock its holder already holds.
const FLIGHT: &str = "SEMIO_REPO_INSTALL_FLIGHT";

/// 🔎 Whether a command line is the machine-wide install (`run repo-mcp:install` with any flags after it).
pub(super) fn is_install(args: &[String]) -> bool {
    let words: Vec<&str> = POLICY["install"].as_array().expect("install words").iter().filter_map(Value::as_str).collect();
    args.len() >= words.len() && args.iter().zip(&words).all(|(argument, word)| argument == word)
}

/// 🛫 Whether this call of the install must queue in the machine-wide flight: every external start does (the launcher, the bootstrap, the sidecar, the MCP, a session hook, a person), unless its marker is proven by the live holder (`proven`): only the install child of the holder carries the holder's nonce and descends from the holder.
pub(super) fn must_fly(args: &[String], env: &dyn Fn(&str) -> Option<String>, proven: &dyn Fn(&str) -> bool) -> bool { is_install(args) && !env(FLIGHT).is_some_and(|marker| proven(&marker)) }

/// 🔢 The exit code of a flight: the install the caller waited for succeeded, failed (its output is said), was cancelled or ran out of time.
pub(super) fn exit_code(outcome: Outcome, say: &mut dyn FnMut(&str)) -> i32 {
    match outcome {
        Outcome::Installed(_) => 0,
        Outcome::Failed(output) => { say(&output); 1 }
        Outcome::Cancelled => { say(CANCELLED); 130 }
        Outcome::TimedOut(refusal) => { say(&refusal); number("timedOutExitCode") as i32 }
        Outcome::Refused(refusal) => { say(&refusal); number("refusedExitCode") as i32 }
    }
}

/// 🧭 The binary of this process, used to run the install and as the fallback when no generation is active.
pub(super) fn binary() -> PathBuf {
    let own = std::env::current_exe().ok().map(|path| PathBuf::from(path.to_string_lossy().trim_end_matches(" (deleted)").to_owned()));
    own.filter(|path| path.is_file()).unwrap_or_else(|| PathBuf::from("repo"))
}

/// 🚀 Runs the same command line again in the target binary with the hand-off count raised by one, so a chain of stale binaries ends at the declared maximum instead of looping.
pub(super) fn reexec(binary: &Path, args: &[String], used: u64) -> i32 {
    let mut command = Command::new(binary);
    command.args(args).env(text("attempted"), (used + 1).to_string());
    #[cfg(unix)]
    { use std::os::unix::process::CommandExt; let error = command.exec(); eprintln!("{}", NOT_REEXECUTED.replace("{reason}", &error.to_string())); 1 }
    #[cfg(not(unix))]
    { match command.status() { Ok(status) => status.code().unwrap_or(1), Err(error) => { eprintln!("{}", NOT_REEXECUTED.replace("{reason}", &error.to_string())); 1 } } }
}

/// 🏗 The command of the foreground install child of the flight holder: the call's own words and the holder's nonce, without the build mode of the caller.
fn install_command(binary: &Path, args: &[String], nonce: &str) -> Command {
    let mut command = Command::new(binary);
    strip_caller_build(&mut command);
    command.args(args).env(FLIGHT, nonce);
    command
}

/// 🎬 Runs the install child, copying its output live to this process while keeping the last `outputKeptBytes` of it for the attribution of a compile error.
fn run_teeing(binary: &Path, args: &[String], nonce: &str, log: Option<&SharedLog>, cancelled: &dyn Fn() -> bool,
    flight_directory: &Path) -> std::io::Result<(Observed<std::process::ExitStatus>, String)> {
    use std::io::{self, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use semio_framework_process_owned_child::{run_observed, tool_streams, Stop};

    let mut command = install_command(binary, args, nonce);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let kept = Mutex::new(Vec::<u8>::new());
    let maximum = number("outputKeptBytes") as usize;
    let relay_chunk = |bytes: &[u8], error: bool| {
        if let Some(log) = log { write_log(log, bytes); }
        else if error { let _ = io::stderr().write_all(bytes); }
        else { let _ = io::stdout().write_all(bytes); }
        let mut held = kept.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        held.extend_from_slice(bytes);
        if held.len() > maximum { let excess = held.len() - maximum; held.drain(..excess); }
    };
    let done = Arc::new(AtomicBool::new(false));
    let status = std::thread::scope(|scope| {
        let relay_chunk = &relay_chunk;
        let finished = &done;
        let mut watcher = None;
        let status = run_observed(command, &|| cancelled().then_some(Stop::Interrupt), |child| {
            let out = child.stdout.take().expect("piped stdout");
            let err = child.stderr.take().expect("piped stderr");
            scope.spawn(move || { let _ = tool_streams::relay(out, io::sink(), finished, |bytes| relay_chunk(bytes, false)); });
            scope.spawn(move || { let _ = tool_streams::relay(err, io::sink(), finished, |bytes| relay_chunk(bytes, true)); });
            watcher = Some(flight::watch_progress(flight_directory.to_path_buf(), child.id(), done.clone()));
        }, |child| child.wait());
        done.store(true, Ordering::Release);
        if let Some(watcher) = watcher { let _ = watcher.join(); }
        status
    })?;
    let text = String::from_utf8_lossy(&kept.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner())).into_owned();
    Ok((status, text))
}

/// ⏳ The pause before the next run of an install child that ended transiently (`tempfailExitCode` or `terminatedExitCode` when the caller did not cancel): doubles from `retryPauseSeconds` up to `retryPauseMaximumSeconds`; `None` for any other end or once `retryMaximum` runs were repeated.
pub(super) fn transient_pause(code: Option<i32>, cancelled: bool, repeated: u64) -> Option<std::time::Duration> {
    let transient = !cancelled && code.is_some_and(|code| [number("tempfailExitCode"), number("terminatedExitCode")].contains(&(code as u64)));
    (transient && repeated < number("retryMaximum")).then(|| std::time::Duration::from_secs(number("retryPauseSeconds").saturating_mul(1 << repeated.min(16)).min(number("retryPauseMaximumSeconds"))))
}

/// 🔁 The install child of the flight holder with the recapture loop: after a transient end (see `transient_pause`) the same install runs again once the pause is over; after a failure whose compile error names a file that changed after the capture (its mtime is later than the start of that run) the tree is captured again, after the closure's quiet window, and the install runs again, at most `recaptureMaximum` times; the failure that ends the loop names the file and whether it was still changing.
fn install_with_recapture(root: &Path, binary: &Path, args: &[String], nonce: &str, quiet: &dyn Fn(Option<&SharedLog>), found: &dyn Fn() -> PathBuf,
    cancelled: &dyn Fn() -> bool, log: Option<&SharedLog>, flight_directory: &Path) -> Outcome {
    let (mut attempt, mut repeated) = (0, 0);
    loop {
        if cancelled() { return Outcome::Cancelled; }
        quiet(log);
        if cancelled() { return Outcome::Cancelled; }
        let captured = flight::now_ms();
        let observed = run_teeing(binary, args, nonce, log, cancelled, flight_directory);
        if cancelled() { return Outcome::Cancelled; }
        let (status, output) = match observed {
            Ok((Observed::Reaped { reason: None, observation }, output)) => (observation, output),
            Ok(_) => return Outcome::Cancelled,
            Err(error) => return Outcome::Failed(NOT_STARTED.replace("{reason}", &error.to_string())),
        };
        if status.success() { return Outcome::Installed(found()); }
        if let Some(pause) = transient_pause(Some(status.code().unwrap_or(number("terminatedExitCode") as i32)), cancelled(), repeated) {
            repeated += 1;
            install_note(log, &TRANSIENT.replace("{status}", &status.to_string()).replace("{seconds}", &pause.as_secs().to_string()).replace("{attempt}", &repeated.to_string()).replace("{maximum}", &number("retryMaximum").to_string()));
            let until = std::time::Instant::now() + pause;
            while std::time::Instant::now() < until && !cancelled() { std::thread::sleep(std::time::Duration::from_millis(number("pollMilliseconds"))); }
            if cancelled() { return Outcome::Cancelled; }
            continue;
        }
        if cancelled() { return Outcome::Cancelled; }
        let now = flight::now_ms();
        let tree_moved = flight::closure(root, cancelled).and_then(|scopes| flight::recent_edit(&scopes, now, now.saturating_sub(captured), &|| cancelled()));
        let Some(cause) = flight::flux_cause(&output, root, captured, now, tree_moved.as_deref()) else { return Outcome::Failed(FAILED.replace("{status}", &status.to_string()).replace("{variable}", text("optOut"))); };
        let maximum = number(if cause.moved { "recaptureMaximum" } else { "recaptureRecentMaximum" });
        if attempt >= maximum {
            return Outcome::Failed(format!("{} {}", FAILED.replace("{status}", &status.to_string()).replace("{variable}", text("optOut")), CHANGED.replace("{file}", &cause.file).replace("{changing}", if cause.changing { "yes / ja" } else { "no / nein" }).replace("{attempts}", &attempt.to_string())));
        }
        attempt += 1;
        install_note(log, &format!("{} {}", flight::flux_text("flux").replace("{stage}", INSTALL_STAGE).replace("{code}", &cause.code).replace("{file}", &cause.file).replace("{minutes}", &(cause.age_ms / 60000).to_string()).replace("{quiet}", &(flight::flux_number("settleMilliseconds") / 1000).to_string()), RECAPTURE.replace("{attempt}", &attempt.to_string()).replace("{maximum}", &maximum.to_string())));
    }
}

/// 🧭 The build front door's paired workspace, shared by flight suppression and capture.
fn paired_flight_root(start: &Path) -> Result<PathBuf, String> {
    semio_framework_repo_cli_launcher_context::required_root(start).map(Path::to_path_buf)
}

/// 📍 Resolves the selected repository, workspace environment or current directory as the build does.
fn flight_root(env: semio_framework_repo_cli_launcher_context::Environment<'_>) -> Result<PathBuf, String> {
    let start = semio_framework_repo_cli_launcher_context::start_directory(env).map_err(|error| error.to_string())?;
    paired_flight_root(&start)
}

/// 🛫 The door of every external install: `repo run repo-mcp:install` queues in the machine-wide flight (one install per machine and source snapshot, every other caller waits and observes its result), whoever starts it; `None` when the call is not an install, is the holder's own child, or the installation root is unavailable.
pub fn guard(words: &[String], args: &[String], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    if !is_install(words) { return None; }
    let directory = installation_root().filter(|path| std::fs::create_dir_all(path).is_ok())?;
    let proof = |marker: &str| flight::proven(&directory, marker, &|pid| semio_framework_process_identity::observe_ancestor(pid).is_some());
    if !must_fly(words, &env, &proof) { return None; }
    let (binary, baseline) = (binary(), active_installation().map(|(id, _)| id));
    let (active, found) = (|| active_installation().map(|(id, _)| id), || active_installation().map_or_else(|| binary.clone(), |(_, frontend)| frontend));
    let timed_out = |seconds: u64| TIMED_OUT.replace("{seconds}", &seconds.to_string()).replace("{generation}", baseline.as_deref().unwrap_or(NO_GENERATION));
    let root = match flight_root(&env) { Ok(root) => root, Err(error) => { eprintln!("{error}"); return Some(2); } };
    let background = handoffs(&env) == number("maximumHandoffs")
        && env(text("installSource")).as_deref() == Some(text("installSourceHeal"));
    let probe = |pid| {
        if semio_framework_process_identity::observe_ancestor(pid).is_some() {
            flight::Presence::Ancestor
        } else if semio_framework_process_identity::process_is_absent(pid) {
            flight::Presence::Gone
        } else {
            flight::Presence::Alive
        }
    };
    let mut say = |line: &str| eprintln!("{line}");
    let outcome = flight::single_flight(&directory, &|| flight::snapshot(&root, flight::now_ms(), cancelled), &baseline, &active, cancelled, &found, &timed_out, &probe, &mut say, &mut |nonce| {
        let scopes = flight::closure(&root, cancelled);
        let quiet = |log: Option<&SharedLog>| {
            let Some(scopes) = &scopes else { return };
            let (window, poll, maximum) = (flight::flux_number("settleMilliseconds"), flight::flux_number("settlePollMilliseconds"), flight::flux_number("settleMaximumMilliseconds"));
            let began = std::time::Instant::now();
            let stopped = || cancelled() || began.elapsed().as_millis() as u64 >= maximum;
            while let Some(edited) = flight::recent_edit(scopes, flight::now_ms(), window, &stopped) {
                if stopped() { break; }
                install_note(log, &QUIET.replace("{path}", &edited.display().to_string()).replace("{seconds}", &(window / 1000).to_string()));
                let wake = std::time::Instant::now() + std::time::Duration::from_millis(poll);
                while std::time::Instant::now() < wake && !stopped() {
                    std::thread::sleep(std::time::Duration::from_millis(number("pollMilliseconds")));
                }
            }
        };
        let log = background.then(|| Arc::new(Mutex::new(
            diagnostics::Log::open(&directory, text("logFile"), text("previousLogFile"), number("maximumLogBytes")).ok()
        )));
        let outcome = install_with_recapture(&root, &binary, args, nonce, &quiet, &found, cancelled, log.as_ref(), &directory);
        if let Some(log) = &log {
            let terminal = match &outcome {
                Outcome::Installed(_) => "The repo install finished. / Die Installation von repo ist abgeschlossen.",
                Outcome::Failed(output) | Outcome::TimedOut(output) | Outcome::Refused(output) => output,
                Outcome::Cancelled => CANCELLED,
            };
            install_note(Some(log), terminal);
            if let Ok(mut writer) = log.lock() {
                if let Some(writer) = writer.take() { let _ = writer.sync(); }
            }
        }
        outcome
    });
    Some(exit_code(outcome, &mut say))
}

/// 🩹 The door of a stale call: hands off (never returning on Unix) to an installation that already moved on, else starts the one background flight when it may and returns `None` at once, so the plain refusal that names the contract or schema mismatch follows; it never waits for an install.
pub fn heal(args: &[String]) -> Option<i32> {
    recover(args, HealMode::Background)
}

fn recover(args: &[String], mode: HealMode) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let binary = binary();
    let moved = || active_installation().filter(|(_, frontend)| !running(&binary, frontend)).map(|(_, frontend)| frontend);
    let follow = |target: PathBuf| reexec(&target, args, handoffs(&env));
    match initial_route(mode, enabled(&env), &moved) {
        Route::Handoff(target) => { eprintln!("{MOVED}"); return Some(follow(target)); }
        Route::Start => {}
        _ => return None,
    }
    let directory = installation_root().filter(|path| std::fs::create_dir_all(path).is_ok())?;
    let log = directory.join(text("logFile"));
    let dispatch = |reason| act(reason, &mut Detached { binary: binary.clone() }, &log, &mut |line| eprintln!("{line}"));
    let snapshot = || match flight_root(&env) {
        Ok(root) => flight::snapshot(&root, flight::now_ms(), &|| false),
        Err(error) => { eprintln!("{error}"); None }
    };
    let target = match flight::try_owned(&directory, || dispatch(route(true, moved(), false, flight::last(&directory).as_ref(), snapshot, flight::now_ms()))) {
        Ok(Some(target)) => target,
        Ok(None) => dispatch(Route::Running),
        Err(error) => { eprintln!("{}", NOT_STARTED.replace("{reason}", &error.to_string())); None }
    };
    target.map(follow)
}

#[cfg(test)]
mod tests {
    use super::{act, background_command, Detached, enabled, exit_code, handoffs, initial_route, is_install, must_fly, route, step, Background, HealMode, Observation, Outcome, Route, Step};
    use super::flight::Record;
    use serde_json::Value;
    use std::path::{Path, PathBuf};

    #[test]
    fn a_transient_end_of_the_install_child_is_repeated_with_a_doubling_pause_and_never_a_cancellation() {
        let secs = |code, cancelled, repeated| super::transient_pause(code, cancelled, repeated).map(|pause| pause.as_secs());
        assert_eq!((secs(Some(75), false, 0), secs(Some(75), false, 1), secs(Some(75), false, 4)), (Some(30), Some(60), Some(300)));
        assert_eq!((secs(Some(75), false, 5), secs(Some(143), false, 0), secs(Some(143), true, 0)), (None, Some(30), None));
        assert_eq!((secs(Some(1), false, 0), secs(Some(0), false, 0), secs(None, false, 0), secs(Some(75), true, 0)), (None, None, None, None));
    }

    #[test]
    fn published_argv_uses_the_host_gate_environment() {
        assert_eq!(super::text("argvEnvironment"), "SEMIO_REPO_ARGV");
    }

    const NOW: u64 = 10_000_000_000;

    fn target() -> PathBuf { PathBuf::from("/store/g/new/repo") }

    fn words(text: &str) -> Vec<String> { text.split(' ').map(str::to_owned).collect() }

    fn record(snapshot: &str, ok: bool, at_ms: u64) -> Record { Record { snapshot: snapshot.to_owned(), ok, at_ms, output: "error[E0432]".to_owned() } }

    struct Fake { starts: usize, result: Result<(), String> }

    impl Background for Fake { fn start(&mut self) -> Result<(), String> { self.starts += 1; self.result.clone() } }

    fn handle(route: Route, result: Result<(), String>) -> (Option<PathBuf>, usize, Vec<String>) {
        let mut fake = Fake { starts: 0, result };
        let mut said = Vec::new();
        let target = act(route, &mut fake, Path::new("/store/reinstall.log"), &mut |line| said.push(line.to_owned()));
        (target, fake.starts, said)
    }

    #[test]
    fn light_recovery_only_follows_an_already_installed_generation() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
        for row in fixture["initialRecovery"].as_array().unwrap() {
            let mode = if row["light"] == true { HealMode::Follow } else { HealMode::Background };
            let route = initial_route(mode, row["enabled"] == true, || (row["moved"] == true).then(target));
            let decision = match route { Route::Off => "refuse", Route::Handoff(_) => "follow", Route::Start => "inspect", _ => unreachable!() };
            assert_eq!(decision, row["decision"].as_str().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn a_stale_call_starts_one_background_flight_and_returns_at_once_with_the_reason() {
        let (target, starts, said) = handle(route(true, None, false, None, || Some("s1".into()), NOW), Ok(()));
        assert_eq!((target, starts, said.len()), (None, 1, 1));
        assert!(said[0].contains("contract or schema version") && said[0].contains("background") && said[0].contains("/store/reinstall.log") && said[0].contains(" / "));
    }

    #[test]
    fn a_running_flight_is_left_alone_and_never_started_twice() {
        let (target, starts, said) = handle(route(true, None, true, Some(&record("s0", false, 1)), || Some("s1".into()), NOW), Ok(()));
        assert_eq!((target, starts, said.len()), (None, 0, 1));
        assert!(said[0].contains("already running"));
    }

    #[test]
    fn a_failed_install_never_runs_again_on_the_same_snapshot_however_old_it_is_but_runs_when_the_snapshot_changes() {
        let failed = record("broken", false, 1);
        assert_eq!(route(true, None, false, Some(&failed), || Some("broken".into()), NOW), Route::Settled { ok: false });
        let (target, starts, said) = handle(route(true, None, false, Some(&failed), || Some("broken".into()), NOW), Ok(()));
        assert_eq!((target, starts, said.len()), (None, 0, 1));
        assert!(said[0].contains("does not start again until the sources change") && said[0].contains("failed"));
        assert_eq!(route(true, None, false, Some(&failed), || Some("edited".into()), NOW), Route::Start);
        assert_eq!(handle(Route::Start, Ok(())).1, 1);
    }

    #[test]
    fn an_automatic_install_is_debounced_whatever_the_snapshot_and_the_outcome_of_the_last_one() {
        let interval = super::number("automaticMinimumIntervalSeconds") * 1000;
        for ok in [true, false] {
            let recent = record("older", ok, NOW - interval + 1000);
            assert_eq!(route(true, None, false, Some(&recent), || Some("edited".into()), NOW), Route::Debounced, "ok {ok}");
            let old = record("older", ok, NOW - interval);
            assert_eq!(route(true, None, false, Some(&old), || Some("edited".into()), NOW), Route::Start, "ok {ok}");
        }
        assert_eq!(route(true, None, true, Some(&record("older", true, NOW - 1)), || Some("edited".into()), NOW), Route::Running, "a running flight is named before the debounce");
        let (target, starts, said) = handle(Route::Debounced, Ok(()));
        assert_eq!((target, starts, said.len()), (None, 0, 1));
        assert!(said[0].contains("at most one automatic reinstall") && said[0].contains(" / "));
    }

    #[test]
    fn the_route_follows_the_shared_vectors() {
        let vector: Value = serde_json::from_str(include_str!("../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
        let (now, interval) = (vector["routeCases"]["nowMs"].as_u64().unwrap(), vector["routeCases"]["minimumIntervalSeconds"].as_u64().unwrap());
        assert_eq!(interval, super::number("automaticMinimumIntervalSeconds"));
        for case in vector["routeCases"]["cases"].as_array().unwrap() {
            let last = case["last"].as_object().map(|row| record(row["snapshot"].as_str().unwrap(), row["ok"].as_bool().unwrap(), now - row["ageSeconds"].as_u64().unwrap() * 1000));
            let calls = std::cell::Cell::new(0);
            let capture = || { calls.set(calls.get() + 1); case["snapshot"].as_str().map(str::to_owned) };
            let found = match route(true, None, case["held"].as_bool().unwrap(), last.as_ref(), capture, now) {
                Route::Start => "start".to_owned(), Route::Running => "running".to_owned(), Route::Debounced => "debounced".to_owned(),
                Route::Settled { ok } => format!("settled-{}", if ok { "ok" } else { "failed" }), other => format!("{other:?}"),
            };
            assert_eq!(found, case["route"].as_str().unwrap(), "{}", case["name"]);
            assert_eq!(calls.get(), usize::from(case["readsSnapshot"].as_bool().unwrap()), "{}", case["name"]);
        }
    }

    #[test]
    fn an_install_that_succeeded_on_this_snapshot_is_not_repeated_either() {
        assert_eq!(route(true, None, false, Some(&record("s1", true, 1)), || Some("s1".into()), NOW), Route::Settled { ok: true });
    }

    #[test]
    fn an_installation_that_already_moved_on_is_followed_without_starting_anything() {
        let route = route(true, Some(target()), true, Some(&record("s1", false, 1)), || panic!("handoff must not scan"), NOW);
        let (followed, starts, _) = handle(route, Ok(()));
        assert_eq!((followed, starts), (Some(target()), 0));
    }

    #[test]
    fn an_opted_out_call_gets_the_plain_refusal_and_nothing_starts() {
        let (followed, starts, said) = handle(route(false, Some(target()), false, None, || panic!("opt-out must not scan"), NOW), Ok(()));
        assert_eq!((followed, starts, said.len()), (None, 0, 0));
    }

    #[test]
    fn a_background_flight_that_cannot_start_is_said_and_refused_not_waited_for() {
        let (target, starts, said) = handle(Route::Start, Err("no such file".to_owned()));
        assert_eq!((target, starts, said.len()), (None, 1, 1));
        assert!(said[0].contains("could not be started") && said[0].contains("no such file"));
    }

    #[cfg(unix)]
    #[test]
    fn a_real_sandboxed_install_that_fails_on_a_late_edit_is_captured_again_and_succeeds() {
        use std::os::unix::fs::PermissionsExt;
        let sandbox = std::env::temp_dir().join(format!("semio-recapture-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sandbox);
        std::fs::create_dir_all(&sandbox).unwrap();
        let (source, counter, script) = (sandbox.join("peer.rs"), sandbox.join("runs"), sandbox.join("install.sh"));
        std::fs::write(&source, "fn a() {}").unwrap();
        std::fs::write(&script, format!("#!/bin/sh\necho run >> '{counter}'\nif [ \"$(wc -l < '{counter}')\" -lt 2 ]; then\n  sleep 1\n  echo 'edited' >> '{source}'\n  echo 'error[E0425]: cannot find value'\n  echo '  --> peer.rs:1:1'\n  exit 1\nfi\nexit 0\n", counter = counter.display(), source = source.display())).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let quiet_calls = std::cell::Cell::new(0);
        let outcome = super::install_with_recapture(&sandbox, &script, &[], "nonce", &|_| quiet_calls.set(quiet_calls.get() + 1), &|| PathBuf::from("/store/g/new/repo"), &|| false, None, &sandbox);
        assert!(matches!(outcome, Outcome::Installed(_)), "{outcome:?}");
        assert_eq!(std::fs::read_to_string(&counter).unwrap().lines().count(), 2, "one failed run, one recaptured run");
        assert_eq!(quiet_calls.get(), 2, "the closure waits for quiet before each capture");
        std::fs::write(&script, format!("#!/bin/sh\nsleep 1\necho x >> '{source}'\necho 'error[E0425]: y'\necho '  --> peer.rs:1:1'\nexit 1\n", source = source.display())).unwrap();
        match super::install_with_recapture(&sandbox, &script, &[], "nonce", &|_| (), &|| PathBuf::new(), &|| false, None, &sandbox) {
            Outcome::Failed(text) => assert!(text.contains("peer.rs") && text.contains("yes / ja"), "{text}"),
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&sandbox);
    }

    #[test]
    fn the_foreground_install_child_never_inherits_the_build_mode_of_a_waiting_caller() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
        let command = super::install_command(Path::new("/store/g/old/repo"), &["run".to_owned(), "repo-mcp:install".to_owned(), "--configuration=prototype".to_owned()], "nonce");
        let removed = command.get_envs().filter_map(|(name, value)| value.is_none().then(|| name.to_string_lossy().into_owned())).collect::<Vec<_>>();
        let expected = fixture["background"]["removedEnvironment"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(removed, expected);
        assert!(command.get_envs().any(|(name, value)| name == "SEMIO_REPO_INSTALL_FLIGHT" && value.is_some()));
    }

    #[test]
    fn the_background_flight_is_the_machine_wide_install_that_never_heals_itself_and_has_no_input() {
        let command = background_command(Path::new("/store/g/old/repo"));
        assert_eq!(command.get_args().map(|word| word.to_string_lossy().into_owned()).collect::<Vec<_>>(), ["run", "repo-mcp:install"]);
        let attempted = command.get_envs().find(|(name, _)| *name == "SEMIO_REPO_SELF_REINSTALL_ATTEMPTED").and_then(|(_, value)| value).map(|value| value.to_string_lossy().into_owned());
        assert_eq!(attempted.as_deref(), Some("2"));
        let source = command.get_envs().find(|(name, _)| *name == "SEMIO_REPO_INSTALL_SOURCE").and_then(|(_, value)| value).map(|value| value.to_string_lossy().into_owned());
        assert_eq!(source.as_deref(), Some("heal"));
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
        let removed = command.get_envs().filter_map(|(name, value)| value.is_none().then(|| name.to_string_lossy().into_owned())).collect::<Vec<_>>();
        let expected = fixture["background"]["removedEnvironment"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(removed, expected);
        assert!(!enabled(&|name| (name == "SEMIO_REPO_SELF_REINSTALL_ATTEMPTED").then(|| "2".to_owned())));
    }

    #[test]
    fn only_the_machine_wide_install_command_is_an_install_whatever_flags_follow() {
        for (line, expected) in [("run repo-mcp:install", true), ("run repo-mcp:install --language=de --json", true), ("run repo-mcp:install --", true), ("run repo-mcp:test", false), ("run-many repo-mcp:install", false), ("cargo build", false), ("repo-mcp:install", false), ("", false)] {
            let args = if line.is_empty() { Vec::new() } else { words(line) };
            assert_eq!(is_install(&args), expected, "{line}");
        }
    }

    #[test]
    fn an_install_after_global_flags_is_still_an_install() {
        for line in ["--language=de run repo-mcp:install", "--language de run repo-mcp:install --json", "--repo=/r run repo-mcp:install", "--repo /r --language=en run repo-mcp:install"] {
            assert!(is_install(semio_framework_repo_cli_launcher_context::command_words(&words(line))), "{line}");
        }
        assert!(!is_install(semio_framework_repo_cli_launcher_context::command_words(&words("--language=de run repo-mcp:test"))));
    }

    #[test]
    fn every_external_install_flies_unless_the_live_holder_proves_the_marker() {
        let marked = |name: &str| (name == "SEMIO_REPO_INSTALL_FLIGHT").then(|| "nonce".to_owned());
        let install = words("run repo-mcp:install");
        assert!(must_fly(&install, &|_| None, &|_| true), "no marker, no exemption");
        assert!(!must_fly(&words("run repo-mcp:test"), &|_| None, &|_| false));
        assert!(!must_fly(&install, &marked, &|marker| marker == "nonce"), "the real child passes");
        assert!(must_fly(&install, &marked, &|_| false), "an inherited, copied or stale marker queues");
        let attempted = |name: &str| (name == "SEMIO_REPO_SELF_REINSTALL_ATTEMPTED").then(|| "2".to_owned());
        assert!(must_fly(&install, &attempted, &|_| true), "a hand-off count alone is no proof");
        assert!(must_fly(&install, &|name: &str| (name == "SEMIO_REPO_SELF_REINSTALL").then(|| "off".to_owned()), &|_| false), "the opt-out is about the stale refusal, not about concurrent installs");
    }

    #[test]
    fn the_exit_code_of_a_flight_follows_the_outcome() {
        let mut said = Vec::new();
        assert_eq!(exit_code(Outcome::Installed(target()), &mut |line| said.push(line.to_owned())), 0);
        assert_eq!(exit_code(Outcome::Failed("boom".to_owned()), &mut |line| said.push(line.to_owned())), 1);
        assert_eq!(exit_code(Outcome::Cancelled, &mut |line| said.push(line.to_owned())), 130);
        assert_eq!(exit_code(Outcome::TimedOut("late".to_owned()), &mut |line| said.push(line.to_owned())), 75);
        assert_eq!(exit_code(Outcome::Refused("blocked".to_owned()), &mut |line| said.push(line.to_owned())), 75);
        assert!(said.iter().any(|line| line == "boom") && said.iter().any(|line| line == "late"));
        assert_eq!(said.last().map(String::as_str), Some("blocked"));
    }

    #[test]
    fn a_timed_out_wait_is_a_typed_refusal_that_names_what_it_waited_for() {
        assert!(super::TIMED_OUT.contains("repo-mcp:install") && super::TIMED_OUT.contains("{generation}") && super::TIMED_OUT.contains(" / "));
    }

    #[test]
    fn the_opt_out_and_the_declared_hand_off_count_disable_the_door() {
        let with = |name: &'static str, value: &'static str| move |asked: &str| (asked == name).then(|| value.to_owned());
        assert!(enabled(&|_| None));
        assert!(!enabled(&with("SEMIO_REPO_SELF_REINSTALL", "off")));
        assert!(enabled(&with("SEMIO_REPO_SELF_REINSTALL", "on")));
        assert!(enabled(&with("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED", "")));
        assert!(enabled(&with("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED", "1")));
        assert!(!enabled(&with("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED", "2")));
        assert!(!enabled(&with("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED", "7")));
        assert_eq!(handoffs(&with("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED", "1")), 1);
        assert_eq!(handoffs(&with("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED", "x")), 0);
    }

    #[test]
    fn flight_source_root_honors_the_explicit_repository_selection() {
        const CHILD: &str = "SEMIO_TEST_FLIGHT_SELECTED_ROOT";
        if let Some(sandbox) = std::env::var_os(CHILD) {
            let sandbox = PathBuf::from(sandbox);
            let selected = sandbox.join("second");
            semio_framework_repo_cli_launcher_context::bind_repository(&selected);
            let competing = sandbox.join("first").to_string_lossy().into_owned();
            assert_eq!(super::flight_root(&|name| (name == "SEMIO_WORKSPACE_ROOT").then(|| competing.clone())).unwrap(), selected);
            return;
        }
        let sandbox = std::env::temp_dir().join(format!("semio-flight-selected-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sandbox);
        for path in ["first", "second"] {
            let directory = sandbox.join(path);
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join("package.json"), r#"{"workspaces":[]}"#).unwrap();
            std::fs::write(directory.join("📋️project.json"), "{}").unwrap();
        }
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("flight_source_root_honors_the_explicit_repository_selection")
            .env(CHILD, &sandbox).status().unwrap();
        std::fs::remove_dir_all(&sandbox).unwrap();
        assert!(status.success());
    }

    #[test]
    fn flight_source_root_matches_the_selected_paired_workspace() {
        let vector: Value = serde_json::from_str(include_str!("../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
        let outside = [std::env::temp_dir(), PathBuf::from("/tmp"), std::env::var_os("SystemRoot").map(|root| PathBuf::from(root).join("Temp")).unwrap_or_default()]
            .into_iter().find(|base| base.is_dir() && super::paired_flight_root(base).is_err())
            .expect("a temporary directory outside every paired workspace (repo cargo places TMPDIR inside the checkout, whose parents are paired)");
        let sandbox = outside.join(format!("semio-flight-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sandbox);
        for path in ["first/nested", "second", "unpaired"] { std::fs::create_dir_all(sandbox.join(path)).unwrap(); }
        for path in ["first", "second"] {
            std::fs::write(sandbox.join(path).join("package.json"), r#"{"workspaces":[]}"#).unwrap();
            std::fs::write(sandbox.join(path).join("📋️project.json"), "{}").unwrap();
        }
        for case in vector["sourceRootCases"].as_array().unwrap() {
            let start = sandbox.join(case["start"].as_str().unwrap());
            let expected = case["root"].as_str().map(|root| sandbox.join(root));
            assert_eq!(super::paired_flight_root(&start).ok(), expected, "{}", case["name"]);
        }
        std::fs::remove_dir_all(&sandbox).unwrap();
    }

    #[test]
    fn the_wait_scenarios_of_the_vectors_end_where_they_declare() {
        let vector: Value = serde_json::from_str(include_str!("../🧪️tests/🔁️reinstall/🔣️.json")).unwrap();
        for case in vector["cases"].as_array().unwrap() {
            let baseline = case["baseline"].as_str().map(str::to_owned);
            let looks: Vec<Observation> = case["observations"].as_array().unwrap().iter().map(|row| Observation { elapsed: row["elapsed"].as_u64().unwrap(), active: row["active"].as_str().map(str::to_owned), cancelled: row["cancelled"].as_bool().unwrap_or(false) }).collect();
            let at = looks.iter().position(|look| step(&baseline, case["maximum"].as_u64().unwrap(), look) != Step::Wait).expect("a wait that ends");
            let name = match step(&baseline, case["maximum"].as_u64().unwrap(), &looks[at]) { Step::Handoff => "handoff", Step::Cancelled => "cancelled", Step::TimedOut => "timed-out", Step::Wait => "wait" };
            assert_eq!((name, at), (case["step"].as_str().unwrap(), case["at"].as_u64().unwrap() as usize), "{}", case["name"]);
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_detached_flight_returns_without_inheriting_a_raw_log_sink() {
        use std::os::unix::fs::PermissionsExt;
        let directory = std::env::temp_dir().join(format!("semio-detached-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let script = directory.join("repo");
        let done = directory.join("done");
        std::fs::write(&script, format!("#!/bin/sh\nsleep 2\nprintf '%s' \"$*\" > '{}'\necho raw stdout\necho raw stderr >&2\n", done.display())).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let began = std::time::Instant::now();
        Detached { binary: script }.start().unwrap();
        assert!(began.elapsed() < std::time::Duration::from_millis(1500));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !done.is_file() && std::time::Instant::now() < deadline { std::thread::sleep(std::time::Duration::from_millis(100)); }
        assert_eq!(std::fs::read_to_string(done).unwrap(), "run repo-mcp:install");
        assert!(!directory.join("reinstall.log").exists());
        assert!(!directory.join("reinstall-run.log").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(unix)]
    #[test]
    fn the_flight_tee_keeps_both_streams_and_the_error_tail() {
        use std::os::unix::fs::PermissionsExt;
        let directory = std::env::temp_dir().join(format!("semio-reinstall-tee-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let script = directory.join("repo");
        std::fs::write(&script, "#!/bin/sh\nprintf 'original stdout\n'; printf 'original stderr\n' >&2; exit 7\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let writer = super::diagnostics::Log::open(&directory, "test.log", "previous.log", 128).unwrap();
        let log = super::Arc::new(super::Mutex::new(Some(writer)));
        let (status, tail) = super::run_teeing(&script, &[], "opaque-test", Some(&log), &|| false, &directory).unwrap();
        assert!(matches!(status, super::Observed::Reaped { reason: None, observation } if observation.code() == Some(7)));
        drop(log);
        let persisted = std::fs::read_to_string(directory.join("test.log")).unwrap();
        for line in ["original stdout", "original stderr"] {
            assert!(tail.contains(line));
            assert!(persisted.contains(line));
        }
        let _ = std::fs::remove_dir_all(&directory);
    }
}
