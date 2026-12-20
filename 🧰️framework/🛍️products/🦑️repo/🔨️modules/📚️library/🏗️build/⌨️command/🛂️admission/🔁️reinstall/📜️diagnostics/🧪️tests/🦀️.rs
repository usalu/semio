//! 🧪️ Feeds the shared byte-retention cases through the real file owner in disposable roots.

use super::*;
use serde_json::Value;
use std::fs;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn bounded_reinstall_log_retains_the_current_and_previous_physical_segments() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let root = Scratch(std::env::temp_dir().join(format!("rr-{}-{time:x}", std::process::id())));
    fs::create_dir(&root.0).unwrap();
    for (index, row) in rows.iter().enumerate() {
        let directory = root.0.join(index.to_string());
        fs::create_dir(&directory).unwrap();
        for (field, name) in [("start", "a.log"), ("older", "p.log")] {
            if let Some(value) = row[field].as_str() { fs::write(directory.join(name), value).unwrap(); }
        }
        let maximum = row["maximum"].as_u64().unwrap();
        let mut log = Log::open(&directory, "a.log", "p.log", maximum).unwrap();
        for chunk in row["writes"].as_array().unwrap() {
            log.write(chunk.as_str().unwrap().as_bytes()).unwrap();
            assert!(fs::metadata(directory.join("a.log")).unwrap().len() <= maximum);
        }
        log.sync().unwrap();
        drop(log);
        let read = |name| fs::read(directory.join(name)).ok();
        assert_eq!(read("a.log"), row["active"].as_str().map(|value| value.as_bytes().to_vec()), "{row}");
        assert_eq!(read("p.log"), row["previous"].as_str().map(|value| value.as_bytes().to_vec()), "{row}");
    }
}

#[test]
fn oversized_or_linked_existing_log_refuses_without_replacing_evidence() {
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let root = Scratch(std::env::temp_dir().join(format!("rri-{}-{time:x}", std::process::id())));
    fs::create_dir(&root.0).unwrap();
    let current = root.0.join("a.log");
    fs::write(&current, b"immutable previous evidence").unwrap();
    assert!(Log::open(&root.0, "a.log", "p.log", 4).is_err());
    assert_eq!(fs::read(&current).unwrap(), b"immutable previous evidence");
    assert!(!root.0.join("p.log").exists());
    let alias = root.0.join("alias");
    fs::hard_link(&current, &alias).unwrap();
    assert!(Log::open(&root.0, "a.log", "p.log", 128).is_err());
    assert_eq!(fs::read(alias).unwrap(), b"immutable previous evidence");
    assert!(!root.0.join("p.log").exists());
}
