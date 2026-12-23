//! 📚️ What the commits of the checked-out line say of the bytes of a path (twin of `committedBlobsV1`): the git blob ids the path held in them, read with `git log --raw` through the runner, optional locks off, within a time limit and until cancelled.
//! @see ../../🎣️tiers/🧬️schema/🔣️.json `ReplayCase`

use crate::runner::{is_oid, text, Outcome, Run, Runner};
use std::{collections::{HashMap, HashSet}, path::Path, time::{Duration, Instant}};

/// 🧭️ What git says of a folder named `.git` that holds no repository.
const NOT_A_REPOSITORY: &str = "not a git repository";

/// 📏️ The bytes of pathspecs one git call carries, below the command-line limit of every platform.
const ARGUMENT_BYTES: usize = 24_000;

/// 🪜️ How many commits below the tip are tried when the history of the asked paths cannot be read from the tip, as after a commit whose objects have not all arrived.
const READABLE_STEPS: usize = 16;

/// 🗺️ Which asked paths the readable history touched; `complete` when it was read from the tip itself, else from an older commit, so that an untouched path is only known to be absent up to there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touched { pub paths: HashSet<String>, pub complete: bool }

/// 🧬️ The answer for one path: its blob ids, `Error` when git failed or ran out of time, `NoGit` without a `.git` folder where nothing can be decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Committed { Blobs(HashSet<String>), Error, NoGit }

/// 🧬️ Which of `paths` any commit of the line touched, asked for these paths only (`git log --name-only -z <tip> -- <paths>`, in as many calls as the command line needs, together within `limit`): the answer reads just the trees on the way to these paths, so it stays cheap however large the history is and does not fail for a tree elsewhere that has not arrived yet. Where the tip cannot be read, the newest readable commit below it answers (`complete` false). `Error` when git failed or ran out of time, `NoGit` without a `.git` folder. A path a complete answer leaves out cannot be a replay of a committed version, so such a put is not asked path by path.
/// @see ../🎣️tiers/🧬️schema/🔣️.json `ReplayCase`
pub fn committed_paths(runner: &dyn Runner, worktree: &Path, refs: &[String], paths: &[String], limit: Duration, cancelled: &dyn Fn() -> bool) -> Result<Touched, Committed> {
    if std::fs::symlink_metadata(worktree.join(".git")).is_err() { return Err(Committed::NoGit); }
    let started = Instant::now();
    let over = || cancelled() || started.elapsed() >= limit;
    let options = Run { view: true, env: vec![("GIT_OPTIONAL_LOCKS".into(), "0".into())], ..Run::default() };
    let Some(tip) = tip_of(runner, worktree, refs, &options, &over)? else { return Ok(Touched { paths: HashSet::new(), complete: true }) };
    for step in 0..=READABLE_STEPS {
        match touched_by(runner, worktree, &format!("{tip}~{step}"), paths, &options, &over) {
            Some(found) => return Ok(Touched { paths: found, complete: step == 0 }),
            None if over() => break,
            None => {}
        }
    }
    Err(Committed::Error)
}

/// 🔎️ The asked paths the line ending at `revision` touched, `None` when git cannot read it.
fn touched_by(runner: &dyn Runner, worktree: &Path, revision: &str, paths: &[String], options: &Run, over: &dyn Fn() -> bool) -> Option<HashSet<String>> {
    let (mut found, mut rest) = (HashSet::new(), paths);
    while !rest.is_empty() {
        let mut length = 0usize;
        let count = rest.iter().take_while(|path| { length += path.len() + 12; length <= ARGUMENT_BYTES }).count().max(1);
        let names: Vec<String> = rest[..count].iter().map(|path| format!(":(literal){path}")).collect();
        rest = &rest[count..];
        let mut arguments = vec!["--no-optional-locks", "-c", "core.quotepath=false", "log", "--format=", "--name-only", "--no-renames", "--no-color", "-z", revision, "--"];
        arguments.extend(names.iter().map(String::as_str));
        let outcome = runner.run(worktree, &arguments, options, over).filter(|outcome| outcome.code == 0 && !over())?;
        found.extend(String::from_utf8_lossy(&outcome.out).split('\0').map(|name| name.trim_matches('\n').to_owned()).filter(|name| !name.is_empty()));
    }
    Some(found)
}

/// 🔝️ The commit of the first of `refs` that resolves, `None` without any commit yet.
fn tip_of(runner: &dyn Runner, worktree: &Path, refs: &[String], options: &Run, over: &dyn Fn() -> bool) -> Result<Option<String>, Committed> {
    for line in refs {
        let spec = format!("{line}^{{commit}}");
        let Some(outcome) = runner.run(worktree, &["--no-optional-locks", "rev-parse", "--verify", "--quiet", &spec], options, over) else { return Err(Committed::Error) };
        if outcome.err.contains(NOT_A_REPOSITORY) { return Err(Committed::NoGit); }
        if over() || outcome.code > 1 { return Err(Committed::Error); }
        if let Some(commit) = text(Some(outcome)).filter(|commit| is_oid(commit)) { return Ok(Some(commit)); }
    }
    Ok(None)
}

/// 📚️ The blobs every given path held in the commits of the line (the first of `refs` that resolves, no commit limit), paths after a failure or the end of the time are `Error`; a ref that does not resolve (no commit yet) holds no blob. Only committed bytes count: staged or uncommitted work is unknown to it.
pub fn committed_blobs(runner: &dyn Runner, worktree: &Path, paths: &[String], refs: &[String], limit: Duration, cancelled: &dyn Fn() -> bool) -> HashMap<String, Committed> {
    let mut answers: HashMap<String, Committed> = HashMap::new();
    if std::fs::symlink_metadata(worktree.join(".git")).is_err() { for path in paths { answers.insert(path.clone(), Committed::NoGit); } return answers; }
    let started = Instant::now();
    let stop = || cancelled() || started.elapsed() >= limit;
    let run = Run { env: vec![("GIT_OPTIONAL_LOCKS".to_owned(), "0".to_owned())], view: true, ..Run::default() };
    let fail = |answers: &mut HashMap<String, Committed>| { for path in paths { answers.entry(path.clone()).or_insert(Committed::Error); } };
    let tip = match tip_of(runner, worktree, refs, &run, &stop) {
        Ok(tip) => tip,
        Err(Committed::NoGit) => { for path in paths { answers.insert(path.clone(), Committed::NoGit); } return answers; }
        Err(_) => { fail(&mut answers); return answers; }
    };
    let zero = "0".repeat(40);
    for path in paths {
        let Some(tip) = tip.as_deref() else { answers.insert(path.clone(), Committed::Blobs(HashSet::new())); continue };
        let spec = format!(":(literal){path}");
        let outcome: Option<Outcome> = runner.run(worktree, &["--no-optional-locks", "log", "--format=%H", "--raw", "--no-abbrev", "--no-renames", "--no-color", tip, "--", &spec], &run, &stop);
        let Some(outcome) = outcome.filter(|done| done.code == 0 && !stop()) else { fail(&mut answers); return answers };
        let mut blobs = HashSet::new();
        for row in String::from_utf8_lossy(&outcome.out).lines().filter(|row| row.starts_with(':')) {
            let parts: Vec<&str> = row.split_whitespace().collect();
            for blob in parts.iter().skip(2).take(2).filter(|blob| is_oid(blob) && **blob != zero) { blobs.insert((*blob).to_owned()); }
        }
        answers.insert(path.clone(), Committed::Blobs(blobs));
    }
    answers
}
