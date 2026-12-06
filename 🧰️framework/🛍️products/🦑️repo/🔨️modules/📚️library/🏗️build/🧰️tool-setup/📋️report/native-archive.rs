//! 📦 Resolves and observes installed native archive version probes.

use super::{native_version, Observation, Report, VersionProbe};
use semio_framework_process_owned_child::capture_text;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

fn array(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }

fn component(value: &str) -> bool {
    !value.is_empty() && value != "." && value != ".." && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

struct Distribution<'a> {
    version: &'a str,
    sha: &'a str,
    binary_dir: &'a str,
    binaries: &'a [Value],
}

impl<'a> Distribution<'a> {
    fn read(spec: &'a Value, host: &str) -> Option<Self> {
        let version = spec["version"].as_str().filter(|value| component(value))?;
        let row = array(&spec["distributions"]).iter().find(|row| row["host"] == host)?;
        let sha = row["sha256"].as_str().filter(|sha| sha.len() == 64 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
        let binary_dir = row["binaryDirectory"].as_str().filter(|value| *value == "." || value.split('/').all(component))?;
        let binaries = row["binaries"].as_array()?;
        if binaries.is_empty() || binaries.iter().any(|name| !name.as_str().is_some_and(component)) { return None; }
        Some(Self { version, sha, binary_dir, binaries })
    }

    fn home(&self, tools: &Path, id: &str, host: &str) -> PathBuf {
        tools.join("native").join(id).join(self.version).join(format!("{host}-{}", &self.sha[..16]))
    }

    fn directory_in(&self, home: &Path) -> PathBuf {
        if self.binary_dir == "." { home.to_owned() } else { home.join(self.binary_dir) }
    }
}

/// 🚪 Parses the explicit ordered verification request, including the launcher language option.
pub fn select_ids<'a>(args: &'a [String], flag: &str) -> Option<Vec<&'a str>> {
    let contract = native_version();
    let mut operands = Vec::new();
    let mut arguments = args.iter();
    while let Some(word) = arguments.next() {
        if word == flag {
            if arguments.next().is_none_or(|value| value.starts_with('-')) { return None; }
        } else if !word.strip_prefix(flag).is_some_and(|tail| tail.starts_with('=')) {
            if word.starts_with('-') { return None; }
            operands.push(word.as_str());
        }
    }
    let head = array(&contract["arguments"]);
    if operands.len() <= head.len() || !head.iter().zip(&operands).all(|(expected, value)| expected == *value) {
        return None;
    }
    let ids = operands.split_off(head.len());
    (ids.len() as u64 <= contract["maximumRows"].as_u64()?).then_some(ids)
}

/// 🧮 An attested installation location and distribution selected from a toolchain document.
pub struct Installation<'a> {
    distribution: Distribution<'a>,
    home: PathBuf,
    directory: PathBuf,
    program: PathBuf,
    identity: String,
}

impl<'a> Installation<'a> {
    /// 🔎 Locates the configured binary without consulting command overrides or PATH.
    pub fn from_pin(probe: &VersionProbe, document: &'a Value, tools: &Path, host: &str) -> Option<Self> {
        let row = probe.row();
        let pointer = row["pin"]["pointer"].as_str()?.strip_suffix("/version")?;
        let executable = row["locate"][0]["executable"].as_str()?;
        let distribution = Distribution::read(document.pointer(pointer)?, host)?;
        let filename = format!("{executable}{}", std::env::consts::EXE_SUFFIX);
        if !distribution.binaries.iter().any(|binary| binary == &filename) { return None; }
        let home = distribution.home(tools, probe.id(), host);
        let directory = distribution.directory_in(&home);
        let program = directory.join(filename);
        let identity = format!("{}:{}:{host}:{}", probe.id(), distribution.version, distribution.sha);
        Some(Self { distribution, home, directory, program, identity })
    }

    /// 🛠️ Gives the provisioned executable path.
    pub fn program(&self) -> &Path { &self.program }

    /// 🗂️ Gives the authored distribution directory.
    pub fn directory(&self) -> &Path { &self.directory }

    /// 🔑 Supplies the distribution expected by the common provisioned resolver.
    pub fn resolver_pin(&self) -> Value {
        json!({"sha256":self.distribution.sha,"extras":{"binaryDirectory":self.distribution.binary_dir}})
    }

    /// 🪪 Verifies the pinned receipt and all related binary hashes before spawning.
    pub fn valid_receipt(&self, tools: &Path, read: impl FnOnce(&Path) -> Option<Value>, cancelled: &dyn Fn() -> bool) -> bool {
        if self.home.ancestors().take_while(|path| *path != tools).any(|path| !path.symlink_metadata().is_ok_and(|metadata| metadata.is_dir())) { return false; }
        let Some(receipt) = read(&self.home.join(".toolchain.json")) else { return false; };
        if receipt["owner"] != "workspace:native-tools" || receipt["identity"] != self.identity { return false; }
        let Ok(workspace) = semio_framework_filesystem_workspace::Workspace::new(&self.home) else { return false; };
        self.distribution.binaries.iter().all(|name| {
            let name = name.as_str().expect("checked binary name");
            let member = if self.distribution.binary_dir == "." { name.to_owned() } else { format!("{}/{name}", self.distribution.binary_dir) };
            let Some(expected) = receipt["files"][&member].as_str() else { return false; };
            let mut hash = semio_framework_hash::Sha256::new();
            workspace.observe_bytes(&member, 1 << 30, cancelled, &mut |bytes| hash.update(bytes)).is_ok()
                && semio_framework_hash::hex_lower(&hash.finalize()) == expected
        })
    }
}

/// 🌿 Prepends the authored native tool directories to the subprocess search path.
pub fn configure_path(command: &mut Command, document: &Value, tools: &Path, host: &str) {
    let native = array(&native_version()["pathTools"]).iter().filter_map(|row| {
        let id = row["id"].as_str()?;
        let dist = Distribution::read(document.pointer(row["distribution"].as_str()?)?, host)?;
        Some(dist.directory_in(&dist.home(tools, id, host)))
    });
    let ambient = std::env::var_os("PATH").unwrap_or_default();
    let path = native.chain(std::env::split_paths(&ambient).filter(|path| !path.as_os_str().is_empty()));
    if let Ok(path) = std::env::join_paths(path) { command.env("PATH", path); }
}

/// 📥 Captures and interprets the already admitted version child.
pub fn observe(probe: &VersionProbe, command: Command, arguments: &[String], pin: &str, path: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Report {
    let policy = native_version();
    let limits = capture_text::Limits {
        bytes: policy["maximumProbeBytes"].as_u64().expect("authored byte limit") as usize,
        lines: policy["maximumProbeLines"].as_u64().expect("authored line limit") as usize,
    };
    let path = path.to_string_lossy();
    let failed = |message: &str| probe.observe(Observation::ProbeFailed { pin, message });
    match capture_text::capture(command, limits, cancelled) {
        Ok(result) => {
            if let Some(message) = result.refusal { return failed(&message); }
            if result.exit == Some(0) && result.child_signal.is_none() {
                return probe.observe(Observation::Captured { pin, path: &path, output: &result.output });
            }
            let status = result.exit.map_or_else(|| "null".to_owned(), |code| code.to_string());
            let signal = result.child_signal.map_or_else(|| "null".to_owned(), signal_name);
            failed(&format!("{path} {} exited with status {status} signal {signal}\n{}", arguments.join(" "), result.output))
        }
        Err(error) => failed(&format!("spawn {path} {error}")),
    }
}

#[cfg(not(unix))]
fn signal_name(signal: i32) -> String { signal.to_string() }

#[cfg(unix)]
fn signal_name(signal: i32) -> String {
    match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        6 => "SIGABRT",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        15 => "SIGTERM",
        _ => return signal.to_string(),
    }.to_owned()
}
