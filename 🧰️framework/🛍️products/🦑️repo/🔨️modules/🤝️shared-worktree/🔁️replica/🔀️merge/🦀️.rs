//! 🔀️ The three-way line merge the replica applies when an inbound event meets an unpublished local edit of the same path, byte-exact twin of the TypeScript merge.
//! @see ./🧬️schema/🔣️.json

use serde_json::Value;
use std::{collections::HashMap, sync::LazyLock};

static LIMITS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("merge schema")["definitions"]["Limits"]["const"].clone());

/// 📏️ The largest side in bytes the apply merges.
pub fn bytes_limit() -> usize { LIMITS["bytes"].as_u64().expect("merge bytes limit") as usize }

/// ✂️ The most line edits between the base and one side that the merge aligns.
pub fn edits_limit() -> usize { LIMITS["edits"].as_u64().expect("merge edits limit") as usize }

/// 🧾️ Why there is no merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { Binary, TooLarge, TooDifferent, Conflict }

impl Reason {
    /// 🏷️ The name of the reason in the shared fixtures.
    pub fn name(self) -> &'static str { match self { Reason::Binary => "binary", Reason::TooLarge => "too-large", Reason::TooDifferent => "too-different", Reason::Conflict => "conflict" } }
}

/// 🧾️ The answer of the merge: the merged bytes, or why there are none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome { Clean(Vec<u8>), Refused(Reason) }

#[derive(Clone, Copy)]
struct Hunk { start: usize, end: usize, from: usize, to: usize }

fn lines_of(bytes: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut start = 0;
    while let Some(at) = bytes[start..].iter().position(|byte| *byte == b'\n') { lines.push(&bytes[start..start + at + 1]); start += at + 1; }
    if start < bytes.len() { lines.push(&bytes[start..]); }
    lines
}

fn intern<'a>(ids: &mut HashMap<&'a [u8], i32>, lines: &[&'a [u8]]) -> Vec<i32> { lines.iter().map(|line| { let next = ids.len() as i32; *ids.entry(line).or_insert(next) }).collect() }

fn hunks_of(a: &[i32], b: &[i32], limit: usize) -> Option<(Vec<Hunk>, usize)> {
    let (mut prefix, mut suffix) = (0, 0);
    while prefix < a.len() && prefix < b.len() && a[prefix] == b[prefix] { prefix += 1; }
    while suffix < a.len() - prefix && suffix < b.len() - prefix && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix] { suffix += 1; }
    let (n, m) = ((a.len() - prefix - suffix) as i64, (b.len() - prefix - suffix) as i64);
    if n == 0 && m == 0 { return Some((Vec::new(), 0)); }
    let (at, bt) = (|x: i64| a[prefix + x as usize], |y: i64| b[prefix + y as usize]);
    let max = n + m;
    let offset = max + 1;
    let mut v = vec![0i64; (2 * max + 3) as usize];
    let mut trace: Vec<Vec<i64>> = Vec::new();
    let mut found: i64 = -1;
    let mut d = 0i64;
    while d <= max && d <= limit as i64 && found < 0 {
        let mut k = -d;
        while k <= d {
            let mut x = if k == -d || (k != d && v[(offset + k - 1) as usize] < v[(offset + k + 1) as usize]) { v[(offset + k + 1) as usize] } else { v[(offset + k - 1) as usize] + 1 };
            let mut y = x - k;
            while x < n && y < m && at(x) == bt(y) { x += 1; y += 1; }
            v[(offset + k) as usize] = x;
            if x >= n && y >= m { found = d; break; }
            k += 2;
        }
        trace.push(v[(offset - d) as usize..(offset + d + 1) as usize].to_vec());
        d += 1;
    }
    if found < 0 { return None; }
    let mut matched = vec![-1i64; n as usize];
    let (mut x, mut y) = (n, m);
    let mut d = found;
    while d > 0 {
        let previous = &trace[(d - 1) as usize];
        let k = x - y;
        let old = |key: i64| previous[(key + d - 1) as usize];
        let down = k == -d || (k != d && old(k - 1) < old(k + 1));
        let key = if down { k + 1 } else { k - 1 };
        let px = old(key);
        let py = px - key;
        let sx = if down { px } else { px + 1 };
        for i in sx..x { matched[i as usize] = py + i64::from(down) + (i - sx); }
        x = px;
        y = py;
        d -= 1;
    }
    for i in 0..x { matched[i as usize] = i; }
    let mut hunks = Vec::new();
    let (mut i, mut j) = (0i64, 0i64);
    let p = prefix as i64;
    loop {
        let (si, sj) = (i, j);
        while i < n && matched[i as usize] == -1 { i += 1; }
        let nj = if i < n { matched[i as usize] } else { m };
        if i > si || nj > sj { hunks.push(Hunk { start: (p + si) as usize, end: (p + i) as usize, from: (p + sj) as usize, to: (p + nj) as usize }); }
        if i >= n { break; }
        i += 1;
        j = nj + 1;
    }
    Some((hunks, found as usize))
}

/// 📏️ The number of edited lines (the length of the shortest edit script) between `from` and `to`, or `None` beyond `limit` edits: the diff of the merge costs this many rounds over the lines between the common head and tail, not a comparison of every line with every other, so a test measures the work and not the seconds.
pub fn edit_distance(from: &[u8], to: &[u8], limit: usize) -> Option<usize> {
    let mut ids: HashMap<&[u8], i32> = HashMap::new();
    let (a, b) = (lines_of(from), lines_of(to));
    let (ai, bi) = (intern(&mut ids, &a), intern(&mut ids, &b));
    hunks_of(&ai, &bi, limit).map(|(_, distance)| distance)
}

/// 🔀️ Three-way merge of the lines of `ours` and `theirs` against their common `base`, byte exact (lines end at `\n`, the last one may lack it). Changes of the two sides that overlap or touch are a conflict unless both sides made the same change; binary content, sides over the byte limit and sides more than the edit limit away from the base are never merged.
pub fn merge_text(base: &[u8], ours: &[u8], theirs: &[u8]) -> Outcome {
    if ours == theirs || base == theirs { return Outcome::Clean(ours.to_vec()); }
    if base == ours { return Outcome::Clean(theirs.to_vec()); }
    let limit = bytes_limit();
    if base.len() > limit || ours.len() > limit || theirs.len() > limit { return Outcome::Refused(Reason::TooLarge); }
    if [base, ours, theirs].iter().any(|side| side.contains(&0)) { return Outcome::Refused(Reason::Binary); }
    let mut ids: HashMap<&[u8], i32> = HashMap::new();
    let (b, o, t) = (lines_of(base), lines_of(ours), lines_of(theirs));
    let bi = intern(&mut ids, &b);
    let (oi, ti) = (intern(&mut ids, &o), intern(&mut ids, &t));
    let (Some((left, _)), Some((right, _))) = (hunks_of(&bi, &oi, edits_limit()), hunks_of(&bi, &ti, edits_limit())) else { return Outcome::Refused(Reason::TooDifferent) };
    let mut all: Vec<(Hunk, usize)> = left.into_iter().map(|hunk| (hunk, 0)).chain(right.into_iter().map(|hunk| (hunk, 1))).collect();
    all.sort_by_key(|(hunk, side)| (hunk.start, hunk.end, *side));
    let sides = [&o, &t];
    let mut out: Vec<u8> = Vec::new();
    let mut cursor = 0;
    let mut index = 0;
    while index < all.len() {
        let mut group = vec![all[index]];
        let mut end = all[index].0.end;
        index += 1;
        while index < all.len() && all[index].0.start <= end { group.push(all[index]); end = end.max(all[index].0.end); index += 1; }
        let start = group[0].0.start;
        for line in &b[cursor..start] { out.extend_from_slice(line); }
        let span = |side: usize| -> &[&[u8]] {
            let own: Vec<&Hunk> = group.iter().filter(|member| member.1 == side).map(|member| &member.0).collect();
            let (first, last) = (own[0], own[own.len() - 1]);
            &sides[side][first.from - (first.start - start)..last.to + (end - last.end)]
        };
        let touched_left = group.iter().any(|member| member.1 == 0);
        let touched_right = group.iter().any(|member| member.1 == 1);
        if touched_left != touched_right { for line in span(group[0].1) { out.extend_from_slice(line); } }
        else {
            let (mine, yours) = (span(0), span(1));
            if mine != yours { return Outcome::Refused(Reason::Conflict); }
            for line in mine { out.extend_from_slice(line); }
        }
        cursor = end;
    }
    for line in &b[cursor..] { out.extend_from_slice(line); }
    Outcome::Clean(out)
}

static MEMBERSHIP: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("merge schema")["definitions"]["Membership"]["const"].clone());

struct Entry { start: usize, end: usize, text: Vec<u8> }

fn blank(byte: u8) -> bool { byte == b' ' || byte == b'\t' }

fn skip(text: &[u8], mut at: usize) -> usize { while at < text.len() && blank(text[at]) { at += 1; } at }

fn line_end(text: &[u8], at: usize) -> usize { text[at..].iter().position(|byte| *byte == b'\n').map_or(text.len(), |stop| at + stop) }

fn array_entries(text: &[u8], open: usize) -> (Vec<Entry>, usize) {
    let (mut entries, mut depth, mut at) = (Vec::new(), 0usize, open);
    while at < text.len() {
        let byte = text[at];
        if byte == b'#' { at = line_end(text, at); continue; }
        if byte == b'"' || byte == b'\'' {
            let start = at;
            at += 1;
            while at < text.len() && text[at] != byte && text[at] != b'\n' { if byte == b'"' && text[at] == b'\\' { at += 1; } at += 1; }
            let end = (at + 1).min(text.len());
            if depth == 1 { entries.push(Entry { start, end, text: text[start + 1..at.min(text.len())].to_vec() }); }
        } else if byte == b'[' { depth += 1; }
        else if byte == b']' { depth -= 1; if depth == 0 { return (entries, at + 1); } }
        at += 1;
    }
    (entries, text.len())
}

fn removal(text: &[u8], entry: &Entry) -> (usize, usize) {
    let line_start = text[..entry.start].iter().rposition(|byte| *byte == b'\n').map_or(0, |at| at + 1);
    let mark = skip(text, entry.end);
    let comma = text.get(mark) == Some(&b',');
    let tail = if comma { skip(text, mark + 1) } else { mark };
    let after = if text.get(tail) == Some(&b'#') { line_end(text, tail) } else { tail };
    if skip(text, line_start) == entry.start && (after >= text.len() || text[after] == b'\n' || text[after] == b'\r') { return (line_start, if text.get(after) == Some(&b'\r') { after + 2 } else { after + 1 }); }
    if comma { return (entry.start, tail); }
    let mut before = entry.start;
    while before > 0 && blank(text[before - 1]) { before -= 1; }
    if before > 0 && text[before - 1] == b',' { before -= 1; while before > 0 && blank(text[before - 1]) { before -= 1; } }
    (before, entry.end)
}

fn is_table(trimmed: &[u8], name: &str) -> bool {
    let Ok(text) = std::str::from_utf8(trimmed) else { return false };
    let Some(rest) = text.trim_end().strip_prefix('[') else { return false };
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix(name) else { return false };
    let rest = rest.trim_start();
    rest.strip_prefix(']').is_some_and(|tail| { let tail = tail.trim_start(); tail.is_empty() || tail.starts_with('#') })
}

fn key_of(trimmed: &[u8]) -> Option<(&[u8], usize)> {
    let name = trimmed.iter().take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-')).count();
    if name == 0 { return None; }
    let mut at = skip(trimmed, name);
    if trimmed.get(at) != Some(&b'=') { return None; }
    at = skip(trimmed, at + 1);
    (trimmed.get(at) == Some(&b'[')).then_some((&trimmed[..name], at))
}

/// 🧭️ Drops from the `members` array of the `[workspace]` table every entry that its `exclude` array names too (exclusion wins), so that a peer adding a crate the local workspace excludes cannot put it back; the layout of every other byte, table and key stays. Run on the clean merge of a `Cargo.toml`. Twin of `reconcileWorkspaceMembershipV1` in `🟦️.ts`.
/// @see ./🧬️schema/🔣️.json
pub fn reconcile_workspace_membership(bytes: &[u8]) -> Vec<u8> {
    let (table, kept, excluded_key) = (MEMBERSHIP["table"].as_str().expect("membership table"), MEMBERSHIP["kept"].as_str().expect("membership kept key"), MEMBERSHIP["excluded"].as_str().expect("membership excluded key"));
    let (mut members, mut excluded, mut inside, mut line) = (Vec::<Entry>::new(), Vec::<Vec<u8>>::new(), false, 0usize);
    while line < bytes.len() {
        let next = (line_end(bytes, line) + 1).min(bytes.len());
        let trimmed_at = skip(bytes, line);
        let trimmed = &bytes[trimmed_at..next];
        if trimmed.first() == Some(&b'[') { inside = is_table(trimmed, table); line = next; continue; }
        let Some((key, open)) = key_of(trimmed) else { line = next; continue };
        let (entries, end) = array_entries(bytes, trimmed_at + open);
        if inside && key == kept.as_bytes() { members.extend(entries); }
        else if inside && key == excluded_key.as_bytes() { excluded.extend(entries.into_iter().map(|entry| entry.text)); }
        line = if end >= bytes.len() { bytes.len() } else { (line_end(bytes, end) + 1).min(bytes.len()) };
    }
    let mut out = bytes.to_vec();
    for entry in members.iter().rev().filter(|entry| excluded.contains(&entry.text)) { let (from, to) = removal(&out, entry); out.drain(from..to.min(out.len())); }
    out
}
