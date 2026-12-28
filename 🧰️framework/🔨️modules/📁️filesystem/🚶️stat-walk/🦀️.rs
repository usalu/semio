//! 🚶️ Lists every directory of a tree once, in parallel, and takes the stamp of each entry without following links.
//!
//! On macOS one system call returns the names and stamps of a whole batch of a directory; elsewhere every entry is asked by itself.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};

#[cfg(target_os = "macos")]
#[path = "🍎️bulk/🦀️.rs"]
mod bulk;

/// 📇️ The stamp of one directory entry: times in nanoseconds, `mode` with the file type bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub size: u64,
    pub mtime: i64,
    pub ctime: i64,
    pub inode: u64,
    pub mode: u32,
}

/// 🏷️ What a directory entry is; a link is never followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Directory,
    File,
    Link,
    Other,
}

/// 🛣️ How directories are listed: `Native` uses the bulk call of the platform where there is one, `Lstat` asks for every entry by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Native,
    Lstat,
}

/// 🎛️ How a walk runs.
pub struct Walk<'a> {
    pub threads: usize,
    pub route: Route,
    pub cancelled: &'a AtomicBool,
}

/// 🚫️ Why a walk did not see the whole tree.
#[derive(Debug)]
pub enum Fault {
    Cancelled,
    Io(PathBuf, io::Error),
}

/// 🧾️ One entry of a directory.
pub type Listed = (OsString, Kind, Stamp);

/// 🔢️ The stamp of metadata that was taken without following links. Without POSIX metadata the change time, the inode and the device are zero.
#[cfg(unix)]
pub fn stamp_of(metadata: &fs::Metadata) -> Stamp {
    use std::os::unix::fs::MetadataExt;
    Stamp { size: metadata.size(), mtime: metadata.mtime() * 1_000_000_000 + metadata.mtime_nsec(), ctime: metadata.ctime() * 1_000_000_000 + metadata.ctime_nsec(), inode: metadata.ino(), mode: metadata.mode() }
}

/// 🔢️ The stamp of metadata that was taken without following links. Without POSIX metadata the change time, the inode and the device are zero.
#[cfg(not(unix))]
pub fn stamp_of(metadata: &fs::Metadata) -> Stamp {
    let mtime = metadata.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |time| time.as_nanos() as i64);
    let mode = if metadata.is_symlink() {
        0o120000
    } else if metadata.permissions().readonly() {
        0o100444
    } else {
        0o100644
    };
    Stamp { size: metadata.len(), mtime, ctime: 0, inode: 0, mode }
}

/// 👻️ Whether an entry or a directory is gone, or no longer a directory, since it was listed: a live tree changes under the walk.
fn vanished(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

fn list_lstat(directory: &Path) -> io::Result<Vec<Listed>> {
    fs::read_dir(directory)?
        .filter_map(|entry| match entry.and_then(|entry| Ok((fs::symlink_metadata(entry.path())?, entry))) {
            Err(error) if vanished(&error) => None,
            other => Some(other),
        })
        .map(|found| {
            let (metadata, entry) = found?;
            let kind = metadata.file_type();
            let kind = if kind.is_dir() {
                Kind::Directory
            } else if kind.is_file() {
                Kind::File
            } else if kind.is_symlink() {
                Kind::Link
            } else {
                Kind::Other
            };
            Ok((entry.file_name(), kind, stamp_of(&metadata)))
        })
        .collect()
}

/// 📃️ The entries of one directory, in the order the file system gives them.
pub fn list(route: Route, directory: &Path) -> io::Result<Vec<Listed>> {
    #[cfg(target_os = "macos")]
    if route == Route::Native {
        return bulk::list(directory);
    }
    let _ = route;
    list_lstat(directory)
}

/// 🌳️ Hands every entry below `root` to `visit` under its `/`-joined relative path, from several threads and in no order. `skip` gets the relative path of a directory (empty for the root) and a name in it; a skipped entry is neither visited nor entered. An entry or directory that vanishes during the walk is left out; `root` itself missing, or any other directory that cannot be listed, ends the walk.
pub fn walk(root: &Path, walk: &Walk, skip: impl Fn(&str, &OsStr) -> bool + Sync, visit: impl Fn(&str, Kind, Stamp) + Sync) -> Result<(), Fault> {
    let queue = Mutex::new((vec![(root.to_owned(), String::new())], 0usize, None::<Fault>));
    let waiting = Condvar::new();
    let threads = walk.threads.max(1);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let (directory, prefix) = {
                    let mut state = queue.lock().expect("walk");
                    loop {
                        if state.2.is_some() || state.0.is_empty() && state.1 == 0 {
                            waiting.notify_all();
                            return;
                        }
                        if let Some(next) = state.0.pop() {
                            state.1 += 1;
                            break next;
                        }
                        state = waiting.wait(state).expect("walk");
                    }
                };
                let listed = if walk.cancelled.load(Ordering::Relaxed) { Err(Fault::Cancelled) } else { list(walk.route, &directory).map_err(|error| Fault::Io(directory.clone(), error)) };
                let mut found = Vec::new();
                let failure = match listed {
                    Ok(entries) => {
                        for (name, kind, stamp) in entries {
                            if skip(&prefix, &name) {
                                continue;
                            }
                            let relative = if prefix.is_empty() { name.to_string_lossy().into_owned() } else { format!("{prefix}/{}", name.to_string_lossy()) };
                            visit(&relative, kind, stamp);
                            if kind == Kind::Directory {
                                found.push((directory.join(&name), relative));
                            }
                        }
                        None
                    }
                    Err(Fault::Io(_, error)) if !prefix.is_empty() && vanished(&error) => None,
                    Err(fault) => Some(fault),
                };
                let mut state = queue.lock().expect("walk");
                let spare = found.len().saturating_sub(1);
                state.0.append(&mut found);
                state.1 -= 1;
                if let Some(fault) = failure {
                    state.2.get_or_insert(fault);
                }
                if state.2.is_some() || state.0.is_empty() && state.1 == 0 {
                    waiting.notify_all();
                } else {
                    (0..spare.min(threads)).for_each(|_| waiting.notify_one());
                }
            });
        }
    });
    queue.into_inner().expect("walk").2.map_or(Ok(()), Err)
}

#[cfg(all(test, unix))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
