//! 🧭️ Host process ancestry for agent-session identity.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn head(line: &str) -> (&str, &str) {
    let line = line.trim_start();
    line.split_once(char::is_whitespace).unwrap_or((line, ""))
}

fn ps(listing: &str, mut pid: u64, limit: u64) -> Vec<Value> {
    let mut table = BTreeMap::new();
    for line in listing.lines() {
        let (name, line) = head(line);
        let (parent, line) = head(line);
        let line = line.trim_start();
        let Some((started, command)) = line.split_at_checked(24) else { continue };
        let (Ok(name), Ok(parent)) = (name.parse::<u64>(), parent.parse::<u64>()) else { continue };
        table.insert(name, (parent, started, command.trim()));
    }
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for _ in 0..limit {
        if pid <= 1 || !seen.insert(pid) { break; }
        let Some((parent, started, command)) = table.get(&pid) else { break };
        result.push(json!({"pid":pid,"started":started,"command":command}));
        pid = *parent;
    }
    result
}

fn linux(read: impl Fn(&str) -> Option<String>, mut pid: u64, limit: u64) -> Vec<Value> {
    let mut result = Vec::new();
    for _ in 0..limit {
        if pid <= 1 { break; }
        let Some(stat) = read(&format!("/proc/{pid}/stat")) else { break };
        let Some((_, fields)) = stat.rsplit_once(')') else { break };
        let fields: Vec<_> = fields.split_whitespace().collect();
        let Some(parent) = fields.get(1).and_then(|value| value.parse::<u64>().ok()) else { break };
        let Some(tick) = fields.get(19).filter(|value| value.bytes().all(|byte| byte.is_ascii_digit())) else { break };
        let command = read(&format!("/proc/{pid}/cmdline")).unwrap_or_default().trim_end_matches('\0').replace('\0', " ");
        let command = if command.is_empty() { read(&format!("/proc/{pid}/comm")).unwrap_or_default().trim().to_owned() } else { command };
        result.push(json!({"pid":pid,"started":format!("tick:{tick}"),"command":command}));
        pid = parent;
    }
    result
}

#[cfg(unix)]
pub(crate) fn parent() -> u64 {
    unsafe extern "C" { fn getppid() -> i32; }
    unsafe { getppid() }.max(0) as u64
}

#[cfg(windows)]
pub(crate) fn parent() -> u64 {
    use std::ffi::c_void;
    #[repr(C)]
    struct Entry {
        size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32,
        parent: u32, priority: i32, flags: u32, executable: [u16; 260],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
        fn Process32FirstW(snapshot: *mut c_void, entry: *mut Entry) -> i32;
        fn Process32NextW(snapshot: *mut c_void, entry: *mut Entry) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    unsafe {
        let handle = CreateToolhelp32Snapshot(2, 0);
        if handle as isize == -1 { return 0; }
        let mut entry: Entry = std::mem::zeroed();
        entry.size = std::mem::size_of::<Entry>() as u32;
        let mut more = Process32FirstW(handle, &mut entry);
        let mut parent = 0;
        while more != 0 {
            if entry.pid == std::process::id() { parent = u64::from(entry.parent); break; }
            more = Process32NextW(handle, &mut entry);
        }
        CloseHandle(handle);
        parent
    }
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn parent() -> u64 { 0 }

fn windows(listing: &Value, mut pid: u64, limit: u64) -> Vec<Value> {
    let records = listing.as_array().map(Vec::as_slice).unwrap_or_else(|| std::slice::from_ref(listing));
    let table: BTreeMap<_, _> = records.iter().filter_map(|record| Some((record["pid"].as_u64()?, record))).collect();
    let mut child = None;
    let mut result = Vec::new();
    for _ in 0..limit {
        if pid <= 4 { break; }
        let Some(record) = table.get(&pid) else { break };
        let (Some(started), Some(command), Some(parent)) = (record["started"].as_str(), record["command"].as_str(), record["ppid"].as_u64()) else { break };
        if child.is_some_and(|child| started > child) { break; }
        result.push(json!({"pid":pid,"started":started,"command":command}));
        child = Some(started);
        pid = parent;
    }
    result
}

pub(super) fn output(command: &mut Command, input: Option<Vec<u8>>) -> Option<(i32, Vec<u8>)> {
    output_with_timeout(command, input, Duration::from_secs(20))
}

pub(super) fn output_with_timeout(command: &mut Command, input: Option<Vec<u8>>, timeout: Duration) -> Option<(i32, Vec<u8>)> {
    const LIMIT: u64 = 33_554_432;
    if input.is_some() { command.stdin(Stdio::piped()); }
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let writer = input.zip(child.stdin.take()).map(|(data, mut stdin)| std::thread::spawn(move || stdin.write_all(&data)));
    let stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() as u64 <= LIMIT).then_some(bytes)
    });
    let deadline = Instant::now() + timeout;
    let code = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => { let _ = child.kill(); let _ = child.wait(); break None; }
        }
    };
    if let Some(writer) = writer { writer.join().ok()?.ok()?; }
    Some((code?, reader.join().ok()??))
}

fn listing(command: &mut Command) -> Option<Vec<u8>> {
    let (code, output) = output(command, None)?;
    (code == 0).then_some(output)
}

pub(crate) fn system() -> Vec<Value> {
    let limit = super::number(&super::policy()["identity"]["ancestryDepth"]);
    let parent = parent();
    if cfg!(target_os = "linux") {
        return linux(|path| std::fs::read_to_string(path).ok(), parent, limit);
    }
    if cfg!(windows) {
        let command = "Get-CimInstance Win32_Process | ForEach-Object { [pscustomobject]@{ pid=[int]$_.ProcessId; ppid=[int]$_.ParentProcessId; started=$_.CreationDate.ToUniversalTime().ToString('o'); command=([string]$_.CommandLine + ' ' + [string]$_.Name).Trim() } } | ConvertTo-Json -Compress";
        let powershell = std::env::var("SystemRoot").map(|root| format!("{root}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe")).unwrap_or_else(|_| "powershell.exe".into());
        let value = listing(semio_framework_repo_workspace::spawn_command(&powershell).args(["-NoProfile", "-NonInteractive", "-Command", command]))
            .and_then(|output| serde_json::from_slice::<Value>(&output).ok());
        return value.map_or_else(Vec::new, |value| windows(&value, parent, limit));
    }
    listing(semio_framework_repo_workspace::spawn_command("ps").args(["-axo", "pid=,ppid=,lstart=,command="]))
        .map_or_else(Vec::new, |output| ps(&String::from_utf8_lossy(&output), parent, limit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_neutral_ancestry_on_all_platforms() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let chain = &fixture["linuxChain"];
        assert_eq!(json!(linux(|path| chain["files"][path].as_str().map(str::to_owned), chain["first"].as_u64().unwrap(), 16)), chain["rows"]);
        let pids = |rows: Vec<Value>| json!(rows.iter().map(|row| &row["pid"]).collect::<Vec<_>>());
        let chain = &fixture["psListing"];
        assert_eq!(pids(ps(chain["text"].as_str().unwrap(), chain["first"].as_u64().unwrap(), 16)), chain["pids"]);
        let chain = &fixture["windows"];
        assert_eq!(pids(windows(&chain["listing"], chain["first"].as_u64().unwrap(), 16)), chain["pids"]);
        assert_eq!(pids(windows(&chain["listing"], chain["orphanFirst"].as_u64().unwrap(), 16)), chain["orphanPids"]);
    }
}
