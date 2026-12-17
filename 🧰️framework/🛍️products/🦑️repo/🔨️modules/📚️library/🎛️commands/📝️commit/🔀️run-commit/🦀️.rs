//! 🔀️ The bundle commit workflow: log, diff, analyze, check and prepare with tag, squash and push.

use super::attribution::{attribute, format_git_delta_sum_brief, format_bundle_header_line, range_git_delta_total, sort_commit_bundles_by_edit_total, validate_bundle_commit_attribution};
use super::body::{commit_bundle_body_error, parse_commit_bundle_body};
use super::bundle_model::{Bundle, Delta};
use super::clock::Moment;
use super::contributor::{branch_validation_error, current_branch, find_contributor, Contributor};
use super::dates::format_bundle_date_line;
use super::emit::{emit_commit_analysis, emit_commit_diff, emit_commit_log, validate_bundle_bullets_fresh};
use super::git::Git;
use super::metrics::scan::{fold, scan_files, MetricsRunner, Progress, ScanRunner, Tree};
use super::metrics::summary::format_commit_metrics_lines;
use super::prepare_commands::format_commit_prepare_agent_reply;
use super::session::Session;
use super::steps::{is_commit_prepare_only, load_commit_steps};
use super::tags::{find_last_bundle_wip_commit, format_bundle_subject, format_bundle_tag_name};
use super::texts::Outcome;

/// 🧱️ Builds the final bundle commit message of a range.
pub fn build_commit_message(git: &Git, contributor: &Contributor, bundles: &[Bundle], wip_sha: &str, head: &str, runner: &dyn MetricsRunner, progress: Option<&Progress>, now: &Moment) -> Outcome<String> {
    let bundles = sort_commit_bundles_by_edit_total(git, wip_sha, head, bundles)?;
    let derived = attribute(git, wip_sha, head, &bundles, progress)?;
    let metrics = validate_bundle_commit_attribution(git, wip_sha, head, &bundles, &derived, runner)?;
    let files = scan_files(git, &Tree::Revision(head.to_owned()), progress)?;
    let mut lines = vec![format_bundle_subject(contributor, now), String::new()];
    for (index, bundle) in bundles.iter().enumerate() {
        let scan = fold(&files, &derived.prefix_sets[index]);
        let (uloc_bloc, size_bloc) = (scan.uloc_total(), scan.size_total());
        let total = |part: &super::attribution::Partition| part.bundle_totals.get(index).copied().unwrap_or_default();
        lines.push(format_bundle_header_line(&bundle.label, &total(&derived.uloc), &total(&derived.size), uloc_bloc, size_bloc));
        for section in &bundle.dates {
            let day = |days: &super::attribution::DayDeltas| days.get(index).and_then(|map| map.get(&section.date_line)).copied().unwrap_or_default();
            lines.push(format_bundle_date_line(&section.date_line, &day(&derived.uloc_days), &day(&derived.size_days), uloc_bloc, size_bloc));
            lines.extend(section.bullets.iter().cloned());
        }
        if index + 1 < bundles.len() { lines.push(String::new()); }
    }
    let footer = format_commit_metrics_lines(&metrics);
    if !footer.is_empty() {
        lines.extend(footer);
        lines.push(String::new());
    }
    lines.push(format!("Signed-off-by: {} <{}>", contributor.name, contributor.email));
    Ok(format!("{}\n", lines.join("\n")))
}

fn ahead_of(git: &Git, wip: &str) -> bool {
    let ahead = git.git(&["rev-list", "--count", &format!("{wip}..HEAD")]);
    ahead.ok && ahead.out.parse::<u64>().is_ok_and(|count| count > 0)
}

fn split_dash(segments: &[String]) -> (&[String], Option<&str>) {
    match segments.iter().position(|segment| segment == "--") {
        Some(at) => (&segments[1.min(at)..at], segments.get(at + 1).map(String::as_str)),
        None => (segments.get(1..).unwrap_or_default(), None),
    }
}

fn check(session: &mut Session<'_>, segments: &[String]) -> Result<i32, super::texts::Failure> {
    let (_, file) = split_dash(segments);
    let body = match session.read_body(file) {
        Ok(body) => body,
        Err(error) => {
            session.line(&error);
            return Ok(1);
        }
    };
    if body.trim().is_empty() {
        session.say("run.check-pass-bundle-body-on", &[]);
        return Ok(1);
    }
    if let Some(error) = commit_bundle_body_error(&body) {
        session.line(&error);
        return Ok(1);
    }
    let Some(wip) = find_last_bundle_wip_commit(&session.git) else {
        session.say("run.no-prior-bundle-wip-found", &[]);
        return Ok(1);
    };
    if !ahead_of(&session.git, &wip.sha) {
        session.say("run.no-commits-after-last-bundle", &[]);
        return Ok(1);
    }
    let runner = ScanRunner { progress: session.progress.clone() };
    let bundles = parse_commit_bundle_body(&body)?;
    validate_bundle_bullets_fresh(&session.git, &wip.sha, "HEAD", &bundles)?;
    let derived = attribute(&session.git, &wip.sha, "HEAD", &bundles, session.progress.as_ref())?;
    validate_bundle_commit_attribution(&session.git, &wip.sha, "HEAD", &bundles, &derived, &runner)?;
    let range: Delta = range_git_delta_total(&session.git, &wip.sha, "HEAD")?;
    session.say("run.check-ok", &[("range", format_git_delta_sum_brief(&range))]);
    session.say("run.check-per-bundle-days-bundle", &[]);
    Ok(0)
}

fn prepare(session: &mut Session<'_>, contributor: &Contributor, segments: &[String]) -> Result<i32, super::texts::Failure> {
    let (levels, file) = split_dash(segments);
    let git = session.git.clone();
    let steps = load_commit_steps(&git.root, contributor, levels);
    let prepare_only = is_commit_prepare_only(levels);
    let message_path = git.git_dir().join("compose-commit-message");
    let Some(wip) = find_last_bundle_wip_commit(&git) else {
        session.say("run.no-prior-bundle-wip-found", &[]);
        return Ok(1);
    };
    if !ahead_of(&git, &wip.sha) {
        session.say("run.no-commits-after-last-bundle-2", &[]);
        return Ok(1);
    }
    let body = match session.read_body(file) {
        Ok(body) => body,
        Err(error) => {
            session.line(&error);
            return Ok(1);
        }
    };
    let message = if !body.trim().is_empty() {
        if let Some(error) = commit_bundle_body_error(&body) {
            session.line(&error);
            return Ok(1);
        }
        let bundles = parse_commit_bundle_body(&body)?;
        validate_bundle_bullets_fresh(&git, &wip.sha, "HEAD", &bundles)?;
        let runner = ScanRunner { progress: session.progress.clone() };
        let message = build_commit_message(&git, contributor, &bundles, &wip.sha, "HEAD", &runner, session.progress.as_ref(), &session.now)?;
        let _ = std::fs::write(&message_path, &message);
        message
    } else if message_path.exists() {
        let message = std::fs::read_to_string(&message_path).unwrap_or_default();
        if message.trim().is_empty() {
            session.say("run.compose-message-is-empty-prepare", &[]);
            return Ok(1);
        }
        message
    } else {
        emit_commit_analysis(session);
        return Ok(1);
    };
    if prepare_only {
        if body.trim().is_empty() {
            emit_commit_analysis(session);
            return Ok(1);
        }
        let tag_name = format_bundle_tag_name(contributor, &session.now);
        let reply = format_commit_prepare_agent_reply(&tag_name, &wip.sha, Some(".git/compose-commit-message"), &message);
        session.emit(&reply);
        return Ok(0);
    }
    if steps.tag || steps.squash || steps.push {
        let status = git.git(&["status", "--porcelain"]);
        if status.ok && !status.out.trim().is_empty() {
            session.say("run.working-tree-must-be-clean", &[]);
            return Ok(1);
        }
    }
    if steps.tag {
        git.check()?;
        let tag_name = format_bundle_tag_name(contributor, &session.now);
        let run = git.raw(&["tag", "-s", "-m", &tag_name, &tag_name, "HEAD"], None);
        if run.status != 0 { return Ok(session.git_failure(&run, "git tag failed")); }
    }
    if steps.squash {
        git.check()?;
        let run = git.raw(&["reset", "--soft", &wip.sha], None);
        if run.status != 0 { return Ok(session.git_failure(&run, "git reset --soft failed")); }
        let draft = git.git_dir().join("COMMIT_EDITMSG");
        let _ = std::fs::write(&draft, &message);
        let run = git.raw(&["commit", "-S", "-F", &draft.to_string_lossy()], None);
        if run.status != 0 { return Ok(session.git_failure(&run, "git commit failed")); }
    }
    if steps.push {
        git.check()?;
        let run = git.raw(&["push", "--follow-tags"], None);
        if run.status != 0 { return Ok(session.git_failure(&run, "git push failed")); }
    }
    session.emit(&message);
    Ok(0)
}

/// 🔀️ Runs one `commit` command and answers its exit code.
pub fn run_commit(session: &mut Session<'_>, segments: &[String]) -> i32 {
    let command = segments.first().map_or("prepare", String::as_str).to_owned();
    if let Some(error) = branch_validation_error("commit", &current_branch(&session.git)) {
        session.line(&error);
        return 1;
    }
    if session.git.shallow() {
        session.say("run.history-is-shallow", &[]);
        return 1;
    }
    let Some(contributor) = find_contributor(&session.git) else {
        let email = session.git.email();
        session.say("run.no-contributor-for-git-user", &[("email", if email.is_empty() { "(unset)".to_owned() } else { email })]);
        return 1;
    };
    let outcome = match command.as_str() {
        "log" => Ok(emit_commit_log(session)),
        "diff" => Ok(emit_commit_diff(session)),
        "analyze" => Ok(emit_commit_analysis(session)),
        "check" => check(session, segments),
        "prepare" => prepare(session, &contributor, segments),
        _ => {
            session.say("run.usage", &[]);
            return 1;
        }
    };
    match outcome {
        Ok(code) => code,
        Err(failure) => session.fail(&failure),
    }
}
