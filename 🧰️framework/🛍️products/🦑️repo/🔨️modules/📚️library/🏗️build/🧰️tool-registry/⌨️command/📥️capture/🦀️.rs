//! 📥️ Decodes bounded results from the registered tool owner.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::Serialize;
use serde_json::Value;
use std::borrow::Cow;
use std::{io::{self,Write},process::Command};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

pub const SCHEMA:&str=include_str!("🔣️.json");
pub const SCHEMA_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/📥️capture/🔣️.json";
static CAPTURE:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("registered tool capture schema"));
static RESULT:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(SCHEMA).expect("registered tool result"));

/// 🐹️ Resolves the job-variable export only for the registered expected-probe owner.
pub fn probe_jobs_environment(tool:&str,expected:bool)->Option<&'static str>{
    if !expected{return None;}
    CAPTURE["definitions"]["ProbeEnvironment"]["const"][tool].as_str()
}

/// 📏️ Returns the maximum envelope bytes and physical tool execution window.
pub fn limits()->(usize,Duration){
    let policy=&CAPTURE["definitions"]["Limits"]["const"];
    (policy["maximumMultiplexedBytes"].as_u64().unwrap() as usize,Duration::from_millis(policy["executionMilliseconds"].as_u64().unwrap()))
}

/// 🧾️ Reads a settled tool's status and diagnostics from its owned capture.
pub fn decode(bytes:&[u8])->Result<(bool,String),i32>{
    let text=std::str::from_utf8(bytes).map_err(|_|2)?;
    RESULT.validate_json(text).map_err(|_|2)?;
    let value:Value=serde_json::from_str(text).map_err(|_|2)?;
    if value["signal"].is_string(){return Err(super::CANCELLED);}
    let status=value["status"].as_u64().ok_or(2)?;
    let mut output=value["stdout"].as_str().ok_or(2)?.to_owned();
    output.push_str(value["stderr"].as_str().ok_or(2)?);
    Ok((status==0,output))
}

fn limit(name: &str) -> u64 {
    CAPTURE["definitions"]["Limits"]["const"][name].as_u64().expect("tool capture bound")
}

/// 🔎️ Checks the probe length in the same code units as the retained invocation.
pub fn valid_probe(expected: &str) -> bool {
    let bound = limit("maximumProbeCharacters") as usize;
    !expected.is_empty() && expected.encode_utf16().take(bound + 1).count() <= bound
}

/// 🎞️ Physical effects selected by the capture and probe policy.
#[derive(Clone, Copy)]
pub enum Stage { Probe, Main }
impl Stage {
    pub fn limits(self) -> (Duration, usize) {
        let (time, bytes) = match self {
            Self::Probe => ("probeMilliseconds", "probeMaximumStreamBytes"),
            Self::Main => ("executionMilliseconds", "maximumStreamBytes"),
        };
        (Duration::from_millis(limit(time)), limit(bytes) as usize)
    }
}

/// 📤️ The bounded result of one settled registered child.
pub struct Evidence {
    pub exit: Option<i32>,
    pub child_signal: Option<i32>,
    pub timed_out: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub overflow: bool,
}

#[derive(Serialize)]
struct Receipt<'a> {
    version: u8,
    status: Option<i32>,
    signal: Option<&'static str>,
    stdout: Cow<'a, str>,
    stderr: Cow<'a, str>,
}

/// 🕰️ Projects at most one localized capture heartbeat per elapsed second.
pub fn progress(message: String, mut emit: impl FnMut(String) + Send) -> impl FnMut() + Send {
    let started = Instant::now();
    let mut last = 0;
    move || {
        let seconds = started.elapsed().as_secs();
        if seconds > last {
            emit(message.replace("{seconds}", &seconds.to_string()));
            last = seconds;
        }
    }
}

/// 📃️ Resolves the optional probe before producing a closed tool capture receipt.
pub fn project(expected: Option<(&str, bool)>, message: impl Fn(&str) -> String, mut observe: impl FnMut(Stage) -> Result<Option<Evidence>, String>) -> Result<String, String> {
    let mut capture = |stage: Stage| {
        let result = observe(stage)?;
        if result.as_ref().is_some_and(|result| result.overflow) {
            return Err(message("outputLimit").replace("{bytes}", &stage.limits().1.to_string()));
        }
        Ok(result)
    };
    if let Some((expected, first_line)) = expected {
        let result = capture(Stage::Probe)?;
        let failed = |status| message("failed").replace("{status}", status);
        let result = result.ok_or_else(|| failed("probe"))?;
        let stdout = String::from_utf8_lossy(&result.stdout);
        let value = if first_line { stdout.split_once('\n').map_or(stdout.as_ref(), |(first, _)| first) } else { stdout.as_ref() };
        let observed = value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{0085}') || c == '\u{feff}');
        if result.exit != Some(0) || observed != expected {
            return Err(failed(signal(result.timed_out, result.child_signal).unwrap_or("probe")));
        }
    }
    let result = capture(Stage::Main)?.ok_or_else(|| message("failed").replace("{status}", "capture"))?;
    let receipt = Receipt { version: 1, status: result.exit, signal: signal(result.timed_out, result.child_signal),
        stdout: String::from_utf8_lossy(&result.stdout), stderr: String::from_utf8_lossy(&result.stderr) };
    serde_json::to_string(&receipt).map(|row| row + "\n").map_err(|error| error.to_string())
}

fn signal(timed_out: bool, child_signal: Option<i32>) -> Option<&'static str> {
    if timed_out { return Some("SIGTERM"); }
    const DARWIN: &[&str] = &["", "SIGHUP", "SIGINT", "SIGQUIT", "SIGILL", "SIGTRAP", "SIGABRT", "SIGEMT", "SIGFPE", "SIGKILL", "SIGBUS", "SIGSEGV", "SIGSYS", "SIGPIPE", "SIGALRM", "SIGTERM", "SIGURG", "SIGSTOP", "SIGTSTP", "SIGCONT", "SIGCHLD", "SIGTTIN", "SIGTTOU", "SIGIO", "SIGXCPU", "SIGXFSZ", "SIGVTALRM", "SIGPROF", "SIGWINCH", "SIGINFO", "SIGUSR1", "SIGUSR2"];
    const LINUX: &[&str] = &["", "SIGHUP", "SIGINT", "SIGQUIT", "SIGILL", "SIGTRAP", "SIGABRT", "SIGBUS", "SIGFPE", "SIGKILL", "SIGUSR1", "SIGSEGV", "SIGUSR2", "SIGPIPE", "SIGALRM", "SIGTERM", "SIGSTKFLT", "SIGCHLD", "SIGCONT", "SIGSTOP", "SIGTSTP", "SIGTTIN", "SIGTTOU", "SIGURG", "SIGXCPU", "SIGXFSZ", "SIGVTALRM", "SIGPROF", "SIGWINCH", "SIGIO", "SIGPWR", "SIGSYS"];
    let names = match std::env::consts::OS { "macos" => DARWIN, "linux" => LINUX, _ => return None };
    names.get(child_signal? as usize).copied().filter(|name| !name.is_empty())
}

/// 🎞️ Holds the declared probe and the translated capture messages for one resolved tool.
pub struct Prepared {
    id:String,
    language:String,
    messages:crate::tool_admission::RegistryValue,
    probe:Option<Command>,
}

impl Prepared {
    /// 📦️ Prepares the probe using the same actual executable, cwd and sanitized environment as the main command.
    pub fn new(main:&Command,prefix:&[String],suffix:&[String],registered:&crate::tool_admission::RegistryValue,
        messages:&crate::tool_admission::RegistryValue,language:&str,with_probe:bool,
    )->Self{
        let probe=with_probe.then(||registered["probe"]["arguments"].as_array()).flatten().map(|arguments|{
            let mut probe=Command::new(main.get_program());
            if let Some(cwd)=main.get_current_dir(){probe.current_dir(cwd);}
            probe.env_clear().envs(main.get_envs().filter_map(|(name,value)|Some((name,value?))));
            probe.args(prefix).args(arguments.iter().map(|value|value.as_str().unwrap_or_default())).args(suffix);
            probe
        });
        Self{id:registered["id"].as_str().unwrap_or_default().into(),language:language.into(),messages:messages.clone(),probe}
    }

    pub fn message(&self,name:&str)->String{
        self.messages[name][self.language.as_str()].as_str().unwrap_or_default().replace("{tool}",&self.id)
    }

    pub fn jobs_environment(&self,expected:bool)->Option<&'static str>{
        probe_jobs_environment(&self.id,expected)
    }

    /// 🎬️ Projects the probe and main command through the same bounded execution port.
    pub fn capture(mut self,command:Command,expected:Option<(&str,bool)>,
        mut execute:impl FnMut(Command,Stage)->Result<Evidence,String>,
    )->Result<String,String>{
        let mut main=Some(command);
        let mut probe=self.probe.take();
        project(expected,|name|self.message(name),|stage|{
            let child=match stage{Stage::Probe=>probe.take(),Stage::Main=>main.take()};
            child.map(|command|execute(command,stage)).transpose()
        })
    }
}

/// 📮️ Publishes only the settled receipt or error and mirrors the same bytes to the caller's Run.
pub fn publish(outcome:Result<Result<String,String>,i32>,mut copy:impl FnMut(&[u8]))->i32{
    match outcome{
        Err(code)=>code,
        Ok(Err(error))=>{
            eprintln!("{error}");
            copy(format!("{error}\n").as_bytes());
            1
        }
        Ok(Ok(receipt))=>if io::stdout().lock().write_all(receipt.as_bytes()).is_ok(){
            copy(receipt.as_bytes());
            0
        }else{1},
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
