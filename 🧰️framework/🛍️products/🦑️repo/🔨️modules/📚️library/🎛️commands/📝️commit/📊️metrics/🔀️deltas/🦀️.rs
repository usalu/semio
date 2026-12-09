//! 🔀️ Per-language line and byte deltas of a revision range or of the index, read from numstat rows and blobs.

use super::super::bundle_model::Delta;
use super::super::texts::Outcome;
use super::super::git::Git;
use super::path_rules::{classify_path, normalize_repo_path, should_skip_path, MAX_METRICS_FILE_BYTES};
use super::uloc::diff_json_uloc;
use std::collections::{BTreeMap, BTreeSet};

/// 🧾️ One numstat row; renames join the old and new path with a tab.
#[derive(Debug, Clone)]
pub struct Row {
    pub path: String,
    pub added: i64,
    pub removed: i64,
}

/// 🌐️ Deltas per language bucket.
pub type LangDeltas = BTreeMap<String, Delta>;

/// ✂️ Splits numstat counters into replaced (edited), net added and net removed lines.
pub fn split_numstat_delta(added: i64, removed: i64) -> Delta {
    let (a, r) = (added.max(0), removed.max(0));
    let edited = a.min(r);
    Delta { edited, added: a - edited, removed: r - edited }
}

fn parse_numstat_z(raw: &str) -> Vec<Row> {
    let entries: Vec<&str> = raw.split('\0').collect();
    let mut rows = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        let entry = entries[index];
        index += 1;
        if entry.is_empty() { continue; }
        let parts: Vec<&str> = entry.split('\t').collect();
        if parts.len() < 3 { continue; }
        let count = |text: &str| if text == "-" { 0 } else { text.parse::<i64>().unwrap_or(0) };
        let mut path = parts[2..].join("\t");
        if path.is_empty() && entries.get(index).is_some_and(|e| !e.is_empty()) && entries.get(index + 1).is_some_and(|e| !e.is_empty()) {
            path = format!("{}\t{}", entries[index], entries[index + 1]);
            index += 2;
        }
        if !path.is_empty() { rows.push(Row { path, added: count(parts[0]), removed: count(parts[1]) }); }
    }
    rows
}

/// 📈️ Git numstat between two revisions.
pub fn range_numstat(git: &Git, base: &str, head: &str) -> Vec<Row> {
    let run = git.raw(&["diff", "--numstat", "-z", &format!("{base}..{head}")], None);
    if run.status != 0 { return Vec::new(); }
    parse_numstat_z(&String::from_utf8_lossy(&run.stdout))
}

/// 🗂️ Git numstat of the index.
pub fn cached_numstat(git: &Git) -> Vec<Row> {
    let run = git.raw(&["diff", "--cached", "--numstat", "-z"], None);
    if run.status != 0 { return Vec::new(); }
    parse_numstat_z(&String::from_utf8_lossy(&run.stdout))
}

/// 📂️ Whether a path lies under any prefix; no prefixes means everything.
pub fn path_under_prefixes(rel: &str, prefixes: &[String]) -> bool {
    if prefixes.is_empty() { return true; }
    let n = normalize_repo_path(rel);
    prefixes.iter().any(|raw| {
        let normalized = normalize_repo_path(raw);
        let p = normalized.strip_suffix('/').unwrap_or(&normalized);
        !p.is_empty() && (n == p || n.strip_prefix(p).is_some_and(|rest| rest.starts_with('/')))
    })
}

fn brace_rename(part: &str) -> Option<Vec<String>> {
    for (open, _) in part.match_indices('{').collect::<Vec<_>>().into_iter().rev() {
        let inner = &part[open + 1..];
        let Some(arrow) = inner.char_indices().skip(1).find(|(i, _)| inner[*i..].starts_with("=>")).map(|(i, _)| i) else { continue };
        let before = inner[..arrow].trim_end();
        let after = inner[arrow + 2..].trim_start();
        let Some(close) = after.char_indices().skip(1).find(|(_, c)| *c == '}').map(|(i, _)| i) else { continue };
        let (old, new, suffix) = (before.trim(), after[..close].trim(), &after[close + 1..]);
        return Some([old, new].iter().filter(|side| !side.is_empty()).map(|side| format!("{}{side}{suffix}", &part[..open])).collect());
    }
    None
}

/// 🛤️ The paths of one numstat row; renames join the old and new path with a tab or `=>`.
pub fn paths_from_numstat_row(field: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |value: String| if !out.contains(&value) { out.push(value) };
    for part in field.split('\t').map(str::trim).filter(|part| !part.is_empty()) {
        if let Some(sides) = brace_rename(part) {
            sides.into_iter().for_each(&mut push);
            continue;
        }
        if let Some(index) = part.find("=>") {
            let from = part[..index].trim();
            let to = part[index + 2..].split("=>").next().unwrap_or("").trim();
            if !from.is_empty() { push(from.to_owned()); }
            if !to.is_empty() { push(to.to_owned()); }
            continue;
        }
        push(part.to_owned());
    }
    out
}

fn object_sizes(git: &Git, specs: &[String]) -> BTreeMap<String, u64> {
    let unique: Vec<&String> = specs.iter().collect::<BTreeSet<_>>().into_iter().collect();
    if unique.is_empty() { return BTreeMap::new(); }
    let input = unique.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n") + "\n";
    let run = git.raw(&["cat-file", "--batch-check=%(objecttype)\t%(objectsize)"], Some(input.as_bytes()));
    if run.status != 0 { return BTreeMap::new(); }
    let text = String::from_utf8_lossy(&run.stdout);
    let mut sizes = BTreeMap::new();
    for (spec, line) in unique.iter().zip(text.split('\n')) {
        if let Some(size) = line.strip_prefix("blob\t").and_then(|size| size.parse::<u64>().ok()) { sizes.insert((*spec).clone(), size); }
    }
    sizes
}

const BLOB_BATCH_BYTES: u64 = 16 * 1024 * 1024;

fn blob_texts(git: &Git, specs: &[String]) -> BTreeMap<String, Option<String>> {
    let unique: Vec<String> = specs.iter().collect::<BTreeSet<_>>().into_iter().cloned().collect();
    let sizes = object_sizes(git, &unique);
    let mut texts = BTreeMap::new();
    let (mut batch, mut bytes): (Vec<String>, u64) = (Vec::new(), 0);
    let flush = |batch: &mut Vec<String>, texts: &mut BTreeMap<String, Option<String>>| {
        if batch.is_empty() { return; }
        let run = git.raw(&["cat-file", "--batch"], Some((batch.join("\n") + "\n").as_bytes()));
        let output = run.stdout;
        let mut offset = 0;
        for spec in batch.iter() {
            let mut value = None;
            if run.status == 0 {
                if let Some(end) = output[offset..].iter().position(|b| *b == b'\n').map(|i| i + offset) {
                    let header = String::from_utf8_lossy(&output[offset..end]).into_owned();
                    offset = end + 1;
                    let size = header.split(' ').collect::<Vec<_>>();
                    if size.len() == 3 && size[1] == "blob" && size[0].bytes().all(|b| b.is_ascii_hexdigit()) {
                        if let Ok(size) = size[2].parse::<usize>() {
                            if offset + size <= output.len() {
                                let body = &output[offset..offset + size];
                                offset += size;
                                if output.get(offset) == Some(&b'\n') { offset += 1; }
                                if !body.contains(&0) { value = Some(String::from_utf8_lossy(body).into_owned()); }
                            }
                        }
                    }
                }
            }
            texts.insert(spec.clone(), value);
        }
        batch.clear();
    };
    for spec in unique {
        match sizes.get(&spec) {
            Some(size) if *size <= MAX_METRICS_FILE_BYTES => {
                if !batch.is_empty() && bytes + size > BLOB_BATCH_BYTES { flush(&mut batch, &mut texts); bytes = 0; }
                batch.push(spec);
                bytes += size;
            }
            _ => { texts.insert(spec, None); }
        }
    }
    flush(&mut batch, &mut texts);
    texts
}

fn is_json(path: Option<&str>) -> bool {
    path.is_some_and(|p| p.rfind('.').is_some_and(|i| matches!(p[i..].to_lowercase().as_str(), ".json" | ".jsonc")))
}

fn add(deltas: &mut LangDeltas, language: &str, delta: Delta) {
    let slot = deltas.entry(language.to_owned()).or_default();
    *slot = slot.plus(&delta);
}

struct Pair {
    old: Option<String>,
    new: Option<String>,
}

fn pair(row: &Row) -> Option<Pair> {
    let paths = paths_from_numstat_row(&row.path);
    match paths.len() {
        0 => None,
        1 => Some(Pair { old: Some(paths[0].clone()), new: Some(paths[0].clone()) }),
        _ => Some(Pair { old: Some(paths[0].clone()), new: Some(paths[1].clone()) }),
    }
}

fn counted(path: &Option<String>) -> &'static str {
    path.as_deref().filter(|p| !should_skip_path(p)).map_or("", classify_path)
}

fn row_delta(row: &Row, pair: &Pair, old_rev: &str, new_rev: &str, blobs: &BTreeMap<String, Option<String>>) -> LangDeltas {
    let mut deltas = LangDeltas::new();
    let (old_language, new_language) = (counted(&pair.old), counted(&pair.new));
    let json_of = |path: &Option<String>, rev: &str| if is_json(path.as_deref()) { path.as_ref().and_then(|p| blobs.get(&format!("{rev}:{p}")).cloned().flatten()) } else { None };
    let (old_json, new_json) = (json_of(&pair.old, old_rev), json_of(&pair.new, new_rev));
    if old_language == "JSON" && new_language == "JSON" {
        if let Some(delta) = diff_json_uloc(old_json.as_deref(), new_json.as_deref()) {
            add(&mut deltas, "JSON", delta);
            return deltas;
        }
    }
    if !old_language.is_empty() && old_language == new_language && old_language != "JSON" {
        add(&mut deltas, old_language, split_numstat_delta(row.added, row.removed));
        return deltas;
    }
    if old_language == "JSON" {
        match diff_json_uloc(old_json.as_deref(), None) {
            Some(delta) => add(&mut deltas, old_language, delta),
            None if old_language == new_language => add(&mut deltas, old_language, split_numstat_delta(row.added, row.removed)),
            None => {}
        }
    } else if !old_language.is_empty() {
        add(&mut deltas, old_language, split_numstat_delta(0, row.removed));
    }
    if new_language == "JSON" {
        match diff_json_uloc(None, new_json.as_deref()) {
            Some(delta) => add(&mut deltas, new_language, delta),
            None if old_language != new_language => add(&mut deltas, new_language, split_numstat_delta(row.added, 0)),
            None => {}
        }
    } else if !new_language.is_empty() {
        add(&mut deltas, new_language, split_numstat_delta(row.added, 0));
    }
    deltas
}

/// 🧩️ Per-row, per-language uloc deltas from revision blobs, keeping JSON's key based unit.
pub fn accumulate_uloc_by_row(git: &Git, rows: &[Row], old_rev: &str, new_rev: &str, prefixes: Option<&[String]>) -> Outcome<Vec<LangDeltas>> {
    git.check()?;
    let mut result = vec![LangDeltas::new(); rows.len()];
    let entries: Vec<(usize, &Row, Pair)> = rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| pair(row).map(|pair| (index, row, pair)))
        .filter(|(_, _, pair)| [&pair.old, &pair.new].iter().any(|p| p.as_deref().is_some_and(|p| !should_skip_path(p) && prefixes.is_none_or(|prefixes| path_under_prefixes(p, prefixes)))))
        .collect();
    let specs: Vec<String> = entries
        .iter()
        .flat_map(|(_, _, pair)| {
            let old = pair.old.iter().filter(|p| is_json(Some(p))).map(|p| format!("{old_rev}:{p}"));
            let new = pair.new.iter().filter(|p| is_json(Some(p))).map(|p| format!("{new_rev}:{p}"));
            old.chain(new).collect::<Vec<_>>()
        })
        .collect();
    let blobs = blob_texts(git, &specs);
    git.check()?;
    for (index, row, pair) in &entries { result[*index] = row_delta(row, pair, old_rev, new_rev, &blobs); }
    Ok(result)
}

/// 🧩️ Per-language uloc deltas of numstat rows.
pub fn accumulate_uloc_from_paths(git: &Git, rows: &[Row], old_rev: &str, new_rev: &str, prefixes: Option<&[String]>) -> Outcome<LangDeltas> {
    let mut deltas = LangDeltas::new();
    for row in accumulate_uloc_by_row(git, rows, old_rev, new_rev, prefixes)? {
        for (language, delta) in row { add(&mut deltas, &language, delta); }
    }
    Ok(deltas)
}

/// 📏️ The sizes of the given paths at two revisions.
pub fn size_lookup(git: &Git, paths: &[String], old_rev: &str, new_rev: &str) -> BTreeMap<String, u64> {
    let specs: Vec<String> = paths.iter().flat_map(|p| [format!("{old_rev}:{p}"), format!("{new_rev}:{p}")]).collect();
    object_sizes(git, &specs)
}

/// 📏️ Per-language byte deltas of paths from looked up sizes.
pub fn size_deltas_with(sizes: &BTreeMap<String, u64>, paths: &[String], old_rev: &str, new_rev: &str, prefixes: Option<&[String]>) -> LangDeltas {
    let mut deltas = LangDeltas::new();
    for path in paths.iter().filter(|p| !should_skip_path(p) && prefixes.is_none_or(|prefixes| path_under_prefixes(p, prefixes))) {
        let language = classify_path(path);
        if language.is_empty() { continue; }
        let old = sizes.get(&format!("{old_rev}:{path}")).copied().unwrap_or(0) as i64;
        let new = sizes.get(&format!("{new_rev}:{path}")).copied().unwrap_or(0) as i64;
        add(&mut deltas, language, split_numstat_delta(new, old));
    }
    deltas
}

/// 📏️ Per-language byte deltas from the path sizes at two git revisions.
pub fn accumulate_size_from_paths(git: &Git, paths: &[String], old_rev: &str, new_rev: &str, prefixes: Option<&[String]>) -> LangDeltas {
    let wanted: Vec<String> = paths.iter().filter(|p| !should_skip_path(p) && prefixes.is_none_or(|prefixes| path_under_prefixes(p, prefixes))).cloned().collect();
    size_deltas_with(&size_lookup(git, &wanted, old_rev, new_rev), &wanted, old_rev, new_rev, None)
}

/// 📏️ The paths of numstat rows.
pub fn row_paths(rows: &[Row]) -> Vec<String> {
    rows.iter().flat_map(|row| paths_from_numstat_row(&row.path)).collect()
}

/// 🗂️ Staged byte deltas against HEAD.
pub fn accumulate_staged_size(git: &Git) -> LangDeltas {
    accumulate_size_from_paths(git, &row_paths(&cached_numstat(git)), "HEAD", ":0", None)
}

/// 🗂️ Staged uloc deltas against HEAD.
pub fn accumulate_staged_uloc(git: &Git) -> Outcome<LangDeltas> {
    accumulate_uloc_from_paths(git, &cached_numstat(git), "HEAD", ":0", None)
}

/// 📈️ Byte deltas of a revision range.
pub fn accumulate_range_size(git: &Git, base: &str, head: &str, prefixes: Option<&[String]>) -> LangDeltas {
    accumulate_size_from_paths(git, &row_paths(&range_numstat(git, base, head)), base, head, prefixes)
}

/// 📈️ Uloc deltas of a revision range.
pub fn accumulate_range_uloc(git: &Git, base: &str, head: &str, prefixes: Option<&[String]>) -> Outcome<LangDeltas> {
    accumulate_uloc_from_paths(git, &range_numstat(git, base, head), base, head, prefixes)
}

/// ➕️ Sums the deltas over all languages.
pub fn sum_lang_deltas(deltas: &LangDeltas) -> Delta {
    deltas.values().fold(Delta::default(), |sum, delta| sum.plus(delta))
}

/// 🐙️ Per-language deltas of numstat rows without reading blobs.
pub fn accumulate_numstat(rows: &[Row], prefixes: Option<&[String]>) -> LangDeltas {
    let mut deltas = LangDeltas::new();
    for row in rows {
        if should_skip_path(&row.path) || prefixes.is_some_and(|prefixes| !path_under_prefixes(&row.path, prefixes)) { continue; }
        let language = classify_path(&row.path);
        if !language.is_empty() { add(&mut deltas, language, split_numstat_delta(row.added, row.removed)); }
    }
    deltas
}
