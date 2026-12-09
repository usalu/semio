//! 🔌️ The tool-independent interface of the programs the cleaner consults: git, disk usage, the process table.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// 🛑️ Why a cleaning stops before it finishes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Cancelled,
    Failed(String),
}

impl std::fmt::Display for Stop {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Stop::Cancelled => formatter.write_str("cancelled / abgebrochen"),
            Stop::Failed(message) => formatter.write_str(message),
        }
    }
}

/// ⏸️ Cancellation and progress of one cleaning.
pub struct Control<'a> {
    pub cancelled: &'a dyn Fn() -> bool,
    pub progress: &'a dyn Fn(&str),
}

impl Control<'_> {
    /// 🛑️ Fails with [`Stop::Cancelled`] once the owner asked to stop.
    pub fn check(&self) -> Result<(), Stop> {
        if (self.cancelled)() { Err(Stop::Cancelled) } else { Ok(()) }
    }
}

/// 🧰️ Everything the cleaner asks of the outside world.
pub trait Tools {
    /// 🌿️ Exact NUL-delimited paths of `git ls-files -z <args>` below `root`; `None` when git fails, times out or prints a non-UTF-8 path.
    fn git_paths(&self, root: &Path, args: &[&str], timeout: Duration, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>>;
    /// 📏️ Allocated bytes of a directory tree where the platform has a fast answer.
    fn disk_usage(&self, path: &Path) -> Option<u64>;
    /// 📸️ The command line of every live process; `None` when the table is unreadable.
    fn process_commands(&self) -> Option<Vec<String>>;
    /// 💓️ Whether a process id is alive; `None` when it cannot be told.
    fn process_alive(&self, pid: u64) -> Option<bool>;
    /// 🗑️ Removes a path from the git index and the working tree.
    fn git_remove(&self, root: &Path, relative: &str);
    /// 📜️ Runs a script of the checkout through the repository launcher with inherited streams and returns its exit code.
    fn run_script(&self, script: &Path, arguments: &[String], directory: &Path) -> i32;
}

/// 🖥️ The operating system's own tools.
pub struct SystemTools;

fn git_command(root: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(root).env_clear();
    command.envs(std::env::vars_os().filter(|(name, _)| !name.to_string_lossy().to_ascii_uppercase().starts_with("GIT_")));
    command.env("GIT_OPTIONAL_LOCKS", "0").env("GIT_CEILING_DIRECTORIES", root.parent().unwrap_or(root));
    command
}

impl Tools for SystemTools {
    fn git_paths(&self, root: &Path, args: &[&str], timeout: Duration, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
        let mut child = git_command(root).arg("ls-files").arg("-z").args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let mut stdout = child.stdout.take()?;
        let reader = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut stdout, &mut bytes).map(|_| bytes)
        });
        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() < timeout && !cancelled() => std::thread::sleep(Duration::from_millis(5)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        };
        let bytes = reader.join().ok()?.ok()?;
        if !status.success() { return None; }
        let text = String::from_utf8(bytes).ok()?;
        Some(text.split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect())
    }

    fn disk_usage(&self, path: &Path) -> Option<u64> {
        if cfg!(windows) { return None; }
        let output = Command::new("du").arg("-sk").arg(path).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        if !output.status.success() { return None; }
        let kibibytes: u64 = String::from_utf8_lossy(&output.stdout).split_whitespace().next()?.parse().ok()?;
        Some(kibibytes * 1024)
    }

    fn process_commands(&self) -> Option<Vec<String>> {
        let output = if cfg!(windows) {
            Command::new("powershell.exe").args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_Process | ForEach-Object { $_.CommandLine }"]).output().ok()?
        } else {
            Command::new("ps").args(["-axo", "pid=,ppid=,stat=,command="]).output().ok()?
        };
        output.status.success().then(|| String::from_utf8_lossy(&output.stdout).lines().map(str::to_owned).collect())
    }

    fn process_alive(&self, pid: u64) -> Option<bool> {
        if cfg!(windows) {
            let output = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH"]).output().ok()?;
            return Some(String::from_utf8_lossy(&output.stdout).contains(&pid.to_string()));
        }
        let output = Command::new("kill").args(["-0", &pid.to_string()]).stdin(Stdio::null()).output().ok()?;
        Some(output.status.success() || String::from_utf8_lossy(&output.stderr).contains("not permitted"))
    }

    fn run_script(&self, script: &Path, arguments: &[String], directory: &Path) -> i32 {
        let program = std::env::current_exe().unwrap_or_else(|_| "repo".into());
        Command::new(program).arg(script).args(arguments).current_dir(directory).status().ok().and_then(|status| status.code()).unwrap_or(1)
    }

    fn git_remove(&self, root: &Path, relative: &str) {
        let _ = git_command(root).args(["rm", "-f", "--", relative]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}
