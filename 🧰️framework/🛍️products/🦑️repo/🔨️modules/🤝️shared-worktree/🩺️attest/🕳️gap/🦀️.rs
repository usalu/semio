//! 🕳️ The cuts of the journals a checkpoint stands on and the events that lie between two of them: which buckets of the manifest and whether the git state they touch. Twin of `gapBetweenV1`, `oldestUnseenV1`, `cutOfV1` and `sameCutV1` of `../🟦️.ts`.
//! @see ../🟦️.ts

use semio_framework_replica_book::terms::bucket_of;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// 📍️ A position in the journal of one origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Cursor { pub segment: u64, pub bytes: u64 }

impl Cursor {
    /// 📖️ Reads a position of a record.
    pub fn from_value(value: &Value) -> Self { Self { segment: value["segment"].as_u64().unwrap_or(0), bytes: value["bytes"].as_u64().unwrap_or(0) } }
    /// 🧾️ The position as a record holds it.
    pub fn to_value(self) -> Value { serde_json::json!({"segment": self.segment, "bytes": self.bytes}) }
    /// ⏪️ Whether this position lies before `other`.
    pub fn behind(self, other: Cursor) -> bool { (self.segment, self.bytes) < (other.segment, other.bytes) }
}

/// 📍️ A position per origin.
pub type Cut = BTreeMap<String, Cursor>;

/// 📖️ Reads a cut of a record.
pub fn cut_from_value(value: &Value) -> Cut { value.as_object().map(|map| map.iter().map(|(origin, cursor)| (origin.clone(), Cursor::from_value(cursor))).collect()).unwrap_or_default() }

/// 🧾️ A cut as a record holds it, in the order of the origin ids.
pub fn cut_to_value(cut: &Cut) -> Value { Value::Object(cut.iter().map(|(origin, cursor)| (origin.clone(), cursor.to_value())).collect()) }

/// 🟰️ Whether two cuts name the same position for every origin.
pub fn same_cut(left: &Cut, right: &Cut) -> bool { left.keys().chain(right.keys()).all(|origin| left.get(origin).copied().unwrap_or_default() == right.get(origin).copied().unwrap_or_default()) }

/// 🧾️ One event of a journal as far as the comparison needs it.
#[derive(Clone, Debug)]
pub struct GapEvent { pub end: Cursor, pub path: String, pub ms: u64 }

/// 🪟️ The events of one origin between two cursors (`from` exclusive, `to` inclusive).
#[derive(Clone, Debug)]
pub struct Window { pub from: Cursor, pub to: Cursor, pub events: Vec<GapEvent> }

impl Window {
    /// 📖️ Reads a window of the fixtures.
    pub fn from_value(value: &Value) -> Self {
        Self { from: Cursor::from_value(&value["from"]), to: Cursor::from_value(&value["to"]), events: value["events"].as_array().map(|list| list.iter().map(|event| GapEvent { end: Cursor::from_value(&event["end"]), path: event["path"].as_str().unwrap_or_default().to_owned(), ms: event["ms"].as_u64().unwrap_or(0) }).collect()).unwrap_or_default() }
    }
}

/// 🪟️ The windows per origin; an origin without one is not covered.
pub type Windows = BTreeMap<String, Window>;

/// 📖️ Reads the windows of a record.
pub fn windows_from_value(value: &Value) -> Windows { value.as_object().map(|map| map.iter().filter(|(_, window)| window.is_object()).map(|(origin, window)| (origin.clone(), Window::from_value(window))).collect()).unwrap_or_default() }

/// 📏️ The part of the history a state may stem from.
#[derive(Clone, Debug)]
pub struct Span { pub from: Cut, pub to: Cut }

/// 🕳️ The events that lie between two spans.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap { pub events: u64, pub buckets: BTreeSet<usize>, pub git: bool }

/// 🌿️ Whether a path decides the `HEAD` commit, the stage or what a view calls tracked, ignored or attributed.
pub fn git_path(path: &str) -> bool {
    path == ".cache/f/index-base" || path.starts_with(".cache/f/index/") || path == ".git/HEAD" || path == ".git/packed-refs" || path.starts_with(".git/refs/heads/")
        || ["gitignore", "gitattributes", "gitmodules"].iter().any(|suffix| path.strip_suffix(suffix).is_some_and(|rest| rest.ends_with('.') && rest[..rest.len() - 1].rsplit('/').next().is_some_and(str::is_empty)))
}

/// 🕳️ The events that two spans do not certainly share; `None` when a window does not cover a difference.
pub fn gap_between(left: &Span, right: &Span, windows: &Windows) -> Option<Gap> {
    let (mut buckets, mut events, mut git) = (BTreeSet::new(), 0u64, false);
    let origins: BTreeSet<&String> = left.from.keys().chain(left.to.keys()).chain(right.from.keys()).chain(right.to.keys()).collect();
    for origin in origins {
        let at = |cut: &Cut| cut.get(origin).copied().unwrap_or_default();
        let (low_a, low_b, high_a, high_b) = (at(&left.from), at(&right.from), at(&left.to), at(&right.to));
        let low = if low_a.behind(low_b) { low_a } else { low_b };
        let high = if high_a.behind(high_b) { high_b } else { high_a };
        if !low.behind(high) { continue; }
        let window = windows.get(origin)?;
        if low.behind(window.from) || window.to.behind(high) { return None; }
        for event in &window.events { if low.behind(event.end) && !high.behind(event.end) { events += 1; buckets.insert(bucket_of(&event.path)); if git_path(&event.path) { git = true; } } }
    }
    Some(Gap { events, buckets, git })
}

/// ⏱️ The wall-clock time of the oldest event behind the heads but not below `cut`: `Some(None)` when the cut has seen everything, `None` when the windows do not cover the difference.
pub fn oldest_unseen(cut: &Cut, heads: &Cut, windows: &Windows) -> Option<Option<u64>> {
    let mut oldest: Option<u64> = None;
    for (origin, head) in heads {
        let at = cut.get(origin).copied().unwrap_or_default();
        if !at.behind(*head) { continue; }
        let window = windows.get(origin)?;
        if at.behind(window.from) || window.to.behind(*head) { return None; }
        for event in &window.events { if at.behind(event.end) && !head.behind(event.end) { oldest = Some(oldest.map_or(event.ms, |before| before.min(event.ms))); } }
    }
    Some(oldest)
}
