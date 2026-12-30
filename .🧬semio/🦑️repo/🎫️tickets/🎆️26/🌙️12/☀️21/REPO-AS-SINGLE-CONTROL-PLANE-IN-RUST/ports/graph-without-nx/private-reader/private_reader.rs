//! 🔭️ Lets a query read the private native generation while the tree has not moved: the seal keeps the stamp of every file and directory that influenced it beside the projects, so a match costs one stat per stamp.
//! A directory stamp moves when an entry appears or vanishes, a file stamp when its bytes are rewritten. Belongs into the native producer crate.

use serde_json::{json, Value};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const TEXTS: &str = include_str!("private-reader-texts.json");
const DOCUMENT: &str = "query.json";

/// 🟰️ What a query does with the private generation; `Full` means the tree has to be prepared again, and why.
#[derive(Debug, PartialEq)]
pub enum Answer { Projects(Vec<Value>), Full(String) }

fn stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    let modified = u64::try_from(meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos()).ok()?;
    Some((modified, if meta.is_dir() { 0 } else { meta.len() }))
}

/// 📥️ Keeps the projects of a seal with the stamps of the paths that influenced it. `began` is the time the producer started reading: a path written since then has no trustworthy stamp and forces the next query to prepare.
pub fn keep<'a>(directory: &Path, root: &Path, paths: impl IntoIterator<Item = &'a str>, projects: &[Value], began: SystemTime) -> std::io::Result<()> {
    let began = began.duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let stamps: Vec<Value> = paths.into_iter().map(|path| {
        let held = stamp(&root.join(path)).filter(|(modified, _)| u128::from(*modified) < began);
        json!([path, held.map(|row| row.0), held.map(|row| row.1)])
    }).collect();
    std::fs::create_dir_all(directory)?;
    let temporary = directory.join(format!("{DOCUMENT}.{}", std::process::id()));
    std::fs::write(&temporary, serde_json::to_vec(&json!({"stamps": stamps, "projects": projects}))?)?;
    std::fs::rename(temporary, directory.join(DOCUMENT))
}

/// 🔭️ The kept projects when every stamp still holds. The stamps are checked in `threads` slices that stop at the first difference.
pub fn read(directory: &Path, root: &Path, threads: usize) -> Answer {
    let Some(mut document) = std::fs::read(directory.join(DOCUMENT)).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { return Answer::Full("nothing kept".to_owned()); };
    let Some(stamps) = document["stamps"].as_array() else { return Answer::Full("nothing kept".to_owned()); };
    let moved = std::thread::scope(|scope| {
        let workers: Vec<_> = stamps.chunks(stamps.len().div_ceil(threads.max(1)).max(1)).map(|rows| {
            scope.spawn(move || rows.iter().find(|row| {
                let held = row[0].as_str().and_then(|path| stamp(&root.join(path)));
                held.is_none_or(|(modified, size)| row[1].as_u64() != Some(modified) || row[2].as_u64() != Some(size))
            }).map(|row| row[0].as_str().unwrap_or_default().to_owned()))
        }).collect();
        workers.into_iter().filter_map(|worker| worker.join().unwrap_or_else(|_| Some("unreadable".to_owned()))).next()
    });
    match moved {
        Some(path) => Answer::Full(path),
        None => Answer::Projects(match document["projects"].take() { Value::Array(projects) => projects, _ => Vec::new() }),
    }
}

/// 💬️ The hint a query prints with an answer from the private generation.
pub fn hint(language: &str) -> Option<String> { text("privateGeneration", language) }

/// 💬️ The notice a query prints before it prepares the tree in full.
pub fn full(language: &str, reason: &str) -> Option<String> { text("preparing", language).map(|line| line.replace("{reason}", reason)) }

fn text(key: &str, language: &str) -> Option<String> { serde_json::from_str::<Value>(TEXTS).ok()?[key][language].as_str().map(str::to_owned) }

#[cfg(test)]
mod tests {
    use super::Answer;
    use serde_json::Value;
    use std::time::{Duration, SystemTime};

    #[test]
    fn the_shared_cases_hold_until_a_stamp_moves() {
        let corpus: Value = serde_json::from_str(include_str!("private-reader.json")).unwrap();
        for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
            let root = std::env::temp_dir().join(format!("semio-private-reader-{}-{index}", std::process::id()));
            std::fs::create_dir_all(root.join("a")).unwrap();
            std::fs::write(root.join("a/x"), "1").unwrap();
            let kept = root.with_extension("kept");
            super::keep(&kept, &root, ["a", "a/x"], &[Value::from("a")], SystemTime::now() + Duration::from_secs(1)).unwrap();
            if let Some(path) = case["write"].as_str() { std::fs::write(root.join(path), "22").unwrap(); }
            if let Some(path) = case["remove"].as_str() { std::fs::remove_file(root.join(path)).unwrap(); }
            let answer = super::read(&kept, &root, 2);
            assert_eq!(matches!(answer, Answer::Projects(_)), case["held"].as_bool().unwrap(), "{}: {answer:?}", case["name"]);
            std::fs::remove_dir_all(root).unwrap();
            std::fs::remove_dir_all(kept).unwrap();
        }
        for language in ["en", "de"] { assert!(super::hint(language).is_some() && super::full(language, "a").is_some(), "{language}"); }
        assert!(super::hint("fr").is_none());
    }
}
