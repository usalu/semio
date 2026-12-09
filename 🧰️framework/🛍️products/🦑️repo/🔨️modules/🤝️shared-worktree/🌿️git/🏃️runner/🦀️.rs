//! 🏃️ The git subprocess behind a small `Runner` trait: every git process of the replica runs under the pins of the schema, a private config directory, a bounded run time and a cancellation that is polled; tests inject a fake runner.
//! @see ../🧬️schema/🔣️.json

use crate::{pins, timing, view_pins};
use std::{collections::BTreeMap, io::{Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Mutex, OnceLock}, thread, time::{Duration, Instant}};

/// 🏁️ What one git process answered: its exit code, its output and its error text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome { pub code: i32, pub out: Vec<u8>, pub err: String }

/// ⚙️ The options of one git run: another index file, the standard input, the object hash width, extra environment and the view pins.
#[derive(Clone, Debug, Default)]
pub struct Run<'a> { pub index: Option<&'a Path>, pub stdin: Option<&'a [u8]>, pub hash: Option<usize>, pub env: Vec<(String, String)>, pub view: bool }

/// 🔌️ Runs git in a worktree; `None` when git is missing, the run was cancelled or the process could not start.
pub trait Runner {
    /// 🏃️ Runs `git <args>` in `worktree`.
    fn run(&self, worktree: &Path, args: &[&str], options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> Option<Outcome>;
}

/// 📂️ The object directory in which a member keeps the trees it observed; read by every git call of this machine as an alternate.
pub fn observed_directory(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("observed") }

/// 🔖️ A fresh private token of twelve hex digits.
pub fn token() -> String {
    static COUNTER: Mutex<u64> = Mutex::new(0);
    let mut counter = COUNTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *counter += 1;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let mixed = (nanos ^ (u128::from(std::process::id()) << 64) ^ (u128::from(*counter) << 32)).wrapping_mul(0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C835);
    format!("{:012x}", (mixed >> 40) as u64 & 0xFFFF_FFFF_FFFF)
}

fn works(file: &Path) -> bool {
    let Ok(mut child) = Command::new(file).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return false };
    let started = Instant::now();
    let limit = Duration::from_millis(timing("probeMilliseconds"));
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut seen = String::new();
                if let Some(mut out) = child.stdout.take() { let _ = out.read_to_string(&mut seen); }
                return status.success() && seen.starts_with("git version");
            }
            Ok(None) if started.elapsed() < limit => thread::sleep(Duration::from_millis(5)),
            _ => { let _ = child.kill(); let _ = child.wait(); return false; }
        }
    }
}

/// 🔦️ Resolves the git executable: the first candidate of `candidates` that exists and answers `--version`; a miss is retried after two seconds.
pub fn resolve_git() -> Option<PathBuf> {
    static CACHE: OnceLock<Mutex<Option<(Option<PathBuf>, Instant)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    let mut held = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((found, at)) = held.as_ref() { if found.is_some() || at.elapsed() < Duration::from_millis(timing("negativeMilliseconds")) { return found.clone(); } }
    let environment: BTreeMap<String, String> = std::env::vars().collect();
    let platform = if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" };
    let found = crate::candidates(&environment, platform).into_iter().map(PathBuf::from).find(|candidate| (!candidate.is_absolute() || candidate.is_file()) && works(candidate));
    *held = Some((found.clone(), Instant::now()));
    found
}

fn pin_directory(worktree: &Path) -> Option<PathBuf> {
    static KNOWN: Mutex<BTreeMap<PathBuf, Option<PathBuf>>> = Mutex::new(BTreeMap::new());
    let mut known = KNOWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    known.entry(worktree.to_owned()).or_insert_with(|| {
        let directory = worktree.join(".git").join("semio-pin");
        (std::fs::create_dir_all(directory.join("xdg")).is_ok() && std::fs::write(directory.join("config"), "").is_ok()).then_some(directory)
    }).clone()
}

/// 🏃️ The runner that starts the real git executable.
pub struct Process;

impl Runner for Process {
    fn run(&self, worktree: &Path, args: &[&str], options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> Option<Outcome> {
        let file = resolve_git()?;
        if cancelled() { return None; }
        let pin = pin_directory(worktree);
        let null = if cfg!(windows) { "NUL".into() } else { PathBuf::from("/dev/null") };
        let mut command = Command::new(file);
        for (key, value) in pins().into_iter().chain(if options.view { view_pins() } else { Vec::new() }) { command.arg("-c").arg(format!("{key}={value}")); }
        if options.index.is_some() { command.args(["-c", "core.splitIndex=false", "-c", "index.sparse=false"]); }
        command.args(args).current_dir(worktree).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        for (key, _) in std::env::vars().filter(|(key, _)| key.starts_with("GIT_CONFIG_KEY_") || key.starts_with("GIT_CONFIG_VALUE_")) { command.env_remove(key); }
        for name in ["GIT_WORK_TREE", "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_INDEX_FILE", "GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT", "GIT_CONFIG", "GIT_EXTERNAL_DIFF", "GIT_ATTR_SOURCE"] { command.env_remove(name); }
        command.env("GIT_DIR", worktree.join(".git")).env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C").env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_ATTR_NOSYSTEM", "1");
        command.env("GIT_CONFIG_GLOBAL", pin.as_ref().map_or(null.clone(), |directory| directory.join("config"))).env("XDG_CONFIG_HOME", pin.as_ref().map_or(null, |directory| directory.join("xdg")));
        let observed = observed_directory(worktree);
        if observed.is_dir() { command.env("GIT_ALTERNATE_OBJECT_DIRECTORIES", &observed); }
        for (key, value) in &options.env { command.env(key, value); }
        if let Some(index) = options.index { command.env("GIT_INDEX_FILE", index); }
        let mut child = command.spawn().ok()?;
        let mut stdin = child.stdin.take()?;
        let input = options.stdin.map(<[u8]>::to_vec).unwrap_or_default();
        let writer = thread::spawn(move || { let _ = stdin.write_all(&input); });
        let mut stdout = child.stdout.take()?;
        let mut stderr = child.stderr.take()?;
        let out = thread::spawn(move || { let mut bytes = Vec::new(); let _ = stdout.read_to_end(&mut bytes); bytes });
        let err = thread::spawn(move || { let mut bytes = Vec::new(); let _ = stderr.read_to_end(&mut bytes); bytes });
        let started = Instant::now();
        let limit = Duration::from_millis(timing("runMilliseconds"));
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) if !cancelled() && started.elapsed() < limit => thread::sleep(Duration::from_millis(2)),
                _ => { let _ = child.kill(); let _ = child.wait(); break None; }
            }
        };
        let Some(status) = status else { return None };
        let _ = writer.join();
        let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
        Some(status).map(|status| Outcome { code: status.code().unwrap_or(1), out, err: String::from_utf8_lossy(&err).into_owned() })
    }
}

/// 📝️ The trimmed text of a successful outcome.
pub fn text(outcome: Option<Outcome>) -> Option<String> { outcome.filter(|done| done.code == 0).map(|done| String::from_utf8_lossy(&done.out).trim().to_owned()) }

/// 🔢️ Whether a text is an object id (40 or 64 hex digits).
pub fn is_oid(text: &str) -> bool { (text.len() == 40 || text.len() == 64) && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }
