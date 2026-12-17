//! 🧪 Proves the full-disk recovery against the language-agnostic vectors and, for the disk-full detection, against the regex crate.
//! @see ../🧬️schema/🔣️.json

use super::*;
use serde_json::json;
use std::path::Path;

fn vectors() -> Value { serde_json::from_slice(&std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/🔣️.json")).expect("vectors")).expect("vectors json") }

struct Host { frees: Vec<i64>, at: usize, collects: bool, collected: u32 }

impl CriticalPorts for Host {
    fn host_free(&mut self) -> i64 { let free = self.frees[self.at.min(self.frees.len() - 1)]; self.at += 1; free }
    fn collect(&mut self) -> Result<(), String> { self.collected += 1; if self.collects { Ok(()) } else { Err("collect failed".into()) } }
}

#[test]
fn the_critical_guard_collects_once_and_refuses_with_the_vector_message() {
    for row in vectors()["critical"].as_array().unwrap() {
        let mut host = Host { frees: row["frees"].as_array().unwrap().iter().map(|free| free.as_i64().unwrap()).collect(), at: 0, collects: row["collects"].as_bool().unwrap(), collected: 0 };
        let outcome = require_host_above_critical("/p", &mut host);
        assert_eq!(host.collected as i64, row["collected"].as_i64().unwrap(), "{}", row["name"]);
        match (outcome, &row["result"]) {
            (Ok(free), result) => assert_eq!(free, result["free"].as_i64().unwrap(), "{}", row["name"]),
            (Err(refused), result) => { assert_eq!(refused.to_string(), result["error"].as_str().unwrap(), "{}", row["name"]); assert_eq!(refused.free_bytes, result["freeBytes"].as_i64().unwrap()); }
        }
    }
}

struct Command(bool);

impl Execution for Command { fn full(&self) -> bool { self.0 } }

#[test]
fn a_full_command_is_collected_and_run_again_as_the_vectors_log() {
    for row in vectors()["retries"].as_array().unwrap() {
        let sequence: Vec<bool> = row["sequence"].as_array().unwrap().iter().map(|full| full.as_bool().unwrap()).collect();
        let log = std::cell::RefCell::new(Vec::new());
        let index = std::cell::Cell::new(0);
        retry_when_full(|| { let full = sequence[index.get().min(sequence.len() - 1)]; index.set(index.get() + 1); log.borrow_mut().push(format!("run:{full}")); Command(full) }, |_| { log.borrow_mut().push("collect".into()); Ok(()) }, || log.borrow_mut().push("still".into()), row["retries"].as_i64());
        assert_eq!(json!(log.into_inner()), row["log"], "{}", row["name"]);
    }
}

#[test]
fn the_disk_full_detection_agrees_with_the_regex_crate_and_the_vectors() {
    let theirs = regex::RegexBuilder::new("ENOSPC|EDQUOT|no space left on device|database or disk is full|SQLITE_FULL|disk quota exceeded|not enough space on the disk|\\bthe disk is full\\b|nicht genügend Speicherplatz auf dem Datenträger").case_insensitive(true).build().unwrap();
    for row in vectors()["diskTexts"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        assert_eq!((disk_full_text(text), theirs.is_match(text)), (row["full"].as_bool().unwrap(), row["full"].as_bool().unwrap()), "{text:?}");
    }
    assert!(io_disk_full(&std::io::Error::other("write failed: No space left on device")) && !io_disk_full(&std::io::Error::other("permission denied")));
}
