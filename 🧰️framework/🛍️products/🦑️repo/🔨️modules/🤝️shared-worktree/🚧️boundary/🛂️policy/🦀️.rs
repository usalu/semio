//! 🛂️ The path policy of the shared worktree: why a path is never shared, the allow-list of the root `.git`, local-only paths and the path budget; twins of `refusePathV1`, `linkRefusalV1`, `gitSharedV1`, `localOnlyPathV1` and `sharedV1`.
//! @see ../🧬️schema/🔣️.json

use crate::{ignore::IgnoreRules, normalize::{is_nfc, nfc}};
use serde_json::Value;
use std::sync::LazyLock;

/// 🚫️ The longest worktree-relative path the fleet shares, in UTF-16 code units.
pub const PATH_LIMIT_UNITS: usize = 256;

/// 🚫️ Why a path is never shared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal { NotNfc, TooLong, ComponentTooLong, IllegalCharacter, TrailingDotOrSpace, ReservedName, CaseCollision, UnsafeLink }

impl Refusal {
    /// 🏷️ The name of the closed schema enum `Refusal`.
    pub fn name(self) -> &'static str {
        match self {
            Refusal::NotNfc => "not-nfc", Refusal::TooLong => "too-long", Refusal::ComponentTooLong => "component-too-long", Refusal::IllegalCharacter => "illegal-character",
            Refusal::TrailingDotOrSpace => "trailing-dot-or-space", Refusal::ReservedName => "reserved-name", Refusal::CaseCollision => "case-collision", Refusal::UnsafeLink => "unsafe-link",
        }
    }
}

fn units(text: &str) -> usize { text.encode_utf16().count() }

fn illegal(character: char) -> bool { matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\\' | '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}') }

fn reserved_name(name: &str) -> bool {
    if !name.chars().next().is_some_and(|first| matches!(first.to_ascii_lowercase(), 'c' | 'p' | 'a' | 'n' | 'l')) { return false; }
    let stem = name.split('.').next().unwrap_or("").trim_end_matches(' ').to_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$") { return true; }
    let mut characters = stem.chars();
    let prefix: String = characters.by_ref().take(3).collect();
    matches!(prefix.as_str(), "COM" | "LPT") && matches!(characters.next(), Some('1'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}')) && characters.next().is_none()
}

/// 🛂️ Names why a worktree-relative path is never shared; `None` means the path is acceptable. Case collisions are decided by the scanner.
pub fn refuse_path(path: &str) -> Option<Refusal> {
    if !is_nfc(path) { return Some(Refusal::NotNfc); }
    if units(path) > PATH_LIMIT_UNITS { return Some(Refusal::TooLong); }
    if path.split('/').any(|part| units(part) > 85 && part.len() > 255) { return Some(Refusal::ComponentTooLong); }
    if path.chars().any(illegal) { return Some(Refusal::IllegalCharacter); }
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if parts.iter().any(|part| part.ends_with(['.', ' '])) { return Some(Refusal::TrailingDotOrSpace); }
    parts.iter().any(|part| reserved_name(part)).then_some(Refusal::ReservedName)
}

pub(crate) fn refuse_leaf(path: &str, name: &str) -> Option<Refusal> {
    if !is_nfc(name) { Some(Refusal::NotNfc) }
    else if units(path) > PATH_LIMIT_UNITS { Some(Refusal::TooLong) }
    else if name.len() > 255 { Some(Refusal::ComponentTooLong) }
    else if name.chars().any(illegal) { Some(Refusal::IllegalCharacter) }
    else if name.ends_with(['.', ' ']) { Some(Refusal::TrailingDotOrSpace) }
    else if reserved_name(name) { Some(Refusal::ReservedName) }
    else { None }
}

/// 🔗️ Refuses a symbolic link whose target is absolute, drive-qualified, empty or climbs out of the worktree; backslashes count as separators.
pub fn link_refusal(path: &str, target: &str) -> Option<Refusal> {
    let normal = target.replace('\\', "/");
    let bytes = normal.as_bytes();
    if normal.is_empty() || normal.contains('\0') || normal.starts_with('/') || bytes.len() > 1 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' { return Some(Refusal::UnsafeLink); }
    let mut depth = path.split('/').count() as i64 - 1;
    for part in normal.split('/') {
        match part {
            "" | "." => {}
            ".." => { depth -= 1; if depth < 0 { return Some(Refusal::UnsafeLink); } }
            _ => depth += 1,
        }
    }
    None
}

static GIT: LazyLock<Vec<String>> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🧬️schema/🔣️.json")).expect("boundary schema")["definitions"]["GitPolicy"]["const"]["privateRefs"].as_array().expect("private refs").iter().filter_map(|value| value.as_str()).map(str::to_owned).collect());

/// 🌿 Tells whether a path inside the root `.git` is shared: `HEAD`, `packed-refs`, everything below `refs` except the checkpoint refs of the schema `GitPolicy.privateRefs` and below `objects` except `tmp_` objects, `objects/info/alternates` and every name ending `.lock`.
pub fn git_shared(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    if parts[0] != ".git" { return false; }
    let rest = &parts[1..];
    let Some(name) = rest.last() else { return true; };
    if name.ends_with(".lock") { return false; }
    if rest.len() == 1 && matches!(*name, "HEAD" | "packed-refs") { return true; }
    match rest[0] {
        "objects" => !name.starts_with("tmp_") && rest.join("/") != "objects/info/alternates",
        "refs" => { let rel = rest.join("/"); !GIT.iter().any(|root| rel == *root || rel.strip_prefix(root.as_str()).is_some_and(|tail| tail.starts_with('/'))) }
        _ => false,
    }
}

/// 🔒 A path inside the root `.git` that stays on this machine.
pub fn git_private(path: &str) -> bool { (path == ".git" || path.starts_with(".git/")) && !git_shared(path) }

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🧬️schema/🔣️.json")).expect("boundary schema")["definitions"]["LocalOnlyPolicy"]["const"].clone());

fn plain_name(name: &str) -> std::borrow::Cow<'_, str> { if is_nfc(name) && !name.contains('\u{fe0f}') { std::borrow::Cow::Borrowed(name) } else { std::borrow::Cow::Owned(nfc(name).replace('\u{fe0f}', "")) } }

static LOCAL: LazyLock<(Vec<String>, Vec<String>)> = LazyLock::new(|| {
    let strings = |key: &str| POLICY[key].as_array().expect("policy list").iter().filter_map(|value| value.as_str()).map(str::to_owned).collect::<Vec<_>>();
    (strings("rooted"), strings("names").iter().map(|name| plain_name(name).into_owned()).collect())
});

/// 🏠️ Tells whether a worktree-relative path is local-only: a component equals a local-only name after NFC and without emoji variation selectors, or the path is or lies below a rooted local path.
pub fn local_only_path(path: &str) -> bool {
    let (rooted, names) = &*LOCAL;
    rooted.iter().any(|root| path == root || path.strip_prefix(root.as_str()).is_some_and(|rest| rest.starts_with('/'))) || path.split('/').any(|part| { let plain = plain_name(part); names.iter().any(|name| name.as_str() == plain) })
}

static LITTER: LazyLock<(Vec<String>, Vec<String>)> = LazyLock::new(|| {
    let policy = serde_json::from_str::<Value>(include_str!("../🧬️schema/🔣️.json")).expect("boundary schema")["definitions"]["LitterPolicy"]["const"].clone();
    let strings = |key: &str| policy[key].as_array().expect("litter list").iter().filter_map(|value| value.as_str()).map(str::to_owned).collect::<Vec<_>>();
    (strings("names"), strings("prefixes"))
});

/// 🧹️ Tells whether a worktree-relative path is operating-system litter (schema `LitterPolicy`): a component equals a litter name or starts with a litter prefix; twin of `litterPathV1`.
pub fn litter_path(path: &str) -> bool {
    let (names, prefixes) = &*LITTER;
    path.split('/').any(|part| names.iter().any(|name| name == part) || prefixes.iter().any(|prefix| part.starts_with(prefix.as_str())))
}

/// 🗣️ A language of the refusal line; no language is assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { En, De, Both }

/// 🚫️ The refusal line for a deletion of a local-only path by a component that is not the owner.
pub fn local_only_refusal(actor: &str, path: &str, language: Language) -> String {
    let owner = POLICY["owner"].as_str().expect("owner");
    let fill = |tongue: &str| POLICY["texts"]["refused"][tongue].as_str().expect("text").replace("{actor}", actor).replace("{path}", path).replace("{owner}", owner);
    match language { Language::Both => format!("{} / {}", fill("en"), fill("de")), Language::En => fill("en"), Language::De => fill("de") }
}

/// 🤝️ Tells whether a worktree-relative path is shared: the root `.git` only by its allow-list, a nested `.git`, an ignored path, a local-only path and a refused path stay local.
pub fn shared(path: &str, directory: bool, ignore: &dyn IgnoreRules) -> bool {
    if local_only_path(path) || litter_path(path) { return false; }
    if path == ".git" || path.starts_with(".git/") { return git_shared(path) && refuse_path(path).is_none() && !ignore.local(path); }
    !path.split('/').any(|part| part == ".git") && !ignore.ignores(path, directory) && refuse_path(path).is_none()
}

/// 📏️ The unit and the limit of an absolute path on one operating system: `win32` counts UTF-16 units against 259 (32766 with long paths), `darwin` counts UTF-8 bytes against 1023, every other platform against 4095.
pub fn path_budget(platform: &str, long_paths: bool) -> (bool, usize, char) {
    match platform { "win32" => (true, if long_paths { 32766 } else { 259 }, '\\'), "darwin" => (false, 1023, '/'), _ => (false, 4095, '/') }
}

/// 📏️ Measures `worktree` + separator + `path` in the unit of the budget (`true` is UTF-16).
pub fn absolute_units(budget: (bool, usize, char), worktree: &str, path: &str) -> usize {
    let separator = budget.2;
    let absolute = format!("{}{}{}", worktree.trim_end_matches(['/', '\\']), separator, if separator == '/' { path.to_owned() } else { path.replace('/', "\\") });
    if budget.0 { units(&absolute) } else { absolute.len() }
}
