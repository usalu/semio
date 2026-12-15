//! 🔌️ Everything a doctor probe may touch outside the files of the checkout, behind tool-independent interfaces: running programs, free space, the process listing and attachable disk images.
//! @see ../🔌️ports/🟦️.ts

use crate::repo_cli::owned_child;
use semio_framework_image_detach as image_detach;
use semio_framework_native_image_attach::{attach as attach_image, attempt_of, Attempt};
use semio_framework_repo_doctor::{Json, Q};
use std::{process::Command, time::Duration};

/// 🧭️ The platform name of the doctor contract.
pub fn platform() -> &'static str { if cfg!(target_os = "macos") { "darwin" } else if cfg!(windows) { "win32" } else { "linux" } }

/// 🕰️ Milliseconds since the epoch.
pub fn now() -> u64 { crate::repo_cli::session_store::now() }

/// ▶️ Runs a program to completion and answers its standard output; the run ends at the timeout or when the cancellation answers true.
pub fn run(program: &str, args: &[&str], timeout: Duration, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<String, String> {
    let mut command = Command::new(program);
    command.args(args).env("LC_ALL", if cfg!(target_os = "macos") { "en_US.UTF-8" } else { "C.UTF-8" });
    let result = owned_child::capture_output_scoped(command, timeout, 64 << 20, Some(cancelled), || {}).map_err(|error| error.to_string())?;
    if result.interruption.is_some() || result.timed_out { return Err(format!("{program} did not finish")); }
    if result.exit != Some(0) { return Err(format!("{program} exited with {}", result.exit.map_or_else(|| "a signal".to_owned(), |code| code.to_string()))); }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

/// 🏁️ How a bounded run of a program ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Ran { Done { exit: Option<i32>, stdout: String }, TimedOut, Unavailable }

/// 🏃️ Runs a program under a deadline, kills it when the deadline passes and never leaves it behind.
pub trait Runner: Send + Sync {
    fn run(&self, program: &str, args: &[&str], timeout: Duration, cancelled: &(dyn Fn() -> bool + Sync)) -> Ran;
}

/// 🖥️ The programs of this machine.
pub struct System;

impl Runner for System {
    fn run(&self, program: &str, args: &[&str], timeout: Duration, cancelled: &(dyn Fn() -> bool + Sync)) -> Ran {
        let mut command = Command::new(program);
        command.args(args).env("LC_ALL", "en_US.UTF-8");
        match owned_child::capture_output_scoped(command, timeout, 16 << 20, Some(cancelled), || {}) {
            Err(_) => Ran::Unavailable,
            Ok(result) if result.timed_out => Ran::TimedOut,
            Ok(result) if result.interruption.is_some() => Ran::Unavailable,
            Ok(result) => Ran::Done { exit: result.exit, stdout: String::from_utf8_lossy(&result.stdout).into_owned() },
        }
    }
}

/// 📏️ The total and available bytes of the volume that holds a path; `None` when the platform cannot say.
pub fn free_space(path: &std::path::Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<(u64, u64)> {
    if cfg!(windows) { return None; }
    let text = run("df", &["-Pk", &path.to_string_lossy()], Duration::from_secs(5), cancelled).ok()?;
    let columns: Vec<&str> = text.lines().last()?.split_whitespace().collect();
    Some((columns.get(1)?.parse::<u64>().ok()?.saturating_mul(1024), columns.get(3)?.parse::<u64>().ok()?.saturating_mul(1024)))
}

/// ⏱️ Reads `[[dd-]hh:]mm:ss` of `ps` into seconds.
pub fn parse_elapsed(text: &str) -> f64 {
    let text = text.trim();
    let (days, rest) = text.split_once('-').map_or((0.0, text), |(days, rest)| (days.parse().unwrap_or(0.0), rest));
    let parts: Vec<f64> = rest.split(':').map(|part| part.parse().unwrap_or(f64::NAN)).collect();
    if parts.iter().any(|part| part.is_nan()) || !(2..=3).contains(&parts.len()) { return 0.0; }
    let (hours, minutes, seconds) = if parts.len() == 3 { (parts[0], parts[1], parts[2]) } else { (0.0, parts[0], parts[1]) };
    days * 86400.0 + hours * 3600.0 + minutes * 60.0 + seconds
}

fn process(pid: f64, parent: f64, age: f64, rss: f64, cpu: f64, command: &str) -> Json {
    Json::obj().with("pid", Json::Float(pid)).with("parent", Json::Float(parent)).with("ageSeconds", Json::Float(age)).with("rssMegabytes", Json::Float(rss)).with("cpuPercent", Json::Float(cpu)).with("command", Json::str(command))
}

/// 🗒️ Parses `ps -axo pid=,ppid=,etime=,rss=,pcpu=,command=`.
pub fn parse_posix_processes(text: &str) -> Vec<Json> {
    text.lines().filter_map(|line| {
        let mut words = line.split_whitespace();
        let (pid, parent, age, rss, cpu) = (words.next()?.parse::<f64>().ok()?, words.next()?.parse::<f64>().ok()?, words.next()?, words.next()?.parse::<f64>().ok()?, words.next()?.replace(',', ".").parse::<f64>().unwrap_or(0.0));
        let rest = { let mut rest = line.trim_start(); for _ in 0..5 { rest = rest.trim_start_matches(|c: char| !c.is_whitespace()).trim_start(); } rest.trim() };
        (pid > 0.0).then(|| process(pid, parent, parse_elapsed(age), (rss / 1024.0).round(), cpu, rest))
    }).collect()
}

/// 🪟️ Parses the JSON of `Get-CimInstance Win32_Process` (processes without a command line keep their image name).
pub fn parse_windows_processes(text: &str, now_ms: f64) -> Vec<Json> {
    let Some(value) = Json::parse(text) else { return Vec::new() };
    let rows: Vec<&Json> = if matches!(value, Json::Arr(_)) { value.as_array().iter().collect() } else { vec![&value] };
    rows.into_iter().filter_map(|row| {
        let pid = row.g("ProcessId").n();
        if pid < 1.0 { return None; }
        let created = row.g("CreationDate").s();
        let started = created.strip_prefix("/Date(").and_then(|rest| rest.split(')').next()).and_then(|ms| ms.parse::<f64>().ok());
        let age = started.map_or(0.0, |started| ((now_ms - started) / 1000.0).floor().max(0.0));
        Some(process(pid, row.g("ParentProcessId").n(), age, (row.g("WorkingSetSize").n() / 1048576.0).round(), 0.0, row.g("CommandLine").as_str().unwrap_or_else(|| row.g("Name").s())))
    }).collect()
}

/// 📋️ The listing of every process of the machine.
pub fn processes(cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<Json>, String> {
    if cfg!(windows) {
        let script = "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,CreationDate,WorkingSetSize,CommandLine,Name | ConvertTo-Json -Compress";
        Ok(parse_windows_processes(&run("powershell", &["-NoProfile", "-NonInteractive", "-Command", script], Duration::from_secs(15), cancelled)?, now() as f64))
    } else {
        Ok(parse_posix_processes(&run("ps", &["-axo", "pid=,ppid=,etime=,rss=,pcpu=,command="], Duration::from_secs(15), cancelled)?))
    }
}

/// 💿️ What the doctor needs of attachable disk images; only some platforms have them.
pub trait DiskImages: Send + Sync {
    fn available(&self) -> bool;
    fn inventory(&self, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Json, String>;
    fn detach(&self, image: &str, device: &str, force: bool, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String>;
    fn attach(&self, image: &str, mount: &str, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String>;
}

/// 🍎️ Disk images through `hdiutil`, `plutil` and `diskutil` with the attach arguments of the native storage schema.
pub struct Hdiutil;

const HDIUTIL: &str = "/usr/bin/hdiutil";

impl DiskImages for Hdiutil {
    fn available(&self) -> bool { cfg!(target_os = "macos") }
    fn inventory(&self, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Json, String> {
        let plist = run(HDIUTIL, &["info", "-plist"], Duration::from_secs(15), cancelled)?;
        let path = std::env::temp_dir().join(format!("semio-doctor-{}.plist", std::process::id()));
        std::fs::write(&path, plist).map_err(|error| error.to_string())?;
        let converted = run("/usr/bin/plutil", &["-convert", "json", "-o", "-", &path.to_string_lossy()], Duration::from_secs(10), cancelled);
        let _ = std::fs::remove_file(&path);
        Json::parse(&converted?).ok_or_else(|| "The image inventory is not readable".to_owned())
    }
    fn detach(&self, image: &str, device: &str, force: bool, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
        let ports = image_detach::ThrowingPorts(|program: &str, args: &[String]| { let args: Vec<&str> = args.iter().map(String::as_str).collect(); run(program, &args, Duration::from_secs(60), cancelled) });
        let request = image_detach::Request { image, mount: None, device: Some(device), device_attached_by_caller: true, root: None, force: if force { image_detach::Force::Always } else { image_detach::Force::Never } };
        let outcome = image_detach::detach(&ports, &request, None, &image_detach::real_path, cancelled);
        if outcome.detached { Ok(()) } else { Err(image_detach::failure_text(&outcome, &[("image", image), ("device", device)])) }
    }
    fn attach(&self, image: &str, mount: &str, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
        let bounded = |program: &str, args: &[String], timeout: Duration| { let args: Vec<&str> = args.iter().map(String::as_str).collect(); if cancelled() { return Attempt::Failed("cancelled".to_owned()); } attempt_of(run(program, &args, timeout, cancelled)) };
        attach_image(&bounded, mount, image, Duration::from_secs(120))
    }
}

/// 🔭️ The image whose path is `image`, with its mount points and device.
pub fn attached(inventory: &Json, image: &str) -> Option<(Vec<String>, String)> {
    let row = inventory.g("images").as_array().iter().find(|row| row.g("image-path").s() == image)?;
    let entities = row.g("system-entities").as_array();
    let mounts = entities.iter().filter_map(|entity| entity.g("mount-point").as_str()).map(str::to_owned).collect();
    let device = entities.iter().find_map(|entity| entity.g("dev-entry").as_str()).map(|device| { let digits = device.trim_end_matches(|c: char| c.is_ascii_digit()); if digits.ends_with('s') && digits.len() < device.len() && digits.trim_end_matches('s').chars().last().is_some_and(|c| c.is_ascii_digit()) { digits[..digits.len() - 1].to_owned() } else { device.to_owned() } })?;
    Some((mounts, device))
}

/// 💽️ The lower-case file system type of the volume that holds a path, read from the text of `mount` (darwin), `/proc/self/mountinfo` (linux) or the file system name PowerShell prints for the drive (win32): the longest mount point that contains the path wins; `None` when the text names none. Twin of `volumeOfMountsV1`.
/// @see ../🧪️tests/🧫️fixtures/volumes.json
pub fn volume_of_mounts(platform: &str, text: &str, path: &str) -> Option<String> {
    if platform == "win32" { return text.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_lowercase); }
    let darwin = |line: &str| -> Option<(String, String)> {
        let start = line.find(" on ")?;
        let open = line.rfind(" (")?;
        if open < start + 4 { return None; }
        let kind = line[open + 2..].split([',', ')']).next()?.trim().to_lowercase();
        Some((line[start + 4..open].to_owned(), kind))
    };
    let linux = |line: &str| -> Option<(String, String)> {
        let (head, tail) = line.split_once(" - ")?;
        let mount = head.split(' ').nth(4)?.replace("\\040", " ");
        let kind = tail.split(' ').next().filter(|kind| !kind.is_empty())?.to_lowercase();
        Some((mount, kind))
    };
    let mut best: Option<(String, String)> = None;
    for line in text.lines() {
        let Some((mount, kind)) = (if platform == "darwin" { darwin(line) } else { linux(line) }) else { continue };
        if !(path == mount || mount == "/" || path.strip_prefix(mount.as_str()).is_some_and(|rest| rest.starts_with('/'))) { continue; }
        if best.as_ref().is_none_or(|(held, _)| mount.len() > held.len()) { best = Some((mount, kind)); }
    }
    best.map(|(_, kind)| kind)
}
