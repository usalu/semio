//! 🔭️ The working-tree view and its incremental update through a `Runner`: `git status` under the view pins, the case and normalisation repair of the names and the delta of a change.
//! @see ../🧬️schema/🔣️.json

use crate::{guards::{spelling, volume}, heal::{git_present, tracked_entries}, plumbing::diff_tree, runner::{Outcome, Run, Runner}, view::{assemble_view, parse_git_view, View}};
use semio_framework_replica_boundary::{normalize::nfc, policy::link_refusal};
use std::{collections::BTreeSet, fs, path::Path};

fn quiet(extra: &[(&str, &str)]) -> Run<'static> { Run { view: true, env: std::iter::once(("GIT_OPTIONAL_LOCKS", "0")).chain(extra.iter().copied()).map(|(key, value)| (key.to_owned(), value.to_owned())).collect(), ..Run::default() } }

fn carried(worktree: &Path, view: View) -> View {
    let refused: BTreeSet<String> = view.lines.iter().filter(|line| line.starts_with("??")).filter(|line| {
        let path = crate::view::path_of(line);
        let file = worktree.join(path);
        fs::symlink_metadata(&file).is_ok_and(|info| info.file_type().is_symlink()) && fs::read_link(&file).is_ok_and(|target| link_refusal(path, &target.to_string_lossy()).is_some())
    }).cloned().collect();
    if refused.is_empty() { view } else { assemble_view(&view.lines.iter().filter(|line| !refused.contains(*line)).cloned().collect::<Vec<_>>(), &view.stage) }
}

fn status(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let done = runner.run(worktree, &["--no-optional-locks", "status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames"], &quiet(&[]), cancelled).filter(|done| done.code == 0)?;
    (!cancelled()).then(|| String::from_utf8_lossy(&done.out).into_owned())
}

/// 🪟️ Reads the working-tree view with `git status` under the pins and the view pins; `None` without git, when git fails or on cancellation.
pub fn git_view(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> Option<View> {
    if !git_present(runner, worktree, cancelled) { return None; }
    let porcelain = status(runner, worktree, cancelled)?;
    let measured = volume(worktree);
    if !measured.case_insensitive && !measured.normalisation_insensitive { return Some(carried(worktree, parse_git_view(&porcelain, &[], &[]))); }
    let tracked = tracked_entries(runner, worktree, cancelled)?;
    if cancelled() { return None; }
    let spelled = spelling(worktree, &tracked.iter().map(|entry| entry.path.clone()).collect::<Vec<_>>());
    Some(carried(worktree, parse_git_view(&porcelain, &spelled.absent, &spelled.composed)))
}

/// 🔬️ What changed since a view was read: the published or applied paths and, after a stage move, the trees before and after.
#[derive(Clone, Debug, Default)]
pub struct Change { pub paths: Vec<String>, pub restage: Option<(Option<String>, Option<String>)> }

fn in_chunks(runner: &dyn Runner, worktree: &Path, head: &[&str], paths: &[String], extra: &[(&str, &str)], cancelled: &dyn Fn() -> bool) -> Option<Vec<Outcome>> {
    let (mut outputs, mut start) = (Vec::new(), 0);
    while start < paths.len() {
        let (mut end, mut bytes) = (start, 0usize);
        while end < paths.len() && end - start < 800 && (end == start || bytes + paths[end].len() < 16_000) { bytes += paths[end].len() + 1; end += 1; }
        let mut args: Vec<&str> = head.to_vec();
        args.push("--");
        args.extend(paths[start..end].iter().map(String::as_str));
        let done = runner.run(worktree, &args, &quiet(extra), cancelled).filter(|done| done.code == 0)?;
        if cancelled() { return None; }
        outputs.push(done);
        start = end;
    }
    Some(outputs)
}

/// 🔬️ Updates a view incrementally: only the paths of `change` and those whose stage entry moved are classified again; `None` when a full read is needed.
pub fn git_view_delta(runner: &dyn Runner, worktree: &Path, previous: &View, change: &Change, cancelled: &dyn Fn() -> bool) -> Option<View> {
    let mut affected: BTreeSet<String> = BTreeSet::new();
    for path in &change.paths {
        let name = nfc(path);
        if name == ".git" || name.starts_with(".git/") { continue; }
        if name == ".gitignore" || name.ends_with("/.gitignore") { return None; }
        affected.insert(name);
    }
    if affected.len() > 20_000 { return None; }
    let mut stage = previous.stage.clone();
    if let Some((from, to)) = &change.restage {
        let (from, to) = (from.as_deref()?, to.as_deref()?);
        if from != to { for entry in diff_tree(runner, worktree, Some(from), to, cancelled)? { affected.insert(nfc(&entry.path)); } }
        let done = runner.run(worktree, &["--no-optional-locks", "diff", "--cached", "--name-status", "--no-renames", "-z"], &quiet(&[]), cancelled).filter(|done| done.code == 0)?;
        let text = String::from_utf8_lossy(&done.out).into_owned();
        let fields: Vec<&str> = text.split('\0').collect();
        let next: Vec<String> = fields.chunks(2).filter(|pair| pair.len() == 2).map(|pair| format!("{} {}", pair[0].chars().next().unwrap_or(' '), nfc(pair[1]))).collect();
        let (before, after): (BTreeSet<&String>, BTreeSet<&String>) = (previous.stage.iter().collect(), next.iter().collect());
        for entry in before.symmetric_difference(&after) { affected.insert(entry.chars().skip(2).collect()); }
        stage = next;
    }
    if affected.is_empty() { return Some(previous.clone()); }
    let paths: Vec<String> = affected.iter().cloned().collect();
    let outputs = in_chunks(runner, worktree, &["--no-optional-locks", "status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames"], &paths, &[], cancelled)?;
    let measured = volume(worktree);
    let (mut deleted, mut untracked): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    if measured.case_insensitive || measured.normalisation_insensitive {
        let listed = in_chunks(runner, worktree, &["--no-optional-locks", "ls-files", "-z", "--stage"], &paths, &[("GIT_LITERAL_PATHSPECS", "1")], cancelled)?;
        let mut tracked: BTreeSet<String> = BTreeSet::new();
        for output in &listed { for record in String::from_utf8_lossy(&output.out).split('\0') { if let Some(cut) = record.find('\t') { tracked.insert(record[cut + 1..].to_owned()); } } }
        let spelled = spelling(worktree, &tracked.into_iter().collect::<Vec<_>>());
        (deleted, untracked) = (spelled.absent, spelled.composed);
    }
    let porcelain: String = outputs.iter().map(|output| String::from_utf8_lossy(&output.out).into_owned()).collect();
    let fresh = carried(worktree, parse_git_view(&porcelain, &deleted, &untracked)).lines;
    let covered = |line: &String| { let mut path: String = line.chars().skip(3).collect(); loop { if affected.contains(&path) { return true; } match path.rfind('/') { Some(cut) => path.truncate(cut), None => return false } } };
    let mut lines: Vec<String> = previous.lines.iter().filter(|line| !covered(line)).cloned().collect();
    lines.extend(fresh);
    Some(assemble_view(&lines, &stage))
}
