//! 🌱️ Refreshes the authored playground inventory away from the calling terminal.
use std::{io, path::Path, process::{Child, Command, Stdio}, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};

#[cfg(windows)]
#[path = "../../../../../../🔨️modules/⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"]
mod windows_child;

struct RefreshChild {
    child: Child,
    #[cfg(windows)]
    job: windows_child::ChildJob,
}

impl RefreshChild {
    fn start(root: &Path, language: &str) -> io::Result<Self> {
        let mut command = Command::new("repo");
        command.arg(format!("--language={language}")).args(["dev", "catalog"]).current_dir(root).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(unix)] {
            use std::os::unix::process::CommandExt;
            Ok(Self { child: command.process_group(0).spawn()? })
        }
        #[cfg(windows)] {
            windows_child::configure_console(&mut command);
            let (child, job) = windows_child::ChildJob::spawn(&mut command, false)?;
            Ok(Self { child, job })
        }
    }

    fn cancel(&mut self) {
        #[cfg(unix)] {
            unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
            if let Ok(pid) = i32::try_from(self.child.id()) { unsafe { kill(-pid, 9); } }
        }
        #[cfg(windows)]
        let _ = self.job.terminate(1);
        let _ = self.child.wait();
    }
}

/// 🚦️ Reuses the playground publication receipt and bounds the original refresh command.
pub(super) fn refresh_playgrounds(root: &Path, language: &str, cancelled: &AtomicBool) -> Result<(), String> {
    if cancelled.load(Ordering::Relaxed) { return Ok(()); }
    let mut refresh = RefreshChild::start(root, language).map_err(|error| format!("Playground catalog refresh could not start: {error}"))?;
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match refresh.child.try_wait() {
            Ok(Some(status)) => return if status.success() { Ok(()) } else { Err(format!("Playground catalog refresh exited with {status}")) },
            Ok(None) => {}
            Err(error) => {
                refresh.cancel();
                return Err(format!("Playground catalog refresh failed: {error}"));
            }
        }
        let stopped = cancelled.load(Ordering::Relaxed);
        if stopped || Instant::now() >= deadline {
            refresh.cancel();
            return if stopped { Ok(()) } else { Err("Playground catalog refresh timed out".into()) };
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}
