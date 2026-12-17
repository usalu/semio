//! 🪙️ The micro-commit workflow: stage, digest, metrics, prepare, commit and push of one checkpoint, bounded in output whatever the size of the index.

use super::bullets::{list_cached_paths, normalize_bullet_lines, staged_area_counts, ticket_bullets, validate_bullet_emojis, validate_bullet_spacing, validate_bullets_against_staged, write_prepared_bullets};
use super::contributor::{branch_validation_error, current_branch, find_contributor, load_level};
use super::digest::{clip, excerpt_picks, parse_raw_numstat, render_row, render_tally, tally, tree_rows, Change};
use super::git::{Git, Said};
use super::hooks::install_micro_commit_git_hooks;
use super::metrics::scan::ScanRunner;
use super::metrics::summary::{build_commit_metrics, format_commit_metrics_lines};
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

const DIGEST_ROWS: usize = 80;
const DIGEST_BYTES: usize = 48_000;
const EXCERPT_PICKS: usize = 24;
const EXCERPT_FLOOR: usize = 1_500;

struct DiffRequest {
    rows: usize,
    bytes: usize,
    patch: bool,
    paths: Vec<String>,
}

fn diff_request(segments: &[String]) -> Option<DiffRequest> {
    let mut request = DiffRequest { rows: DIGEST_ROWS, bytes: DIGEST_BYTES, patch: false, paths: Vec::new() };
    let mut rest = segments.iter().skip(1);
    while let Some(segment) = rest.next() {
        match segment.as_str() {
            "--rows" => request.rows = rest.next()?.parse().ok().filter(|rows| *rows > 0)?,
            "--bytes" => request.bytes = rest.next()?.parse().ok()?,
            "--patch" => request.patch = true,
            "--" => {
                request.paths.extend(rest.by_ref().cloned());
                break;
            }
            _ => return None,
        }
    }
    Some(request)
}

fn with_paths<'a>(mut args: Vec<&'a str>, paths: &'a [String]) -> Vec<&'a str> {
    if !paths.is_empty() {
        args.push("--");
        args.extend(paths.iter().map(String::as_str));
    }
    args
}

fn staged_changes(git: &Git, paths: &[String]) -> Result<Vec<Change>, String> {
    let run = git.raw(&with_paths(vec!["diff", "--cached", "--no-renames", "--no-ext-diff", "--raw", "--numstat", "-z"], paths), None);
    if run.status != 0 { return Err(String::from_utf8_lossy(&run.stderr).trim().to_owned()); }
    Ok(parse_raw_numstat(&run.stdout))
}

fn excerpt(git: &Git, path: &str) -> String {
    let literal = format!(":(literal){path}");
    let run = git.raw(&["diff", "--cached", "--no-renames", "--no-ext-diff", "--no-color", "-U3", "--", &literal], None);
    String::from_utf8_lossy(&run.stdout).into_owned()
}

fn digest_lines(session: &Session<'_>, changes: &[Change], request: &DiffRequest) -> Result<Vec<String>, super::texts::Failure> {
    let git = session.git.clone();
    let language = session.language;
    let say = |key: &str, values: &[(&str, String)]| super::texts::text(key, language, values);
    let mut lines = vec![say("micro.digest-total", &[("tally", render_tally(&tally(changes)))]), say("micro.digest-legend", &[])];
    let paths: Vec<String> = if request.paths.is_empty() { list_cached_paths(&git) } else { changes.iter().map(|change| change.path.clone()).collect() };
    let areas = staged_area_counts(&paths);
    if !areas.is_empty() {
        lines.push(say("micro.digest-areas", &[("areas", areas.iter().map(|(id, count)| format!("{id} \u{D7}{count}")).collect::<Vec<_>>().join(", "))]));
    }
    if request.paths.is_empty() {
        lines.extend(ticket_bullets(&git).iter().map(|bullet| say("micro.digest-ticket", &[("bullet", bullet.clone())])));
    }
    let rows = tree_rows(changes, request.rows);
    lines.push(String::new());
    lines.push(say("micro.digest-tree", &[("rows", rows.len().to_string())]));
    lines.extend(rows.iter().map(render_row));
    let picks = excerpt_picks(changes, EXCERPT_PICKS);
    let share = (request.bytes / picks.len().max(1)).max(EXCERPT_FLOOR);
    let (mut left, mut shown, mut body) = (request.bytes, 0, Vec::new());
    for path in &picks {
        git.check()?;
        if left < EXCERPT_FLOOR.min(request.bytes) || request.bytes == 0 { break; }
        let patch = excerpt(&git, path);
        if patch.is_empty() { continue; }
        let (kept, dropped) = clip(&patch, share.min(left));
        if kept.is_empty() { continue; }
        left -= kept.len();
        shown += 1;
        body.push(kept.trim_end().to_owned());
        if dropped > 0 { body.push(say("micro.digest-clipped", &[("lines", dropped.to_string())])); }
    }
    lines.push(String::new());
    lines.push(say("micro.digest-excerpts", &[("shown", shown.to_string()), ("picked", picks.len().to_string()), ("bytes", request.bytes.to_string())]));
    lines.extend(body);
    lines.push(String::new());
    lines.push(say("micro.digest-drill", &[]));
    Ok(lines)
}

fn diff(session: &mut Session<'_>, segments: &[String]) -> Result<i32, super::texts::Failure> {
    let Some(request) = diff_request(segments) else {
        session.say("micro.usage", &[]);
        return Ok(1);
    };
    let git = session.git.clone();
    if request.patch {
        if request.paths.is_empty() {
            session.say("micro.patch-needs-paths", &[]);
            return Ok(1);
        }
        let run = git.raw(&with_paths(vec!["diff", "--cached", "--no-ext-diff", "--no-color"], &request.paths), None);
        if run.status != 0 { return Ok(session.git_failure(&run, "git diff --cached failed")); }
        let _ = std::io::Write::write_all(session.out, &run.stdout);
        return Ok(0);
    }
    let changes = match staged_changes(&git, &request.paths) {
        Ok(changes) => changes,
        Err(error) => {
            session.say("micro.diff-failed", &[("error", error)]);
            return Ok(1);
        }
    };
    git.check()?;
    if changes.is_empty() { return Ok(0); }
    let lines = digest_lines(session, &changes, &request)?;
    session.emit(&lines.join("\n"));
    Ok(0)
}

fn metrics(session: &mut Session<'_>) -> Result<i32, super::texts::Failure> {
    let runner = ScanRunner { progress: session.progress.clone() };
    let bundle = build_commit_metrics(&session.git, &runner)?;
    session.emit(&format_commit_metrics_lines(&bundle).join("\n"));
    Ok(0)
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
        let changes = staged_changes(&git, &[]).unwrap_or_default();
        let lines = digest_lines(session, &changes, &DiffRequest { rows: DIGEST_ROWS, bytes: DIGEST_BYTES, patch: false, paths: Vec::new() })?;
        session.line(&lines.join("\n"));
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
        "diff" => diff(session, segments),
        "metrics" => metrics(session),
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
