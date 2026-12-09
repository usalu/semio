//! 👤️ The contributor of the git user, the allowed branches and the configured micro-commit level.

use super::emoji_presentation::normalize;
use super::git::Git;
use serde_json::Value;
use std::path::{Path, PathBuf};

const SEMIO_ROOT: &str = ".\u{1F9EC}semio";
const REPO_META: &str = "\u{1F991}\u{FE0F}repo";
const DEVS: &str = "\u{1F9D1}\u{FE0F}\u{200D}\u{1F4BB}\u{FE0F}devs";
const CONTRIBUTOR_FILE: &str = "\u{1F9D1}\u{FE0F}\u{200D}\u{1F4BB}\u{FE0F}contributor.json";

/// 👤️ One contributor of the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contributor {
    pub alias: String,
    pub emoji: String,
    pub name: String,
    pub email: String,
    pub emails: Vec<String>,
}

impl Contributor {
    /// 📖️ Reads a contributor from its JSON document.
    pub fn from_json(value: &Value) -> Contributor {
        let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
        Contributor { alias: text("alias"), emoji: text("emoji"), name: text("name"), email: text("email"), emails: value["emails"].as_array().map(|list| list.iter().filter_map(|e| e.as_str().map(str::to_owned)).collect()).unwrap_or_default() }
    }
}

/// 🦑️ The repository metadata directory of a workspace root.
pub fn meta_dir_of(root: &Path) -> PathBuf {
    root.join(SEMIO_ROOT).join(REPO_META)
}

/// 🧑️ The contributor directory below the metadata directory.
pub fn devs_dir_of(meta: &Path) -> PathBuf {
    meta.join(DEVS)
}

/// 📜️ Reads the `level` of a per-contributor file in the alias or the emoji and alias folder.
pub fn read_level_file(meta: &Path, contributor: &Contributor, file: &str) -> Option<String> {
    let devs = devs_dir_of(meta);
    [devs.join(&contributor.alias), devs.join(format!("{}{}", contributor.emoji, contributor.alias))]
        .iter()
        .find_map(|dir| serde_json::from_str::<Value>(&std::fs::read_to_string(dir.join(file)).ok()?).ok())
        .and_then(|value| value["level"].as_str().map(str::to_owned))
}

fn contributors(root: &Path) -> Option<Vec<Contributor>> {
    let devs = devs_dir_of(&meta_dir_of(root));
    let mut entries: Vec<_> = std::fs::read_dir(&devs).ok()?.filter_map(Result::ok).filter(|entry| entry.path().is_dir()).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    Some(entries.iter().filter_map(|entry| serde_json::from_str::<Value>(&std::fs::read_to_string(entry.path().join(CONTRIBUTOR_FILE)).ok()?).ok()).map(|value| Contributor::from_json(&value)).collect())
}

/// 🌿️ The current branch name, or why it cannot be read.
pub fn current_branch(git: &Git) -> Result<String, String> {
    let said = git.git(&["branch", "--show-current"]);
    if said.ok { Ok(said.out) } else { Err(if said.out.is_empty() { "git branch --show-current failed".to_owned() } else { said.out }) }
}

/// 🚫️ The refusal for a branch that is neither a wip nor a dev branch.
pub fn branch_validation_error(command: &str, branch: &Result<String, String>) -> Option<String> {
    match branch {
        Err(error) => Some(format!("{command}: cannot read current branch: {error}")),
        Ok(name) if name.is_empty() => Some(format!("{command}: detached HEAD; switch to a branch containing \u{26F3}\u{FE0F}wip or \u{1F3D7}\u{FE0F}dev")),
        Ok(name) => {
            let normalized = normalize(name);
            let allowed = [normalize("\u{26F3}\u{FE0F}wip"), normalize("\u{1F3D7}\u{FE0F}dev")].iter().any(|marker| normalized.contains(marker.as_str()));
            (!allowed).then(|| format!("{command}: current branch \"{name}\" must contain \u{26F3}\u{FE0F}wip or \u{1F3D7}\u{FE0F}dev"))
        }
    }
}

/// ✅️ Whether micro-commits are allowed on the current branch.
pub fn branch_allowed(git: &Git) -> bool {
    branch_validation_error("micro-commit", &current_branch(git)).is_none()
}

/// 🔎️ Finds the contributor of the git user email, else of the branch name.
pub fn find_contributor(git: &Git) -> Option<Contributor> {
    let email = git.email().to_lowercase();
    let all = contributors(&git.root)?;
    if !email.is_empty() {
        if let Some(found) = all.iter().find(|c| std::iter::once(&c.email).chain(&c.emails).filter(|e| !e.is_empty()).any(|e| e.to_lowercase() == email)) { return Some(found.clone()); }
    }
    let branch = git.git(&["branch", "--show-current"]).out;
    if branch.is_empty() { return None; }
    let found = all.iter().find(|c| branch.contains(&c.alias) || (!c.emoji.is_empty() && branch.contains(&c.emoji)))?;
    if email.is_empty() && !found.email.is_empty() {
        git.git(&["config", "--local", "user.email", &found.email]);
        if !found.name.is_empty() { git.git(&["config", "--local", "user.name", &found.name]); }
    }
    Some(found.clone())
}

/// 🪜️ The micro-commit level: an explicit word, else the configured level, else prepare-only.
pub fn load_level(root: &Path, contributor: &Contributor, segments: &[String]) -> &'static str {
    let token = segments.join(" ").to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| super::steps::has_word(&token, word));
    if has(&["gp", "gpush", "push!", "+push"]) { return "prepare-and-commit-and-push"; }
    if has(&["gc", "commit!", "+commit"]) { return "prepare-and-commit"; }
    if has(&["g.", "gprepare", "prepare!", "+prepare"]) { return "prepare-only"; }
    match read_level_file(&meta_dir_of(root), contributor, "micro-commit.json").as_deref() {
        Some("prepare-and-commit") => "prepare-and-commit",
        Some("prepare-and-commit-and-push") => "prepare-and-commit-and-push",
        _ => "prepare-only",
    }
}
