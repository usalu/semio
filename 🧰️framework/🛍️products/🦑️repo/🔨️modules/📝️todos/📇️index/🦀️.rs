//! 📇️ The persisted todo index: the todos of every scanned file keyed by path, so listing them reads nothing it already knows. A cold build scans the checkout once, in parallel, reporting every folder it enters and stopping when the observer says so. A warm read asks the operating system's change journal what moved since the recorded point and re-reads only those paths; where no journal answers it compares modification times and sizes against a second, stamp table and re-reads only the files whose stamp moved. The index is a projection of [`scan_todos`]: the list it answers is element for element the one a full scan answers.
//!
//! No record is ever updated in place: a change replaces the todos of the paths it names, the document is written atomically (temp file, then rename), the last writer wins and an unreadable or other-version file is ignored (full rescan). Deleting the files is the rebuild switch.
//!
//! @see ../🧬️schema/🔣️.json (`TodoIndex`, `TodoStamps`)

use super::*;
use semio_framework_filesystem_folder_watch as folder_watch;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[path = "📦️stamps/🦀️.rs"]
mod stamps;

use stamps::{Entry as Stamp, FileStamp, Table};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const VERSION: u64 = 1;
const RACY_NANOS: u64 = 2_000_000_000;
const TRUST_MILLIS: u64 = 3_600_000;
const PATIENCE: Duration = Duration::from_secs(10);
const WORKERS: usize = 4;
const VERIFY_MILLIS: u64 = 86_400_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Hit {
    name: String,
    description: String,
    line: i64,
}

type Key = Vec<String>;
type Hits = BTreeMap<Key, Vec<Hit>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Feed {
    volume: String,
    id: u64,
    at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct Row {
    path: String,
    todos: Vec<Hit>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Document {
    version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    feed: Option<Feed>,
    files: Vec<Row>,
}

/// 🧭️ How a listing was answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// 📜️ From the persisted index and the operating system's change journal.
    Journal,
    /// ⏱️ From the persisted index and the stamp table, re-reading the files whose stamp moved.
    Stamps,
    /// 🧊️ From a full scan, because no usable index existed.
    Cold,
}

/// 📋️ What a listing cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub mode: Mode,
    pub extracted: usize,
}

/// 💾️ Where the index and its stamp table live.
#[derive(Debug, Clone)]
pub struct IndexFiles {
    pub index: PathBuf,
    pub stamps: PathBuf,
}

/// 📇️ The todo index of one checkout.
pub struct TodoIndex<'a> {
    root: &'a Path,
    files: IndexFiles,
    journal: bool,
    observe: &'a (dyn Fn(&str) -> bool + Sync),
    recorder: Option<&'a (dyn Fn(&Path) + Sync)>,
}

fn now_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |span| span.as_millis() as u64)
}

fn nanos(metadata: &std::fs::Metadata) -> u64 {
    metadata.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |span| span.as_nanos() as u64)
}

fn scanned(name: &str) -> bool {
    name == TODO_MARKDOWN_NAME || TODO_SCAN_EXTENSIONS.contains(&extension_of(name).as_str())
}

fn walkable(name: &str) -> bool {
    !TODO_SKIPPED_DIRECTORIES.contains(&name) && !(name.starts_with('.') && name != semio_framework_repo_workspace::SEMIO_DIR_NAME)
}

fn key_of(path: &str) -> Key {
    let mut key: Key = path.split('/').map(str::to_string).collect();
    if let Some(last) = key.last_mut().filter(|last| *last == TODO_MARKDOWN_NAME) { last.clear(); }
    key
}

fn path_of(key: &[String]) -> String {
    key.iter().map(|segment| if segment.is_empty() { TODO_MARKDOWN_NAME } else { segment.as_str() }).collect::<Vec<_>>().join("/")
}

fn todo_of(key: &[String], hit: &Hit) -> Todo {
    let path = path_of(key);
    let markdown = key.last().is_some_and(String::is_empty);
    let (parent_id, location) = if markdown {
        (key[..key.len() - 1].join("/"), Location { file_path: path, line: 0, column: 0 })
    } else {
        (path.clone(), Location { file_path: path, line: hit.line, column: 1 })
    };
    Todo { id: identity::slugify(&hit.name), name: hit.name.clone(), description: hit.description.clone(), parent_id, location: Some(location) }
}

fn extract(tree: &FsTodoTree, path: &str) -> Vec<Hit> {
    let Some(document) = tree.read(path) else { return Vec::new() };
    let todos = if path.rsplit('/').next() == Some(TODO_MARKDOWN_NAME) {
        parse_todo_markdown(&document, path.strip_suffix(TODO_MARKDOWN_NAME).map_or("", |folder| folder.trim_end_matches('/')))
    } else {
        parse_todo_comments(&document, path)
    };
    todos.into_iter().map(|todo| Hit { line: todo.location.map_or(0, |location| location.line), name: todo.name, description: todo.description }).collect()
}

fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let file = std::fs::File::open(path).ok()?;
    serde_json::from_reader(std::io::BufReader::new(file)).ok()
}

fn save<T: Serialize>(path: &Path, value: &T) {
    if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
    let staged = path.with_extension(format!("{}.tmp", std::process::id()));
    let written = std::fs::File::create(&staged).ok().and_then(|file| serde_json::to_writer(std::io::BufWriter::new(file), value).ok());
    if written.is_none() || (std::fs::rename(&staged, path).is_err() && (std::fs::remove_file(path).is_err() || std::fs::rename(&staged, path).is_err())) {
        let _ = std::fs::remove_file(&staged);
    }
}

#[derive(Default)]
struct Local {
    folders: Vec<(String, Stamp)>,
    hits: Vec<(Key, Vec<Hit>)>,
    gone: Vec<String>,
    gone_files: Vec<Key>,
    extracted: usize,
    changed: bool,
}

fn merge(hits: &mut Hits, found: &mut Local) {
    for folder in found.gone.drain(..) {
        let segments: Key = folder.split('/').map(str::to_string).collect();
        hits.retain(|key, _| !key.starts_with(&segments));
    }
    for key in found.gone_files.drain(..) { hits.remove(&key); }
    for (key, todos) in found.hits.drain(..) {
        if todos.is_empty() { hits.remove(&key); } else { hits.insert(key, todos); }
    }
}

#[derive(Default)]
struct Queue {
    items: Vec<String>,
}

struct Walk<'a> {
    tree: &'a FsTodoTree,
    table: &'a Table,
    verify: bool,
    recorded: u64,
    started: u64,
    observe: &'a (dyn Fn(&str) -> bool + Sync),
    stopped: std::sync::atomic::AtomicBool,
    queue: Mutex<Queue>,
    pending: AtomicUsize,
    idle: AtomicUsize,
    wake: Condvar,
    total: Mutex<Local>,
}

impl Walk<'_> {
    fn settled(&self, mtime: u64) -> bool { mtime != 0 && mtime.saturating_add(RACY_NANOS) <= self.recorded }

    fn visit(&self, path: &str, local: &mut Local) -> Vec<String> {
        if self.stopped.load(Ordering::Relaxed) { return Vec::new(); }
        if !(self.observe)(path) {
            self.stopped.store(true, Ordering::Relaxed);
            return Vec::new();
        }
        let Some(mtime) = std::fs::metadata(self.tree.absolute(path)).ok().map(|metadata| nanos(&metadata)) else {
            local.gone.push(path.to_string());
            return Vec::new();
        };
        let known = self.table.find(path);
        let trusted = known.as_ref().filter(|known| known.mtime == mtime && self.settled(mtime));
        if let (Some(known), false) = (trusted, self.verify) {
            local.folders.push((path.to_string(), Stamp::Kept(known.start, known.end)));
            return known.dirs.iter().map(|name| join_path(path, name)).collect();
        }
        let (dirs, names) = match trusted {
            Some(known) => (known.dirs.iter().map(|name| name.to_string()).collect::<Vec<_>>(), known.files.iter().map(|file| file.0.to_string()).collect::<Vec<_>>()),
            None => {
                local.changed = true;
                let (mut dirs, mut names) = (Vec::new(), Vec::new());
                for entry in self.tree.children(path) {
                    let name = entry.path.rsplit('/').next().unwrap_or_default().to_string();
                    if entry.is_dir { dirs.push(name); } else if scanned(&name) { names.push(name); }
                }
                dirs.sort_unstable();
                names.sort_unstable();
                (dirs, names)
            }
        };
        let previous: HashMap<&str, (u64, u64)> = known.as_ref().map(|known| known.files.iter().map(|file| (file.0, (file.1, file.2))).collect()).unwrap_or_default();
        if let Some(known) = &known {
            for old in known.dirs.iter().filter(|old| !dirs.iter().any(|name| name == *old)) { local.gone.push(join_path(path, old)); }
            for old in known.files.iter().filter(|old| !names.iter().any(|name| name == old.0)) { local.gone_files.push(key_of(&join_path(path, old.0))); }
        }
        let mut files: Vec<FileStamp> = Vec::with_capacity(names.len());
        let mut moved = false;
        for name in names {
            let file = join_path(path, &name);
            let Some(metadata) = std::fs::metadata(self.tree.absolute(&file)).ok().filter(std::fs::Metadata::is_file) else {
                local.gone_files.push(key_of(&file));
                moved = true;
                continue;
            };
            let (modified, size) = (nanos(&metadata), metadata.len());
            if !previous.get(name.as_str()).is_some_and(|stamp| *stamp == (modified, size) && self.settled(modified)) {
                local.extracted += 1;
                moved = true;
                local.hits.push((key_of(&file), extract(self.tree, &file)));
            }
            files.push((name, modified, size));
        }
        local.changed |= moved;
        let stamped = if mtime.saturating_add(RACY_NANOS) > self.started { 0 } else { mtime };
        match (trusted, moved) {
            (Some(known), false) => local.folders.push((path.to_string(), Stamp::Kept(known.start, known.end))),
            _ => local.folders.push((path.to_string(), Stamp::Fresh { mtime: stamped, dirs: dirs.clone(), files })),
        }
        dirs.into_iter().map(|name| join_path(path, &name)).collect()
    }

    fn take(&self) -> Option<String> {
        let mut queue = self.queue.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            if let Some(path) = queue.items.pop() { return Some(path); }
            if self.pending.load(Ordering::SeqCst) == 0 || self.stopped.load(Ordering::Relaxed) { return None; }
            self.idle.fetch_add(1, Ordering::SeqCst);
            queue = self.wake.wait_timeout(queue, Duration::from_millis(2)).unwrap_or_else(std::sync::PoisonError::into_inner).0;
            self.idle.fetch_sub(1, Ordering::SeqCst);
        }
    }

    fn work(&self) {
        let mut local = Local::default();
        let mut mine: Vec<String> = Vec::new();
        while let Some(path) = mine.pop().or_else(|| self.take()) {
            let children = self.visit(&path, &mut local);
            self.pending.fetch_add(children.len(), Ordering::SeqCst);
            mine.extend(children);
            if self.pending.fetch_sub(1, Ordering::SeqCst) == 1 { self.wake.notify_all(); }
            if self.idle.load(Ordering::Relaxed) > 0 && mine.len() > 1 {
                let share = mine.split_off(mine.len() / 2);
                self.queue.lock().unwrap_or_else(std::sync::PoisonError::into_inner).items.extend(share);
                self.wake.notify_all();
            }
        }
        self.wake.notify_all();
        let mut total = self.total.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        total.folders.append(&mut local.folders);
        total.hits.append(&mut local.hits);
        total.gone.append(&mut local.gone);
        total.gone_files.append(&mut local.gone_files);
        total.extracted += local.extracted;
        total.changed |= local.changed;
    }
}

fn scan(tree: &FsTodoTree, start: &str, table: &Table, verify: bool, observe: &(dyn Fn(&str) -> bool + Sync)) -> Option<Local> {
    let started = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |span| span.as_nanos() as u64);
    let walk = Walk {
        tree, table, verify, recorded: table.at, started, observe,
        stopped: AtomicBool::new(false),
        queue: Mutex::new(Queue { items: vec![start.to_string()] }),
        pending: AtomicUsize::new(1),
        idle: AtomicUsize::new(0),
        wake: Condvar::new(),
        total: Mutex::new(Local::default()),
    };
    let workers = std::thread::available_parallelism().map_or(1, usize::from).clamp(1, WORKERS);
    std::thread::scope(|scope| {
        for _ in 0..workers { scope.spawn(|| walk.work()); }
    });
    if walk.stopped.load(Ordering::Relaxed) { return None; }
    Some(walk.total.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner))
}

fn cancelled() -> TodoError {
    TodoError::Port("request cancelled".into())
}

impl<'a> TodoIndex<'a> {
    /// 🌱️ The index of a checkout, persisted in `files`, observed by nobody.
    pub fn new(root: &'a Path, files: IndexFiles) -> Self {
        Self { root, files, journal: true, observe: &|_| true, recorder: None }
    }

    /// 📜️ Whether the operating system's change journal may answer; off, only the stamp table validates.
    pub fn with_journal(mut self, journal: bool) -> Self {
        self.journal = journal;
        self
    }

    /// 📈️ Reports every folder a scan enters and stops the scan when the observer returns `false`.
    pub fn with_observer(mut self, observe: &'a (dyn Fn(&str) -> bool + Sync)) -> Self {
        self.observe = observe;
        self
    }

    /// 🎙️ Called with the journal folder when no journal can be read, so a long lived process that records the checkout (Linux has no system journal) can be started for the next listing.
    pub fn with_recorder(mut self, ensure: &'a (dyn Fn(&Path) + Sync)) -> Self {
        self.recorder = Some(ensure);
        self
    }

    /// 📋️ Every todo the checkout carries, in the order of [`scan_todos`].
    pub fn list(&self) -> Result<Vec<Todo>, TodoError> {
        self.list_reported().map(|(todos, _)| todos)
    }

    /// 🧾️ The same list with what answering it cost.
    pub fn list_reported(&self) -> Result<(Vec<Todo>, Report), TodoError> {
        let tree = FsTodoTree::new(self.root);
        if tree.workspace.is_err() {
            return Ok((scan_todos(&tree), Report { mode: Mode::Cold, extracted: 0 }));
        }
        let document = load::<Document>(&self.files.index).filter(|document| document.version == VERSION);
        let had = document.is_some();
        let mut feed = document.as_ref().and_then(|document| document.feed.clone());
        let mut hits: Hits = document.into_iter().flat_map(|document| document.files).map(|entry| (key_of(&entry.path), entry.todos)).collect();
        let (mode, extracted, changed) = match self.catch_up(&tree, &mut hits, &mut feed)? {
            Some((extracted, changed)) => (Mode::Journal, extracted, changed),
            None => {
                let (extracted, changed) = self.rebuild(&tree, &mut hits, &mut feed)?;
                (if had { Mode::Stamps } else { Mode::Cold }, extracted, changed)
            }
        };
        if changed {
            let files = hits.iter().map(|(key, todos)| Row { path: path_of(key), todos: todos.clone() }).collect();
            save(&self.files.index, &Document { version: VERSION, feed, files });
        }
        let todos = hits.iter().flat_map(|(key, found)| found.iter().map(|hit| todo_of(key, hit))).collect();
        Ok((todos, Report { mode, extracted }))
    }

    fn mark(&self, feed: &mut Option<Feed>, cursor: Option<folder_watch::Cursor>) -> bool {
        let next = cursor.map(|cursor| Feed { volume: cursor.volume, id: cursor.id, at: now_millis() });
        let moved = next.as_ref().map(|next| (&next.volume, next.id)) != feed.as_ref().map(|feed| (&feed.volume, feed.id));
        *feed = next;
        moved
    }

    fn folder(&self) -> &Path {
        self.files.index.parent().unwrap_or(self.root)
    }

    fn cursor(&self) -> Option<folder_watch::Cursor> {
        let cursor = if self.journal { folder_watch::cursor(self.root, self.folder()) } else { None };
        if cursor.is_none() && self.journal { if let Some(ensure) = self.recorder { ensure(self.folder()); } }
        cursor
    }

    fn rebuild(&self, tree: &FsTodoTree, hits: &mut Hits, feed: &mut Option<Feed>) -> Result<(usize, bool), TodoError> {
        let cursor = self.cursor();
        let table = Table::load(&self.files.stamps).unwrap_or_else(Table::empty);
        let started = now_millis();
        let verify = table.len() == 0 || started.saturating_sub(table.verified) > VERIFY_MILLIS;
        let mut found = scan(tree, "", &table, verify, self.observe).ok_or_else(cancelled)?;
        let before = hits.clone();
        merge(hits, &mut found);
        let moved = found.changed || found.folders.len() != table.len() || verify;
        if moved { stamps::write(&self.files.stamps, &table, started * 1_000_000, if verify { started } else { table.verified }, found.folders); }
        Ok((found.extracted, self.mark(feed, cursor) || moved || *hits != before))
    }

    fn catch_up(&self, tree: &FsTodoTree, hits: &mut Hits, feed: &mut Option<Feed>) -> Result<Option<(usize, bool)>, TodoError> {
        let Some(known) = feed.clone().filter(|known| self.journal && now_millis().saturating_sub(known.at) <= TRUST_MILLIS) else { return Ok(None) };
        let Some(cursor) = self.cursor() else { return Ok(None) };
        let since = folder_watch::Cursor { volume: known.volume, id: known.id };
        let Some(replay) = folder_watch::replay(self.root, &since, self.folder(), PATIENCE) else { return Ok(None) };
        let Ok(canonical) = std::fs::canonicalize(self.root) else { return Ok(None) };
        if replay.everything || replay.changes.iter().any(|change| change.rescan) { return Ok(None); }
        let (mut extracted, mut changed, mut seen) = (0, false, HashSet::new());
        for change in &replay.changes {
            let Ok(relative) = change.path.strip_prefix(&canonical) else { continue };
            let segments: Option<Vec<String>> = relative.components().map(|part| part.as_os_str().to_str().map(str::to_string)).collect();
            let Some(segments) = segments.filter(|segments| !segments.is_empty()) else { continue };
            if !seen.insert(segments.clone()) || !segments[..segments.len() - 1].iter().all(|segment| walkable(segment)) { continue; }
            let path = segments.join("/");
            let name = segments[segments.len() - 1].as_str();
            let metadata = std::fs::symlink_metadata(tree.absolute(&path)).ok();
            let before = hits.len();
            match metadata {
                Some(metadata) if metadata.is_file() && scanned(name) => {
                    let found = extract(tree, &path);
                    extracted += 1;
                    let key = key_of(&path);
                    let replaced = if found.is_empty() { hits.remove(&key) } else { hits.insert(key, found.clone()) };
                    changed |= replaced.as_ref() != (!found.is_empty()).then_some(&found);
                }
                Some(metadata) if metadata.is_dir() && change.appeared && walkable(name) => {
                    hits.retain(|key, _| !key.starts_with(&segments));
                    let mut found = scan(tree, &path, &Table::empty(), false, self.observe).ok_or_else(cancelled)?;
                    extracted += found.extracted;
                    merge(hits, &mut found);
                    changed = true;
                }
                Some(metadata) if metadata.is_dir() => {}
                _ => {
                    let key = key_of(&path);
                    hits.retain(|stored, _| stored != &key && !stored.starts_with(&segments));
                    changed |= hits.len() != before;
                }
            }
        }
        Ok(Some((extracted, self.mark(feed, Some(cursor)) || changed)))
    }
}

impl TodoLocator for TodoIndex<'_> {
    fn locate(&self, id: &str) -> Result<Option<String>, TodoError> {
        Ok(self.list()?.into_iter().find(|todo| todo.id == id).and_then(|todo| todo.location.map(|location| location.file_path)))
    }
}

/// 🎙️ Records the changes of a checkout into the file journal of `folder` until no listing asked for it within `idle`, `stop` is raised or the platform has no recorder (macOS and Windows read their own journal). The folders a todo scan never enters are not watched, except the ancestors of `folder`, so the barrier of a replay is seen.
pub fn record_changes(root: &Path, folder: &Path, idle: Duration, stop: &std::sync::atomic::AtomicBool) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        let (base, keep) = (std::fs::canonicalize(root)?, folder.to_path_buf());
        let skip = std::sync::Arc::new(move |path: &Path| {
            let Ok(relative) = path.strip_prefix(&base) else { return false };
            let names: Vec<_> = relative.components().filter_map(|part| part.as_os_str().to_str()).collect();
            !names.iter().all(|name| walkable(name)) && !keep.starts_with(path)
        });
        folder_watch::journal::record(root, folder, skip, idle, stop)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (root, folder, idle, stop);
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "the operating system keeps its own change journal"))
    }
}
