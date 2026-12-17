#![allow(dead_code)]

#[path = JOURNAL_PATH]
mod journal;
#[path = LOGS_PATH]
mod logs;

use journal::{POLICY, Phase};
use serde_json::{Value, json};
use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

thread_local! {
    static READS: Cell<u32> = const { Cell::new(0) };
}

fn diagnostic(line: &str) -> io::Result<()> { writeln!(io::stderr(), "{line}") }
fn result(line: &str) -> io::Result<()> { writeln!(io::stdout(), "{line}") }
fn message(_: &str, key: &str, _: &[(&str, &str)]) -> String { key.into() }
fn policy_text(key: &str) -> &str { POLICY[key].as_str().unwrap() }

mod version {
    pub fn observe_cancellation() -> Option<fn() -> bool> { None }
}

mod session_store {
    pub fn alive(pid: u64) -> bool { pid == 42 }
    pub fn now() -> u64 {
        super::READS.with(|reads| {
            reads.set(reads.get() + 1);
            if reads.get() == 2 { super::complete(); }
        });
        1000
    }
}

fn arguments() -> (PathBuf, Value) {
    let mut args = std::env::args_os().skip(1);
    let directory = PathBuf::from(args.next().unwrap());
    let fixture: Vec<Value> = serde_json::from_slice(&fs::read(args.next().unwrap()).unwrap()).unwrap();
    let name = args.next().unwrap();
    let case = fixture.into_iter().find(|row| row["name"].as_str().unwrap() == name).unwrap();
    (directory, case)
}

fn journal_event(directory: &Path, event: &Value) {
    let mut journal = OpenOptions::new().append(true).create(true)
        .open(directory.join(policy_text("journalFile"))).unwrap();
    writeln!(journal, "{event}").unwrap();
}

fn complete() {
    let (directory, case) = arguments();
    let mut selected = OpenOptions::new().append(true).open(directory.join("selected.log")).unwrap();
    selected.write_all(case["append"].as_str().unwrap().as_bytes()).unwrap();
    for event in case["events"].as_array().unwrap() { journal_event(&directory, event); }
}

fn main() {
    let (directory, case) = arguments();
    let name = case["name"].as_str().unwrap();
    let selected = directory.join("selected.log");
    fs::create_dir(&directory).unwrap();
    fs::write(&selected, case["initial"].as_str().unwrap()).unwrap();
    fs::write(directory.join(policy_text("logFile")), "wrong file\n").unwrap();
    journal_event(&directory, &json!({
        "kind": "started", "atMs": 1000, "name": name, "argv": ["repo"], "supervisorPid": 42, "logFile": selected
    }));
    assert_eq!(logs::run(&directory, name, 5, true, "en").unwrap(), 0);
    assert_eq!(READS.with(Cell::get), 3);
}
