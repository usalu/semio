//! 🧾️ The durable record of every signal this process sends, in the store the death note of the target reads.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{SystemTime, UNIX_EPOCH};

const DIRECTORY: &str = "stop-requests";

fn escape(text: &str) -> String {
    text.chars().fold(String::new(), |mut out, c| {
        match c {
            '"' | '\\' => { out.push('\\'); out.push(c); }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' => { let _ = write!(out, "\\u{:04x}", c as u32); }
            c => out.push(c),
        }
        out
    })
}

/// 🧾️ One record as the exact JSON line every implementation writes.
/// @see ../../🎛️owned-execution/🪦️death-note/🧪️tests/🧫️kill-record/🔣️.json
pub fn kill_record_json(at: u128, pid: u32, ppid: u32, command: &str, reason: &str, target: Option<i32>, signal: Option<&str>) -> String {
    let mut line = format!("{{\"version\":1,\"at\":{at},\"pid\":{pid},\"ppid\":{ppid},\"command\":\"{}\",\"reason\":\"{}\"", escape(command), escape(reason));
    if let Some(target) = target { let _ = write!(line, ",\"target\":{target}"); }
    if let Some(signal) = signal { let _ = write!(line, ",\"signal\":\"{}\"", escape(signal)); }
    line.push('}');
    line
}

#[cfg(unix)]
fn ids() -> (u32, u32, String) {
    unsafe extern "C" { fn getuid() -> u32; fn getppid() -> u32; }
    unsafe { (getuid(), getppid(), getuid().to_string()) }
}
#[cfg(windows)]
fn ids() -> (u32, u32, String) { (0, 0, "user".into()) }

/// 🧾️ The directory of the journal: the host capacity directory of the user (`SEMIO_HOST_CAPACITY_DIRECTORY`, else the cache of the platform below `semio/host-capacity`) and `stop-requests`, the very one the TypeScript reader resolves (`stopRequestDirectoryV1`); never below the temporary directory, which differs per environment and is wiped.
/// @see ../../🎛️owned-execution/🪦️death-note/🟦️.ts
pub fn journal_directory(get: &dyn Fn(&str) -> Option<String>) -> std::path::PathBuf {
    let present = |name: &str| get(name).filter(|value| !value.is_empty());
    let home = present("HOME").or_else(|| present("USERPROFILE")).unwrap_or_default();
    let base = if let Some(over) = present("SEMIO_HOST_CAPACITY_DIRECTORY") { return std::path::PathBuf::from(over).join(DIRECTORY); }
    else if cfg!(target_os = "macos") { std::path::PathBuf::from(&home).join("Library").join("Caches") }
    else if cfg!(windows) { present("LOCALAPPDATA").map_or_else(|| std::path::PathBuf::from(&home).join("AppData").join("Local"), std::path::PathBuf::from) }
    else { present("XDG_CACHE_HOME").filter(|value| std::path::Path::new(value).is_absolute()).map_or_else(|| std::path::PathBuf::from(&home).join(".cache"), std::path::PathBuf::from) };
    base.join("semio").join("host-capacity").join(DIRECTORY)
}

/// 📝️ Notes before it is sent that this process sends `signal` (`TERM`, `KILL`, ...) to `target` (a pid, or minus a process group) for `reason`; never fails the signal.
pub fn record_kill(target: i32, signal: &str, reason: &str) {
    static SEQUENCE: AtomicU32 = AtomicU32::new(0);
    let (_, ppid, _) = ids();
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let command = std::env::args().collect::<Vec<_>>().join(" ").chars().take(300).collect::<String>();
    let directory = journal_directory(&|name| std::env::var(name).ok());
    let line = kill_record_json(at, std::process::id(), ppid, &command, reason, Some(target), Some(&format!("SIG{signal}")));
    let _ = std::fs::create_dir_all(&directory).and_then(|()| std::fs::write(directory.join(format!("{at}-{}-{}.json", std::process::id(), SEQUENCE.fetch_add(1, Relaxed))), line));
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_journal_directory_ignores_the_temporary_directory_and_honours_the_override() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        assert_eq!(super::journal_directory(&env(&[("SEMIO_HOST_CAPACITY_DIRECTORY", "/state"), ("TMPDIR", "/a")])), std::path::PathBuf::from("/state/stop-requests"));
        assert_eq!(super::journal_directory(&env(&[("SEMIO_HOST_CAPACITY_DIRECTORY", "/state"), ("TMPDIR", "/b")])), std::path::PathBuf::from("/state/stop-requests"));
        let plain = super::journal_directory(&env(&[("HOME", "/home/u"), ("TMPDIR", "/a")]));
        assert!(plain.ends_with("semio/host-capacity/stop-requests") && !plain.starts_with("/a"));
    }

    #[test]
    fn writes_the_lines_of_the_shared_fixture() {
        let cases = include_str!("../../🎛️owned-execution/🪦️death-note/🧪️tests/🧫️kill-record/cases.tsv");
        let expected = include_str!("../../🎛️owned-execution/🪦️death-note/🧪️tests/🧫️kill-record/expected.jsonl");
        assert_eq!(cases.lines().count(), expected.lines().count());
        for (case, want) in cases.lines().zip(expected.lines()) {
            let f: Vec<&str> = case.split('\t').collect();
            let optional = |text: &str| (!text.is_empty()).then(|| text.to_string());
            let got = super::kill_record_json(f[0].parse().unwrap(), f[1].parse().unwrap(), f[2].parse().unwrap(), &f[6].replace("\\t", "\t"), f[5], optional(f[3]).map(|t| t.parse().unwrap()), optional(f[4]).as_deref());
            assert_eq!(got, want);
        }
    }
}
