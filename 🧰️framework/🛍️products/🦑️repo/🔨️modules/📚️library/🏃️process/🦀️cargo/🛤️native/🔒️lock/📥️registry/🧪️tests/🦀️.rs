//! 🧪 Proves the registry ensure against the language-agnostic vectors of `🧫️fixtures/🔣️.json`, against the `regex` crate on the lock rows and against a scripted Cargo that never sees the lockfile written.
//! @see ../🦀️.rs

use super::*;
use crate::Hold;
use std::cell::RefCell;
use std::collections::BTreeMap;

fn vectors() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("vectors") }

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-registry-{name}-{}-{}", std::process::id(), semio_framework_repo_cargo_lanes::now_ms()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn write_home(home: &Path, files: &serde_json::Value) {
    for (name, body) in files.as_object().unwrap() {
        let path = home.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body.as_str().unwrap()).unwrap();
    }
}

fn home_named(name: &str) -> serde_json::Value { vectors()["homes"].as_array().unwrap().iter().find(|row| row["name"] == name).unwrap().clone() }

#[test]
fn the_locked_archives_equal_the_vectors_and_the_regex_crate() {
    let vectors = vectors();
    let found = locked_archives(vectors["lock"].as_str().unwrap());
    assert_eq!(serde_json::json!(found), vectors["archives"]);
    let rows = regex::Regex::new(r#"(?m)^name = "([^"]+)"\nversion = "([^"]+)"\nsource = "(?:registry|sparse)\+"#).unwrap();
    let mut by_regex: Vec<(String, String)> = rows.captures_iter(vectors["lock"].as_str().unwrap()).map(|row| (row[1].to_owned(), row[2].to_owned())).collect();
    by_regex.sort();
    by_regex.dedup();
    assert_eq!(by_regex, found);
}

#[test]
fn the_registry_gap_of_every_home_equals_the_vectors() {
    let locked = locked_archives(vectors()["lock"].as_str().unwrap());
    for row in vectors()["homes"].as_array().unwrap() {
        let home = scratch("home");
        write_home(&home, &row["files"]);
        assert_eq!(serde_json::json!(registry_missing(&home, &locked)), row["missing"], "{}", row["name"]);
        let _ = std::fs::remove_dir_all(&home);
    }
}

struct Script { calls: RefCell<Vec<Vec<String>>>, lines: RefCell<Vec<String>>, home: PathBuf, locate: String, fetch: serde_json::Value, adds: BTreeMap<String, String> }

impl Port for Script {
    fn run(&self, args: &[String]) -> Run {
        self.calls.borrow_mut().push(args.to_vec());
        if args[0] == "locate-project" { return Run { status: Some(0), stdout: format!("{}\n", self.locate), stderr: String::new() }; }
        for (name, body) in &self.adds {
            let path = self.home.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, body).unwrap();
        }
        Run { status: self.fetch["status"].as_i64().map(|code| code as i32), stdout: String::new(), stderr: self.fetch["stderr"].as_str().unwrap_or("").to_owned() }
    }
    fn try_hold(&self, _resource: &str) -> Option<Hold> { Some(Box::new(())) }
    fn pause(&self, _milliseconds: u64) -> bool { true }
    fn report(&self, line: &str) { self.lines.borrow_mut().push(line.to_owned()); }
}

#[test]
fn a_registry_gap_is_fetched_online_like_the_vectors_say_and_the_lockfile_is_never_written() {
    let vectors = vectors();
    for row in vectors["ensure"].as_array().unwrap() {
        let (root, home) = (scratch("workspace"), scratch("cargo-home"));
        let (lock, manifest) = (root.join("Cargo.lock"), root.join("Cargo.toml"));
        std::fs::write(&lock, vectors["lock"].as_str().unwrap()).unwrap();
        std::fs::write(&manifest, "[workspace]\n").unwrap();
        write_home(&home, &home_named(row["home"].as_str().unwrap())["files"]);
        let adds = match row["fetch"]["adds"].as_str() { Some(name) => home_named(name)["files"].as_object().unwrap().iter().map(|(path, body)| (path.clone(), body.as_str().unwrap().to_owned())).collect(), None => BTreeMap::new() };
        let script = Script { calls: RefCell::default(), lines: RefCell::default(), home: home.clone(), locate: manifest.to_string_lossy().into_owned(), fetch: row["fetch"].clone(), adds };
        let before = std::fs::read(&lock).unwrap();
        let result = ensure_registry(&Registry { manifest: &manifest, home: &home, offline: row["offline"].as_bool().unwrap() }, &script);
        let expand = |text: &str| text.replace("<manifest>", &manifest.to_string_lossy()).replace("<root>", &root.to_string_lossy());
        let calls: Vec<Vec<String>> = row["calls"].as_array().unwrap().iter().map(|call| call.as_array().unwrap().iter().map(|word| expand(word.as_str().unwrap())).collect()).collect();
        assert_eq!(*script.calls.borrow(), calls, "{}", row["name"]);
        let lines: Vec<String> = row["lines"].as_array().unwrap().iter().map(|line| expand(line.as_str().unwrap())).collect();
        assert_eq!(*script.lines.borrow(), lines, "{}", row["name"]);
        assert_eq!(std::fs::read(&lock).unwrap(), before, "{}", row["name"]);
        let wanted = &row["result"];
        match result {
            Ok(count) => assert_eq!(count as u64, wanted["fetched"].as_u64().unwrap(), "{}", row["name"]),
            Err(Failure::Cancelled) => assert!(wanted["cancelled"].as_bool().unwrap(), "{}", row["name"]),
            Err(Failure::Refused(refused)) => {
                assert_eq!(refused.crate_name.as_deref(), wanted["crate"].as_str(), "{}", row["name"]);
                assert!(refused.en.contains(wanted["marker"][0].as_str().unwrap()) && refused.de.contains(wanted["marker"][1].as_str().unwrap()), "{}", row["name"]);
            }
        }
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&home);
    }
}
