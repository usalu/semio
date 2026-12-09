//! 🌳️ Version control behind a tool-independent port; the system adapter drives the `git` command line.

use super::texts::{Failure, Outcome};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 🏁️ What one version control command left behind.
#[derive(Debug, Clone, Default)]
pub struct GitRun {
    pub status: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// 🔌️ The only way the commit workflow reaches version control.
pub trait GitPort: Send + Sync {
    /// 🏃️ Runs one command in a directory and feeds it optional input.
    fn run(&self, cwd: &Path, args: &[String], input: Option<&[u8]>) -> std::io::Result<GitRun>;
}

/// 🌿️ The adapter that drives the `git` command line.
pub struct SystemGit;

fn global_config_unreadable() -> bool {
    let configured = std::env::var("GIT_CONFIG_GLOBAL").ok().map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    let path = match configured {
        Some(path) => PathBuf::from(path),
        None => match std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            Some(home) => PathBuf::from(home).join(".gitconfig"),
            None => return false,
        },
    };
    match std::fs::read(&path) {
        Ok(_) => false,
        Err(error) => error.kind() != std::io::ErrorKind::NotFound || std::env::var_os("GIT_CONFIG_GLOBAL").is_some_and(|value| !value.is_empty()),
    }
}

impl GitPort for SystemGit {
    fn run(&self, cwd: &Path, args: &[String], input: Option<&[u8]>) -> std::io::Result<GitRun> {
        let mut command = semio_framework_repo_workspace::spawn_command("git");
        command.args(args).current_dir(cwd).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE");
        if global_config_unreadable() {
            command.env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        }
        command.stdin(if input.is_some() { std::process::Stdio::piped() } else { std::process::Stdio::null() });
        command.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        let mut child = command.spawn()?;
        let writer = input.map(|bytes| {
            let mut stdin = child.stdin.take().expect("piped stdin");
            let bytes = bytes.to_vec();
            std::thread::spawn(move || {
                let _ = stdin.write_all(&bytes);
            })
        });
        let mut stderr = child.stderr.take().expect("piped stderr");
        let reader = std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stderr.read_to_end(&mut buffer);
            buffer
        });
        let mut stdout = Vec::new();
        child.stdout.take().expect("piped stdout").read_to_end(&mut stdout)?;
        let status = child.wait()?;
        if let Some(writer) = writer {
            let _ = writer.join();
        }
        Ok(GitRun { status: status.code().unwrap_or(-1), stdout, stderr: reader.join().unwrap_or_default() })
    }
}

/// 🛑️ Tells a long operation to stop.
pub type Cancel = Arc<dyn Fn() -> bool + Send + Sync>;

/// 🧰️ The trimmed verdict of one command.
#[derive(Debug, Clone)]
pub struct Said {
    pub ok: bool,
    pub out: String,
}

const LOCK_ATTEMPTS: u32 = 20;
const LOCK_DELAY_MS: u64 = 300;

/// 🌳️ A repository bound to a port, its root and a cancellation signal.
#[derive(Clone)]
pub struct Git {
    port: Arc<dyn GitPort>,
    pub root: PathBuf,
    cancel: Cancel,
}

impl Git {
    /// 🌱️ Opens the worktree root that contains `start`.
    pub fn open(port: Arc<dyn GitPort>, start: &Path, cancel: Cancel) -> Git {
        let git = Git { port, root: start.to_path_buf(), cancel };
        let top = git.raw(&["rev-parse", "--show-toplevel"], None);
        let root = if top.status == 0 { String::from_utf8_lossy(&top.stdout).trim().to_owned() } else { String::new() };
        Git { root: if root.is_empty() { start.to_path_buf() } else { PathBuf::from(root) }, ..git }
    }

    /// 🛑️ Fails with a cancellation once the signal is raised.
    pub fn check(&self) -> Outcome<()> {
        if (self.cancel)() { Err(Failure::Cancelled) } else { Ok(()) }
    }

    /// 📡️ Whether the signal is raised.
    pub fn cancelled(&self) -> bool {
        (self.cancel)()
    }

    /// 🏃️ Runs one command without interpretation.
    pub fn raw(&self, args: &[&str], input: Option<&[u8]>) -> GitRun {
        let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.port.run(&self.root, &owned, input).unwrap_or_else(|error| GitRun { status: -1, stdout: Vec::new(), stderr: error.to_string().into_bytes() })
    }

    /// ⏳️ Runs one command and retries on a concurrent `index.lock` so another process mid-write does not fail the commit.
    pub fn git(&self, args: &[&str]) -> Said {
        for attempt in 1..=LOCK_ATTEMPTS {
            let run = self.raw(args, None);
            if run.status == 0 {
                return Said { ok: true, out: String::from_utf8_lossy(&run.stdout).trim().to_owned() };
            }
            let bytes = if run.stderr.is_empty() { &run.stdout } else { &run.stderr };
            let out = String::from_utf8_lossy(bytes).trim().to_owned();
            if attempt < LOCK_ATTEMPTS && lock_message(&out) && !self.cancelled() {
                std::thread::sleep(std::time::Duration::from_millis(LOCK_DELAY_MS));
                continue;
            }
            return Said { ok: false, out };
        }
        Said { ok: false, out: "git: index.lock retry budget exhausted".to_owned() }
    }

    /// 📁️ The git directory.
    pub fn git_dir(&self) -> PathBuf {
        let run = self.raw(&["rev-parse", "--git-dir"], None);
        let dir = String::from_utf8_lossy(&run.stdout).trim().to_owned();
        if run.status != 0 { return self.root.join(".git"); }
        let path = PathBuf::from(&dir);
        if path.is_absolute() { path } else { self.root.join(path) }
    }

    /// 📜️ Every tracked path.
    pub fn tracked_paths(&self) -> Vec<String> {
        let run = self.raw(&["ls-files", "-z"], None);
        if run.status != 0 { return Vec::new(); }
        String::from_utf8_lossy(&run.stdout).split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect()
    }

    /// 🗂️ The names staged in the index.
    pub fn cached_names(&self, extra: &[&str]) -> Vec<String> {
        let mut args = vec!["diff", "--cached", "--name-only", "-z"];
        args.extend_from_slice(extra);
        let run = self.raw(&args, None);
        if run.status != 0 { return Vec::new(); }
        String::from_utf8_lossy(&run.stdout).split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect()
    }

    /// 🪢️ Whether history reads through a shallow boundary.
    pub fn shallow(&self) -> bool {
        self.git(&["rev-parse", "--is-shallow-repository"]).out == "true"
    }

    /// ✉️ The configured user email.
    pub fn email(&self) -> String {
        self.git(&["config", "user.email"]).out
    }

    /// 🔖️ The commit HEAD points to, when there is one.
    pub fn head(&self) -> Option<String> {
        let run = self.raw(&["rev-parse", "HEAD"], None);
        let head = String::from_utf8_lossy(&run.stdout).trim().to_owned();
        (run.status == 0 && !head.is_empty()).then_some(head)
    }
}

fn lock_message(out: &str) -> bool {
    out.find("Unable to create '").is_some_and(|index| out[index..].contains("index.lock'"))
}
