//! ⏱️ One child process behind a tool-independent interface: it runs the repository, a registered tool or any program with an exact environment, an optional wall-clock budget and
//! cancellation that ends the whole process group, and reports how it ended. The budget variable follows `JSON.Number` of the TypeScript process budget.
//! @see ../../../🏃️process/⏱️budget/🟦️.ts (the TypeScript budget reader)
//! @see ../../../../../../../🔨️modules/🏃️process/🪓️termination/🦀️.rs (owned process groups)

use crate::Text;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// 🎯️ What a job runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Program {
    Repo,
    Tool(String),
}

/// 🧾️ One fully determined child process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub program: Program,
    pub arguments: Vec<String>,
    pub directory: PathBuf,
    pub environment: Vec<(String, Option<String>)>,
    pub budget_ms: u64,
}

/// 🏁️ How a child ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Exited(i32),
    Signalled(i32),
    Cancelled,
    Expired,
}

/// 🔌️ Runs a job and reports how it ended; the interface every subcommand of this crate orchestrates external tools through.
pub trait Spawner {
    fn run(&self, job: &Job, stopped: &dyn Fn() -> bool) -> Result<End, Text>;
}

/// 🚪️ Runs jobs for real: `Repo` is this very executable and a tool resolves through the registry routing of the workspace crate.
pub struct Native {
    pub executable: PathBuf,
}

fn wait(mut child: std::process::Child, release: &mut dyn FnMut(), flag: &AtomicBool, stopped: &dyn Fn() -> bool) -> std::io::Result<ExitStatus> {
    loop {
        if let Some(status) = child.try_wait()? { release(); return Ok(status); }
        if stopped() { flag.store(true, Ordering::Relaxed); }
        std::thread::sleep(Duration::from_millis(25));
    }
}

impl Spawner for Native {
    fn run(&self, job: &Job, stopped: &dyn Fn() -> bool) -> Result<End, Text> {
        let name = match &job.program { Program::Repo => "repo".to_owned(), Program::Tool(tool) => tool.clone() };
        let failure = |error: std::io::Error| Text { en: format!("Cannot run {name}: {error}"), de: format!("{name} konnte nicht ausgeführt werden: {error}") };
        let mut command = match &job.program { Program::Repo => Command::new(&self.executable), Program::Tool(tool) => semio_framework_repo_workspace::spawn_command(tool) };
        command.args(&job.arguments).current_dir(&job.directory).stdin(std::process::Stdio::null());
        for (key, value) in &job.environment { match value { Some(value) => { command.env(key, value); } None => { command.env_remove(key); } } }
        let flag = AtomicBool::new(false);
        let deadline = (job.budget_ms > 0).then(|| Instant::now() + Duration::from_millis(job.budget_ms));
        let cancelled = || flag.load(Ordering::Relaxed);
        let completion = semio_framework_process_owned_child::drive_tool(&mut command, deadline, Some(&cancelled), || {}, |child, release| wait(child, release, &flag, stopped)).map_err(failure)?;
        Ok(match (completion.interruption, completion.timed_out, completion.exit, completion.child_signal) {
            (Some(_), _, _, _) => End::Cancelled,
            (None, true, _, _) => End::Expired,
            (None, false, Some(code), _) => End::Exited(code),
            (None, false, None, Some(signal)) => End::Signalled(signal),
            (None, false, None, None) => End::Exited(1),
        })
    }
}

/// 🔢️ `Number(text)` of an environment value as the process budgets read it; `None` is `NaN`.
pub fn js_number(text: &str) -> Option<f64> {
    let trimmed = text.trim_matches(|character: char| character.is_whitespace() || character == '\u{feff}');
    if trimmed.is_empty() { return Some(0.0); }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(digits) = trimmed.strip_prefix(prefix) { return (!digits.is_empty()).then(|| u64::from_str_radix(digits, radix).ok().map(|value| value as f64)).flatten(); }
    }
    let body = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    if body == "Infinity" { return Some(if trimmed.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }); }
    let digits = body.bytes().filter(u8::is_ascii_digit).count();
    let shape = body.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'e' | b'E' | b'+' | b'-')) && digits > 0 && !body.starts_with(['e', 'E']);
    if shape { trimmed.parse::<f64>().ok() } else { None }
}

/// 💰️ A wall-clock budget in milliseconds from the named variable (0 is unbounded); `Number(value)` must be an integer from 0 to 2^53-1.
pub fn budget_ms(name: &str, environment: &dyn Fn(&str) -> Option<String>) -> Result<u64, Text> {
    let invalid = || Text { en: format!("Invalid process budget {name}"), de: format!("Ungültiges Prozessbudget {name}") };
    match environment(name) {
        None => Ok(0),
        Some(text) => js_number(&text).filter(|value| value.is_finite() && value.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(value)).map(|value| value as u64).ok_or_else(invalid),
    }
}

/// 🏗️ The budget of a build command: `SEMIO_BUILD_BUDGET_MS`.
pub fn build_budget_ms(environment: &dyn Fn(&str) -> Option<String>) -> Result<u64, Text> { budget_ms("SEMIO_BUILD_BUDGET_MS", environment) }

/// 🗂️ The directory of a path as text, for messages.
pub fn shown(path: &Path) -> String { path.display().to_string() }
