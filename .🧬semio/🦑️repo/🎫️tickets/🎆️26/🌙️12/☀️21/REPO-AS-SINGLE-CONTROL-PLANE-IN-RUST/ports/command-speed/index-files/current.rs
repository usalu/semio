//! ⏱️ The rows of the checkout, never slower than the walk: from the index when it answers in time, else from the walk, which alone answers for a small tree; a reader at a terminal may have the last listing at once while the index checks it. See [`super`].

use super::*;
use semio_framework_repo_tree_index::{read_proven, write_proven};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PATIENCE: Duration = Duration::from_secs(2);
const TRUSTED_SECONDS: u64 = 3600;
const REFRESHING: Duration = Duration::from_secs(120);
const INDEXED_FOLDERS: usize = 1000;
const LAST: [&str; 5] = [".🧬semio", "🦑️repo", "⚡️cache", "codebase-index", "last-listing"];

/// 🧭️ Which source answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// 📇️ The tree index.
    Index(Mode),
    /// 🚶️ The walk.
    Walk,
}

/// 📨️ What a reader of the current rows hears; a row is a path and whether it is a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found<'a> {
    /// ⏳️ The rows of a listing of this age follow as [`Found::Old`]; the current rows come after the check.
    Stale(Duration),
    /// 🕰️ A row of the last listing, not current.
    Old(&'a str, bool),
    /// ✅️ A current row.
    Row(&'a str, bool),
}

/// 🧾️ How the current rows were answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Current {
    pub route: Route,
    pub unchecked: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Last {
    fingerprint: String,
    at: u64,
    folders: usize,
    rows: Vec<(String, bool)>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |span| span.as_secs())
}

impl Codebase {
    /// ⏱️ Visits the current rows. `ordered` takes the component order of the walk for files or folders, else the whole-tree walk; `interim` allows the last listing before the check.
    #[allow(clippy::too_many_arguments)]
    pub fn visit_current(&self, files: bool, folders: bool, ordered: bool, interim: bool, check: &(dyn Fn() -> bool + Sync), observe: &(dyn Fn(&str) -> bool + Sync), visit: &mut dyn FnMut(Found<'_>) -> bool) -> Result<Current, IndexError> {
        let walked = Current { route: Route::Walk, unchecked: Vec::new() };
        let usable = |last: &Last| last.folders >= INDEXED_FOLDERS && (interim || now().saturating_sub(last.at) < TRUSTED_SECONDS);
        let Some(last) = self.last_listing().filter(usable) else {
            return if self.walk_rows(files, folders, ordered, &mut || check(), &mut |path, folder| visit(Found::Row(path, folder))) { Ok(walked) } else { Err(IndexError::Cancelled) };
        };
        let age = now().saturating_sub(last.at);
        let abandoned = AtomicBool::new(false);
        std::thread::scope(|scope| -> Result<Current, IndexError> {
            let (send, receive) = mpsc::sync_channel(1);
            let abandoned = &abandoned;
            scope.spawn(move || {
                let listen = |folder: &str| !abandoned.load(Ordering::Relaxed) && check() && observe(folder);
                let _ = send.send(self.listed(Some(PATIENCE), &listen));
            });
            let answered = if interim {
                let early = if age < TRUSTED_SECONDS { receive.recv_timeout(PATIENCE).ok() } else { None };
                if early.is_none() {
                    let shown = visit(Found::Stale(Duration::from_secs(age)))
                        && last.rows.iter().filter(|row| if row.1 { folders } else { files }).all(|(path, folder)| check() && visit(Found::Old(path, *folder)));
                    if !shown {
                        abandoned.store(true, Ordering::Relaxed);
                        return Err(IndexError::Cancelled);
                    }
                }
                Some(match early {
                    Some(listed) => listed?,
                    None => receive.recv().map_err(|_| IndexError::Cancelled)??,
                })
            } else {
                let started = Instant::now();
                let mut held = Some(Vec::<(String, bool)>::new());
                let mut answer = None;
                let complete = self.walk_rows(files, folders, ordered, &mut || check(), &mut |path, folder| {
                    let Some(rows) = &mut held else { return visit(Found::Row(path, folder)) };
                    if let Ok(Ok(listed)) = receive.try_recv() {
                        answer = Some(listed);
                        return false;
                    }
                    rows.push((path.to_owned(), folder));
                    if started.elapsed() < PATIENCE { return true; }
                    abandoned.store(true, Ordering::Relaxed);
                    held.take().unwrap_or_default().iter().all(|(path, folder)| visit(Found::Row(path, *folder)))
                });
                if answer.is_none() {
                    abandoned.store(true, Ordering::Relaxed);
                    let flushed = complete && held.take().unwrap_or_default().iter().all(|(path, folder)| visit(Found::Row(path, *folder)));
                    return if flushed { Ok(Current { route: Route::Walk, unchecked: Vec::new() }) } else { Err(IndexError::Cancelled) };
                }
                answer
            };
            let Some(listed) = answered else { return Err(IndexError::Cancelled) };
            self.emit(&listed, files, folders, check, visit)
        })
    }

    /// 🔄️ Brings the index and the last listing up to date; what the detached refresh runs.
    pub fn refresh_index(&self) -> Result<(), IndexError> {
        let listed = self.listing(&|_| true)?;
        self.emit(&listed, false, false, &|| true, &mut |_| true).map(|_| ())
    }

    /// 🎟️ Whether this process should start a refresh: none was started in the last two minutes.
    pub fn claim_refresh(&self) -> bool {
        let marker = self.cached(&LAST).with_extension("refreshing");
        let recent = marker.metadata().and_then(|metadata| metadata.modified()).is_ok_and(|at| at.elapsed().is_ok_and(|age| age < REFRESHING));
        !recent && marker.parent().is_some_and(|folder| std::fs::create_dir_all(folder).is_ok()) && std::fs::write(&marker, []).is_ok()
    }

    fn walk_rows(&self, files: bool, folders: bool, ordered: bool, mut check: &mut dyn FnMut() -> bool, visit: &mut dyn FnMut(&str, bool) -> bool) -> bool {
        if !ordered { return self.visit_whole_tree_paths(files, &mut check, &mut |path, folder| visit(path, folder)); }
        if folders { return self.visit_scope_folders_after("", "", &mut check, &mut |path| visit(path, true)); }
        self.visit_scope_files_after("", "", &mut check, &mut |path| visit(path, false))
    }

    fn emit(&self, listed: &Listed<'_>, files: bool, folders: bool, check: &(dyn Fn() -> bool + Sync), visit: &mut dyn FnMut(Found<'_>) -> bool) -> Result<Current, IndexError> {
        let mut rows = Vec::new();
        let complete = listed.visit_after("", "", true, true, &mut || check(), &mut |path, folder| {
            rows.push((path.to_owned(), folder));
            !(if folder { folders } else { files }) || visit(Found::Row(path, folder))
        });
        if !complete { return Err(IndexError::Cancelled); }
        let last = Last { fingerprint: listed.source.fingerprint(), at: now(), folders: listed.listing.folders.len(), rows };
        if let Ok(body) = serde_json::to_vec(&last) { write_proven(&self.cached(&LAST), &body); }
        Ok(Current { route: Route::Index(listed.mode()), unchecked: listed.unchecked() })
    }

    fn last_listing(&self) -> Option<Last> {
        read_proven(&self.cached(&STORE))?;
        let last: Last = serde_json::from_slice(&read_proven(&self.cached(&LAST))?).ok()?;
        (last.fingerprint == self.considered().fingerprint()).then_some(last)
    }
}

#[cfg(test)]
#[path = "../../../../🧪️tests/⏱️current-rows/🦀️.rs"]
mod tests;
