//! 🧱️ The stage plumbing: trees written from the index, listed between two trees, applied to the index and folded from registers, all through git's plumbing commands behind the `Runner`.
//! @see ../🧬️schema/🔣️.json

use crate::runner::{is_oid, observed_directory, text, token, Outcome, Run, Runner};
use crate::{INDEX_PREFIX};
use semio_framework_replica_boundary::policy::refuse_path;
use std::{fs, path::Path};

const SHA1_EMPTY: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const SHA256_EMPTY: &str = "6ef19b41225c5369f1c104d45d8d85efa9b057b53b14b4b9b939dd74decc5321";

/// 🔀️ One change of the stage: the path, the mode (`000000` removes) and the object id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change { pub path: String, pub mode: String, pub oid: String }

/// 🌲 Writes the tree of the stage with `git write-tree`; `None` when git, the repository or an object is missing, the stage has unmerged entries or the index lock is held.
pub fn write_tree(runner: &dyn Runner, worktree: &Path, options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> Option<String> {
    text(runner.run(worktree, &["write-tree"], options, cancelled)).filter(|oid| is_oid(oid))
}

/// 📮️ Where the trees of a stage snapshot are written: the real object directory (the group server, whose trees every member reads) or the machine-local observed directory (every member, so no tree of a member ever enters `.git/objects` or leaves the machine).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observer { Write, Observe }

/// 🌲 Writes the tree of the stage the way `observer` says: `write_tree` or `observe_tree`.
pub fn observe_with(observer: Observer, runner: &dyn Runner, worktree: &Path, options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> Option<String> {
    match observer { Observer::Write => write_tree(runner, worktree, options, cancelled), Observer::Observe => observe_tree(runner, worktree, options, cancelled) }
}

/// 🫥 Computes the tree of the stage like `write_tree` without leaving an object in `.git` and without touching the real index: git reads a private copy of the index and writes the trees into the machine-local observed object directory.
pub fn observe_tree(runner: &dyn Runner, worktree: &Path, options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let scratch = worktree.join(".cache").join("f").join("tmp").join(format!("observe-{}", token()));
    let objects = observed_directory(worktree);
    let result = (|| {
        fs::create_dir_all(&scratch).ok()?;
        fs::create_dir_all(&objects).ok()?;
        let copy = scratch.join("index");
        let source = options.index.map_or_else(|| worktree.join(".git").join("index"), Path::to_path_buf);
        match fs::copy(&source, &copy) { Ok(_) => {} Err(error) if error.kind() == std::io::ErrorKind::NotFound => {} Err(_) => return None }
        let mut env = options.env.clone();
        env.push(("GIT_OBJECT_DIRECTORY".to_owned(), objects.to_string_lossy().into_owned()));
        env.push(("GIT_ALTERNATE_OBJECT_DIRECTORIES".to_owned(), worktree.join(".git").join("objects").to_string_lossy().into_owned()));
        write_tree(runner, worktree, &Run { index: Some(&copy), stdin: options.stdin, hash: options.hash, env, view: options.view }, cancelled)
    })();
    let _ = fs::remove_dir_all(&scratch);
    result
}

/// 🆔 The empty tree id of the repository's object format.
pub fn empty_tree(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> String {
    if text(runner.run(worktree, &["rev-parse", "--show-object-format"], &Run::default(), cancelled)).as_deref() == Some("sha256") { SHA256_EMPTY } else { SHA1_EMPTY }.to_owned()
}

/// 🔬 Lists the differences between two trees with `git diff-tree -r -z --no-renames` (`from` `None` means the empty tree); `None` when git fails.
pub fn diff_tree(runner: &dyn Runner, worktree: &Path, from: Option<&str>, to: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Change>> {
    let from = from.map_or_else(|| empty_tree(runner, worktree, cancelled), str::to_owned);
    let outcome = runner.run(worktree, &["diff-tree", "-r", "-z", "--no-renames", "--no-abbrev", &from, to], &Run::default(), cancelled)?;
    if outcome.code != 0 { return None; }
    let listing = String::from_utf8_lossy(&outcome.out).into_owned();
    let parts: Vec<&str> = listing.split('\0').collect();
    let mut changes = Vec::new();
    let mut index = 0;
    while index + 1 < parts.len() {
        let header: Vec<&str> = parts[index].split(' ').collect();
        if header.len() < 5 || !header[0].starts_with(':') { return None; }
        let path = parts[index + 1].to_owned();
        changes.push(if header[1] == "000000" { Change { path, mode: "000000".to_owned(), oid: "0".repeat(header[3].len()) } } else { Change { path, mode: header[1].to_owned(), oid: header[3].to_owned() } });
        index += 2;
    }
    Some(changes)
}

/// ✍️ Applies changes to the stage with one `git update-index -z --replace --index-info` batch (removals first, so a file can become a directory); `false` when git fails or the index lock is held.
pub fn update_index(runner: &dyn Runner, worktree: &Path, changes: &[Change], options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> bool {
    if changes.is_empty() { return true; }
    let zeros = "0".repeat(options.hash.unwrap_or(40));
    let mut body = String::new();
    for change in changes.iter().filter(|change| change.mode == "000000") { body += &format!("0 {zeros}\t{}\0", change.path); }
    for change in changes.iter().filter(|change| change.mode != "000000") { body += &format!("{} {}\t{}\0", change.mode, change.oid, change.path); }
    let run = Run { stdin: Some(body.as_bytes()), index: options.index, hash: options.hash, env: options.env.clone(), view: options.view };
    runner.run(worktree, &["update-index", "-z", "--replace", "--index-info"], &run, cancelled).is_some_and(|outcome| outcome.code == 0)
}

/// 📥 Replaces the stage by a tree with `git read-tree` (index only, the worktree is not touched).
pub fn read_tree(runner: &dyn Runner, worktree: &Path, oid: &str, options: &Run<'_>, cancelled: &dyn Fn() -> bool) -> bool {
    runner.run(worktree, &["read-tree", oid], options, cancelled).is_some_and(|outcome: Outcome| outcome.code == 0)
}

/// 🕳️ Names the object ids the repository does not hold (`git cat-file --batch-check`); `None` when git fails.
pub fn missing_objects(runner: &dyn Runner, worktree: &Path, oids: &[String], cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    if oids.is_empty() { return Some(Vec::new()); }
    let input = format!("{}\n", oids.join("\n"));
    let outcome = runner.run(worktree, &["cat-file", "--batch-check=%(objectname)"], &Run { stdin: Some(input.as_bytes()), ..Run::default() }, cancelled)?;
    if outcome.code != 0 { return None; }
    Some(String::from_utf8_lossy(&outcome.out).lines().filter_map(|line| line.strip_suffix(" missing").map(str::to_owned)).collect())
}

/// 🧮 Folds the base tree and the entries newer than it in a temporary index and returns the resulting tree; `None` when a step fails or an object is missing.
pub fn fold_index(runner: &dyn Runner, worktree: &Path, base_tree: &str, entries: &[Change], observer: Observer, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let directory = worktree.join(".cache").join("f").join("tmp");
    let index = directory.join(format!("index-{}", token()));
    fs::create_dir_all(&directory).ok()?;
    let result = (|| {
        let options = Run { index: Some(&index), ..Run::default() };
        if !read_tree(runner, worktree, base_tree, &options, cancelled) { return None; }
        if !update_index(runner, worktree, entries, &Run { index: Some(&index), hash: Some(base_tree.len()), ..Run::default() }, cancelled) { return None; }
        observe_with(observer, runner, worktree, &options, cancelled)
    })();
    let _ = fs::remove_file(&index);
    let _ = fs::remove_file(format!("{}.lock", index.display()));
    result
}

/// 🗂️ One register of the index realm: its clock and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Register { pub hlc: String, pub operation: Operation }

/// 🗂️ What a register says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation { Delete, Link(String), Put }

/// 🌳 The tree a base register names (`tree <oid>` as a link target).
pub fn tree_of(entry: &Register) -> Option<String> {
    match &entry.operation { Operation::Link(target) => target.strip_prefix("tree ").filter(|oid| is_oid(oid)).map(str::to_owned), _ => None }
}

/// 🔀️ The change a register states for a path of the index realm, `None` for a refused name or a malformed register.
pub fn change_of(path: &str, entry: &Register) -> Option<Change> {
    let name = path.get(INDEX_PREFIX.len()..)?;
    if refuse_path(name).is_some() { return None; }
    match &entry.operation {
        Operation::Delete => Some(Change { path: name.to_owned(), mode: "000000".to_owned(), oid: String::new() }),
        Operation::Put => None,
        Operation::Link(target) => {
            let words: Vec<&str> = target.split(' ').collect();
            let [mode, oid] = words.as_slice() else { return None };
            (mode.len() == 6 && mode.bytes().all(|byte| (b'0'..=b'7').contains(&byte)) && is_oid(oid)).then(|| Change { path: name.to_owned(), mode: (*mode).to_owned(), oid: (*oid).to_owned() })
        }
    }
}

/// 🧮 Folds a base register and the entry registers into one tree: only entries with an hlc greater than the base's count, the rest are void; `None` when the base is no tree register or a git step fails.
pub fn fold_registers(runner: &dyn Runner, worktree: &Path, base: &Register, registers: &[(String, Register)], observer: Observer, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let base_tree = tree_of(base)?;
    let entries: Vec<Change> = registers.iter().filter(|(path, entry)| path != crate::INDEX_BASE && path.starts_with(INDEX_PREFIX) && entry.hlc > base.hlc).filter_map(|(path, entry)| change_of(path, entry)).collect();
    fold_index(runner, worktree, &base_tree, &entries, observer, cancelled)
}
