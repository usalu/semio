//! 🧪️ The shared mounted-sources corpus, which the TypeScript route checks against rustc, and rustc's own dep-info.

use semio_framework_repo_cargo_source_set::{cargo_source_set, cargo_source_set_with, Memo};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PREFIX: &str = "{workspaceRoot}/";

fn corpus() -> Vec<Value> {
    let corpus: Value = serde_json::from_str(include_str!("../../🧪️tests/🦀️mounted-sources/🔣️.json")).expect("corpus");
    corpus["cases"].as_array().expect("cases").clone()
}

fn build(name: &str, row: &Value) -> PathBuf {
    let root = std::env::temp_dir().join(format!("source-set-{}-{name}", std::process::id()));
    for (path, text) in row["files"].as_object().expect("files") {
        let file = root.join(path);
        fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        fs::write(file, text.as_str().expect("text")).expect("file");
    }
    root.canonicalize().expect("root")
}

fn files(set: &Value, field: &str) -> BTreeSet<String> {
    set[field].as_array().into_iter().flatten().map(|path| path.as_str().expect("path").strip_prefix(PREFIX).expect("prefix").to_owned()).collect()
}

fn listed(row: &Value, field: &str) -> BTreeSet<String> {
    row[field].as_array().into_iter().flatten().map(|path| path.as_str().expect("path").to_owned()).collect()
}

fn compiler_reads(root: &Path, krate: &str, entry: &Path) -> BTreeSet<String> {
    let directory = root.join(krate);
    let out = root.join("oracle.d");
    let _ = fs::remove_file(&out);
    let status = Command::new("rustc").args(["--edition=2021", "--crate-type=lib", "--crate-name=probe", "--cap-lints=allow", "--test"]).arg(format!("--emit=dep-info={}", out.display())).arg(entry).env("CARGO_MANIFEST_DIR", &directory).current_dir(&directory).output().expect("rustc");
    let dependencies = fs::read_to_string(&out).unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&status.stderr)));
    let line = dependencies.lines().next().and_then(|line| line.split_once(": ")).expect("rule").1;
    line.replace("\\ ", "\u{0}").split_whitespace().map(|path| directory.join(path.replace('\u{0}', " "))).map(|path| path.canonicalize().expect("read").strip_prefix(root).expect("inside").to_string_lossy().replace('\\', "/")).collect()
}

#[test]
fn answers_the_shared_corpus() {
    for row in corpus() {
        let name = row["name"].as_str().expect("name");
        let (root, krate) = (build(name, &row), row["crate"].as_str().expect("crate"));
        let named = row["flavor"] == "named";
        let set = cargo_source_set(&root, krate, named, !named);
        assert_eq!(set["resolved"], row["resolved"], "{name}: {set}");
        if row["resolved"] == true {
            assert_eq!(files(&set, "files"), listed(&row, "expected"), "{name}");
            assert_eq!(files(&set, "emitters"), listed(&row, "emitters"), "{name}");
        } else {
            assert_eq!(set["reason"], row["reason"], "{name}: {set}");
        }
        fs::remove_dir_all(root).expect("cleanup");
    }
}

#[test]
fn covers_what_the_compiler_reads() {
    for row in corpus().iter().filter(|row| row["resolved"] == true && row["flavor"] == "named") {
        let name = row["name"].as_str().expect("name");
        let (root, krate) = (build(&format!("rustc-{name}"), row), row["crate"].as_str().expect("crate"));
        let set = cargo_source_set(&root, krate, true, false);
        let manifest = fs::read_to_string(root.join(krate).join("Cargo.toml")).expect("manifest");
        let library = manifest.split_once("[lib]").and_then(|(_, rest)| rest.split_once("path = \"")).and_then(|(_, rest)| rest.split_once('"')).map_or("src/lib.rs", |(path, _)| path);
        let mut reads = BTreeSet::new();
        for entry in [library, "tests/t.rs", "build.rs"].iter().map(Path::new).filter(|entry| root.join(krate).join(entry).exists()) {
            reads.extend(compiler_reads(&root, krate, entry));
        }
        assert_eq!(files(&set, "files"), reads, "{name}");
        fs::remove_dir_all(root).expect("cleanup");
    }
}

#[test]
fn an_unparsable_manifest_is_refused() {
    let row = serde_json::json!({"files": {"broken/Cargo.toml": "[package\n", "broken/src/lib.rs": ""}});
    let root = build("unparsable", &row);
    let set = cargo_source_set(&root, "broken", true, false);
    assert_eq!((&set["resolved"], &set["reason"]), (&Value::Bool(false), &Value::from("unparsable")), "{set}");
    fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn the_memo_keeps_its_limit_without_changing_answers() {
    for row in corpus().iter().filter(|row| row["resolved"] == true) {
        let name = row["name"].as_str().expect("name");
        let (root, krate) = (build(&format!("memo-{name}"), row), row["crate"].as_str().expect("crate"));
        let memo = Memo::new(1);
        assert_eq!(cargo_source_set_with(&memo, &root, krate, true, false), cargo_source_set(&root, krate, true, false), "{name}");
        assert!(memo.len() <= 1, "{name}");
        fs::remove_dir_all(root).expect("cleanup");
    }
}

#[test]
#[ignore = "whole repository: bun <crate>/answers.ts <workspace> <out.jsonl>, then SEMIO_SOURCE_SET_ANSWERS=<out.jsonl> SEMIO_SOURCE_SET_WORKSPACE=<workspace> cargo test -- --ignored"]
fn agrees_with_the_typescript_route_on_this_repository() {
    let answers = std::env::var_os("SEMIO_SOURCE_SET_ANSWERS").expect("SEMIO_SOURCE_SET_ANSWERS");
    let workspace = std::env::var_os("SEMIO_SOURCE_SET_WORKSPACE").map(PathBuf::from).expect("workspace");
    let memo = Memo::default();
    let mut differing = Vec::new();
    for line in fs::read_to_string(answers).expect("answers").lines() {
        let row: Value = serde_json::from_str(line).expect("row");
        let expected = &row["set"];
        let set = cargo_source_set_with(&memo, &workspace, expected["root"].as_str().expect("root"), row["tests"] == true, row["compiled"] == true);
        if &set != expected { differing.push(format!("{expected}\n{set}")); }
    }
    assert!(differing.is_empty(), "{} differ, first:\n{}", differing.len(), differing[0]);
}
