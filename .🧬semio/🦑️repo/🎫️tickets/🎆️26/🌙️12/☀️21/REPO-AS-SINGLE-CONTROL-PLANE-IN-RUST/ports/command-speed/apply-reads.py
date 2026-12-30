"""🏎️ Turn-7 wiring of the read-command repairs (preflight, fleet why-not-ready, tree goal): exact hunks and new files, nothing written when one no longer fits. Usage: python3 apply-reads.py [--check]"""
import os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
WALK = MODULES + "🤝️shared-worktree/🚶️walk/"
BUILD = MODULES + "📚️library/🏗️build/"
READ = BUILD + "🩺️preflight/🔁️graph-laws/📖️read/🦀️.rs"
COMMAND = BUILD + "🩺️preflight/⌨️command/🦀️.rs"
FLEET = BUILD + "🚢️fleet-status/⌨️command/🦀️.rs"
WHY = BUILD + "🚢️fleet-status/🩺️why-not-ready/"
TICKETS = MODULES + "🎫️tickets/"
INDEX = TICKETS + "📇️index/🦀️.rs"
PORT = MODULES + "🔗️graphql/🎥️context-port/🦀️.rs"
CONTEXT = MODULES + "🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs"
TREE = MODULES + "⌨️cli/🧭️repo-cli/🗂️tree-source-and-search/🦀️.rs"
HUNKS = []
NEW = {}


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


NEW[WALK + "🗃️memo/🦀️.rs"] = r'''//! 🗃️ What an earlier walk read, proven current by file identity: device, inode, size, modification and change time. A proven folder is not opened and a proven file is not read again. Where the platform names no file identity, everything is read every time.

use std::{collections::HashMap, ffi::OsString, fs, io, path::{Path, PathBuf}, sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex, PoisonError}, time::{Duration, SystemTime, UNIX_EPOCH}};

const MAGIC: &[u8] = b"semio-walk-memo-1\n";

/// 🧩️ What a folder entry is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind { Folder, File, Link, Other }

/// 📛️ One folder entry as the file system names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Named { pub raw: OsString, pub kind: Kind }

/// 📂️ The entries of one folder, read from the file system.
pub fn list(folder: &Path) -> io::Result<Vec<Named>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let Ok(kind) = entry.file_type() else { continue };
        let kind = if kind.is_dir() { Kind::Folder } else if kind.is_file() { Kind::File } else if kind.is_symlink() { Kind::Link } else { Kind::Other };
        names.push(Named { raw: entry.file_name(), kind });
    }
    Ok(names)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp { device: u64, inode: u64, size: u64, modified: u64, changed: u64 }

#[cfg(unix)]
fn stamp(path: &Path) -> Option<Stamp> {
    use std::os::unix::fs::MetadataExt;
    let found = fs::metadata(path).ok()?;
    let nanos = |seconds: i64, rest: i64| u64::try_from(seconds).unwrap_or(0).saturating_mul(1_000_000_000).saturating_add(u64::try_from(rest).unwrap_or(0));
    Some(Stamp { device: found.dev(), inode: found.ino(), size: found.size(), modified: nanos(found.mtime(), found.mtime_nsec()), changed: nanos(found.ctime(), found.ctime_nsec()) })
}

#[cfg(not(unix))]
fn stamp(_: &Path) -> Option<Stamp> { None }

#[cfg(unix)]
fn encode_names(names: &[Named]) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let mut out = Vec::new();
    for named in names {
        let bytes = named.raw.as_bytes();
        out.push(match named.kind { Kind::Folder => 0, Kind::File => 1, Kind::Link => 2, Kind::Other => 3 });
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    out
}

#[cfg(unix)]
fn decode_names(mut bytes: &[u8]) -> Option<Vec<Named>> {
    use std::os::unix::ffi::OsStringExt;
    let mut names = Vec::new();
    while let Some((&kind, rest)) = bytes.split_first() {
        let length = u32::from_le_bytes(rest.get(..4)?.try_into().ok()?) as usize;
        let name = rest.get(4..4 + length)?.to_vec();
        let kind = match kind { 0 => Kind::Folder, 1 => Kind::File, 2 => Kind::Link, 3 => Kind::Other, _ => return None };
        names.push(Named { raw: OsString::from_vec(name), kind });
        bytes = &rest[4 + length..];
    }
    Some(names)
}

#[cfg(not(unix))]
fn encode_names(_: &[Named]) -> Vec<u8> { Vec::new() }

#[cfg(not(unix))]
fn decode_names(_: &[u8]) -> Option<Vec<Named>> { None }

struct Row { stamp: Stamp, value: Arc<[u8]> }

type Rows = HashMap<(u64, u64), Row>;

fn decode(bytes: &[u8]) -> Option<Rows> {
    let mut bytes = bytes.strip_prefix(MAGIC)?;
    let mut rows = Rows::new();
    while !bytes.is_empty() {
        let head = bytes.get(..44)?;
        let word = |at: usize| head[at * 8..at * 8 + 8].try_into().ok().map(u64::from_le_bytes);
        let stamp = Stamp { device: word(0)?, inode: word(1)?, size: word(2)?, modified: word(3)?, changed: word(4)? };
        let length = u32::from_le_bytes(head[40..44].try_into().ok()?) as usize;
        rows.insert((stamp.device, stamp.inode), Row { stamp, value: bytes.get(44..44 + length)?.into() });
        bytes = &bytes[44 + length..];
    }
    Some(rows)
}

/// 🧠️ One stored memo and what this run proved of it or read anew; only what this run asked for is kept.
pub struct Memo { file: PathBuf, horizon: u64, stored: Rows, used: Mutex<Rows>, fresh: AtomicUsize, reads: AtomicUsize }

impl Memo {
    /// 📖️ Loads the memo at `file`; what changed within `settle` of now is read but never kept, so a change within one tick of the file system clock cannot hide.
    pub fn open(file: PathBuf, settle: Duration) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().saturating_sub(settle);
        let stored = fs::read(&file).ok().and_then(|bytes| decode(&bytes)).unwrap_or_default();
        Self { file, horizon: u64::try_from(now.as_nanos()).unwrap_or(u64::MAX), stored, used: Mutex::default(), fresh: AtomicUsize::new(0), reads: AtomicUsize::new(0) }
    }

    fn recall(&self, stamp: Stamp) -> Option<Arc<[u8]>> {
        let key = (stamp.device, stamp.inode);
        let value = self.stored.get(&key).filter(|row| row.stamp == stamp)?.value.clone();
        self.used.lock().unwrap_or_else(PoisonError::into_inner).insert(key, Row { stamp, value: value.clone() });
        Some(value)
    }

    fn keep(&self, stamp: Stamp, value: Vec<u8>) {
        if stamp.modified.max(stamp.changed) >= self.horizon { return; }
        self.used.lock().unwrap_or_else(PoisonError::into_inner).insert((stamp.device, stamp.inode), Row { stamp, value: value.into() });
        self.fresh.fetch_add(1, Ordering::Relaxed);
    }

    /// 📂️ The entries of one folder, from the memo while the folder is unchanged.
    pub fn list(&self, folder: &Path) -> io::Result<Vec<Named>> {
        let stamp = stamp(folder);
        if let Some(names) = stamp.and_then(|stamp| self.recall(stamp)).and_then(|value| decode_names(&value)) { return Ok(names); }
        self.reads.fetch_add(1, Ordering::Relaxed);
        let names = list(folder)?;
        if let Some(stamp) = stamp { self.keep(stamp, encode_names(&names)); }
        Ok(names)
    }

    /// 📄️ The bytes of one file, from the memo while the file is unchanged.
    pub fn read(&self, file: &Path) -> io::Result<Vec<u8>> {
        let stamp = stamp(file);
        if let Some(value) = stamp.and_then(|stamp| self.recall(stamp)) { return Ok(value.to_vec()); }
        self.reads.fetch_add(1, Ordering::Relaxed);
        let bytes = fs::read(file)?;
        if let Some(stamp) = stamp { self.keep(stamp, bytes.clone()); }
        Ok(bytes)
    }

    /// 🔢️ How many folders and files this run had to read.
    pub fn reads(&self) -> usize { self.reads.load(Ordering::Relaxed) }

    /// 💾️ Replaces the stored memo in one step when this run learned or dropped something.
    pub fn save(&self) -> io::Result<()> {
        let used = self.used.lock().unwrap_or_else(PoisonError::into_inner);
        if self.fresh.load(Ordering::Relaxed) == 0 && used.len() == self.stored.len() { return Ok(()); }
        let mut out = MAGIC.to_vec();
        for row in used.values() {
            let stamp = row.stamp;
            for word in [stamp.device, stamp.inode, stamp.size, stamp.modified, stamp.changed] { out.extend_from_slice(&word.to_le_bytes()); }
            out.extend_from_slice(&(row.value.len() as u32).to_le_bytes());
            out.extend_from_slice(&row.value);
        }
        if let Some(parent) = self.file.parent() { fs::create_dir_all(parent)?; }
        let staged = self.file.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&staged, out)?;
        fs::rename(&staged, &self.file).inspect_err(|_| { let _ = fs::remove_file(&staged); })
    }
}

#[cfg(all(test, unix))]
#[path = "../🧪️tests/🗃️memo/🦀️.rs"]
mod tests;
'''

NEW[WALK + "🧫️fixtures/🗃️memo.json"] = '''{
  "files": {".gitignore": "*.log\\nbuild/\\n", "a/one.txt": "1", "a/b/two.txt": "2", "a/b/skip.log": "x", "build/out.bin": "x", "c/three.txt": "3"},
  "tracked": ["a/one.txt"],
  "steps": [
    {"name": "cold", "found": [".gitignore", "a/b/two.txt", "c/three.txt"], "reads": 5},
    {"name": "warm", "found": [".gitignore", "a/b/two.txt", "c/three.txt"], "reads": 0},
    {"name": "a file is added", "write": {"a/b/four.txt": "4"}, "found": [".gitignore", "a/b/four.txt", "a/b/two.txt", "c/three.txt"], "reads": 1},
    {"name": "a file is edited in place", "write": {"c/three.txt": "33"}, "found": [".gitignore", "a/b/four.txt", "a/b/two.txt", "c/three.txt"], "reads": 0},
    {"name": "the ignore file is edited", "write": {".gitignore": "*.log\\n"}, "found": [".gitignore", "a/b/four.txt", "a/b/two.txt", "build/out.bin", "c/three.txt"], "reads": 2},
    {"name": "a file is removed", "remove": ["c/three.txt"], "found": [".gitignore", "a/b/four.txt", "a/b/two.txt", "build/out.bin"], "reads": 1}
  ]
}
'''

NEW[WALK + "🧪️tests/🗃️memo/🦀️.rs"] = r'''use super::*;
use crate::{git, untracked_with};
use serde_json::Value;
use std::process::Command;

fn run(root: &Path, args: &[&str]) -> Vec<String> {
    let answer = Command::new("git").args(args).current_dir(root).output().unwrap();
    assert!(answer.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&answer.stderr));
    answer.stdout.split(|&byte| byte == 0).filter(|part| !part.is_empty()).map(|part| String::from_utf8_lossy(part).into_owned()).collect()
}

fn write(path: PathBuf, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[test]
fn an_unchanged_folder_is_not_opened_and_the_list_stays_that_of_git() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🗃️memo.json")).unwrap();
    let base = std::env::temp_dir().join(format!("semio-walk-memo-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let root = base.join("tree");
    for (path, content) in fixture["files"].as_object().unwrap() { write(root.join(path), content.as_str().unwrap()); }
    run(&root, &["init", "-q"]);
    for path in fixture["tracked"].as_array().unwrap() { run(&root, &["add", path.as_str().unwrap()]); }
    for step in fixture["steps"].as_array().unwrap() {
        for (path, content) in step["write"].as_object().into_iter().flatten() { write(root.join(path), content.as_str().unwrap()); }
        for path in step["remove"].as_array().into_iter().flatten() { fs::remove_file(root.join(path.as_str().unwrap())).unwrap(); }
        std::thread::sleep(Duration::from_millis(30));
        let tracked = run(&root, &["ls-files", "-z", "-c"]);
        let memo = Memo::open(base.join("memo.bin"), Duration::ZERO);
        let found = untracked_with(&root, &git::rules(&root).unwrap(), &tracked, Some(&memo), &|| false, &|_| {}).unwrap();
        memo.save().unwrap();
        let name = step["name"].as_str().unwrap();
        assert_eq!(serde_json::json!(found), step["found"], "{name}");
        assert_eq!(found, run(&root, &["-c", "core.excludesfile=", "ls-files", "-z", "-o", "--exclude-standard"]), "{name}");
        assert_eq!(memo.reads() as u64, step["reads"].as_u64().unwrap(), "{name}");
    }
    let _ = fs::remove_dir_all(&base);
}
'''

WALK_RS = WALK + "🦀️.rs"
hunk(WALK_RS, """pub mod git;
""", """pub mod git;

#[path = "🗃️memo/🦀️.rs"]
pub mod memo;
""")
hunk(WALK_RS, """    progress: &'a (dyn Fn(usize) + Sync),
}
""", """    progress: &'a (dyn Fn(usize) + Sync),
    memo: Option<&'a memo::Memo>,
}
""")
hunk(WALK_RS, """        let reader = match fs::read_dir(&job.real) {
            Ok(reader) => reader,
""", """        let listing = match self.memo.map_or_else(|| memo::list(&job.real), |memo| memo.list(&job.real)) {
            Ok(listing) => listing,
""")
hunk(WALK_RS, """        for entry in reader {
            let entry = entry?;
            let Ok(kind) = entry.file_type() else { continue };
            let raw = entry.file_name();
            let name""", """        for memo::Named { raw, kind } in listing {
            let name""")
hunk(WALK_RS, """            if !(kind.is_dir() || kind.is_file() || kind.is_symlink()) { continue; }
            declared |= kind.is_file() && name == self.rules.ignore_file;
            children.push(Child { name, raw, folder: kind.is_dir() });""", """            if kind == memo::Kind::Other { continue; }
            declared |= kind == memo::Kind::File && name == self.rules.ignore_file;
            children.push(Child { name, raw, folder: kind == memo::Kind::Folder });""")
hunk(WALK_RS, """            match fs::read(job.real.join(&self.rules.ignore_file)) {""", """            let ignore = job.real.join(&self.rules.ignore_file);
            match self.memo.map_or_else(|| fs::read(&ignore), |memo| memo.read(&ignore)) {""")
hunk(WALK_RS, """    listed(root, rules, tracked, false, cancelled, progress)
}
""", """    listed(root, rules, tracked, false, None, cancelled, progress)
}

/// 🔍️ [`untracked`] that leaves unopened what `memo` proves unchanged.
pub fn untracked_with(root: &Path, rules: &Rules, tracked: &[String], memo: Option<&memo::Memo>, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(usize) + Sync)) -> io::Result<Vec<String>> {
    listed(root, rules, tracked, false, memo, cancelled, progress)
}
""")
hunk(WALK_RS, "    listed(root, rules, tracked, true, cancelled, progress)", "    listed(root, rules, tracked, true, None, cancelled, progress)")
hunk(WALK_RS, "fn listed(root: &Path, rules: &Rules, tracked: &[String], hidden: bool, cancelled", "fn listed(root: &Path, rules: &Rules, tracked: &[String], hidden: bool, memo: Option<&memo::Memo>, cancelled")
hunk(WALK_RS, "levels: AtomicUsize::new(0), cancelled, progress };", "levels: AtomicUsize::new(0), cancelled, progress, memo };")

hunk(READ, """use semio_framework_replica_walk as walk;
""", """use semio_framework_replica_walk as walk;
pub use walk::memo::Memo;
""")
hunk(READ, """    pub fn files(&self, progress: &(dyn Fn(usize) + Sync)) -> io::Result<Option<Listing>> {
""", """    pub fn files(&self, progress: &(dyn Fn(usize) + Sync)) -> io::Result<Option<Listing>> { self.files_with(None, progress) }

    /// 🗃️ [`Checkout::files`] that leaves unopened the folders `memo` proves unchanged.
    pub fn files_with(&self, memo: Option<&Memo>, progress: &(dyn Fn(usize) + Sync)) -> io::Result<Option<Listing>> {
""")
hunk(READ, "walk::untracked(&self.root, &walk::git::rules(&self.root)?, &tracked, self.check, progress)?", "walk::untracked_with(&self.root, &walk::git::rules(&self.root)?, &tracked, memo, self.check, progress)?")
hunk(READ, """impl Source for Checkout<'_> {""", """/// 🧠️ A checkout whose tables are read again only when their file identity changed.
pub struct Remembered<'a> { pub checkout: &'a Checkout<'a>, pub memo: &'a Memo }

impl Source for Remembered<'_> {
    fn read(&self, path: &str) -> Option<String> {
        self.memo.read(&self.checkout.root.join(path)).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }

    fn ignored(&self, probes: &[String]) -> io::Result<Vec<String>> { self.checkout.ignored(probes) }
}

impl Source for Checkout<'_> {""")

hunk(COMMAND, "//! ⌨️ Runs the repository preflight natively: independent steps side by side, their results in a stable order, with progress and cancellation; it changes nothing.",
     "//! ⌨️ Runs the repository preflight natively: independent steps side by side, the quick ones first in a stable order, with progress and cancellation; it changes nothing but its own proof of unchanged folders and tables under `.cache`.")
hunk(COMMAND, "mpsc, LazyLock, Mutex, PoisonError}", "mpsc, Arc, LazyLock, Mutex, PoisonError, TryLockError}")
hunk(COMMAND, """fn graph_step(language: Option<&str>, root: &Path, watch: &Watch) -> io::Result<Outcome> {""", """/// 🗂️ The one file list of a run, walked by whichever step asks first and shared with the others.
#[derive(Default)]
struct SharedListing { walked: AtomicUsize, listing: Mutex<Option<Option<Arc<laws::read::Listing>>>> }

fn listing(root: &Path, shared: &SharedListing, watch: &Watch) -> io::Result<Option<Arc<laws::read::Listing>>> {
    let stopped = || watch.stopped();
    let show = |folders: usize| watch.stage("listing", vec![("folders", folders.to_string())]);
    let mut held = loop {
        show(shared.walked.load(Ordering::Relaxed));
        match shared.listing.try_lock() {
            Ok(held) => break held,
            Err(TryLockError::Poisoned(held)) => break held.into_inner(),
            Err(TryLockError::WouldBlock) if stopped() => return Err(io::Error::from(io::ErrorKind::Interrupted)),
            Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(10)),
        }
    };
    if let Some(found) = &*held { return Ok(found.clone()); }
    let folders = laws::read::Memo::open(root.join(".cache").join("f").join("preflight-folders.bin"), Duration::from_secs(2));
    let checkout = laws::read::Checkout { root: root.to_owned(), check: &stopped };
    let found = checkout.files_with(Some(&folders), &|count| { shared.walked.store(count, Ordering::Relaxed); show(count) })?.map(Arc::new);
    let _ = folders.save();
    *held = Some(found.clone());
    Ok(found)
}

fn graph_step(language: Option<&str>, root: &Path, shared: &SharedListing, watch: &Watch) -> io::Result<Outcome> {""")
hunk(COMMAND, """    watch.stage("listing", vec![("folders", "0".to_owned())]);
    let Some(listing) = checkout.files(&|folders| watch.stage("listing", vec![("folders", folders.to_string())]))? else {""", """    let tables = laws::read::Memo::open(root.join(".cache").join("f").join("preflight-tables.bin"), Duration::from_secs(2));
    let Some(listing) = listing(root, shared, watch)? else {""")
hunk(COMMAND, "laws::read::world(listing.files, &checkout, &stopped, ", "laws::read::world(listing.files.clone(), &laws::read::Remembered { checkout: &checkout, memo: &tables }, &stopped, ")
hunk(COMMAND, """    watch.stage("judging", Vec::new());
""", """    let _ = tables.save();
    watch.stage("judging", Vec::new());
""")
hunk(COMMAND, "fn names_step(language: Option<&str>, root: &Path, worker: &NameWorker, watch: &Watch)", "fn names_step(language: Option<&str>, root: &Path, shared: &SharedListing, worker: &NameWorker, watch: &Watch)")
hunk(COMMAND, "(checkout.files(&|_| ())?, checkout.changed()?)", "(listing(root, shared, watch)?, checkout.changed()?)")
hunk(COMMAND, "required: &'a preflight::Platform, worker: &'a NameWorker) -> Vec<Step<'a>> {", "required: &'a preflight::Platform, worker: &'a NameWorker, shared: &'a SharedListing) -> Vec<Step<'a>> {")
hunk(COMMAND, """        Step { name: "laws", run: Box::new(move |watch: &Watch| graph_step(language, root, watch)) },
        Step { name: "names", run: Box::new(move |watch: &Watch| names_step(language, root, worker, watch)) },
        Step { name: "host", run: Box::new(move |watch: &Watch| host_step(language, root, required, watch)) },
""", """        Step { name: "host", run: Box::new(move |watch: &Watch| host_step(language, root, required, watch)) },
        Step { name: "laws", run: Box::new(move |watch: &Watch| graph_step(language, root, shared, watch)) },
        Step { name: "names", run: Box::new(move |watch: &Watch| names_step(language, root, shared, worker, watch)) },
""")
hunk(COMMAND, """    let code = sequence(steps(language, &root, required, worker), language""", """    let shared = SharedListing::default();
    let code = sequence(steps(language, &root, required, worker, &shared), language""")

COMMAND_TESTS = BUILD + "🩺️preflight/⌨️command/🧪️tests/🦀️.rs"


def listing_case(text):
    """🧪️ Adds the structural budget of one walk for every step that needs the file list."""
    if "walk_the_tree_once" in text:
        return text
    return text + '''
#[test]
fn both_steps_that_need_the_file_list_walk_the_tree_once() {
    let root = std::env::temp_dir().join(format!("semio-preflight-listing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&root).status().unwrap().success());
    std::fs::write(root.join("a.txt"), "a").unwrap();
    let (shared, limit, detail) = (super::SharedListing::default(), std::sync::atomic::AtomicUsize::new(usize::MAX), std::sync::Mutex::new(None));
    let watch = super::Watch { cancelled: &|| false, limit: &limit, index: 0, detail: &detail };
    let first = super::listing(&root, &shared, &watch).unwrap().unwrap();
    std::fs::write(root.join("b.txt"), "b").unwrap();
    let second = super::listing(&root, &shared, &watch).unwrap().unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    assert_eq!(second.files, ["a.txt"]);
    std::fs::remove_dir_all(&root).unwrap();
}
'''


NEW[WHY + "🧫️stored.json"] = '''{
  "atMs": 1000000,
  "sentences": [["g1-a: reports setup ready.", "g1-a: meldet Einrichtungsbereitschaft."]],
  "cases": [
    {"name": "young", "nowMs": 1042000, "language": "en", "expected": {"code": 0, "lines": ["Last known answer, 42 s old; the store is being read again:", "g1-a: reports setup ready."]}},
    {"name": "a day old is still answered with its age", "nowMs": 87400000, "language": "de", "expected": {"code": 0, "lines": ["Letzte bekannte Antwort, 86400 s alt; der Speicher wird erneut gelesen:", "g1-a: meldet Einrichtungsbereitschaft."]}},
    {"name": "from the future", "nowMs": 999999, "language": "en", "expected": null},
    {"name": "another question", "nowMs": 1042000, "language": "en", "worker": "g1-b", "expected": null},
    {"name": "partial", "nowMs": 1001000, "language": "en", "error": "store-timeout", "expected": {"code": 2, "lines": ["Last known answer, 1 s old; the store is being read again:", "g1-a: reports setup ready.", "The fleet store observation exceeded its deadline."]}}
  ]
}
'''

NEW[WHY + "🐍️stored.py"] = '''"""🐍️ A second reading of the stored-answer cases from the authored texts. Usage: python3 🐍️stored.py"""
import json, os

here = os.path.dirname(os.path.abspath(__file__))
load = lambda name: json.load(open(os.path.join(here, name), encoding="utf-8"))
texts, shared = load("🔣️.json"), load("🧫️stored.json")
for case in shared["cases"]:
    age, language = case["nowMs"] - shared["atMs"], case["language"]
    answer = None
    if age >= 0 and "worker" not in case:
        lines = [texts["messages"][language]["copy-age"].replace("{age}", str(age // 1000))]
        lines += [pair[["en", "de"].index(language)] for pair in shared["sentences"]]
        if "error" in case:
            lines.append(texts["errors"][case["error"]][language])
        answer = {"code": 2 if "error" in case else 0, "lines": lines}
    assert answer == case["expected"], case["name"]
print(len(shared["cases"]), "cases")
'''

RULES = WHY + "🦀️.rs"
CASES = WHY + "🧪️tests/🦀️.rs"
SCHEMA = WHY + "🔣️.json"
STORED = """fn remembered(root: &Path, requested: Option<&str>) -> Option<std::path::PathBuf> {
    let name = match requested {
        None => "why-not-ready.json".to_owned(),
        Some(worker) if valid_worker(worker) => format!("why-not-ready.{worker}.json"),
        Some(_) => return None,
    };
    Some(root.join(".cache").join("f").join(name))
}

fn refusals(error: Option<&str>, requested: Option<&str>, language: Option<&str>) -> Vec<String> {
    error.into_iter().filter(|error| SCHEMA["errors"][*error].is_object())
        .flat_map(|error| LANGUAGES.map(|selected| (error, selected))).filter(|(_, known)| language.is_none_or(|value| value == *known))
        .map(|(error, selected)| format_template(text(&SCHEMA["errors"][error][selected]), &[("worker", requested.unwrap_or_default())])).collect()
}

/// 🧠️ Keeps an observation as the last known answer to its question, with what it could not read.
pub(super) fn remember(root: &Path, requested: Option<&str>, workers: &[Blocker], failure: Option<&str>, now: u64) -> io::Result<()> {
    let Some(target) = remembered(root, requested) else { return Ok(()) };
    let staged = target.with_extension(format!("{}.tmp", std::process::id()));
    fs::create_dir_all(target.parent().expect("copy folder"))?;
    let code = if failure.is_some() { 2 } else { exit_code(workers) };
    fs::write(&staged, json!({"version": 2, "atMs": now, "sentences": sentences(workers), "workers": workers, "code": code, "error": failure}).to_string())?;
    fs::rename(&staged, &target).inspect_err(|_| { let _ = fs::remove_file(&staged); })
}

/// ⏳️ The stored answer to the same question in the asked shape and its exit code, however old; nothing when there is none or it is from the future.
pub(super) fn stored(root: &Path, requested: Option<&str>, language: Option<&str>, json: bool, now: u64) -> Option<(Vec<String>, i32)> {
    let copy = bounded_record(&remembered(root, requested)?, MAXIMUM_RECORD_BYTES);
    let at = timestamp(&copy["atMs"]).filter(|at| *at <= now && copy["version"] == 2)?;
    let code = i32::try_from(copy["code"].as_i64()?).ok()?;
    let error = copy["error"].as_str();
    if json {
        let mut report = json!({"version": 1, "workers": copy["workers"], "observedAtMs": at});
        if let Some(error) = error { report["error"] = json!(error); }
        return Some((vec![report.to_string()], code));
    }
    let kept = serde_json::from_value::<Vec<[String; 2]>>(copy["sentences"].clone()).ok().filter(|kept| !kept.is_empty())?;
    let mut lines = heading("copy-age", language, &((now - at) / 1000).to_string());
    lines.extend(selected(&kept, language).map(str::to_owned));
    lines.extend(refusals(error, requested, language));
    Some((lines, code))
}

/// ⚡️ Prints the stored answer and starts its renewal; it is given no store, so it cannot wait for one.
pub(super) fn answer_stored(root: &Path, requested: Option<&str>, language: Option<&str>, json: bool, now: u64, refresh: impl FnOnce()) -> Option<i32> {
    let (lines, code) = stored(root, requested, language, json, now)?;
    let mut output = io::stdout().lock();
    for line in lines { let _ = writeln!(output, "{line}"); }
    let _ = output.flush();
    refresh();
    Some(code)
}

/// 🕰️ The time the detached renewal waits for the store.
pub(super) fn refresh_budget() -> Duration { Duration::from_millis(SCHEMA["policy"]["refreshBudgetMilliseconds"].as_u64().expect("readiness refresh budget")) }

fn lock(root: &Path) -> std::path::PathBuf { root.join(".cache").join("f").join("why-not-ready.lock") }

/// 🔒️ Claims the one renewal of this checkout; a claim older than two budgets is abandoned.
pub(super) fn claim(root: &Path) -> bool {
    let lock = lock(root);
    if fs::metadata(&lock).and_then(|found| found.modified()).is_ok_and(|at| at.elapsed().is_ok_and(|age| age > refresh_budget() * 2)) { let _ = fs::remove_file(&lock); }
    fs::create_dir_all(lock.parent().expect("copy folder")).is_ok() && fs::OpenOptions::new().write(true).create_new(true).open(lock).is_ok()
}

/// 🔓️ Ends the claim of the renewal.
pub(super) fn release(root: &Path) { let _ = fs::remove_file(lock(root)); }

"""


def stored_block(text):
    """🧠️ Replaces the copy functions, from the old path helper up to the heading helper."""
    if "fn answer_stored" in text:
        return text
    start = text.index("fn remembered(root: &Path) -> std::path::PathBuf")
    end = text.index("/// 🆕️ The line between the last known answer")
    return text[:start] + STORED + text[end:]


hunk(RULES, "/// 🆕️ The line between the last known answer and the one of this run.\npub(super) fn heading", "/// 🆕️ One authored line about the copy in the asked languages.\nfn heading")
hunk(RULES, """        for (error, selected) in error.into_iter().flat_map(|error| LANGUAGES.map(|selected| (error, selected))).filter(|(_, known)| language.is_none_or(|value| value == *known)) {
            let line = format_template(text(&SCHEMA["errors"][error][selected]), &[("worker", requested.unwrap_or_default())]);
            let _ = writeln!(output, "{line}");
        }""", """        for line in refusals(error, requested, language) {
            let _ = writeln!(output, "{line}");
        }""")
hunk(SCHEMA, '''  "readBudgetMilliseconds": 2500,
''', '''  "readBudgetMilliseconds": 2500,
  "refreshBudgetMilliseconds": 60000,
''')
hunk(SCHEMA, '''    "version": {
     "const": 1
    },
    "workers": {''', '''    "version": {
     "const": 1
    },
    "observedAtMs": {"description": "EN: Present on a stored answer: when it was observed. DE: Bei einer gespeicherten Antwort: wann sie beobachtet wurde.", "type": "integer", "minimum": 0},
    "workers": {''')
hunk(SCHEMA, '''   "copy-now": "Read now:",
''', "")
hunk(SCHEMA, '''   "copy-now": "Jetzt gelesen:",
''', "")

hunk(CASES, "use super::{blocker, gather, last_causes, read, recall, remember, report, select_origin};", "use super::{answer_stored, blocker, claim, gather, last_causes, read, release, remember, report, select_origin, stored};")


def stored_case(text):
    """🧪️ Replaces the age-limited recall test by the shared stored-answer cases."""
    if "a_stored_answer_is_printed_without_a_store" in text:
        return text
    start = text.index("#[test]\nfn the_last_known_answer_is_recalled")
    end = text.index('std::fs::remove_dir_all(&root).expect("removed");\n}\n', start) + len('std::fs::remove_dir_all(&root).expect("removed");\n}\n')
    return text[:start] + '''#[test]
fn a_stored_answer_is_printed_without_a_store_and_starts_one_renewal() {
    let shared: Value = serde_json::from_str(include_str!("../🧫️stored.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-why-copy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let workers = vec![blocker("g1-a", 1_000_000, &json!({"credential": true, "ready": {"ready": true, "updatedMs": 999_999}}))];
    let mut renewals = 0;
    assert_eq!(answer_stored(&root, None, Some("en"), false, 1_000_000, || renewals += 1), None);
    for case in shared["cases"].as_array().unwrap() {
        remember(&root, None, &workers, case["error"].as_str(), shared["atMs"].as_u64().unwrap()).unwrap();
        let answer = stored(&root, case["worker"].as_str(), case["language"].as_str(), false, case["nowMs"].as_u64().unwrap());
        assert_eq!(json!(answer.map(|(lines, code)| json!({"code": code, "lines": lines}))), case["expected"], "{}", case["name"]);
    }
    assert!(answer_stored(&root, None, Some("en"), true, 1_000_001, || renewals += 1).is_some());
    assert_eq!(renewals, 1);
    assert!(claim(&root));
    assert!(!claim(&root), "one renewal at a time");
    release(&root);
    assert!(claim(&root));
    fs::remove_dir_all(&root).expect("removed");
}
''' + text[end:]


hunk(FLEET, """fn run_readiness(root: &std::path::Path, argv: &[String], env: version::Environment<'_>, worker: Option<&str>, json: bool) -> i32 {""", """fn renew_readiness(root: &std::path::Path, worker: Option<&str>) {
    if !readiness::claim(root) { return; }
    let Ok(program) = std::env::current_exe() else { return readiness::release(root) };
    let mut command = std::process::Command::new(program);
    command.args(["fleet", "why-not-ready"]).args(worker).arg("--refresh-readings").current_dir(root)
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_0008 | 0x0000_0200);
    if command.spawn().is_err() { readiness::release(root); }
}

fn run_readiness(root: &std::path::Path, argv: &[String], env: version::Environment<'_>, worker: Option<&str>, json: bool, renewing: bool) -> i32 {""")
hunk(FLEET, """    let store = readers::native::store_root(root,""", """    if !renewing {
        if let Some(code) = readiness::answer_stored(root, worker, language, json, session_store::now(), || renew_readiness(root, worker)) { return code; }
    }
    let store = readers::native::store_root(root,""")
hunk(FLEET, """    let Some(store) = store else { return readiness::emit(&[], Some("no-store"), worker, language, json); };
    let recalled = if json { Vec::new() } else { readiness::recall(root, worker, language, readers::status::copy::limit("copyMaximumAgeMilliseconds"), session_store::now()) };
    if !recalled.is_empty() { println!("{}", recalled.join("\\n")); }
    let requested = worker.map(str::to_owned);
    let workers = readers::native::store_gate::read_bounded(move || readiness::read_within(&store, requested.as_deref(), session_store::now, readiness::read_budget()));""", """    let Some(store) = store else {
        if renewing { readiness::release(root); return 0; }
        return readiness::emit(&[], Some("no-store"), worker, language, json);
    };
    let requested = worker.map(str::to_owned);
    let budget = if renewing { readiness::refresh_budget() } else { readiness::read_budget() };
    let read = move || readiness::read_within(&store, requested.as_deref(), session_store::now, budget);
    let workers = if renewing {
        readers::native::store_gate::read_with_deadline(budget + readers::native::store_gate::deadline(), None, read).ok()
    } else {
        readers::native::store_gate::read_bounded(read)
    };""")
hunk(FLEET, """            if !late && !workers.is_empty() { let _ = readiness::remember(root, worker, &workers, session_store::now()); }
            if !recalled.is_empty() { println!("{}", readiness::heading("copy-now", language, "").join("\\n")); }
            readiness::emit(&workers, late.then_some("store-timeout"), worker, language, json)
        }
        Some(Err(reason)) => readiness::emit(&[], Some(reason), worker, language, json),
        None => readiness::emit(&[], Some("store-timeout"), worker, language, json),""", """            let failure = late.then_some("store-timeout");
            if !workers.is_empty() && (renewing || !late) { let _ = readiness::remember(root, worker, &workers, failure, session_store::now()); }
            if renewing { readiness::release(root); return 0; }
            if late { renew_readiness(root, worker); }
            readiness::emit(&workers, failure, worker, language, json)
        }
        failed => {
            if renewing { readiness::release(root); return 0; }
            renew_readiness(root, worker);
            readiness::emit(&[], Some(failed.and_then(Result::err).unwrap_or("store-timeout")), worker, language, json)
        }""")
hunk(FLEET, """    let readiness = readiness_request(argv, &env);
    let renewing = argv.iter().any(|word| word == "--refresh-readings");
    let asked: Vec<String> = argv.iter().filter(|word| *word != "--refresh-readings").cloned().collect();""", """    let renewing = argv.iter().any(|word| word == "--refresh-readings");
    let asked: Vec<String> = argv.iter().filter(|word| *word != "--refresh-readings").cloned().collect();
    let readiness = readiness_request(&asked, &env);""")
hunk(FLEET, "return Some(run_readiness(root, argv, &env, worker, json)); }", "return Some(run_readiness(root, &asked, &env, worker, json, renewing)); }")

hunk(INDEX, "const VERSION: u64 = 4;", "const VERSION: u64 = 5;")
hunk(INDEX, """type Stamp = (u8, u64, u64);
""", """type Stamp = (u8, u64, u64);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape { Listing, Interactions, Outline }
""")
hunk(INDEX, """    prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interactions""", """    prompt: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    inherited: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interactions""")
hunk(INDEX, "        let prompt = if ticket.description.is_empty() {", "        let inherited = ticket.description.is_empty();\n        let prompt = if inherited {")
hunk(INDEX, "goal: ticket.goal, parent: ticket.parent, prompt, interactions:", "goal: ticket.goal, parent: ticket.parent, prompt, inherited, summary: ticket.summary, interactions:")
hunk(INDEX, "summary: &Summary, detailed: bool) -> Option<Ticket> {\n        let interactions = if detailed {", "summary: &Summary, shape: Shape) -> Option<Ticket> {\n        let interactions = if shape == Shape::Interactions {")
hunk(INDEX, "description: summary.prompt.clone(), summary: String::new(),", "description: if shape == Shape::Outline && summary.inherited { String::new() } else { summary.prompt.clone() }, summary: if shape == Shape::Outline { summary.summary.clone() } else { String::new() },")
hunk(INDEX, "resolved: Vec<DayResolution>, whole: bool, detailed: bool, matches", "resolved: Vec<DayResolution>, whole: bool, shape: Shape, matches")
hunk(INDEX, "Self::lightweight(*date, &base, summary, detailed)", "Self::lightweight(*date, &base, summary, shape)")
hunk(INDEX, "year.is_none() && month.is_none() && day.is_none(), false, matches))", "year.is_none() && month.is_none() && day.is_none(), Shape::Listing, matches))")
hunk(INDEX, "        Some(self.finish(cache, cached, days, resolved, true, true, |_| true))\n    }\n", """        Some(self.finish(cache, cached, days, resolved, true, Shape::Interactions, |_| true))
    }

    /// 🌳️ The serial reader of [`Self::outlines_parallel_while`].
    pub fn outlines_while(&self, cache: &str, permit: impl Fn() -> bool) -> Option<Vec<Ticket>> {
        if !permit() { return None; }
        let (cached, days) = (self.load_index(cache), self.listed_days(None, None, None));
        let resolved = self.resolve_serial(&days, &cached, &permit)?;
        Some(self.finish(cache, cached, days, resolved, true, Shape::Outline, |_| true))
    }
""")
hunk(INDEX, "self.listing_parallel_while(cache, year, month, day, false, matches, permit)", "self.listing_parallel_while(cache, year, month, day, Shape::Listing, matches, permit)")
hunk(INDEX, """        self.listing_parallel_while(cache, None, None, None, true, |_| true, permit)
    }
""", """        self.listing_parallel_while(cache, None, None, None, Shape::Interactions, |_| true, permit)
    }

    /// 🌳️ Every ticket with what a goal tree shows of it: the document's own prompt and summary.
    pub fn outlines_parallel_while(&self, cache: &str, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>
    where S: Sync, T: Sync, C: Sync, E: Sync {
        self.listing_parallel_while(cache, None, None, None, Shape::Outline, |_| true, permit)
    }
""")
hunk(INDEX, "day: Option<i64>, detailed: bool, matches: impl Fn(&str) -> bool, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>\n    where", "day: Option<i64>, shape: Shape, matches: impl Fn(&str) -> bool, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>\n    where")
hunk(INDEX, "resolved, whole, detailed, matches)", "resolved, whole, shape, matches)", 2)

TICKET_SCHEMA = TICKETS + "🧬️schema/🔣️.json"


def ticket_schema(text):
    """📐️ Admits the two new summary members and the new index version."""
    start = text.index('"ListingIndex"')
    head, tail = text[:start], text[start:]
    if '"inherited"' in tail:
        return text
    tail = tail.replace('"const": 4', '"const": 5', 1)
    at = tail.index('"interactions": {')
    tail = tail[:at] + '"inherited": {\n                      "type": "boolean"\n                    },\n                    "summary": {\n                      "type": "string"\n                    },\n                    ' + tail[at:]
    return head + tail


hunk(TICKETS + "🧪️tests/🧫️fixtures/listing-index.json", '{"title": "Gamma closed", "status": "closed", "description": "second prompt"}', '{"title": "Gamma closed", "status": "closed", "description": "second prompt", "summary": "done"}')
hunk(TICKETS + "🧪️tests/📇️listing-index/🦀️.rs", """        assert_eq!(listed, expected(&service), "{name}");
""", """        assert_eq!(listed, expected(&service), "{name}");
        let outline = |row: Ticket| (row.year, row.month, row.day, row.slug, row.title, row.description, row.summary, row.goal, row.parent, row.status);
        assert_eq!(service.outlines_while(cache, || true).unwrap().into_iter().map(outline).collect::<Vec<_>>(), service.list(None, None, None).unwrap().into_iter().map(outline).collect::<Vec<_>>(), "{name} outlines");
""")

hunk(PORT, """    /// 📍️ The first listed ticket with an exact slug in the given date scope.""", """    /// 🌳️ Every ticket with what a goal tree shows of it; a persisted read model answers it without opening unchanged documents.
    fn ticket_outlines(&self) -> Result<Vec<Ticket>, ContextError> { self.tickets(None, None, None, None) }
    /// 📍️ The first listed ticket with an exact slug in the given date scope.""")
hunk(CONTEXT, """    fn first_ticket(&self,""", """    fn ticket_outlines(&self) -> Result<Vec<Ticket>, ContextError> {
        let cache = self.ticket_index_path();
        self.with_ticket_reads(|service| service.outlines_parallel_while(&cache, || self.may_read())).ok_or_else(|| ContextError::new("request cancelled"))
    }

    fn first_ticket(&self,""")
hunk(TREE, "context.tickets(None, None, None, None).unwrap_or_default().into_iter().map(|ticket| semio_framework_repo_tree::TicketRecord {", "context.ticket_outlines().unwrap_or_default().into_iter().map(|ticket| semio_framework_repo_tree::TicketRecord {")

CHANGES = ((RULES, stored_block), (CASES, stored_case), (TICKET_SCHEMA, ticket_schema), (COMMAND_TESTS, listing_case))


def main():
    check = "--check" in sys.argv[1:]
    texts, problems = {}, []

    def load(path):
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = handle.read()
        return texts[path]

    for path, change in CHANGES:
        try:
            texts[path] = change(load(path))
        except ValueError as error:
            problems.append(f"{path}: {error}")
    for path, old, new, count in HUNKS:
        text = load(path)
        applied = old not in text if not new or new in old else new in text
        if applied:
            continue
        if text.count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:80]!r}, found {text.count(old)}")
            continue
        texts[path] = text.replace(old, new)
    for path, text in NEW.items():
        target = os.path.join(ROOT, path)
        if os.path.exists(target) and load(path) != text:
            problems.append(f"{path}: exists with other content")
        texts[path] = text
        if len(path) > 256:
            problems.append(f"{path}: longer than 256 characters")
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, text in texts.items():
        target = os.path.join(ROOT, path)
        if os.path.exists(target):
            with open(target, encoding="utf-8", newline="") as handle:
                if handle.read() == text:
                    continue
        print(("would change " if check else "changed ") + path)
        if not check:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "w", encoding="utf-8", newline="") as handle:
                handle.write(text)


main()
