//! 📜️ Folder history: what changed below a folder since a recorded point, asked of the operating system's own persistent change journal, so a short lived process learns the changes of the time it was not running without walking the tree.
//!
//! One contract, three journals: macOS replays the FSEvents history of the volume (cursor = volume UUID and event id), Windows reads the NTFS change journal (cursor = volume serial and journal id, and the next USN), everywhere else a recorder process appends the events of an inotify watch to a journal file under the cache folder and keeps a liveness lease (cursor = journal id and byte offset, see [`journal`]). Whoever cannot answer answers `None` and the caller validates by comparing modification times.
//!
//! @see ../🧬️schema/🔣️.json (`History`)
//! @see https://developer.apple.com/documentation/coreservices/1443980-fseventstreamcreate
//! @see https://learn.microsoft.com/windows/win32/fileio/change-journals

use std::path::{Path, PathBuf};
use std::time::Duration;

/// 📌️ A point in the journal of one volume: the volume that issued the identifier and the identifier itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub volume: String,
    pub id: u64,
}

/// 🔔️ One changed path as the journal reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    pub folder: bool,
    pub appeared: bool,
    pub rescan: bool,
}

/// 📖️ Everything the journal reports after a cursor; `everything` when it lost events and only a full comparison is safe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replay {
    pub changes: Vec<Change>,
    pub everything: bool,
}

#[path = "📒️journal/🦀️.rs"]
pub mod journal;

#[cfg(target_os = "macos")]
#[path = "🍎️fsevents/🦀️.rs"]
mod native;
#[cfg(windows)]
#[path = "🪟️usn/🦀️.rs"]
mod native;
#[cfg(not(any(target_os = "macos", windows)))]
mod native {
    use super::{journal, Cursor, Replay};
    use std::path::Path;
    use std::time::Duration;

    pub(crate) fn cursor(_: &Path, folder: &Path) -> Option<Cursor> { journal::cursor(folder) }

    pub(crate) fn replay(root: &Path, since: &Cursor, folder: &Path, _: Duration) -> Option<Replay> { journal::replay(root, folder, since) }
}

/// 🧭️ The newest point of the journal of the volume below `root` (`folder` is where a file journal lives), `None` where no journal is readable.
pub fn cursor(root: &Path, folder: &Path) -> Option<Cursor> { native::cursor(root, folder) }

/// 🎞️ Replays the journal of the volume below `root` from `since` until everything that happened before the call is in it, `None` when the journal cannot answer within `patience`, belongs to another volume or is not readable here. The journal learns of a change a moment after it happened, so a marker file is created in `barrier` (a folder below `root`) and the replay is repeated until it reports the marker: changes are reported in order, so everything earlier is then in the answer. The marker is removed again and never reported.
pub fn replay(root: &Path, since: &Cursor, barrier: &Path, patience: Duration) -> Option<Replay> {
    let canonical = std::fs::canonicalize(root).ok()?;
    std::fs::create_dir_all(barrier).ok()?;
    let folder = std::fs::canonicalize(barrier).ok().filter(|folder| folder.starts_with(&canonical))?;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |span| span.as_nanos());
    let marker = folder.join(format!(".folder-history-{}-{nanos}", std::process::id()));
    std::fs::write(&marker, b"").ok()?;
    let deadline = std::time::Instant::now() + patience;
    let answer = loop {
        let Some(mut found) = native::replay(root, since, &folder, patience) else { break None };
        let seen = found.changes.iter().any(|change| change.path == marker);
        if seen || found.everything {
            found.changes.retain(|change| !change.path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(".folder-history-")));
            break Some(found);
        }
        if std::time::Instant::now() >= deadline { break None; }
        std::thread::sleep(Duration::from_millis(15));
    };
    let _ = std::fs::remove_file(&marker);
    answer
}
