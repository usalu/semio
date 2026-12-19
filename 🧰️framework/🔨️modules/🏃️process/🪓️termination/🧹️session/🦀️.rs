//! 🧹️ Session ownership of owned build trees: every owned command is tagged with its owner, a sentinel ends an abandoned group, and a sweep ends what provably has no owner left.
//! @see ../🧬️schema/🔣️.json `Session`
//! @see ./🟦️.ts

use std::process::Command;
use std::sync::OnceLock;

fn schema() -> &'static serde_json::Value {
    static SCHEMA: OnceLock<serde_json::Value> = OnceLock::new();
    SCHEMA.get_or_init(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("termination schema"))
}

fn policy() -> &'static serde_json::Value { &schema()["definitions"]["Session"]["const"] }

fn variable() -> &'static str { policy()["tokenVariable"].as_str().expect("session token variable") }

/// 🏷️ One process that carries a session token: its pid, program name and the pid of the session that owns it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tagged { pub pid: i32, pub program: String, pub owner: i32 }

/// 🎫️ The token of this process as owner: `<pid>-<creation time in ms>`.
pub fn token() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    format!("{}-{now}", std::process::id())
}

/// 🏷️ Marks a command, and so everything it starts, as owned by this process.
pub fn tag(command: &mut Command) { command.env(variable(), token()); }

/// 🔎️ The owner pid a token names (`<pid>-<digits>`), nothing for anything else or for pid 1 and below.
pub fn owner_of(token: &str) -> Option<i32> {
    let (pid, created) = token.split_once('-')?;
    if created.is_empty() || !created.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    pid.parse::<i32>().ok().filter(|pid| *pid > 1)
}

fn program_of(first: &str) -> String { first.rsplit(['/', '\\']).next().unwrap_or(first).to_owned() }

/// 📋️ Reads the rows of `ps -A -ww -E -o pid=,command=` (macOS appends the environment to the command) that carry a session token; every other row is skipped.
pub fn parse_tagged(text: &str) -> Vec<Tagged> {
    let mark = format!("{}=", variable());
    text.lines().filter_map(|line| {
        let line = line.trim_start();
        let (pid, rest) = line.split_once(char::is_whitespace)?;
        let at = rest.find(&format!(" {mark}")).map(|at| at + 1).or_else(|| rest.starts_with(&mark).then_some(0))?;
        let token = rest[at + mark.len()..].split_whitespace().next()?;
        let first = rest.split_whitespace().next()?;
        Some(Tagged { pid: pid.parse().ok()?, program: program_of(first), owner: owner_of(token)? })
    }).collect()
}

/// 🪦️ The processes among `tagged` that are provably orphaned build processes: a swept program whose owning session does not exist any more.
pub fn orphans(tagged: &[Tagged], alive: &dyn Fn(i32) -> bool) -> Vec<Tagged> {
    let programs = policy()["sweepPrograms"].as_array().expect("swept programs");
    tagged.iter().filter(|row| row.pid > 1 && programs.iter().any(|name| name.as_str() == Some(row.program.as_str())) && !alive(row.owner)).cloned().collect()
}

#[cfg(unix)]
mod host {
    use super::*;
    use std::io::Write;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Stdio};
    use std::time::{Duration, Instant};

    unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; fn setsid() -> i32; }

    /// 💓️ Whether a process of this pid exists (one that cannot be signalled for lack of permission exists too).
    pub fn alive(pid: i32) -> bool { unsafe { kill(pid, 0) == 0 || std::io::Error::last_os_error().raw_os_error() == Some(1) } }

    const SENTINEL: &str = r#"read line; [ "$line" = done ] && exit 0; kill -s TERM -- "-$1" 2>/dev/null; sleep "$2"; kill -s KILL -- "-$1" 2>/dev/null"#;

    /// 🛡️ The sentinel of one owned group: a `sh` in its own session that holds the read end of a pipe only this owner holds the write end of. `finish` (or dropping it) sends `done`; an owner that ends any other way, SIGKILL included, closes the pipe and the sentinel ends the whole group.
    pub struct Sentinel(Option<Child>);

    impl Sentinel {
        pub fn arm(group: i32) -> Self {
            let (_, grace) = crate::admitted::termination_waits();
            let mut command = Command::new(policy()["sentinelShell"].as_str().expect("sentinel shell"));
            command.args(["-c", SENTINEL, "sentinel", &group.to_string(), &grace.as_secs().max(1).to_string()]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).env_remove(variable());
            unsafe { command.pre_exec(|| if setsid() >= 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }); }
            Self(command.spawn().ok())
        }

        pub fn finish(&mut self) {
            let Some(mut child) = self.0.take() else { return };
            if let Some(mut input) = child.stdin.take() { let _ = input.write_all(b"done\n"); }
            let _ = child.wait();
        }
    }

    impl Drop for Sentinel { fn drop(&mut self) { self.finish(); } }

    /// 🗂️ The processes of this machine that carry a session token: `ps -E` on macOS, `/proc/<pid>/environ` on Linux.
    #[cfg(target_os = "macos")]
    pub fn table() -> Vec<Tagged> {
        let output = Command::new("ps").args(["-A", "-ww", "-E", "-o", "pid=,command="]).env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null()).output();
        output.map_or_else(|_| Vec::new(), |output| parse_tagged(&String::from_utf8_lossy(&output.stdout)))
    }

    /// 🗃️ The processes of this machine that carry a session token: `/proc/<pid>/environ`.
    #[cfg(target_os = "linux")]
    pub fn table() -> Vec<Tagged> {
        let mark = format!("{}=", variable());
        std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|entry| {
            let pid: i32 = entry.file_name().to_str()?.parse().ok()?;
            let environment = std::fs::read(entry.path().join("environ")).ok()?;
            let token = environment.split(|byte| *byte == 0).find_map(|row| std::str::from_utf8(row).ok()?.strip_prefix(&mark).map(str::to_owned))?;
            let command = std::fs::read(entry.path().join("cmdline")).ok()?;
            let first = String::from_utf8_lossy(command.split(|byte| *byte == 0).next()?).into_owned();
            Some(Tagged { pid, program: program_of(&first), owner: owner_of(&token)? })
        }).collect()
    }

    /// 🈳️ No process table on this host: nothing is tagged.
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub fn table() -> Vec<Tagged> { Vec::new() }

    /// 🧹️ Ends every orphaned build process of the machine (SIGTERM, the grace of the termination policy, SIGKILL for what is left) and answers the processes it ended. Only processes that carry a session token whose owner is gone are touched, never one by its program name alone.
    pub fn sweep() -> Vec<Tagged> {
        let found = orphans(&table(), &alive);
        if found.is_empty() { return found; }
        for row in &found { crate::kill_record::record_kill(row.pid, "TERM", "orphaned build process: its owner session is gone"); unsafe { kill(row.pid, 15); } }
        let (poll, grace) = crate::admitted::termination_waits();
        let deadline = Instant::now() + grace;
        while found.iter().any(|row| alive(row.pid)) && Instant::now() < deadline { std::thread::sleep(poll.min(Duration::from_millis(100))); }
        let remaining = orphans(&table(), &alive);
        for row in found.iter().filter(|row| remaining.iter().any(|left| left.pid == row.pid)) { crate::kill_record::record_kill(row.pid, "KILL", "orphaned build process survived the grace"); unsafe { kill(row.pid, 9); } }
        found
    }

    /// ⏱️ Whether this machine is due a sweep, and marks it done: at most one per interval, decided by the mtime of a marker in the temporary directory.
    pub fn due() -> bool {
        let directory = std::env::temp_dir().join(policy()["stateDirectory"].as_str().expect("session state directory"));
        let marker = directory.join("swept");
        let interval = Duration::from_millis(policy()["sweepIntervalMilliseconds"].as_u64().expect("sweep interval"));
        let fresh = std::fs::metadata(&marker).and_then(|meta| meta.modified()).ok().and_then(|at| at.elapsed().ok()).is_some_and(|age| age < interval);
        if fresh { return false; }
        let _ = std::fs::create_dir_all(&directory);
        std::fs::write(&marker, std::process::id().to_string()).is_ok()
    }
}

#[cfg(unix)]
pub use host::{alive, due, sweep, table, Sentinel};

/// 🗣️ The bilingual notice of one sweep, `<English> / <German>`.
pub fn notice(ended: &[Tagged]) -> String {
    let texts = &schema()["definitions"]["SessionTexts"]["const"];
    let listed = policy()["listedProcesses"].as_u64().expect("listed processes") as usize;
    let list = ended.iter().take(listed).map(|row| format!("{} {} (session {})", row.pid, row.program, row.owner)).collect::<Vec<_>>().join("; ") + &if ended.len() > listed { format!("; +{}", ended.len() - listed) } else { String::new() };
    let fill = |language: &str| texts[language]["swept"].as_str().unwrap_or_default().replace("{count}", &ended.len().to_string()).replace("{list}", &list);
    format!("{} / {}", fill("en"), fill("de"))
}

/// 🚦️ Runs the throttled sweep before an owned swept program (cargo, rustc, ...) starts and says on standard error what it ended; nothing on a host without a process table.
pub fn sweep_before(command: &Command) {
    #[cfg(unix)]
    {
        let program = program_of(&command.get_program().to_string_lossy());
        let swept = policy()["sweepPrograms"].as_array().expect("swept programs").iter().any(|name| name.as_str() == Some(program.as_str()));
        if !swept || !due() { return; }
        let ended = sweep();
        if !ended.is_empty() { eprintln!("{}", notice(&ended)); }
    }
    #[cfg(not(unix))]
    let _ = command;
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
