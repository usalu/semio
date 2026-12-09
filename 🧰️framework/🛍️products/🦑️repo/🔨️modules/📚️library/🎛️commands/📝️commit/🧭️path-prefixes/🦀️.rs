//! 🧭️ Which changed paths belong to which bundle: label tokens decide, path prefixes follow.

use super::bundle_model::Bundle;
use super::git::Git;
use super::labels::label_path_tokens;
use super::metrics::deltas::{path_under_prefixes, paths_from_numstat_row};

/// 📜️ The paths changed in a revision range.
pub fn changed_paths_in_range(git: &Git, base: &str, head: &str) -> Vec<String> {
    let run = git.raw(&["diff", "--name-only", "-z", &format!("{base}..{head}")], None);
    if run.status != 0 { return Vec::new(); }
    String::from_utf8_lossy(&run.stdout).split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect()
}

fn longest_common_prefix(paths: &[String]) -> String {
    let Some(first) = paths.first() else { return String::new() };
    let split: Vec<Vec<&str>> = paths.iter().map(|path| path.split('/').collect()).collect();
    let mut length = 0;
    for (index, segment) in split[0].iter().enumerate() {
        if split.iter().all(|parts| parts.get(index) == Some(segment)) { length = index + 1; } else { break; }
    }
    if length == 0 { return first.split('/').next().unwrap_or("").to_owned(); }
    split[0][..length].join("/")
}

fn matches_tokens(path: &str, tokens: &[String]) -> bool {
    let lower = path.to_lowercase();
    tokens.iter().all(|token| lower.contains(token))
}

/// 📂️ Infers the path prefixes of a bundle label from the changed paths.
pub fn infer_path_prefixes_for_bundle_label(git: &Git, base: &str, head: &str, label: &str, assigned: Option<&[String]>) -> Vec<String> {
    let tokens = label_path_tokens(label);
    if tokens.is_empty() { return Vec::new(); }
    let pool = assigned.map_or_else(|| changed_paths_in_range(git, base, head), <[String]>::to_vec);
    let matched: Vec<String> = pool.into_iter().filter(|path| matches_tokens(path, &tokens)).collect();
    if matched.is_empty() { return Vec::new(); }
    Some(longest_common_prefix(&matched)).filter(|prefix| !prefix.is_empty()).into_iter().collect()
}

fn assign_path_to_bundle_index(bundles: &[Bundle], path: &str) -> Option<usize> {
    let mut best = None;
    let mut best_score = 0;
    for (index, bundle) in bundles.iter().enumerate() {
        let tokens = label_path_tokens(&bundle.label);
        if tokens.is_empty() || !matches_tokens(path, &tokens) { continue; }
        if tokens.len() > best_score {
            best_score = tokens.len();
            best = Some(index);
        }
    }
    best
}

/// 🗂️ Assigns every changed path to the bundle whose label matches it best.
pub fn assign_changed_paths_to_bundles(git: &Git, base: &str, head: &str, bundles: &[Bundle]) -> Vec<Vec<String>> {
    let mut assigned = vec![Vec::new(); bundles.len()];
    for path in changed_paths_in_range(git, base, head) {
        if let Some(index) = assign_path_to_bundle_index(bundles, &path) { assigned[index].push(path); }
    }
    assigned
}

/// 🔨️ The prefix set of every bundle: its paths and the matching parent folders, which covers renames.
pub fn build_bundle_path_prefix_sets(git: &Git, base: &str, head: &str, bundles: &[Bundle]) -> Vec<Vec<String>> {
    let assignments = assign_changed_paths_to_bundles(git, base, head, bundles);
    bundles
        .iter()
        .zip(assignments)
        .map(|(bundle, assigned)| {
            let tokens = label_path_tokens(&bundle.label);
            let mut prefixes: Vec<String> = Vec::new();
            let mut add = |value: String| if !prefixes.contains(&value) { prefixes.push(value) };
            for path in assigned {
                add(path.clone());
                if tokens.is_empty() { continue; }
                let mut acc = String::new();
                for segment in path.split('/') {
                    acc = if acc.is_empty() { segment.to_owned() } else { format!("{acc}/{segment}") };
                    if matches_tokens(&acc, &tokens) { add(acc.clone()); }
                }
            }
            prefixes
        })
        .collect()
}

/// 🗂️ Whether a path belongs to a bundle: its assigned prefixes, else label token scoring.
pub fn path_matches_bundle_index(path: &str, index: usize, prefix_sets: &[Vec<String>], bundles: &[Bundle]) -> bool {
    match prefix_sets.get(index).filter(|prefixes| !prefixes.is_empty()) {
        Some(prefixes) => path_under_prefixes(path, prefixes),
        None => assign_path_to_bundle_index(bundles, path) == Some(index),
    }
}

/// 🔎️ The bundle indices that own a numstat row.
pub fn resolve_bundle_indices_for_numstat_row(field: &str, prefix_sets: &[Vec<String>], bundles: &[Bundle]) -> Vec<usize> {
    let mut matched: Vec<usize> = Vec::new();
    for path in paths_from_numstat_row(field) {
        for index in 0..bundles.len() {
            if path_matches_bundle_index(&path, index, prefix_sets, bundles) && !matched.contains(&index) { matched.push(index); }
        }
    }
    matched
}
