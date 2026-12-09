//! 🧪️ The local read model of the journal over a fixture journal: a first run reads the segment, an unchanged run reads nothing, an append reads only the new line, and a vanished (compacted) segment is not an error.

use super::{model, tail::{ordered_tail, Range}};
use std::{fs, path::{Path, PathBuf}, sync::mpsc};

fn line(path: &str, count: u32) -> String {
    format!("{{\"version\":1,\"hlc\":\"{:013}-{count:06}-o1\",\"path\":\"{path}\",\"base\":null,\"operation\":\"delete\"}}\n", 1_700_000_000_000u64 + u64::from(count))
}

fn run(base: &Path, ranges: Vec<Range>) -> Result<Vec<String>, String> {
    let (send, receive) = mpsc::channel();
    let result = ordered_tail(base, ranges.into_iter(), 100, None, &send);
    drop(send);
    result.map_err(|error| error.to_string())?;
    Ok(receive.iter().flat_map(|frame| frame["paths"].as_array().cloned().unwrap_or_default()).filter_map(|path| path.as_str().map(str::to_owned)).collect())
}

fn range(directory: &Path, segment: u64, start: u64) -> Range {
    let size = fs::metadata(directory.join(format!("{segment:012}.jsonl"))).map_or(0, |facts| facts.len());
    Range { origin: "o1".into(), start: (segment, start), head: (segment, size) }
}

fn fixture() -> (PathBuf, PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("semio-segment-model-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let directory = root.join("origins").join("o1").join("segments");
    fs::create_dir_all(&directory).unwrap();
    (root.clone(), directory, root.join("replica-segments.json"))
}

#[test]
fn a_run_reads_only_what_changed_and_a_vanished_segment_is_compacted() {
    let (root, directory, file) = fixture();
    let base = root.join("origins");
    let first = directory.join("000000000001.jsonl");
    fs::write(&first, [line("a.txt", 1), line("b.txt", 2), line("c.txt", 3)].concat()).unwrap();
    let size = fs::metadata(&first).unwrap().len();

    model::unbind();
    model::bind(file.clone());
    assert_eq!(run(&base, vec![range(&directory, 1, 0)]).unwrap(), ["a.txt", "b.txt", "c.txt"]);
    assert_eq!(model::read_bytes(), size, "the first run reads the segment once");

    model::unbind();
    model::bind(file.clone());
    assert_eq!(run(&base, vec![range(&directory, 1, 0)]).unwrap(), ["a.txt", "b.txt", "c.txt"]);
    assert_eq!(model::read_bytes(), 0, "an unchanged run reads no segment");

    let appended = line("d.txt", 4);
    fs::write(&first, [line("a.txt", 1), line("b.txt", 2), line("c.txt", 3), appended.clone()].concat()).unwrap();
    model::unbind();
    model::bind(file.clone());
    assert_eq!(run(&base, vec![range(&directory, 1, 0)]).unwrap(), ["a.txt", "b.txt", "c.txt", "d.txt"]);
    assert_eq!(model::read_bytes(), appended.len() as u64, "an append reads only the new line, from the stored offset");

    fs::write(directory.join("000000000002.jsonl"), line("e.txt", 5)).unwrap();
    fs::remove_file(&first).unwrap();
    model::unbind();
    model::bind(file.clone());
    let both = Range { origin: "o1".into(), start: (1, 0), head: (2, fs::metadata(directory.join("000000000002.jsonl")).unwrap().len()) };
    assert_eq!(run(&base, vec![both]).unwrap(), ["e.txt"], "a compacted segment is skipped, not an error");

    model::unbind();
    model::bind(file);
    assert!(!fs::read_to_string(root.join("replica-segments.json")).unwrap().contains("000000000001.jsonl"), "the model forgets the vanished segment");
    model::unbind();
    model::bind(root.join("blobs.json"));
    model::remember_blob("attestation", 10, 20, serde_json::json!({"cursors": {}}));
    assert!(model::blob("attestation", 10, 20).is_some(), "an unchanged file serves its stored fact");
    assert!(model::blob("attestation", 10, 21).is_none() && model::blob("attestation", 11, 20).is_none(), "a changed size or time reads the file again");
    model::save(1 << 20).unwrap();
    model::unbind();
    model::bind(root.join("blobs.json"));
    assert!(model::blob("attestation", 10, 20).is_some(), "the stored fact survives a restart");
    model::unbind();
    let _ = fs::remove_dir_all(root);
}
