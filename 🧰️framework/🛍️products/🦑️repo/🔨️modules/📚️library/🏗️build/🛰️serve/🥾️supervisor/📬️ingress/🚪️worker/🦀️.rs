//! 🚪️ Executes the exact hidden same-binary worker after the inherited adoption exchange.

use super::{adopt, launch, POLICY};
use super::super::{run_journaled, Monitoring, NAME};
use semio_framework_process_owned_child::{Observed, Stop};
use semio_framework_repo_js_regex::Regex;
use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;
use std::sync::LazyLock;

static REPLACEMENT: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(
    include_str!("../../../../🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json")
).expect("serve replacement environment policy"));

fn exact_run(words: &[OsString], working: &Path) -> bool {
    let [repository, root, run, target, tail @ ..] = words else { return false };
    if repository != "--repo" || root.as_os_str() != working.as_os_str() || run != "run"
        || target.is_empty() || target.as_encoded_bytes().starts_with(b"--") {
        return false;
    }
    let tail = match tail {
        [tool, more @ ..] if tool.as_encoded_bytes().starts_with(b"--tool=") && tool.as_encoded_bytes().len() > 7 => more,
        _ => tail,
    };
    matches!(tail, [output] if output == "--output=stream")
        || matches!(tail, [output, separator, _, ..] if output == "--output=stream" && separator == "--")
}


struct Request<'a> {
    name: &'a str,
    directory: &'a Path,
    working: &'a Path,
    program: &'a Path,
    words: &'a [OsString],
    first_log: Duration,
    ready: Duration,
    pattern: Option<Regex>,
}

fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidInput, "Invalid native serve worker request") }

fn parse(arguments: &[OsString]) -> io::Result<Request<'_>> {
    let [_, name, directory, working, first_log, ready, pattern, separator, program, words @ ..] = arguments
        else { return Err(invalid()); };
    let name = name.to_str().filter(|value| NAME.is_match(value)).ok_or_else(invalid)?;
    let (directory, working, program) = (Path::new(directory), Path::new(working), Path::new(program));
    if separator != "--" || directory.file_name().and_then(std::ffi::OsStr::to_str) != Some(name)
        || ![directory, working, program].into_iter().all(Path::is_absolute)
        || program != std::env::current_exe()?.as_path() || !exact_run(words, working) {
        return Err(invalid());
    }
    let duration = |text: &OsString| text.to_str().and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0).map(Duration::from_millis).ok_or_else(invalid);
    let pattern: Option<String> = serde_json::from_str(pattern.to_str().ok_or_else(invalid)?).map_err(|_| invalid())?;
    let pattern = pattern.map(|pattern| Regex::new(&pattern, "u")).transpose().map_err(|_| invalid())?;
    Ok(Request { name, directory, working, program, words, first_log: duration(first_log)?, ready: duration(ready)?, pattern })
}

impl Request<'_> {
    fn command(&self) -> Command {
        let mut service = Command::new(self.program);
        service.current_dir(self.working).args(self.words).env("SEMIO_WORKSPACE_ROOT", self.working);
        for name in REPLACEMENT["$defs"]["Policy"]["const"]["replacementUnset"].as_array().expect("serve replacement variables") {
            service.env_remove(name.as_str().expect("serve replacement variable"));
        }
        service
    }
}

pub(in super::super::super) fn selected(arguments: &[OsString]) -> bool {
    arguments.first().is_some_and(|argument| argument == POLICY["workerArgument"].as_str().unwrap())
}

/// 📜️ A prepared native launch derived from the public serve request.
pub(in super::super::super) struct Launch<'a> {
    pub name: &'a str,
    pub directory: &'a Path,
    pub working: &'a Path,
    pub program: &'a Path,
    pub words: &'a [OsString],
    pub first_log: Duration,
    pub ready: Duration,
    pub pattern: Option<&'a str>,
}

/// 🧷️ Starts the internal child path in the current physical executable.
pub(in super::super::super) fn launch_current(prepared: Launch<'_>, timeout: Duration, cancelled: &impl Fn() -> bool) -> io::Result<Child> {
    let mut arguments = vec![
        POLICY["workerArgument"].as_str().expect("native serve worker").into(),
        prepared.name.into(),
        prepared.directory.as_os_str().to_owned(),
        prepared.working.as_os_str().to_owned(),
        prepared.first_log.as_millis().to_string().into(),
        prepared.ready.as_millis().to_string().into(),
        serde_json::to_string(&prepared.pattern)?.into(),
        "--".into(),
        prepared.program.as_os_str().to_owned(),
    ];
    arguments.extend_from_slice(prepared.words);
    if !selected(&arguments) { return Err(invalid()); }
    let request = parse(&arguments)?;
    let mut supervisor = Command::new(std::env::current_exe()?);
    supervisor.args(&arguments);
    launch(request.name, &request.command(), supervisor, timeout, cancelled).map(|(child, _)| child)
}

/// 🚪️ Runs only the hidden child route, with the original prepared command checked at adoption.
pub(in super::super::super) fn try_run(arguments: &[OsString], stop: &impl Fn() -> Option<Stop>) -> Option<io::Result<i32>> {
    if !selected(arguments) { return None; }
    Some((|| {
        let request = parse(arguments)?;
        let input = io::stdin();
        let output = io::stderr();
        if input.is_terminal() || output.is_terminal() { return Err(invalid()); }
        let monitoring = Monitoring { first_log: request.first_log, ready: request.ready, pattern: request.pattern.as_ref() };
        let ended = adopt(request.name, request.command(), input.lock(), output.lock(), |command| {
            run_journaled(request.directory, request.name, command, stop, Some(monitoring), |_| Ok(()))
        })?;
        let code = match ended {
            Observed::BeforeStart(_) => 0,
            Observed::Reaped { reason: None, observation } => i32::from(!observation.success()),
            Observed::Reaped { reason: Some(_), .. } => {
                let current = super::super::super::journal::read(request.directory, u64::MAX, |_| false);
                i32::from(current.is_none_or(|record| record.phase() != super::super::super::journal::Phase::Stopped))
            }
        };
        Ok(code)
    })())
}
