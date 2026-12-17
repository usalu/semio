//! 🧪️ Exercises native scan and ledger publication inside one disposable checkout.

use super::{Checkout, Documents, LEDGER_PATH, REGISTRY_PATH, RUNTIME_PATH, law::{Summary, mutation}};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::sha256_hex;
use serde_json::{Value, json};
use std::{collections::hash_map::RandomState, fs, hash::BuildHasher, io, path::{Path, PathBuf}};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn scratch() -> Scratch {
    let root = Scratch(std::env::temp_dir().join(format!("p{:08x}", RandomState::new().hash_one(0u8) as u32)));
    fs::create_dir(&root.0).unwrap();
    root
}

fn write(root: &Path, path: &str, data: impl AsRef<[u8]>) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

#[test]
fn scans_and_prunes_only_the_admitted_ledger_revision() {
    let root = scratch();
    write(&root.0, REGISTRY_PATH, semio_framework_tool_registry::SOURCE);
    write(&root.0, RUNTIME_PATH, r#"export const RUNTIME_REGISTRY_V1 = {"runtimes":[{"id":"bun","executable":"bun"}]} as const;"#);
    let source = "pkg/spawn_test.go";
    write(&root.0, source, "package pkg\nimport \"os/exec\"\nfunc call(){ exec.Command(\"git\", \"status\") }\n");
    let entry = |path, count| json!({"path":path,"tool":"git","form":"spawn","count":count});
    let ledger = json!({"version":1,"reason":{"en":"fixture","de":"Fixture"},
        "entries":[entry(source, 2),entry("pkg/stale_test.go", 1)]}).to_string();
    write(&root.0, LEDGER_PATH, &ledger);
    let stop = || false;
    let progress = || {};
    let checkout = Checkout::open(&root.0, &stop, &progress).unwrap();
    let documents = Documents::read(&checkout).unwrap();
    let prune = documents.prepare_prune(&stop).unwrap();
    let listing = format!("{source}\0");

    let stopped = || true;
    let cancelled = prune.commit(listing.as_bytes(), false, &checkout, &stopped, &progress).err().unwrap();
    assert_eq!(cancelled.kind(), io::ErrorKind::Interrupted);
    assert_eq!(fs::read_to_string(root.0.join(LEDGER_PATH)).unwrap(), ledger);
    let pruned = prune.commit(listing.as_bytes(), false, &checkout, &stop, &progress).unwrap();
    assert_eq!((pruned.prior_rows, pruned.current_rows), (2, 1));
    let after = fs::read_to_string(root.0.join(LEDGER_PATH)).unwrap();
    let parsed: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(parsed["entries"], json!([entry(source, 1)]));

    let competitor = format!("{after}\n");
    write(&root.0, LEDGER_PATH, &competitor);
    let conflict = prune.commit(listing.as_bytes(), true, &checkout, &stop, &progress).err().unwrap();
    assert_eq!(conflict.to_string(), format!("test-spawn ledger changed during consultation (SHA-256 {})",
        semio_framework_hash::sha256_hex(competitor.as_bytes())));
    assert_eq!(fs::read_to_string(root.0.join(LEDGER_PATH)).unwrap(), competitor);
}

#[test]
fn restores_only_its_published_revision() {
    let root = scratch();
    let path = "ledger.json";
    let before = r#"{"version":1,"reason":{"en":"fixture","de":"Fixture"},"entries":[]}"#;
    write(&root.0, path, before);
    let workspace = Workspace::new(&root.0).unwrap();
    let summary = Summary::default();
    let expected = sha256_hex(before.as_bytes());
    let cancelled = std::sync::atomic::AtomicBool::new(false);
    let commit = || mutation::commit(&workspace, mutation::Update {
        path, expected_sha256: &expected, summary: &summary, accept_new: false,
    }, &cancelled, &mut |_| {}).unwrap();
    let receipt = commit();
    let after = fs::read(root.0.join(path)).unwrap();
    assert_eq!(receipt.before_sha256, expected);
    assert_eq!(receipt.after_sha256, sha256_hex(&after));
    mutation::restore(&workspace, &receipt, &cancelled, &mut |_| {}).unwrap();
    assert_eq!(fs::read_to_string(root.0.join(path)).unwrap(), before);

    let receipt = commit();
    let competitor = format!("{before}\n");
    write(&root.0, path, &competitor);
    assert!(mutation::restore(&workspace, &receipt, &cancelled, &mut |_| {}).is_err());
    assert_eq!(fs::read_to_string(root.0.join(path)).unwrap(), competitor);
}
