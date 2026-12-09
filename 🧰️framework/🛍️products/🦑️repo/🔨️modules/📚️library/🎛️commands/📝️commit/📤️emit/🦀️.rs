//! 📤️ What the commit commands tell the agent: the log, the diff and the copy detection of bullets.

use super::bundle_model::{is_date_section, wip_subject_epoch, Bundle, METRIC};
use super::dates::normalize_date_line;
use super::git::Git;
use super::session::Session;
use super::tags::{find_last_bundle_wip_commit, Wip};
use super::texts::{refuse, Outcome};
use std::collections::BTreeSet;

const COMMIT_DIFF_MAX_BYTES: usize = 1_500_000;

/// 🔀️ Resolves the last bundle commit and its range.
pub fn resolve_commit_bundle_range(git: &Git) -> Option<(Wip, String)> {
    find_last_bundle_wip_commit(git).map(|wip| { let range = format!("{}..HEAD", wip.sha); (wip, range) })
}

fn normalize_compare_line(line: &str) -> String {
    line.trim().split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// 📜️ The comparable lines of the commit bodies in a range.
pub fn commit_history_compare_lines(git: &Git, base: &str, head: &str) -> BTreeSet<String> {
    let run = git.raw(&["log", "--format=%B%x00", &format!("{base}..{head}")], None);
    let mut lines = BTreeSet::new();
    if run.status != 0 { return lines; }
    for body in String::from_utf8_lossy(&run.stdout).split('\0') {
        if body.trim().is_empty() { continue; }
        for raw in body.split('\n') {
            let line = raw.trim();
            if line.encode_utf16().count() < 12 || wip_subject_epoch(line).is_some() || is_date_section(&normalize_date_line(line)) || line.starts_with(METRIC) || line.starts_with("Signed-off-by:") || super::bundle_model::day_len(line).is_some_and(|len| line[len..].starts_with(super::bundle_model::CLOCK)) { continue; }
            lines.insert(normalize_compare_line(line));
        }
    }
    lines
}

/// 🚫️ Whether a bullet repeats a line of a prior commit body.
pub fn bullet_matches_commit_history(bullet: &str, history: &BTreeSet<String>) -> bool {
    history.contains(&normalize_compare_line(bullet))
}

/// 🆕️ Ensures the bullets are newly written from the diff, not pasted from prior commits.
pub fn validate_bundle_bullets_fresh(git: &Git, base: &str, head: &str, bundles: &[Bundle]) -> Outcome<()> {
    let history = commit_history_compare_lines(git, base, head);
    for bullet in bundles.iter().flat_map(|bundle| &bundle.dates).flat_map(|section| &section.bullets) {
        if bullet_matches_commit_history(bullet, &history) { return Err(refuse("failed", "emit.bullet-copies-a-prior-message", &[("bullet", bullet.clone())])); }
    }
    Ok(())
}

fn note(session: &mut Session<'_>) {
    for key in ["emit.bundles-and-file-bundle-mapping", "emit.you-must-read-log-for", "emit.script-only-adds-subject-uloc", "emit.prepare-check-fail-unless-days"] { session.say(key, &[]); }
}

fn header(session: &mut Session<'_>) -> Option<(Wip, String)> {
    let Some((wip, range)) = resolve_commit_bundle_range(&session.git) else {
        session.say("emit.no-prior-bundle-wip-found", &[]);
        return None;
    };
    session.say("emit.last-bundle-wip", &[("subject", wip.subject.clone()), ("sha", wip.sha.chars().take(7).collect())]);
    session.line(&format!("Range: {range}\n"));
    Some((wip, range))
}

/// 🪵️ Prior commit messages since the last bundle, context for the days and never for copying bullets.
pub fn emit_commit_log(session: &mut Session<'_>) -> i32 {
    let Some((_, range)) = header(session) else { return 1 };
    note(session);
    session.say("emit.prior-messages", &[]);
    let log = session.git.git(&["log", "--format=commit %h%n%s%n%b%n---", &range]);
    if log.ok && !log.out.is_empty() { session.line(&log.out); }
    session.say("emit.write-new-bundle-scopes-dates", &[]);
    0
}

/// 📊️ The git diff since the last bundle, the source of the new summaries.
pub fn emit_commit_diff(session: &mut Session<'_>) -> i32 {
    let Some((_, range)) = header(session) else { return 1 };
    let stat = session.git.git(&["diff", "--stat", &range]);
    note(session);
    session.say("emit.git-diff-stat", &[]);
    if stat.ok && !stat.out.is_empty() { session.line(&format!("{}\n", stat.out)); }
    let patch = session.git.git(&["diff", &range]);
    session.say("emit.git-diff", &[]);
    if !patch.ok || patch.out.is_empty() {
        let shown = if patch.out.is_empty() { "(empty diff)\n".to_owned() } else { patch.out };
        session.line(&shown);
        session.say("emit.write-new-bundle-scopes-dates", &[]);
        return 0;
    }
    let bytes = patch.out.len();
    if bytes > COMMIT_DIFF_MAX_BYTES {
        let mut end = COMMIT_DIFF_MAX_BYTES;
        while !patch.out.is_char_boundary(end) { end -= 1; }
        session.line(&patch.out[..end]);
        session.say("emit.diff-truncated-at-maximumbytes-bytes", &[("maximumBytes", COMMIT_DIFF_MAX_BYTES.to_string()), ("bytes", bytes.to_string()), ("range", range)]);
    } else {
        session.line(&format!("{}\n", patch.out));
    }
    session.say("emit.write-new-bundle-scopes-dates", &[]);
    0
}

/// 🔬️ The log, then the diff.
pub fn emit_commit_analysis(session: &mut Session<'_>) -> i32 {
    let code = emit_commit_log(session);
    if code != 0 { return code; }
    session.line("\n");
    emit_commit_diff(session)
}
