//! 🧯️ The file system monitor daemon of git: finding its processes, attributing one to its worktree by its socket, and the memory bound that stops a daemon holding more than the declared bytes.
//! @see ../🧬️schema/🔣️.json

use std::path::{Path, PathBuf};

/// 🔎️ The pids of `git fsmonitor--daemon run` processes in a `pid command` listing (`ps -axo pid=,command=`).
pub fn pids(listing: &str) -> Vec<u64> {
    listing.lines().filter_map(|line| {
        let trimmed = line.trim_start();
        let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
        let (pid, rest) = trimmed.split_at(digits);
        if digits == 0 || !rest.starts_with(char::is_whitespace) { return None; }
        runs_daemon(rest.trim_start()).then(|| pid.parse().ok()).flatten()
    }).collect()
}

fn runs_daemon(command: &str) -> bool {
    let bytes = command.as_bytes();
    let mut at = 0;
    while let Some(found) = command[at..].find("git") {
        let start = at + found;
        at = start + 3;
        if start > 0 && !(bytes[start - 1].is_ascii_whitespace() || bytes[start - 1] == b'/' || bytes[start - 1] == b'\\') { continue; }
        let mut tail = &command[start + 3..];
        if let Some(stripped) = tail.strip_prefix(".exe") { tail = stripped; }
        let tail = tail.strip_prefix('"').unwrap_or(tail);
        if !tail.starts_with(char::is_whitespace) { continue; }
        let Some(rest) = tail.trim_start().strip_prefix("fsmonitor--daemon") else { continue };
        if !rest.starts_with(char::is_whitespace) { continue; }
        let Some(after) = rest.trim_start().strip_prefix("run") else { continue };
        if after.is_empty() || after.starts_with(char::is_whitespace) { return true; }
    }
    false
}

/// 🧦️ The worktree a macOS fsmonitor daemon serves, read from `lsof -a -p <pid> -U -Fn`: the daemon listens on `<worktree>/.git/fsmonitor--daemon.ipc`.
pub fn worktree_of(lsof: &str) -> Option<String> {
    const SUFFIX: &str = "/.git/fsmonitor--daemon.ipc";
    lsof.lines().find(|line| line.starts_with("n/") && line.ends_with(SUFFIX)).map(|line| line[1..line.len() - SUFFIX.len()].to_owned())
}

/// 🧦️ The worktree an fsmonitor daemon serves when its socket is named relative to its directory, read from `lsof -a -p <pid> -Fftn`: the first numbered directory descriptor; `None` when none is listed.
pub fn worktree_of_dirs(lsof: &str) -> Option<String> {
    let (mut fd, mut kind): (Option<&str>, Option<&str>) = (None, None);
    for line in lsof.lines() {
        let (field, value) = line.split_at(line.chars().next().map_or(0, char::len_utf8));
        match field {
            "p" => { fd = None; kind = None; }
            "f" => { fd = Some(value); kind = None; }
            "t" => kind = Some(value),
            "n" if fd.is_some_and(|fd| !fd.is_empty() && fd.bytes().all(|byte| byte.is_ascii_digit())) && kind == Some("DIR") && value.starts_with('/') => return Some(value.to_owned()),
            _ => {}
        }
    }
    None
}

/// 📏️ What one bound check found: the daemon of the worktree, the bytes it held and whether it was stopped for holding more than the bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound { pub pid: u64, pub bytes: u64, pub stopped: bool }

/// 🔌️ What the bound needs of the machine: the daemons with their worktree, the bytes of one daemon and git's stop.
pub trait Ports {
    /// 🧯️ The fsmonitor daemons with the worktree each serves.
    fn daemons(&self, worktree: &Path) -> Result<Vec<(u64, Option<PathBuf>)>, String>;
    /// 📏️ The bytes one daemon holds, `None` when unmeasurable.
    fn bytes(&self, pid: u64) -> Option<u64>;
    /// ✋️ Stops the daemon of a worktree, true when git confirmed.
    fn stop(&self, worktree: &Path) -> bool;
}

fn real(path: &Path) -> PathBuf { std::fs::canonicalize(path).unwrap_or_else(|_| std::path::absolute(path).unwrap_or_else(|_| path.to_owned())) }

/// 🧯️ Bounds git's file system monitor daemon of a worktree: when the daemon that serves `worktree` holds more than `maximum_bytes` it is stopped; `None` when no daemon of this worktree runs, none is measurable or the listing fails.
pub fn bound(worktree: &Path, maximum_bytes: u64, ports: &dyn Ports) -> Option<Bound> {
    let own = real(worktree);
    for (pid, served) in ports.daemons(&own).ok()? {
        let Some(served) = served else { continue };
        if real(&served) != own { continue; }
        let Some(bytes) = ports.bytes(pid) else { continue };
        return Some(Bound { pid, bytes, stopped: bytes > maximum_bytes && ports.stop(&own) });
    }
    None
}
