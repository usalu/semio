//! 🪜️ Which commit steps run: explicit `ct`, `cs`, `cp` words or the contributor's configured level.

use super::contributor::{meta_dir_of, Contributor};
use std::path::Path;

/// 🪜️ The steps one commit run performs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Steps {
    pub tag: bool,
    pub squash: bool,
    pub push: bool,
}

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(crate) fn has_word(token: &str, word: &str) -> bool {
    token.match_indices(word).any(|(index, _)| is_word(token[..index].chars().next_back()) != is_word(word.chars().next()) && is_word(word.chars().next_back()) != is_word(token[index + word.len()..].chars().next()))
}

fn any_word(token: &str, words: &[&str]) -> bool {
    words.iter().any(|word| has_word(token, word))
}

/// 🧭️ Parses explicit step words from argv segments.
pub fn parse_commit_steps(segments: &[String]) -> Steps {
    let token = segments.join(" ").to_lowercase();
    Steps { tag: any_word(&token, &["ct", "ctag", "tag!", "+tag"]), squash: any_word(&token, &["cs", "csquash", "squash!", "+squash"]), push: any_word(&token, &["cp", "cpush", "push!", "+push"]) }
}

fn steps_of_level(level: &str) -> Option<Steps> {
    match level {
        "prepare-only" => Some(Steps::default()),
        "prepare-and-tag" => Some(Steps { tag: true, squash: false, push: false }),
        "prepare-and-tag-and-squash" => Some(Steps { tag: true, squash: true, push: false }),
        "prepare-and-tag-and-squash-and-push" => Some(Steps { tag: true, squash: true, push: true }),
        _ => None,
    }
}

/// 🪜️ Explicit steps, else the configured level, else none.
pub fn load_commit_steps(root: &Path, contributor: &Contributor, segments: &[String]) -> Steps {
    let explicit = parse_commit_steps(segments);
    if explicit.tag || explicit.squash || explicit.push { return explicit; }
    super::contributor::read_level_file(&meta_dir_of(root), contributor, "commit.json").and_then(|level| steps_of_level(&level)).unwrap_or_default()
}

/// 📋️ Whether the run only prepares: an explicit prepare word or no step at all.
pub fn is_commit_prepare_only(segments: &[String]) -> bool {
    let token = segments.join(" ").to_lowercase();
    if any_word(&token, &["c.", "cprepare", "prepare!", "+prepare"]) { return true; }
    let steps = parse_commit_steps(segments);
    !steps.tag && !steps.squash && !steps.push
}
