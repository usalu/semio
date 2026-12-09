//! 📄️ The prepared micro-commit message: build, template files, digest and the prepare-commit-msg hook logic.

use super::bullets::{list_added_ticket_paths, normalize_bullet_lines, read_prepared_bullets, ticket_bullets};
use super::clock::Moment;
use super::contributor::{branch_allowed, find_contributor, Contributor};
use super::counter::{format_second, next_counter};
use super::git::Git;
use super::metrics::scan::MetricsRunner;
use super::metrics::summary::{build_commit_metrics, format_commit_metrics_lines, validate_commit_metrics_delta_sum};
use super::texts::{refuse, Outcome};
use std::path::PathBuf;

pub const GK_COMMIT_TEMPLATE_FILE: &str = "gkcommittemplate.txt";
const GK_TEMPLATE_BASENAME: &str = "gkcommittemplate";
const DRAFT_FILES: [&str; 3] = ["COMMIT_EDITMSG", "MERGE_MSG", "SQUASH_MSG"];

/// 🔏️ The SHA-256 of a message with normalized line ends and no trailing space.
pub fn digest_micro_commit_message(message: &str) -> String {
    semio_framework_hash::sha256_hex(message.replace("\r\n", "\n").trim_end().as_bytes())
}

fn digest_path(git: &Git) -> PathBuf {
    git.git_dir().join("compose-micro-commit-digest")
}

fn active_path(git: &Git) -> PathBuf {
    git.git_dir().join("compose-micro-commit-active")
}

/// 🟢️ Whether a prepare is pending.
pub fn is_prepare_active(git: &Git) -> bool {
    active_path(git).exists()
}

/// 🧱️ Builds the micro-commit message of the staged changes.
pub fn build_micro_commit_message(git: &Git, contributor: &Contributor, diff_bullets: &[String], runner: &dyn MetricsRunner, now: &Moment) -> Outcome<String> {
    let (line1_base, nnn) = next_counter(git, contributor, now)?;
    let authored = if diff_bullets.is_empty() { read_prepared_bullets(git) } else { normalize_bullet_lines(&diff_bullets.join("\n")) };
    let seen: Vec<String> = authored.iter().map(|bullet| bullet.to_lowercase()).collect();
    let mut bullets = authored;
    bullets.extend(ticket_bullets(git).into_iter().filter(|ticket| !seen.contains(&ticket.to_lowercase())));
    bullets.truncate(8);
    if bullets.is_empty() {
        return Err(refuse("missing", "message.at-least-one-description-bullet", &[]));
    }
    let bundle = build_commit_metrics(git, runner)?;
    if bundle.uloc.is_empty() && bundle.size.is_empty() {
        return Err(refuse("missing", "message.required-metric-footer-could-not", &[]));
    }
    validate_commit_metrics_delta_sum(&bundle)?;
    let mut lines = vec![format!("{line1_base}{}{nnn}", super::bundle_model::FLAG), format_second(now)];
    lines.extend(bullets);
    lines.push(String::new());
    lines.extend(format_commit_metrics_lines(&bundle));
    lines.push(String::new());
    lines.push(format!("Signed-off-by: {} <{}>", contributor.name, contributor.email));
    Ok(format!("{}\n", lines.join("\n")))
}

fn remove_prefixed(dir: &std::path::Path, prefix: &str) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(prefix) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// 🧾️ Writes the GitKraken template, the draft files and the digest, and marks the prepare active.
pub fn write_micro_commit_templates(git: &Git, message: &str) {
    let dir = git.git_dir();
    let template = dir.join(GK_COMMIT_TEMPLATE_FILE);
    remove_prefixed(&dir, GK_TEMPLATE_BASENAME);
    let _ = std::fs::write(&template, message);
    for name in DRAFT_FILES {
        let _ = std::fs::write(dir.join(name), message);
    }
    git.git(&["config", "--local", "commit.template", &template.to_string_lossy()]);
    let _ = std::fs::write(digest_path(git), format!("{}\n", digest_micro_commit_message(message)));
    let _ = std::fs::write(active_path(git), "1\n");
}

/// 🔄️ Whether the draft is empty or still the prepared message.
pub fn should_refresh_prepared_commit_message(current: &str, prepared_digest: Option<&str>) -> bool {
    if current.trim().is_empty() { return true; }
    prepared_digest.is_some_and(|digest| digest_micro_commit_message(current) == digest.trim())
}

fn reset_template_state(git: &Git) {
    let dir = git.git_dir();
    remove_prefixed(&dir, GK_TEMPLATE_BASENAME);
    let template = dir.join(GK_COMMIT_TEMPLATE_FILE);
    let _ = std::fs::write(&template, "");
    git.git(&["config", "--local", "commit.template", &template.to_string_lossy()]);
}

/// 🧹️ Clears GitKraken templates, git draft messages and the prepare state.
pub fn clear_git_commit_draft_state(git: &Git) {
    let dir = git.git_dir();
    reset_template_state(git);
    for name in DRAFT_FILES {
        let _ = std::fs::write(dir.join(name), "");
    }
    remove_prefixed(&dir, "compose-micro-commit");
}

/// 🐙️ Resets the templates without wiping the draft message files.
pub fn clear_micro_commit_templates_only(git: &Git) {
    reset_template_state(git);
    remove_prefixed(&git.git_dir(), "compose-micro-commit");
}

/// 🧼️ Clears stale draft state unless a prepare is pending.
pub fn clear_stale_templates_before_prepare(git: &Git) {
    if !is_prepare_active(git) { clear_git_commit_draft_state(git); }
}

/// 🪦️ Clears everything after a commit.
pub fn wipe_after_commit(git: &Git) {
    clear_git_commit_draft_state(git);
}

/// 🪝️ The prepare-commit-msg hook: refreshes the draft while a prepare is pending.
pub fn handle_prepare_commit_msg(git: &Git, msg_file: &str, source: &str, runner: &dyn MetricsRunner, now: &Moment) -> Outcome<()> {
    if !is_prepare_active(git) {
        clear_micro_commit_templates_only(git);
        return Ok(());
    }
    if !branch_allowed(git) || matches!(source, "merge" | "squash") { return Ok(()); }
    let Some(contributor) = find_contributor(git) else { return Ok(()) };
    let prepared = read_prepared_bullets(git);
    if prepared.is_empty() && list_added_ticket_paths(git).is_empty() { return Ok(()); }
    let digest = std::fs::read_to_string(digest_path(git)).ok();
    let current = std::fs::read_to_string(msg_file).unwrap_or_default();
    if !should_refresh_prepared_commit_message(&current, digest.as_deref()) { return Ok(()); }
    let message = build_micro_commit_message(git, &contributor, &prepared, runner, now)?;
    let _ = std::fs::write(msg_file, &message);
    write_micro_commit_templates(git, &message);
    Ok(())
}
