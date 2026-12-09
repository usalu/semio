//! 🪙️ The micro-commit workflow: stage, diff, prepare, commit and push of one small change.

use super::bullets::{list_cached_paths, normalize_bullet_lines, validate_bullet_emojis, validate_bullet_spacing, validate_bullets_against_staged, write_prepared_bullets};
use super::contributor::{branch_validation_error, current_branch, find_contributor, load_level};
use super::git::{Git, Said};
use super::hooks::install_micro_commit_git_hooks;
use super::metrics::scan::ScanRunner;
use super::prepared_message::{build_micro_commit_message, clear_stale_templates_before_prepare, handle_prepare_commit_msg, wipe_after_commit, write_micro_commit_templates};
use super::session::Session;
use super::texts::Outcome;

fn rejected_paths(out: &str) -> Vec<String> {
    out.lines()
        .filter_map(|line| line.strip_prefix("error: '")?.strip_suffix("' does not have a commit checked out"))
        .filter(|path| !path.is_empty() && *path != "." && !std::path::Path::new(path).is_absolute() && !path.starts_with(&format!("..{}", std::path::MAIN_SEPARATOR)))
        .map(str::to_owned)
        .collect()
}

fn stage_micro_commit_changes(git: &Git) -> Outcome<Said> {
    let mut excluded: Vec<String> = Vec::new();
    loop {
        git.check()?;
        let mut args: Vec<String> = vec!["add".to_owned(), "-A".to_owned()];
        if !excluded.is_empty() {
            args.push("--".to_owned());
            args.push(".".to_owned());
            args.extend(excluded.iter().map(|path| format!(":(exclude){path}")));
        }
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let staged = git.git(&borrowed);
        if staged.ok { return Ok(staged); }
        let rejected = rejected_paths(&staged.out);
        if rejected.is_empty() || rejected.iter().all(|path| excluded.contains(path)) { return Ok(staged); }
        for path in rejected {
            if !excluded.contains(&path) { excluded.push(path); }
        }
    }
}

fn prepare(session: &mut Session<'_>, segments: &[String], contributor: &super::contributor::Contributor) -> Result<i32, super::texts::Failure> {
    let git = session.git.clone();
    let dash = segments.iter().position(|segment| segment == "--");
    let levels = match dash {
        Some(at) => &segments[1.min(at)..at],
        None => segments.get(1..).unwrap_or_default(),
    };
    let mut file = dash.and_then(|at| segments.get(at + 1)).cloned();
    if file.is_none() {
        if let Some(last) = segments.last() {
            if last.ends_with(".txt") || last.contains('/') || last.contains('\\') { file = Some(last.clone()); }
        }
    }
    let level = load_level(&git.root, contributor, levels);
    clear_stale_templates_before_prepare(&git);
    let staged = list_cached_paths(&git);
    if staged.is_empty() {
        session.say("micro.nothing-is-staged-stage-the", &[]);
        return Ok(1);
    }
    let input = match session.read_body(file.as_deref()) {
        Ok(input) => input,
        Err(error) => {
            session.line(&error);
            return Ok(1);
        }
    };
    let bullets = normalize_bullet_lines(&input);
    if bullets.is_empty() {
        for path in &staged { session.line(path); }
        session.line("");
        let patch = git.git(&["diff", "--cached"]);
        if !patch.out.is_empty() { session.line(&patch.out); }
        session.say("micro.analyze-the-staged-paths-and", &[]);
        return Ok(1);
    }
    validate_bullet_spacing(&bullets)?;
    validate_bullet_emojis(&bullets)?;
    validate_bullets_against_staged(&bullets, &staged)?;
    write_prepared_bullets(&git, &bullets);
    let runner = ScanRunner { progress: session.progress.clone() };
    let message = build_micro_commit_message(&git, contributor, &bullets, &runner, &session.now)?;
    write_micro_commit_templates(&git, &message);
    session.emit(&message);
    if level == "prepare-only" { return Ok(0); }
    git.check()?;
    let draft = git.git_dir().join("COMMIT_EDITMSG");
    let run = git.raw(&["commit", "-S", "-F", &draft.to_string_lossy()], None);
    if run.status != 0 { return Ok(session.git_failure(&run, "git commit failed")); }
    wipe_after_commit(&git);
    if level == "prepare-and-commit" { return Ok(0); }
    git.check()?;
    let run = git.raw(&["push"], None);
    if run.status != 0 { return Ok(session.git_failure(&run, "git push failed")); }
    Ok(0)
}

/// 🪙️ Runs one `micro-commit` command and answers its exit code.
pub fn run_micro_commit(session: &mut Session<'_>, segments: &[String]) -> i32 {
    let git = session.git.clone();
    let command = segments.first().map_or("prepare", String::as_str).to_owned();
    match command.as_str() {
        "reset" => {
            wipe_after_commit(&git);
            return 0;
        }
        "install-hooks" => {
            install_micro_commit_git_hooks(&git);
            return 0;
        }
        "prepare-commit-msg" => {
            let Some(file) = segments.get(1) else { return 1 };
            let runner = ScanRunner { progress: None };
            let _ = handle_prepare_commit_msg(&git, file, segments.get(2).map_or("", String::as_str), &runner, &session.now);
            return 0;
        }
        _ => {}
    }
    if let Some(error) = branch_validation_error("micro-commit", &current_branch(&git)) {
        session.line(&error);
        return 1;
    }
    if git.shallow() {
        session.say("micro.history-is-shallow", &[]);
        return 1;
    }
    let Some(contributor) = find_contributor(&git) else {
        let email = git.email();
        session.say("micro.no-contributor-for-git-user", &[("email", if email.is_empty() { "(unset)".to_owned() } else { email })]);
        return 1;
    };
    let outcome: Result<i32, super::texts::Failure> = match command.as_str() {
        "stage" => {
            clear_stale_templates_before_prepare(&git);
            stage_micro_commit_changes(&git).map(|staged| {
                if staged.ok { 0 } else {
                    session.line(if staged.out.is_empty() { "git add -A failed" } else { &staged.out });
                    1
                }
            })
        }
        "diff" => {
            let patch = git.git(&["diff", "--cached"]);
            if patch.ok {
                if !patch.out.is_empty() { let _ = std::io::Write::write_all(session.out, format!("{}\n", patch.out).as_bytes()); }
                Ok(0)
            } else {
                session.line(if patch.out.is_empty() { "git diff --cached failed" } else { &patch.out });
                Ok(1)
            }
        }
        "prepare" => prepare(session, segments, &contributor),
        _ => {
            session.say("micro.usage", &[]);
            Ok(1)
        }
    };
    match outcome {
        Ok(code) => code,
        Err(failure) => session.fail(&failure),
    }
}
