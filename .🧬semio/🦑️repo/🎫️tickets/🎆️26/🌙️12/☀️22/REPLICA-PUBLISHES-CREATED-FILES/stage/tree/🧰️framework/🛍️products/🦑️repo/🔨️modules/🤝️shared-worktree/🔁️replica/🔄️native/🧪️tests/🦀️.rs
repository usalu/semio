//! 🧪️ Stages, fetches and refuses native binaries on scratch directories; the names and digests are the vectors of the fixture, which `🐍️.py` checks with hashlib.
//! @see ./🧫️fixtures/🔣️.json

use super::*;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

fn temp(label: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("native-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(path).unwrap()
}

fn program(directory: &Path, text: &str) -> PathBuf { let path = directory.join("source"); fs::write(&path, text).unwrap(); path }

fn accept(_: &Path) -> Result<(), String> { Ok(()) }

#[test]
fn the_names_and_digests_follow_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["targets"].as_array().unwrap() { assert_eq!(snapshot_name(&target_of(row["os"].as_str().unwrap(), row["arch"].as_str().unwrap())), row["name"].as_str().unwrap()); }
    for row in fixture["digests"].as_array().unwrap() { assert_eq!(sha256_hex(row["text"].as_str().unwrap().as_bytes()), row["sha256"].as_str().unwrap()); }
}

#[test]
fn a_staged_binary_replaces_the_old_one_and_records_its_digest() {
    let (entry, scratch) = (temp("entry"), temp("source"));
    stage(&entry, &program(&scratch, "one"), DIGEST, &accept).unwrap();
    assert_eq!(fs::read_to_string(binary(&entry)).unwrap(), "one");
    assert_eq!(installed_digest(&entry).as_deref(), Some(DIGEST));
    stage(&entry, &program(&scratch, "two"), OTHER, &accept).unwrap();
    assert_eq!(fs::read_to_string(binary(&entry)).unwrap(), "two");
    assert_eq!(installed_digest(&entry).as_deref(), Some(OTHER));
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; assert_eq!(fs::metadata(binary(&entry)).unwrap().permissions().mode() & 0o111, 0o111); }
    assert!(fs::read_dir(directory(&entry)).unwrap().flatten().all(|file| !file.file_name().to_string_lossy().starts_with(".repo.")));
}

#[test]
fn a_failing_check_or_a_bad_digest_leaves_the_installed_binary_untouched() {
    let (entry, scratch) = (temp("entry"), temp("source"));
    stage(&entry, &program(&scratch, "good"), DIGEST, &accept).unwrap();
    let refused = stage(&entry, &program(&scratch, "bad"), OTHER, &|_| Err("does not boot".to_owned()));
    assert_eq!(refused, Err("does not boot".to_owned()));
    assert_eq!(fs::read_to_string(binary(&entry)).unwrap(), "good");
    assert_eq!(installed_digest(&entry).as_deref(), Some(DIGEST));
    assert!(stage(&entry, &program(&scratch, "x"), "not a digest", &accept).is_err());
    assert!(fs::read_dir(directory(&entry)).unwrap().flatten().all(|file| !file.file_name().to_string_lossy().starts_with(".repo.")));
}

#[test]
fn the_offer_of_the_store_is_fetched_only_when_its_seal_is_intact() {
    let (entry, store, root, scratch) = (temp("entry"), temp("store"), temp("root"), temp("source"));
    let source = program(&scratch, "offered");
    assert_eq!(fetch(&entry, &store, DIGEST, &accept), Err(None));
    let module = "m";
    code::seal(&root, module, DIGEST, &[(snapshot_name(&target()), source)], 1).unwrap();
    code::publish(&root, &store, DIGEST, "origin").unwrap();
    assert!(offered(&store, DIGEST).is_some());
    fetch(&entry, &store, DIGEST, &accept).unwrap();
    assert_eq!(fs::read_to_string(binary(&entry)).unwrap(), "offered");
    assert_eq!(installed_digest(&entry).as_deref(), Some(DIGEST));
    fs::write(offered(&store, DIGEST).unwrap(), "tampered").unwrap();
    assert!(offered(&store, DIGEST).is_none());
    assert_eq!(fetch(&temp("entry"), &store, DIGEST, &accept), Err(None));
}

#[test]
fn only_a_binary_that_a_sealed_snapshot_of_the_store_holds_is_sealed() {
    let (store, root, scratch) = (temp("store"), temp("root"), temp("source"));
    let source = program(&scratch, "sealed binary");
    assert!(!sealed(&store, &sha256_hex(b"sealed binary")).unwrap(), "an empty store seals nothing");
    code::seal(&root, "m", DIGEST, &[(snapshot_name(&target()), source)], 1).unwrap();
    code::publish(&root, &store, DIGEST, "origin").unwrap();
    assert!(sealed(&store, &sha256_hex(b"sealed binary")).unwrap());
    assert!(!sealed(&store, &sha256_hex(b"a build made on the machine")).unwrap(), "g1-m01 d9059310ae1f ran a binary the store never sealed");
    assert!(!code::store_holds(&store, None, "bin/other", &sha256_hex(b"sealed binary")).unwrap(), "the path of the seal counts too");
}

#[test]
fn the_seal_look_follows_the_shared_vectors_and_never_takes_an_unreadable_seal_for_an_answer() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔏️seal-look.json")).unwrap();
    let binary = sha256_hex(b"the running binary");
    for case in fixture["cases"].as_array().unwrap() {
        let store = temp("look");
        for (digest, seal) in case["snapshots"].as_object().unwrap() {
            let folder = code::store_directory(&store).join(digest);
            fs::create_dir_all(&folder).unwrap();
            let closed = |sha256: &str| json!({"version": 1, "digest": digest, "createdMs": 1, "moduleRoot": "m", "files": [{"path": "bin/repo", "bytes": 1, "sha256": sha256, "executable": true}]}).to_string();
            match seal.as_str().unwrap() {
                "holds" => fs::write(folder.join("sealed.json"), closed(&binary)).unwrap(),
                "other" => fs::write(folder.join("sealed.json"), closed(&sha256_hex(b"another binary"))).unwrap(),
                "broken" => fs::write(folder.join("sealed.json"), "{").unwrap(),
                "unreadable" => fs::create_dir(folder.join("sealed.json")).unwrap(),
                _ => {}
            }
        }
        let look = match code::store_holds(&store, case["named"].as_str(), "bin/repo", &binary) { Ok(true) => "sealed", Ok(false) => "unsealed", Err(_) => "unreadable" };
        assert_eq!(look, case["look"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn the_toolchain_build_runs_the_declared_command_and_names_its_output() {
    let (entry, worktree) = (temp("entry"), temp("worktree"));
    assert!(build(&entry, &worktree, &|| false).is_err());
    fs::create_dir_all(directory(&entry)).unwrap();
    let script = if cfg!(windows) { json!(["cmd", "/C", "echo built> out.bin"]) } else { json!(["sh", "-c", "printf built > out.bin"]) };
    fs::write(directory(&entry).join("build.json"), json!({"command": script, "output": "out.bin"}).to_string()).unwrap();
    let output = build(&entry, &worktree, &|| false).unwrap();
    assert_eq!(output, worktree.join("out.bin"));
    fs::write(directory(&entry).join("build.json"), json!({"command": ["sh", "-c", "exit 3"], "output": "out.bin"}).to_string()).unwrap();
    assert!(build(&entry, &worktree, &|| false).is_err());
    fs::write(directory(&entry).join("build.json"), json!({"command": ["sh", "-c", "sleep 30"], "output": "out.bin"}).to_string()).unwrap();
    assert_eq!(build(&entry, &worktree, &|| true), Err("build cancelled".to_owned()));
}
