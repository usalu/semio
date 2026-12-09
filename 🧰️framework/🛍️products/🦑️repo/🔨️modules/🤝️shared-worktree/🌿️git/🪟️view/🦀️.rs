//! 🪟️ The working-tree view of a worktree: the records of `git status --porcelain=v1 -z` folded into lines, counts and a digest that every machine of a fleet computes alike.
//! @see ../🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use semio_framework_replica_boundary::{normalize::nfc, policy::refuse_path};
use std::collections::{HashMap, HashSet};

/// 🪟️ One view: the counts, the digest over the sorted lines, the lines (every entry that is not purely staged) and the stage entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View { pub staged: usize, pub modified: usize, pub deleted: usize, pub untracked: usize, pub digest: String, pub lines: Vec<String>, pub stage: Vec<String> }

/// 🧽️ Whether an untracked path is ticket scratch (a lane's proof overlay below `<ticket>/<scripts>/<lane>/proof*/`): the view leaves it out.
pub fn view_scratch(path: &str) -> bool {
    let rules = crate::definition("ViewScratch");
    let (root, scripts, prefix) = (rules["root"].as_str().unwrap_or(""), rules["scripts"].as_str().unwrap_or(""), rules["proofPrefix"].as_str().unwrap_or(""));
    let Some(rest) = path.strip_prefix(root) else { return false };
    let parts: Vec<&str> = rest.split('/').collect();
    parts.iter().enumerate().any(|(at, part)| at >= 1 && *part == scripts && parts.len() > at + 3 && parts[at + 2].starts_with(prefix))
}

fn skip(line: &str, count: usize) -> &str { line.char_indices().nth(count).map_or("", |(at, _)| &line[at..]) }

/// 🧭️ The path of a view line.
pub fn path_of(line: &str) -> &str { skip(line, 3) }

/// 🧮️ Builds a view from its lines (any order) and its stage entries: lines of refused paths and untracked scratch are left out, the rest is sorted bytewise and counted.
pub fn assemble_view(lines: &[String], stage: &[String]) -> View {
    let mut sorted: Vec<String> = lines.iter().filter(|line| refuse_path(path_of(line)).is_none() && !(line.starts_with("??") && view_scratch(path_of(line)))).cloned().collect();
    sorted.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let (mut modified, mut deleted, mut untracked) = (0, 0, 0);
    for line in &sorted { if line.starts_with("??") { untracked += 1 } else if line.chars().nth(1) == Some('D') { deleted += 1 } else { modified += 1 } }
    View { staged: stage.len(), modified, deleted, untracked, digest: sha256_hex(sorted.join("\n").as_bytes()), lines: sorted, stage: stage.to_vec() }
}

fn unique(paths: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    paths.iter().map(|path| nfc(path)).filter(|path| seen.insert(path.clone())).collect()
}

/// 🪟️ Reads the records of `git status --porcelain=v1 -z --untracked-files=all` (an entry is `XY path`, a rename or copy is followed by a second field with the old path, which is skipped); `deleted` and `untracked` add the tracked paths the volume spells differently and the composed names that git cannot see.
pub fn parse_git_view(porcelain: &str, deleted: &[String], untracked: &[String]) -> View {
    let parts: Vec<&str> = porcelain.split('\0').collect();
    let (mut lines, mut stage): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut index = 0;
    while index < parts.len() {
        let record: Vec<char> = parts[index].chars().collect();
        index += 1;
        if record.len() < 4 || record[2] != ' ' { continue; }
        let (x, y) = (record[0], record[1]);
        let path = nfc(&record[3..].iter().collect::<String>());
        if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') { index += 1; }
        if x == '!' && y == '!' { continue; }
        if x == '?' && y == '?' { lines.push(format!("?? {path}")); continue; }
        if x != ' ' { stage.push(format!("{x} {path}")); }
        if y == ' ' { continue; }
        lines.push(format!("{x}{y} {path}"));
    }
    let absent = unique(deleted);
    let absent_set: HashSet<&String> = absent.iter().collect();
    let column: HashMap<&str, char> = stage.iter().map(|entry| (skip(entry, 2), entry.chars().next().unwrap_or(' '))).collect();
    let mut kept: Vec<String> = lines.iter().filter(|line| line.starts_with("??") || !absent_set.contains(&path_of(line).to_owned())).cloned().collect();
    let mut known: HashSet<String> = kept.iter().cloned().collect();
    for path in &absent {
        let line = format!("{}D {path}", column.get(path.as_str()).copied().unwrap_or(' '));
        if known.insert(line.clone()) { kept.push(line); }
    }
    for path in unique(untracked) {
        let line = format!("?? {path}");
        if known.insert(line.clone()) { kept.push(line); }
    }
    assemble_view(&kept, &stage)
}
