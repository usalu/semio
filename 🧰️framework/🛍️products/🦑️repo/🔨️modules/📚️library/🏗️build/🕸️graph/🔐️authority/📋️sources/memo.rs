//! 🗃️ Remembers on this machine the content digest and import list of source files under a cheap stat fingerprint, so a repeated observation of an unchanged tree stats every file instead of reading it again.

use semio_framework_filesystem_workspace::EntryFacts;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SETTLED: Duration = Duration::from_millis(2000);
const MAXIMUM_ROWS: usize = 65536;
const FIELD: char = '\t';
const LIST: char = '\u{1f}';

#[derive(Clone)]
struct Row { fingerprint: String, digest: String, imports: Option<Vec<String>> }

struct Memo { file: PathBuf, rows: BTreeMap<String, Row>, used: BTreeMap<String, Row>, inserted: bool }

#[cfg(test)]
thread_local! { pub(crate) static RECALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

thread_local! { static ACTIVE: RefCell<Option<Memo>> = const { RefCell::new(None) }; }

#[cfg(unix)]
fn fingerprint(facts: &EntryFacts) -> Option<String> {
    let (device, inode) = facts.physical_identity();
    let modified = facts.modified?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(format!("{device}:{inode}:{}:{modified}:{}:{}:{}", facts.byte_length(), facts.posix_changed_ns(), facts.native_mode(), facts.link_count()))
}

#[cfg(not(unix))]
fn fingerprint(_: &EntryFacts) -> Option<String> { None }

#[cfg(unix)]
fn settled(facts: &EntryFacts) -> bool {
    let now = SystemTime::now();
    let changed = UNIX_EPOCH + Duration::from_nanos(facts.posix_changed_ns().max(0) as u64);
    [facts.modified, Some(changed)].into_iter().all(|time| time.is_some_and(|time| now.duration_since(time).is_ok_and(|age| age >= SETTLED)))
}

#[cfg(not(unix))]
fn settled(_: &EntryFacts) -> bool { false }

fn name(workspace: &Path) -> String {
    let hash = workspace.as_os_str().as_encoded_bytes().iter().fold(0xcbf29ce484222325u64, |state, byte| (state ^ u64::from(*byte)).wrapping_mul(0x100000001b3));
    format!("{hash:016x}.tsv")
}

fn load(file: &Path) -> BTreeMap<String, Row> {
    let Ok(text) = std::fs::read_to_string(file) else { return BTreeMap::new(); };
    text.lines().filter_map(|line| {
        let mut parts = line.split(FIELD);
        let (path, fingerprint, digest, imports) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || digest.len() != 64 { return None; }
        let imports = match imports { "-" => None, "" => Some(Vec::new()), list => Some(list.split(LIST).map(str::to_owned).collect()) };
        Some((path.to_owned(), Row { fingerprint: fingerprint.to_owned(), digest: digest.to_owned(), imports }))
    }).collect()
}

fn store(memo: &Memo) {
    let Some(directory) = memo.file.parent() else { return; };
    if std::fs::create_dir_all(directory).is_err() { return; }
    let mut text = String::new();
    for (path, row) in &memo.used {
        let imports = row.imports.as_ref().map_or_else(|| "-".to_owned(), |list| list.join(&LIST.to_string()));
        text.push_str(&format!("{path}{FIELD}{}{FIELD}{}{FIELD}{imports}\n", row.fingerprint, row.digest));
    }
    let temporary = memo.file.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&temporary, text).and_then(|_| std::fs::rename(&temporary, &memo.file)).is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
}

/// 🔖️ Keeps one memo active on the calling thread until it is dropped, and writes the observed rows back when this observation added any.
pub(crate) struct Scope;

impl Scope {
    pub(crate) fn open(directory: &Path, workspace: &Path) -> Self {
        let file = directory.join(name(workspace));
        let rows = load(&file);
        ACTIVE.with(|active| *active.borrow_mut() = Some(Memo { file, rows, used: BTreeMap::new(), inserted: false }));
        Self
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let Some(memo) = ACTIVE.with(|active| active.borrow_mut().take()) else { return; };
        if memo.inserted && memo.used.len() <= MAXIMUM_ROWS { store(&memo); }
    }
}

fn recall(path: &str, facts: &EntryFacts) -> Option<Row> {
    let print = fingerprint(facts)?;
    #[cfg(test)] RECALLS.with(|count| count.set(count.get() + 1));
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        let memo = active.as_mut()?;
        let row = memo.rows.get(path).filter(|row| row.fingerprint == print)?.clone();
        memo.used.insert(path.to_owned(), row.clone());
        Some(row)
    })
}

/// 🔑️ The remembered digest of a file whose stat fingerprint is exactly the one it was read under.
pub(crate) fn digest(path: &str, facts: &EntryFacts) -> Option<String> { recall(path, facts).map(|row| row.digest) }

/// 📥️ The remembered import list of a file whose stat fingerprint is exactly the one it was read under.
pub(crate) fn imports(path: &str, facts: &EntryFacts) -> Option<Vec<String>> { recall(path, facts).and_then(|row| row.imports) }

/// 📝️ Remembers a digest, and optionally its import list, only once the file has been unchanged for the settle time of its own timestamps.
pub(crate) fn remember(path: &str, facts: &EntryFacts, digest: &str, imports: Option<&[String]>) {
    let Some(print) = fingerprint(facts).filter(|_| settled(facts) && path.chars().all(|part| part != FIELD && part != '\n')) else { return; };
    if imports.is_some_and(|list| list.iter().any(|item| item.contains([FIELD, LIST, '\n'])) || list == ["-"]) { return; }
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        let Some(memo) = active.as_mut() else { return; };
        let kept = memo.rows.get(path).filter(|row| row.fingerprint == print).and_then(|row| row.imports.clone());
        let row = Row { fingerprint: print, digest: digest.to_owned(), imports: imports.map(<[String]>::to_vec).or(kept) };
        memo.inserted = true;
        memo.used.insert(path.to_owned(), row.clone());
        memo.rows.insert(path.to_owned(), row);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_filesystem_workspace::Workspace;

    #[test]
    fn a_settled_file_is_remembered_by_its_fingerprint_and_forgotten_when_it_changes() {
        let directory = std::env::temp_dir().join(format!("semio-memo-{}", std::process::id()));
        let source = directory.join("source");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("a.ts"), "export {};").unwrap();
        let workspace = Workspace::new(&source).unwrap();
        let facts = || workspace.entry_facts("a.ts", &|| false).unwrap().unwrap();
        let hex = "a".repeat(64);
        {
            let _scope = Scope::open(&directory.join("memo"), &source);
            assert!(digest("a.ts", &facts()).is_none());
            remember("a.ts", &facts(), &hex, Some(&["./b".to_owned()]));
            assert!(digest("a.ts", &facts()).is_none() || cfg!(not(unix)));
        }
        std::thread::sleep(SETTLED + Duration::from_millis(200));
        {
            let _scope = Scope::open(&directory.join("memo"), &source);
            remember("a.ts", &facts(), &hex, Some(&["./b".to_owned()]));
        }
        {
            let _scope = Scope::open(&directory.join("memo"), &source);
            if cfg!(unix) {
                assert_eq!(digest("a.ts", &facts()).as_deref(), Some(hex.as_str()));
                assert_eq!(imports("a.ts", &facts()), Some(vec!["./b".to_owned()]));
            }
            std::fs::write(source.join("a.ts"), "export {}; ").unwrap();
            assert!(digest("a.ts", &facts()).is_none());
        }
        std::fs::remove_dir_all(&directory).unwrap();
    }
}
