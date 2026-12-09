//! 🌳️ The watch roots of a consumer in Rust: which top-level trees are watched at all, which only partially, and which paths an operating system watcher must pass on, twin of `./🟦️.ts` over the same plan vectors.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json
//! @see https://developer.apple.com/documentation/coreservices/1443980-fseventstreamsetexclusionpaths

use super::{consumer_list, nested_names};
use semio_framework_replica_boundary::normalize::nfc;
use std::collections::BTreeMap;

/// 🗺️ One top-level entry of the watched root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry { pub name: String, pub directory: bool }

/// 🌳️ The top-level names a consumer never watches, the directories it watches only partially (`directory: children watched recursively`) and the names it drops below any folder (`nested`: a recursive stream cannot exclude them, so their events are dropped at delivery).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout { pub excluded: Vec<String>, pub expanded: BTreeMap<String, Vec<String>>, pub nested: Vec<String> }

/// 🗺️ The roots that carry no generated tree: shallow ones list their direct children, recursive ones everything below.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan { pub shallow: Vec<String>, pub recursive: Vec<String> }

/// 🌳️ The layout of one consumer: the policy names it never watches (single-component rooted paths included) except the expanded directories.
pub fn layout(consumer: &str, expanded: BTreeMap<String, Vec<String>>) -> Layout {
    let (names, roots) = consumer_list(consumer);
    let excluded = names.into_iter().chain(roots.into_iter().filter(|root| !root.contains('/'))).filter(|name| !expanded.contains_key(name)).collect();
    Layout { excluded, expanded, nested: nested_names(consumer) }
}

/// 🗺️ Splits a recursive watch of the root into the roots that carry no generated tree.
pub fn plan_roots(entries: &[Entry], layout: &Layout) -> Plan {
    let excluded: Vec<String> = layout.excluded.iter().map(|name| nfc(name)).collect();
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by(|left, right| left.name.cmp(&right.name));
    let (mut shallow, mut recursive) = (vec![String::new()], Vec::new());
    for entry in sorted {
        if !entry.directory || excluded.contains(&nfc(&entry.name)) { continue; }
        match layout.expanded.get(&entry.name) {
            None => recursive.push(entry.name.clone()),
            Some(children) => { shallow.push(entry.name.clone()); recursive.extend(children.iter().map(|child| format!("{}/{child}", entry.name))); }
        }
    }
    Plan { shallow, recursive }
}

fn plain(name: &str) -> String { nfc(name).replace('\u{FE0F}', "") }

impl Layout {
    /// ✅️ Whether a path (worktree-relative, POSIX) belongs to a watched tree: every entry of the root itself, nothing below an excluded name, an expanded directory only for its direct children and the listed subtrees, nothing that has a nested name as any component, everything below any other top-level directory.
    pub fn accepts(&self, path: &str) -> bool {
        let path = nfc(path);
        let (top, rest) = path.split_once('/').map_or((path.as_str(), None), |(top, rest)| (top, Some(rest)));
        let Some(rest) = rest else { return true };
        if self.excluded.iter().any(|name| nfc(name) == top) { return false; }
        if self.nested.iter().any(|name| path.split('/').any(|part| plain(part) == plain(name))) { return false; }
        match self.expanded.get(top) {
            None => true,
            Some(children) => !rest.contains('/') || children.iter().any(|child| rest == child || rest.starts_with(&format!("{child}/"))),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
