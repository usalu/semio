//! 🔱️ Linearises concurrent commits of one branch ref without touching the worktree or the stage: the local commits that are missing from the incoming history are re-created on top of it with plumbing only and the ref moves to the result.
//! @see ../🧬️schema/🔣️.json

use crate::plumbing::{diff_tree, missing_objects, read_tree, update_index, write_tree, Change};
use crate::runner::{is_oid, text, token, Run, Runner};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, path::Path, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

/// 🔱️ What `linearize_ref` decided about an incoming commit against the local one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefLinear {
    /// 🔁️ An object is missing or git is busy; how long this exact pair has been waiting.
    Retry { waited_ms: u64 },
    /// ➡️ The local commit is an ancestor: a plain fast-forward.
    Linear,
    /// ⬆️ The incoming commit is an ancestor: keep the local one.
    Ahead,
    /// 🪞️ Every local commit is already in the incoming history; the ref now names the incoming commit.
    Duplicate { winner: String, loser: String },
    /// 🧵️ The local commits were re-created on top of the incoming one; `conflicts` lists the paths both sides changed differently.
    Rewritten { winner: String, loser: String, result: String, conflicts: Vec<String> },
}

struct Commit { tree: String, parent: Option<String>, author: String, committer: String, message: Vec<u8> }

struct Stamp { name: String, email: String, date: String }

fn commit_of(runner: &dyn Runner, worktree: &Path, oid: &str, cancelled: &dyn Fn() -> bool) -> Option<Commit> {
    let outcome = runner.run(worktree, &["cat-file", "commit", oid], &Run::default(), cancelled)?;
    if outcome.code != 0 { return None; }
    let cut = outcome.out.windows(2).position(|pair| pair == b"\n\n");
    let head = String::from_utf8_lossy(&outcome.out[..cut.unwrap_or(outcome.out.len())]).into_owned();
    let find = |key: &str| head.lines().find_map(|line| line.strip_prefix(key).and_then(|rest| rest.strip_prefix(' '))).map(str::to_owned);
    Some(Commit { tree: find("tree")?, parent: find("parent"), author: find("author")?, committer: find("committer")?, message: cut.map_or_else(Vec::new, |at| outcome.out[at + 2..].to_vec()) })
}

fn stamp_of(line: &str) -> Option<Stamp> {
    let mut tokens = line.rsplitn(3, ' ');
    let (zone, seconds, rest) = (tokens.next()?, tokens.next()?, tokens.next()?);
    let zone_ok = zone.len() == 5 && zone.starts_with(['+', '-']) && zone[1..].bytes().all(|byte| byte.is_ascii_digit());
    if !zone_ok || seconds.is_empty() || !seconds.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let inner = rest.strip_suffix('>')?;
    let open = inner.rfind(" <")?;
    let email = &inner[open + 2..];
    if email.contains('>') { return None; }
    Some(Stamp { name: inner[..open].to_owned(), email: email.to_owned(), date: format!("{seconds} {zone}") })
}

fn ancestor(runner: &dyn Runner, worktree: &Path, older: &str, newer: &str, cancelled: &dyn Fn() -> bool) -> Option<bool> {
    let outcome = runner.run(worktree, &["merge-base", "--is-ancestor", older, newer], &Run::default(), cancelled)?;
    (outcome.code <= 1).then_some(outcome.code == 0)
}

fn change_map(runner: &dyn Runner, worktree: &Path, from: Option<&str>, to: &str, cancelled: &dyn Fn() -> bool) -> Option<BTreeMap<String, Change>> {
    Some(diff_tree(runner, worktree, from, to, cancelled)?.into_iter().map(|change| (change.path.clone(), change)).collect())
}

fn ancestors_of(path: &str) -> Vec<&str> { path.match_indices('/').map(|(at, _)| &path[..at]).collect() }

/// 🧬 The per-path three-way merge of two trees that both descend from `base`, with plumbing only: the result starts as `ours`, every path `theirs` changed against `base` and `ours` did not change is taken from `theirs`, a path both changed identically stays, and a path both changed differently (also a file against a directory of the same name) is a conflict that takes `theirs` when `theirs_wins` and keeps `ours` otherwise. `None` when a git step fails.
pub fn merge_trees(runner: &dyn Runner, worktree: &Path, base: Option<&str>, ours: &str, theirs: &str, theirs_wins: bool, cancelled: &dyn Fn() -> bool) -> Option<(String, Vec<String>)> {
    let mine = change_map(runner, worktree, base, ours, cancelled)?;
    let yours = change_map(runner, worktree, base, theirs, cancelled)?;
    let directories: HashSet<&str> = mine.keys().flat_map(|path| ancestors_of(path)).collect();
    let (mut take, mut conflicts) = (Vec::new(), Vec::new());
    for (path, change) in &yours {
        let there = mine.get(path);
        if there.is_some_and(|there| there.mode == change.mode && there.oid == change.oid) { continue; }
        if there.is_some() || directories.contains(path.as_str()) || ancestors_of(path).iter().any(|directory| mine.contains_key(*directory)) {
            conflicts.push(path.clone());
            if theirs_wins { take.push(change.clone()); }
            continue;
        }
        take.push(change.clone());
    }
    if take.is_empty() { return Some((ours.to_owned(), conflicts)); }
    let directory = worktree.join(".cache").join("f").join("tmp");
    let index = directory.join(format!("index-{}", token()));
    fs::create_dir_all(&directory).ok()?;
    let result = (|| {
        if !read_tree(runner, worktree, ours, &Run { index: Some(&index), ..Run::default() }, cancelled) || !update_index(runner, worktree, &take, &Run { index: Some(&index), hash: Some(ours.len()), ..Run::default() }, cancelled) { return None; }
        write_tree(runner, worktree, &Run { index: Some(&index), ..Run::default() }, cancelled)
    })();
    let _ = fs::remove_file(&index);
    let _ = fs::remove_file(format!("{}.lock", index.display()));
    result.map(|tree| (tree, conflicts))
}

fn when_of(line: &str) -> u64 {
    let mut tokens = line.rsplitn(3, ' ');
    let (_, seconds) = (tokens.next(), tokens.next());
    seconds.and_then(|seconds| seconds.parse().ok()).unwrap_or(0)
}

fn signed_keys(runner: &dyn Runner, worktree: &Path, exclude: &str, include: &str, cancelled: &dyn Fn() -> bool) -> Option<HashSet<String>> {
    let exclude = format!("^{exclude}");
    let outcome = runner.run(worktree, &["log", "-z", "-n", "1000", "--date=raw", "--format=%an <%ae> %ad%n%B", &exclude, include], &Run::default(), cancelled)?;
    if outcome.code != 0 { return None; }
    Some(String::from_utf8_lossy(&outcome.out).split('\0').filter(|item| !item.is_empty()).map(|item| item.trim_end().to_owned()).collect())
}

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🔱 Linearises concurrent commits of one branch ref: when `local` (authored on this machine) and `incoming` (the winning ref value) are not on one line, every local commit missing from the incoming history is re-created on top of `incoming` with `git commit-tree` (author, author date, committer and message kept, one parent, the tree is the per-path three-way merge of the original parent, the new tip and the original tree), and the ref moves to the result with `git update-ref` against `local`.
pub fn linearize_ref(runner: &dyn Runner, worktree: &Path, reference: &str, local: &str, incoming: &str, cancelled: &dyn Fn() -> bool) -> RefLinear {
    static WAITS: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
    let key = format!("{}\0{reference}\0{local}\0{incoming}", worktree.display());
    let since = {
        let mut held = WAITS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let waits = held.get_or_insert_with(HashMap::new);
        if waits.len() > 1000 { waits.clear(); }
        *waits.entry(key.clone()).or_insert_with(now_ms)
    };
    let retry = RefLinear::Retry { waited_ms: now_ms().saturating_sub(since) };
    let done = |result: RefLinear| { if let Some(waits) = WAITS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_mut() { waits.remove(&key); } result };
    let attempt = || -> Option<RefLinear> {
        let missing = missing_objects(runner, worktree, &[local.to_owned(), incoming.to_owned()], cancelled)?;
        if !missing.is_empty() { return None; }
        if ancestor(runner, worktree, local, incoming, cancelled)? { return Some(done(RefLinear::Linear)); }
        if ancestor(runner, worktree, incoming, local, cancelled)? { return Some(done(RefLinear::Ahead)); }
        let listing = text(runner.run(worktree, &["rev-list", "--reverse", "--topo-order", &format!("^{incoming}"), local], &Run::default(), cancelled))?;
        let chain: Vec<&str> = listing.lines().filter(|line| is_oid(line)).collect();
        let seen = signed_keys(runner, worktree, local, incoming, cancelled)?;
        let tip_commit = commit_of(runner, worktree, incoming, cancelled)?;
        if chain.is_empty() { return None; }
        let (mut tip, mut tip_tree, mut tip_message, mut tip_when) = (incoming.to_owned(), tip_commit.tree.clone(), String::from_utf8_lossy(&tip_commit.message).trim_end().to_owned(), when_of(&tip_commit.committer));
        let mut conflicts: Vec<String> = Vec::new();
        for oid in chain {
            let commit = commit_of(runner, worktree, oid, cancelled)?;
            let (stamp, who) = (stamp_of(&commit.author)?, stamp_of(&commit.committer)?);
            let message = String::from_utf8_lossy(&commit.message).trim_end().to_owned();
            let base = match &commit.parent { None => None, Some(parent) => Some(text(runner.run(worktree, &["rev-parse", &format!("{parent}^{{tree}}")], &Run::default(), cancelled))?) };
            let when = when_of(&commit.committer);
            let (tree, found) = merge_trees(runner, worktree, base.as_deref(), &tip_tree, &commit.tree, when > tip_when, cancelled)?;
            if seen.contains(&format!("{}\n{message}", commit.author)) || (tree == tip_tree && message == tip_message) { continue; }
            let env = [("GIT_AUTHOR_NAME", &stamp.name), ("GIT_AUTHOR_EMAIL", &stamp.email), ("GIT_AUTHOR_DATE", &stamp.date), ("GIT_COMMITTER_NAME", &who.name), ("GIT_COMMITTER_EMAIL", &who.email), ("GIT_COMMITTER_DATE", &who.date)].map(|(key, value)| (key.to_owned(), value.clone())).to_vec();
            let made = text(runner.run(worktree, &["-c", "commit.gpgsign=false", "commit-tree", &tree, "-p", &tip, "-F", "-"], &Run { stdin: Some(&commit.message), env, ..Run::default() }, cancelled))?;
            if !is_oid(&made) { return None; }
            tip = made;
            tip_tree = tree;
            tip_message = message;
            tip_when = tip_when.max(when);
            conflicts.extend(found);
        }
        let target: Vec<&str> = if reference == "HEAD" { vec!["--no-deref", "HEAD"] } else { vec![reference] };
        let mut args = vec!["update-ref", "-m", "linearise concurrent commit"];
        args.extend(target);
        args.extend([tip.as_str(), local]);
        let moved = runner.run(worktree, &args, &Run { env: vec![("GIT_COMMITTER_NAME".into(), "semio fleet".into()), ("GIT_COMMITTER_EMAIL".into(), "fleet@semio.invalid".into())], ..Run::default() }, cancelled)?;
        if moved.code != 0 { return None; }
        let mut unique = Vec::new();
        for path in conflicts { if !unique.contains(&path) { unique.push(path); } }
        Some(done(if tip == incoming { RefLinear::Duplicate { winner: incoming.to_owned(), loser: local.to_owned() } } else { RefLinear::Rewritten { winner: incoming.to_owned(), loser: local.to_owned(), result: tip, conflicts: unique } }))
    };
    attempt().unwrap_or(retry)
}
