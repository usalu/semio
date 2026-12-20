//! 📚️ What the commits of the checked-out line say of the bytes of a path (twin of `committedBlobsV1`): the git blob ids the path held in them, read with `git log --raw` through the runner, optional locks off, within a time limit and until cancelled.
//! @see ../../🎣️tiers/🧬️schema/🔣️.json `ReplayCase`

use crate::runner::{is_oid, text, Outcome, Run, Runner};
use std::{collections::{HashMap, HashSet}, path::Path, time::{Duration, Instant}};

/// 🧭️ What git says of a folder named `.git` that holds no repository.
const NOT_A_REPOSITORY: &str = "not a git repository";

/// 🧬️ The answer for one path: its blob ids, `Error` when git failed or ran out of time, `NoGit` without a `.git` folder where nothing can be decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Committed { Blobs(HashSet<String>), Error, NoGit }

/// 📚️ Every path any commit of the line touched (one `git log --name-only` for the whole line, no commit limit, the same limits as `committed_blobs`), or why it cannot be told: `Err(NoGit)` without a `.git` folder, `Err(Error)` when git failed or ran out of time. A path outside this set cannot be a replay of a committed version, so such a put is not asked path by path.
pub fn committed_paths(runner: &dyn Runner, worktree: &Path, refs: &[String], limit: Duration, cancelled: &dyn Fn() -> bool) -> Result<HashSet<String>, Committed> {
    if std::fs::symlink_metadata(worktree.join(".git")).is_err() { return Err(Committed::NoGit); }
    let started = Instant::now();
    let stop = || cancelled() || started.elapsed() >= limit;
    let run = Run { env: vec![("GIT_OPTIONAL_LOCKS".to_owned(), "0".to_owned())], view: true, ..Run::default() };
    let mut tip: Option<String> = None;
    for line in refs {
        let spec = format!("{line}^{{commit}}");
        let Some(outcome) = runner.run(worktree, &["--no-optional-locks", "rev-parse", "--verify", "--quiet", &spec], &run, &stop) else { return Err(Committed::Error) };
        if outcome.err.contains(NOT_A_REPOSITORY) { return Err(Committed::NoGit); }
        if stop() || outcome.code > 1 { return Err(Committed::Error); }
        if let Some(commit) = text(Some(outcome)).filter(|commit| is_oid(commit)) { tip = Some(commit); break; }
    }
    let Some(tip) = tip else { return Ok(HashSet::new()) };
    let outcome = runner.run(worktree, &["--no-optional-locks", "-c", "core.quotepath=false", "log", "--format=", "--name-only", "--no-renames", "--no-color", "-z", &tip], &run, &stop);
    let Some(outcome) = outcome.filter(|done| done.code == 0 && !stop()) else { return Err(Committed::Error) };
    Ok(String::from_utf8_lossy(&outcome.out).split('\0').map(|name| name.trim_matches('\n')).filter(|name| !name.is_empty()).map(str::to_owned).collect())
}

/// 📚️ The blobs every given path held in the commits of the line (the first of `refs` that resolves, no commit limit), paths after a failure or the end of the time are `Error`; a ref that does not resolve (no commit yet) holds no blob. Only committed bytes count: staged or uncommitted work is unknown to it.
pub fn committed_blobs(runner: &dyn Runner, worktree: &Path, paths: &[String], refs: &[String], limit: Duration, cancelled: &dyn Fn() -> bool) -> HashMap<String, Committed> {
    let mut answers: HashMap<String, Committed> = HashMap::new();
    if std::fs::symlink_metadata(worktree.join(".git")).is_err() { for path in paths { answers.insert(path.clone(), Committed::NoGit); } return answers; }
    let started = Instant::now();
    let stop = || cancelled() || started.elapsed() >= limit;
    let run = Run { env: vec![("GIT_OPTIONAL_LOCKS".to_owned(), "0".to_owned())], view: true, ..Run::default() };
    let fail = |answers: &mut HashMap<String, Committed>| { for path in paths { answers.entry(path.clone()).or_insert(Committed::Error); } };
    let mut tip: Option<String> = None;
    for line in refs {
        let spec = format!("{line}^{{commit}}");
        let Some(outcome) = runner.run(worktree, &["--no-optional-locks", "rev-parse", "--verify", "--quiet", &spec], &run, &stop) else { fail(&mut answers); return answers };
        if outcome.err.contains(NOT_A_REPOSITORY) { for path in paths { answers.insert(path.clone(), Committed::NoGit); } return answers; }
        if stop() || outcome.code > 1 { fail(&mut answers); return answers; }
        if let Some(commit) = text(Some(outcome)).filter(|commit| is_oid(commit)) { tip = Some(commit); break; }
    }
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
