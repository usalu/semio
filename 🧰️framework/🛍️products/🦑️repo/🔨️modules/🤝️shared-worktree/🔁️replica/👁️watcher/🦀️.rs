//! 👁️ The change watcher of a replica: one tool-independent interface over FSEvents (macOS), inotify (Linux) and ReadDirectoryChangesW (Windows), reached through system calls only, with a polling fallback that takes over when a native backend cannot be opened.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json
//! @see https://developer.apple.com/documentation/coreservices/file_system_events
//! @see https://man7.org/linux/man-pages/man7/inotify.7.html
//! @see https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw

use semio_framework_watch_policy::roots::Layout;
use std::path::Path;

#[path = "🔄️poll/🦀️.rs"]
pub mod poll;
#[cfg(target_os = "macos")]
#[path = "🍎️fsevents/🦀️.rs"]
mod fsevents;
#[cfg(target_os = "linux")]
#[path = "🐧️inotify/🦀️.rs"]
mod inotify;
#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod windows;

/// 🏷️ What happened to a path: it came, went or moved (`Rename`), or its content or metadata changed (`Change`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Change, Rename }

/// 📨️ What a watcher reports: an event at a worktree-relative POSIX path, a loss of events (the consumer must walk the tree), or the end of the watcher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message { Event { kind: Kind, path: String }, Overflow, Failed(String) }

/// 🔌️ One way to learn of changes; `drain` never blocks and returns what arrived since the last call.
pub trait Backend: Send {
    /// 🏷️ The name of the backend (`fsevents`, `inotify`, `windows`, `poll`).
    fn name(&self) -> &'static str;
    /// 📥️ The messages that arrived since the last call.
    fn drain(&mut self) -> Vec<Message>;
}

/// 🎛️ Which backend to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice { Native, Poll }

/// 👁️ An open watcher over one worktree.
pub struct Watch { backend: Box<dyn Backend>, fallback: Option<String> }

impl Watch {
    /// 📥️ The messages that arrived since the last call.
    pub fn drain(&mut self) -> Vec<Message> { self.backend.drain() }
    /// 🏷️ The name of the backend in use.
    pub fn backend(&self) -> &'static str { self.backend.name() }
    /// 🪂️ Why the polling fallback runs instead of the native backend, when it does.
    pub fn fallback(&self) -> Option<&str> { self.fallback.as_deref() }
}

fn native(root: &Path, layout: &Layout) -> Result<Box<dyn Backend>, String> {
    #[cfg(target_os = "macos")]
    return fsevents::open(root, layout).map(|backend| Box::new(backend) as Box<dyn Backend>);
    #[cfg(target_os = "linux")]
    return inotify::open(root, layout).map(|backend| Box::new(backend) as Box<dyn Backend>);
    #[cfg(windows)]
    return windows::open(root, layout).map(|backend| Box::new(backend) as Box<dyn Backend>);
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    { let _ = (root, layout); Err("no native watcher on this platform".to_owned()) }
}

/// 🔓️ Opens a watcher: the native backend of the platform, else the polling fallback with the reason it was needed. `poll_milliseconds` is the shortest wait between two scans of the fallback.
pub fn open(root: &Path, layout: &Layout, poll_milliseconds: u64) -> Watch {
    match native(root, layout) {
        Ok(backend) => Watch { backend, fallback: None },
        Err(reason) => Watch { backend: Box::new(poll::Poll::new(root, layout, poll_milliseconds)), fallback: Some(reason) },
    }
}

/// 🔓️ Opens exactly the chosen backend; the native one reports why it cannot be opened.
pub fn open_with(root: &Path, layout: &Layout, choice: Choice, poll_milliseconds: u64) -> Result<Watch, String> {
    match choice {
        Choice::Native => native(root, layout).map(|backend| Watch { backend, fallback: None }),
        Choice::Poll => Ok(Watch { backend: Box::new(poll::Poll::new(root, layout, poll_milliseconds)), fallback: None }),
    }
}

/// 🧭️ The path of an absolute event path below the root, as a POSIX path; `None` for the root itself and for paths outside.
pub fn relative(root: &Path, absolute: &Path) -> Option<String> {
    let rest = absolute.strip_prefix(root).ok()?;
    let parts: Vec<String> = rest.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
    if parts.is_empty() { None } else { Some(parts.join("/")) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
