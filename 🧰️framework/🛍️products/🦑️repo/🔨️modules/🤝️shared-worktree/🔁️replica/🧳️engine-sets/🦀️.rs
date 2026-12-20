//! 🧳️ Atomic change sets of a replica: a publisher groups the files of one quiet window under one set mark, a receiver applies all members or none. Twin of `🧳️change-sets/🟦️.ts`.
//! @see ../🧳️change-sets/🟦️.ts

use semio_framework_replica_tiers::{set_gate_verdict, set_verdict, SetVerdict, SET_ABANDON_SECONDS, SET_HORIZON_SECONDS, SET_WAIT_SECONDS};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, fs, io::{self, Write}, path::{Path, PathBuf}};

/// 🧩️ One member of a change set as the fold saw it: the path, the hlc of its event and the content it puts (`None` for a delete).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member { pub path: String, pub hlc: String, pub sha256: Option<String>, pub base: Option<String> }

/// 🧩️ What the receiver knows of one member now (schema `SetVerdictCase`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Ready, Missing, Conflict, Superseded, Foreign }

/// 📊️ Where an open change set stands (schema `SetCounts`): waiting for a missing member, staging its blobs for the commit, or held by a veto, a deferral, a short volume or a failed commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition { Waiting, Staging, Held }

/// 📊️ The open change sets by condition (daemon progress): an open set the gate has not judged yet is counted in `open` only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetCounts { pub open: usize, pub waiting: usize, pub staging: usize, pub held: usize }

struct Row { size: u64, first_ms: u64, members: BTreeMap<String, Member>, refused: BTreeSet<String> }

/// 📒️ The sets a replica has seen, by id (the hlc of the first member): a read model of the journal.
#[derive(Default)]
pub struct Sets { rows: HashMap<String, Row>, owners: HashMap<String, String>, conditions: HashMap<String, Condition>, cursor: Option<String> }

impl Sets {
    /// ➕️ Registers one member; the first sight of a set starts its wait.
    pub fn note(&mut self, id: &str, size: u64, member: Member, now_ms: u64) {
        let row = self.rows.entry(id.to_owned()).or_insert_with(|| Row { size, first_ms: now_ms, members: BTreeMap::new(), refused: BTreeSet::new() });
        self.owners.insert(member.hlc.clone(), id.to_owned());
        row.members.insert(member.hlc.clone(), member);
    }

    /// 🚫️ Registers a member whose event the fold refused or held: it leaves the set like a path that is not shared.
    pub fn refuse(&mut self, id: &str, size: u64, hlc: &str, now_ms: u64) {
        let row = self.rows.entry(id.to_owned()).or_insert_with(|| Row { size, first_ms: now_ms, members: BTreeMap::new(), refused: BTreeSet::new() });
        row.refused.insert(hlc.to_owned());
        self.owners.insert(hlc.to_owned(), id.to_owned());
    }

    /// 🔎️ The id of the set an event (by hlc) was marked with.
    pub fn set_of(&self, hlc: &str) -> Option<&str> { self.owners.get(hlc).map(String::as_str) }

    /// 🔎️ The members of a set and its size.
    pub fn find(&self, id: &str) -> Option<(u64, Vec<Member>)> { self.rows.get(id).map(|row| (row.size, row.members.values().cloned().collect())) }

    /// ⚖️ The verdict on one set: members never seen count as missing.
    pub fn verdict(&self, id: &str, state: impl Fn(&Member) -> State, vetoed: bool, now_ms: u64, hlc_ms: u64) -> Option<SetVerdict> {
        let row = self.rows.get(id)?;
        let (mut missing, mut conflicts, mut superseded, mut foreign) = (row.size.saturating_sub(row.members.len() as u64 + row.refused.len() as u64), 0, 0, row.refused.len() as u64);
        for member in row.members.values() {
            match state(member) { State::Ready => {} State::Missing => missing += 1, State::Conflict => conflicts += 1, State::Superseded => superseded += 1, State::Foreign => foreign += 1 }
        }
        Some(set_verdict(row.size, missing, conflicts, superseded, foreign, now_ms.saturating_sub(row.first_ms) / 1000, now_ms.saturating_sub(hlc_ms) / 1000, vetoed, SET_WAIT_SECONDS, SET_ABANDON_SECONDS, SET_HORIZON_SECONDS))
    }

    /// 📊️ Records where an open set stands, or clears it with `None`.
    pub fn mark(&mut self, id: &str, condition: Option<Condition>) {
        match condition { Some(condition) => { self.conditions.insert(id.to_owned(), condition); } None => { self.conditions.remove(id); } }
    }

    /// 📊️ The open sets by condition (twin of `setCountsV1`).
    pub fn counts(&self) -> SetCounts {
        let mut counts = SetCounts { open: self.rows.len(), ..SetCounts::default() };
        for id in self.rows.keys() { match self.conditions.get(id) { Some(Condition::Waiting) => counts.waiting += 1, Some(Condition::Staging) => counts.staging += 1, Some(Condition::Held) => counts.held += 1, None => {} } }
        counts
    }

    /// 🔖️ The id of the set the gate judged last when its time share ended a turn: the next turn continues behind it, so every open set is judged in turn and a set that waits cannot starve the ones behind it (`None` when the pass ended).
    pub fn cursor(&self) -> Option<&str> { self.cursor.as_deref() }

    /// 🔖️ Sets or clears the cursor of the gate pass.
    pub fn set_cursor(&mut self, id: Option<String>) { self.cursor = id; }

    /// 🧹️ Forgets a set that was applied or released.
    pub fn drop_set(&mut self, id: &str) {
        self.conditions.remove(id);
        if let Some(row) = self.rows.remove(id) { for hlc in row.members.keys().chain(row.refused.iter()) { self.owners.remove(hlc); } }
    }
}

/// 📜️ The gate record of an external tool for one set (`.cache/f/gates/sets/<id>.json`, schema `SetGateRecord`): `pass`, `veto` or `none`; a veto always holds the set, a missing record holds it only when `required`.
pub fn gate_record(worktree: &Path, id: &str, required: bool) -> &'static str {
    let file = worktree.join(".cache").join("f").join("gates").join("sets").join(format!("{id}.json"));
    set_gate_verdict(if file.exists() { Some(fs::read_to_string(file).unwrap_or_else(|_| "{".to_owned())) } else { None }.as_deref(), required)
}

/// 📦️ One file of a commit: the bytes to put or `None` to delete.
pub struct File { pub path: String, pub bytes: Option<Vec<u8>>, pub executable: bool }

fn ledger_of(root: &Path) -> PathBuf { root.join(".cache").join("f").join("sets").join("ledger.jsonl") }
fn set_dir(root: &Path, id: &str) -> PathBuf { root.join(".cache").join("f").join("sets").join(id) }
fn absolute(root: &Path, path: &str) -> PathBuf { path.split('/').fold(root.to_path_buf(), |at, part| at.join(part)) }
fn staged_name(target: &Path, id: &str) -> PathBuf { let name = target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(); target.with_file_name(format!(".{name}.set-{id}")) }

fn log(root: &Path, row: &Value) -> io::Result<()> {
    let file = ledger_of(root);
    if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
    let mut handle = fs::OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(handle, "{row}")?;
    handle.sync_all()
}

/// 📜️ The ledger rows of the sets this replica applied, newest last.
pub fn ledger(root: &Path) -> Vec<Value> { fs::read_to_string(ledger_of(root)).map(|text| text.lines().filter(|line| !line.is_empty()).filter_map(|line| serde_json::from_str(line).ok()).collect()).unwrap_or_default() }

/// 🔁️ The sets whose commit began and neither finished nor rolled back (a crash).
pub fn open_sets(root: &Path) -> Vec<String> {
    let mut open = Vec::new();
    for row in ledger(root) {
        let id = row["id"].as_str().unwrap_or_default().to_owned();
        if row["event"] == "set-applying" { if !open.contains(&id) { open.push(id); } } else { open.retain(|each| *each != id); }
    }
    open
}

#[cfg(target_os = "macos")]
fn exchange_native(first: &Path, second: &Path) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    extern "C" { fn renamex_np(from: *const std::ffi::c_char, to: *const std::ffi::c_char, flags: u32) -> i32; }
    const RENAME_SWAP: u32 = 2;
    let (from, to) = (CString::new(first.as_os_str().as_bytes())?, CString::new(second.as_os_str().as_bytes())?);
    if unsafe { renamex_np(from.as_ptr(), to.as_ptr(), RENAME_SWAP) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(target_os = "linux")]
fn exchange_native(first: &Path, second: &Path) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    extern "C" { fn renameat2(old_dir: i32, from: *const std::ffi::c_char, new_dir: i32, to: *const std::ffi::c_char, flags: u32) -> i32; }
    const AT_FDCWD: i32 = -100;
    const RENAME_EXCHANGE: u32 = 2;
    let (from, to) = (CString::new(first.as_os_str().as_bytes())?, CString::new(second.as_os_str().as_bytes())?);
    if unsafe { renameat2(AT_FDCWD, from.as_ptr(), AT_FDCWD, to.as_ptr(), RENAME_EXCHANGE) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn exchange_native(_first: &Path, _second: &Path) -> io::Result<()> { Err(io::Error::from(io::ErrorKind::Unsupported)) }

/// 🔀️ Atomically exchanges two existing paths on one file system (`renamex_np` with `RENAME_SWAP` on macOS, `renameat2` with `RENAME_EXCHANGE` on Linux); `Ok(false)` where the platform or file system cannot, so the caller uses the rename pass.
pub fn exchange(first: &Path, second: &Path) -> io::Result<bool> {
    match exchange_native(first, second) {
        Ok(()) => Ok(true),
        Err(error) if matches!(error.kind(), io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput) || error.raw_os_error().is_some_and(|code| code == 22 || code == 38 || code == 45 || code == 95) => Ok(false),
        Err(error) => Err(error),
    }
}

/// 🧱️ Applies all files of a change set or none: every file is staged beside its target, the set is logged `set-applying` and fsynced, then each existing target is exchanged with its staged file in one step (the previous bytes land under the staged name and are the undo), a missing target is renamed into place and deletes go last; any failure restores every file and logs `set-rolled-back`. Returns `false` when `stop` fired before the commit began.
pub fn commit_set(root: &Path, id: &str, files: &[File], stop: &dyn Fn() -> bool, progress: &dyn Fn(usize, usize)) -> io::Result<bool> {
    let mut staged: Vec<PathBuf> = Vec::new();
    let clean = |staged: &[PathBuf]| { for file in staged { let _ = fs::remove_file(file); } };
    for (index, file) in files.iter().enumerate() {
        if stop() { clean(&staged); return Ok(false); }
        if let Some(bytes) = &file.bytes {
            let temp = staged_name(&absolute(root, &file.path), id);
            let written = (|| -> io::Result<()> {
                if let Some(parent) = temp.parent() { fs::create_dir_all(parent)?; }
                fs::write(&temp, bytes)?;
                #[cfg(unix)]
                { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&temp, fs::Permissions::from_mode(if file.executable { 0o755 } else { 0o644 }))?; }
                Ok(())
            })();
            staged.push(temp);
            if let Err(error) = written { clean(&staged); return Err(error); }
        }
        progress(index + 1, files.len());
    }
    log(root, &json!({"event": "set-applying", "id": id, "files": files.iter().map(|file| json!({"path": file.path, "delete": file.bytes.is_none()})).collect::<Vec<_>>()}))?;
    let undo_dir = set_dir(root, id).join("undo");
    fs::create_dir_all(&undo_dir)?;
    let mut order: Vec<&File> = files.iter().collect();
    order.sort_by_key(|file| file.bytes.is_none());
    let mut done: Vec<(PathBuf, Option<PathBuf>, bool)> = Vec::new();
    let result = (|| -> io::Result<()> {
        for (index, file) in order.iter().enumerate() {
            let target = absolute(root, &file.path);
            let temp = staged_name(&target, id);
            let undo = undo_dir.join(index.to_string());
            if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) { return Err(io::Error::new(io::ErrorKind::IsADirectory, "directory in the way")); }
            if file.bytes.is_some() && target.exists() && exchange(&temp, &target)? {
                fs::rename(&temp, &undo)?;
                done.push((target, Some(undo), true));
                continue;
            }
            let moved = if target.exists() { fs::rename(&target, &undo)?; true } else { false };
            done.push((target.clone(), moved.then(|| undo.clone()), false));
            if file.bytes.is_some() { fs::rename(&temp, &target)?; }
        }
        Ok(())
    })();
    if let Err(error) = result {
        for (target, undo, _) in done.into_iter().rev() {
            let _ = fs::remove_file(&target);
            if let Some(undo) = undo { let _ = fs::rename(undo, &target); }
        }
        clean(&staged);
        let _ = log(root, &json!({"event": "set-rolled-back", "id": id, "reason": error.to_string()}));
        let _ = fs::remove_dir_all(set_dir(root, id));
        return Ok(false);
    }
    log(root, &json!({"event": "set-applied", "id": id}))?;
    let _ = fs::remove_dir_all(set_dir(root, id));
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("replica-sets-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn member(path: &str, hlc: &str) -> Member { Member { path: path.to_owned(), hlc: hlc.to_owned(), sha256: None, base: None } }

    #[test]
    fn the_counts_name_each_open_set_once_by_its_condition_and_a_dropped_set_leaves_them() {
        let mut sets = Sets::default();
        for (id, size) in [("1-0-a", 2), ("2-0-a", 2), ("3-0-a", 2), ("4-0-a", 2)] { sets.note(id, size, member(&format!("{id}.txt"), id), 0); }
        assert_eq!(sets.counts(), SetCounts { open: 4, waiting: 0, staging: 0, held: 0 });
        sets.mark("1-0-a", Some(Condition::Waiting));
        sets.mark("2-0-a", Some(Condition::Staging));
        sets.mark("3-0-a", Some(Condition::Held));
        assert_eq!(sets.counts(), SetCounts { open: 4, waiting: 1, staging: 1, held: 1 });
        sets.mark("2-0-a", Some(Condition::Held));
        assert_eq!(sets.counts(), SetCounts { open: 4, waiting: 1, staging: 0, held: 2 });
        sets.drop_set("3-0-a");
        sets.mark("1-0-a", None);
        assert_eq!(sets.counts(), SetCounts { open: 3, waiting: 0, staging: 0, held: 1 });
    }

    fn file(path: &str, text: &str) -> File { File { path: path.to_owned(), bytes: Some(text.as_bytes().to_vec()), executable: false } }

    #[test]
    fn a_set_lands_whole_replaces_existing_files_and_leaves_no_staged_file() {
        let root = scratch("whole");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src").join("a.ts"), "old a").unwrap();
        assert!(commit_set(&root, "1-0-a", &[file("src/a.ts", "new a"), file("src/b.ts", "new b")], &|| false, &|_, _| {}).unwrap());
        assert_eq!(fs::read_to_string(root.join("src").join("a.ts")).unwrap(), "new a");
        assert_eq!(fs::read_to_string(root.join("src").join("b.ts")).unwrap(), "new b");
        let names: Vec<String> = fs::read_dir(root.join("src")).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(open_sets(&root).is_empty());
        assert_eq!(ledger(&root).iter().map(|row| row["event"].as_str().unwrap().to_owned()).collect::<Vec<_>>(), ["set-applying", "set-applied"]);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_failure_in_the_commit_pass_restores_every_file() {
        let root = scratch("rollback");
        fs::write(root.join("a.ts"), "old a").unwrap();
        fs::create_dir_all(root.join("blocked")).unwrap();
        fs::write(root.join("blocked").join("keep"), "x").unwrap();
        let files = [file("a.ts", "new a"), file("blocked", "a file over a non-empty directory")];
        assert!(!commit_set(&root, "2-0-a", &files, &|| false, &|_, _| {}).unwrap());
        assert_eq!(fs::read_to_string(root.join("a.ts")).unwrap(), "old a");
        assert!(root.join("blocked").join("keep").exists());
        assert!(open_sets(&root).is_empty());
        assert!(ledger(&root).iter().any(|row| row["event"] == "set-rolled-back"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_stop_before_the_commit_changes_nothing_and_a_delete_goes_last() {
        let root = scratch("stop");
        fs::write(root.join("a.ts"), "old a").unwrap();
        assert!(!commit_set(&root, "3-0-a", &[file("a.ts", "new a"), file("b.ts", "new b")], &|| true, &|_, _| {}).unwrap());
        assert_eq!(fs::read_to_string(root.join("a.ts")).unwrap(), "old a");
        assert!(!root.join("b.ts").exists());
        fs::write(root.join("gone.ts"), "x").unwrap();
        assert!(commit_set(&root, "4-0-a", &[File { path: "gone.ts".into(), bytes: None, executable: false }, file("c.ts", "new c")], &|| false, &|_, _| {}).unwrap());
        assert!(!root.join("gone.ts").exists());
        assert_eq!(fs::read_to_string(root.join("c.ts")).unwrap(), "new c");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn the_table_gives_the_verdicts_of_the_shared_vectors_and_the_gate_record_vetoes() {
        let mut sets = Sets::default();
        let member = |path: &str, hlc: &str| Member { path: path.into(), hlc: hlc.into(), sha256: Some("a".repeat(64)), base: None };
        sets.note("s", 3, member("a", "h1"), 0);
        sets.note("s", 3, member("b", "h2"), 0);
        assert_eq!(sets.set_of("h1"), Some("s"));
        assert_eq!(sets.verdict("s", |_| State::Ready, false, 1_000, 0), Some(SetVerdict::Wait));
        assert_eq!(sets.verdict("s", |_| State::Ready, false, 61_000, 0), Some(SetVerdict::Escalate));
        sets.note("s", 3, member("c", "h3"), 0);
        assert_eq!(sets.verdict("s", |_| State::Ready, false, 1_000, 0), Some(SetVerdict::Apply));
        assert_eq!(sets.verdict("s", |_| State::Ready, true, 1_000, 0), Some(SetVerdict::Veto));
        assert_eq!(sets.verdict("s", |each| if each.path == "b" { State::Conflict } else { State::Ready }, false, 1_000, 0), Some(SetVerdict::Conflict));
        sets.drop_set("s");
        assert_eq!(sets.set_of("h1"), None);
        let root = scratch("gate");
        assert_eq!(gate_record(&root, "s", false), "none");
        assert_eq!(gate_record(&root, "s", true), "veto");
        let dir = root.join(".cache").join("f").join("gates").join("sets");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("s.json"), r#"{"version":1,"id":"s","verdict":"veto","reason":"x","atMs":1}"#).unwrap();
        assert_eq!(gate_record(&root, "s", false), "veto");
        fs::write(dir.join("s.json"), r#"{"version":1,"id":"s","verdict":"pass","reason":"","atMs":1}"#).unwrap();
        assert_eq!(gate_record(&root, "s", true), "pass");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn the_exchange_swaps_two_files_where_the_platform_can() {
        let root = scratch("swap");
        fs::write(root.join("one"), "1").unwrap();
        fs::write(root.join("two"), "2").unwrap();
        if exchange(&root.join("one"), &root.join("two")).unwrap() {
            assert_eq!(fs::read_to_string(root.join("one")).unwrap(), "2");
            assert_eq!(fs::read_to_string(root.join("two")).unwrap(), "1");
        }
        let _ = fs::remove_dir_all(root);
    }
}
