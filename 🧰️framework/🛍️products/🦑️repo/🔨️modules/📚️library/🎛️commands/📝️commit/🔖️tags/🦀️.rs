//! 🔖️ Bundle tag and subject names and the search for the newest bundle commit.

use super::bundle_model::{wip_subject_epoch, FIREWORK, FLAG, MERGE, MOON, SUN};
use super::clock::Moment;
use super::contributor::Contributor;
use super::git::Git;

/// 🔀️ The newest commit whose subject is a bundle marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wip {
    pub sha: String,
    pub subject: String,
}

/// 🔀️ Finds the newest bundle commit within the last 500.
pub fn find_last_bundle_wip_commit(git: &Git) -> Option<Wip> {
    let run = git.raw(&["log", "--format=%H%x00%s%x00", "-n", "500"], None);
    if run.status != 0 { return None; }
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    let parts: Vec<&str> = text.split('\0').filter(|part| !part.is_empty()).collect();
    parts.chunks_exact(2).map(|pair| (pair[0].trim(), pair[1].trim())).find(|(_, subject)| wip_subject_epoch(subject).is_some()).map(|(sha, subject)| Wip { sha: sha.to_owned(), subject: subject.to_owned() })
}

fn day(contributor: &Contributor, now: &Moment) -> String {
    format!("{}{}{FIREWORK}{:02}{MOON}{:02}{SUN}{:02}", contributor.emoji, contributor.alias, now.year % 100, now.month, now.day)
}

/// 🏷️ The signed tag name for the micro-commit tip.
pub fn format_bundle_tag_name(contributor: &Contributor, now: &Moment) -> String {
    format!("{}{FLAG}", day(contributor, now))
}

/// 📦️ The bundle squash commit subject.
pub fn format_bundle_subject(contributor: &Contributor, now: &Moment) -> String {
    format!("{}{MERGE}", day(contributor, now))
}
