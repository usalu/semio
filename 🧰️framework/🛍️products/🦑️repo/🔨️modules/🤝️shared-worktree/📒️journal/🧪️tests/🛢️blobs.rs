//! 🧪️ Runs the golden blob store written by the TypeScript client (`🧫️fixtures/golden-blobs.json`): the blob tree, the snapshot text, the newest-snapshot choice, the streaming member reader on malformed and chunked documents, the staging reclaim and the tombstone horizon; plus the copy, verify, repair and cancellation cases that only the Rust client runs.

use super::{blob::{blob_path, chmod_file_only, copy_hashed, copy_verified, repair_blob, store_blob, touch_blob, write_blob, CopyOptions, Repair, StoreOptions, Stored, Sync, LARGE_BLOB_BYTES}, event::{Cursor, Entry}, reclaim::{reclaim_staging, Reclaimed}, snapshot::{expired_horizon, expired_tombstone, read_newest_snapshot, stream_members, write_snapshot}, store::store_paths, Error};
use serde_json::Value;
use std::{cell::Cell, collections::{BTreeMap, HashSet}, fs, path::{Path, PathBuf}};

fn golden() -> Value { serde_json::from_str(include_str!("🧫️fixtures/golden-blobs.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!("replica-blobs-{name}-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn never() -> bool { false }

fn unhex(text: &str) -> Vec<u8> { (0..text.len() / 2).map(|index| u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).unwrap()).collect() }

fn tree(root: &Path, base: &Path, into: &mut BTreeMap<String, String>) {
    for item in fs::read_dir(base).unwrap().filter_map(Result::ok) {
        if item.file_type().unwrap().is_dir() { tree(root, &item.path(), into); } else { into.insert(item.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), semio_framework_hash::hex_lower(&fs::read(item.path()).unwrap())); }
    }
}

fn entries(value: &Value) -> BTreeMap<String, Entry> { value.as_object().unwrap().iter().map(|(path, entry)| (path.clone(), Entry::from_value(entry).unwrap())).collect() }

fn cursors(value: &Value) -> BTreeMap<String, Cursor> { value.as_object().unwrap().iter().map(|(origin, cursor)| (origin.clone(), Cursor { segment: cursor["segment"].as_u64().unwrap(), bytes: cursor["bytes"].as_u64().unwrap() })).collect() }

#[test]
fn the_blob_tree_of_the_typescript_client_is_reproduced_byte_for_byte() {
    let (golden, store) = (golden(), scratch("tree"));
    let origin = golden["origin"].as_str().unwrap();
    for (index, row) in golden["stored"].as_array().unwrap().iter().enumerate() {
        let source = store.join(format!("source-{index}"));
        fs::write(&source, unhex(row["content"].as_str().unwrap())).unwrap();
        let outcome = store_blob(&store.join("store"), origin, &source, StoreOptions::plain(&never)).unwrap();
        assert_eq!(outcome, Stored { sha256: row["sha256"].as_str().unwrap().to_owned(), bytes: row["bytes"].as_u64().unwrap(), stable: true, created: true });
    }
    let again = store.join("again");
    fs::write(&again, "hello").unwrap();
    assert!(!store_blob(&store.join("store"), origin, &again, StoreOptions::plain(&never)).unwrap().created);
    let mut found = BTreeMap::new();
    tree(&store.join("store"), &store.join("store"), &mut found);
    let wanted: BTreeMap<String, String> = golden["blobs"].as_object().unwrap().iter().map(|(name, content)| (name.clone(), content.as_str().unwrap().to_owned())).collect();
    assert_eq!(found, wanted);
    assert!(fs::read_dir(store_paths(&store.join("store")).tmp).unwrap().next().is_none());
    let _ = fs::remove_dir_all(store);
}

#[test]
fn the_snapshot_text_is_the_golden_text_and_the_newest_snapshot_is_chosen_past_a_broken_one() {
    let (golden, root) = (golden(), scratch("snapshot"));
    let (snapshot, store) = (&golden["snapshot"], root.join("store"));
    let origin = golden["origin"].as_str().unwrap();
    let file = write_snapshot(&store, origin, snapshot["hlc"].as_str().unwrap(), &entries(&snapshot["manifest"]), &cursors(&snapshot["cursors"]), &never).unwrap();
    assert_eq!(file.strip_prefix(&store).unwrap().to_string_lossy().replace('\\', "/"), snapshot["name"].as_str().unwrap());
    assert_eq!(fs::read_to_string(&file).unwrap(), snapshot["text"].as_str().unwrap());
    let only: BTreeMap<String, Entry> = entries(&snapshot["manifest"]).into_iter().filter(|(path, _)| path == "a.txt").collect();
    write_snapshot(&store, origin, snapshot["older"].as_str().unwrap(), &only, &BTreeMap::new(), &never).unwrap();
    let broken = store_paths(&store).snapshots.join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("1790086400000-000000-broken.json"), "{not json").unwrap();
    let newest = read_newest_snapshot(&store, None, &BTreeMap::<String, Entry>::new, &never).unwrap().unwrap();
    assert_eq!((newest.hlc.as_str(), newest.manifest.len() as u64), (snapshot["newest"]["hlc"].as_str().unwrap(), snapshot["newest"]["size"].as_u64().unwrap()));
    assert_eq!(newest.cursors, cursors(&snapshot["newest"]["cursors"]));
    assert_eq!(read_newest_snapshot(&store, Some("nobody"), &BTreeMap::<String, Entry>::new, &never).unwrap().map(|found| found.hlc), None);
    assert!(write_snapshot(&store, "Bad Origin", snapshot["hlc"].as_str().unwrap(), &only, &BTreeMap::new(), &never).is_err());
    assert!(matches!(write_snapshot(&store, origin, snapshot["hlc"].as_str().unwrap(), &only, &BTreeMap::new(), &|| true), Err(Error::Cancelled)));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_streaming_reader_gives_the_trace_of_the_oracle_for_every_chunk_size_and_refuses_malformed_documents() {
    let root = scratch("stream");
    for (index, case) in golden()["streams"].as_array().unwrap().iter().enumerate() {
        let file = root.join(format!("d{index}"));
        fs::write(&file, case["document"].as_str().unwrap()).unwrap();
        let (mut trace, mut opened) = (Vec::<Value>::new(), Vec::<String>::new());
        let outcome = stream_members(&file, &HashSet::from(["manifest"]), &mut |outer, inner, text| trace.push(serde_json::json!([outer, inner, text])), &mut |outer| opened.push(outer.to_owned()), case["chunk"].as_u64().unwrap() as usize, &never);
        assert_eq!(outcome.is_err(), case["failed"].as_bool().unwrap(), "{} chunk {}", case["document"], case["chunk"]);
        if !case["failed"].as_bool().unwrap() { assert_eq!((trace, opened), (case["trace"].as_array().unwrap().clone(), case["opened"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>()), "{} chunk {}", case["document"], case["chunk"]); }
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_staging_reclaim_removes_dead_leftovers_and_old_files_and_keeps_placeholders() {
    let (golden, root) = (golden(), scratch("reclaim"));
    let (staging, store) = (&golden["staging"], root.join("store"));
    let tmp = store_paths(&store).tmp;
    assert_eq!(reclaim_staging(&store, Some("alpha"), None, 0), Reclaimed::default());
    fs::create_dir_all(&tmp).unwrap();
    for name in staging["names"].as_array().unwrap() { fs::write(tmp.join(name.as_str().unwrap()), if name == "old-file" { "1234567" } else { "1" }).unwrap(); }
    let listing = || { let mut names: Vec<String> = fs::read_dir(&tmp).unwrap().map(|item| item.unwrap().file_name().to_string_lossy().into_owned()).collect(); names.sort(); names };
    let expect = |value: &Value| Reclaimed { files: value["files"].as_u64().unwrap(), bytes: value["bytes"].as_u64().unwrap() };
    assert_eq!(reclaim_staging(&store, Some("alpha"), None, staging["now"].as_u64().unwrap()), expect(&staging["own"]));
    assert_eq!(listing(), staging["left"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>());
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 + staging["aheadMilliseconds"].as_u64().unwrap();
    assert_eq!(reclaim_staging(&store, None, staging["olderThanMilliseconds"].as_u64(), now), expect(&staging["old"]));
    assert_eq!(listing(), staging["leftAfterOld"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn staging_reclamation_preserves_displaced_origin_files() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🛡️displaced-staging.json")).unwrap();
    let root = scratch("displaced");
    let store = root.join("store");
    let tmp = store_paths(&store).tmp;
    fs::create_dir_all(&tmp).unwrap();
    for name in fixture["files"].as_array().unwrap() { fs::write(tmp.join(name.as_str().unwrap()), "x").unwrap(); }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 + 3_600_000;
    let removed = fixture["removed"].as_u64().unwrap();
    assert_eq!(reclaim_staging(&store, None, Some(1), now), Reclaimed { files: removed, bytes: removed });
    let mut names: Vec<_> = fs::read_dir(tmp).unwrap().map(|item| item.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, fixture["kept"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_tombstone_horizon_vectors_hold() {
    let golden = golden();
    for row in golden["horizon"].as_array().unwrap() { assert_eq!(expired_tombstone(&Entry::from_value(&row["entry"]).unwrap(), row["snapshot"].as_str().unwrap()).unwrap(), row["expired"].as_bool().unwrap(), "{}", row["entry"]); }
    for row in golden["horizons"].as_array().unwrap() { assert_eq!(expired_horizon(row["entry"].as_str().unwrap(), row["snapshot"].as_str().unwrap()).unwrap(), row["expired"].as_bool().unwrap()); }
}

#[test]
fn copies_are_hashed_verified_cancellable_and_leave_nothing_behind_on_failure() {
    let root = scratch("copy");
    let (source, target) = (root.join("source"), root.join("target"));
    fs::write(&source, "hello").unwrap();
    let copied = copy_hashed(&source, &target, &mut CopyOptions::plain(&never)).unwrap();
    assert_eq!((copied.sha256.as_str(), copied.bytes, copied.stable), ("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", 5, true));
    assert_eq!(fs::read(&target).unwrap(), b"hello");
    assert!(copy_hashed(&source, &target, &mut CopyOptions::plain(&never)).is_err());
    fs::remove_file(&target).unwrap();
    assert!(copy_verified(&source, &target, &"0".repeat(64), &mut CopyOptions::plain(&never)).unwrap() == false && !target.exists());
    assert!(copy_verified(&source, &target, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", &mut CopyOptions::plain(&never)).unwrap() && target.exists());
    fs::remove_file(&target).unwrap();
    let asked = Cell::new(Vec::<String>::new());
    let mut decide = |hash: &str| { let mut seen = asked.take(); seen.push(hash.to_owned()); asked.set(seen); false };
    copy_hashed(&source, &target, &mut CopyOptions { sync: Sync::Decide(&mut decide), ..CopyOptions::plain(&never) }).unwrap();
    assert_eq!(asked.take().len(), 1);
    fs::remove_file(&target).unwrap();
    let missing = copy_hashed(&root.join("missing"), &target, &mut CopyOptions::plain(&never));
    assert!(matches!(missing, Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound));
    let big = root.join("big");
    fs::File::create(&big).unwrap().set_len(3 << 20).unwrap();
    let stop = Cell::new(false);
    let mut progress = |done: u64, _: u64| { if done >= 1 << 20 { stop.set(true); } };
    let cancelled = copy_hashed(&big, &target, &mut CopyOptions { progress: Some(&mut progress), ..CopyOptions::plain(&|| stop.get()) });
    assert!(matches!(cancelled, Err(Error::Cancelled)) && !target.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn writing_and_repairing_blobs_never_leaves_a_corrupt_name() {
    let (root, origin) = (scratch("repair"), "alpha");
    let (store, source) = (root.join("store"), root.join("source"));
    fs::write(&source, "hello").unwrap();
    let sha = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    assert!(write_blob(&store, origin, sha, &source, &never).unwrap());
    assert!(!write_blob(&store, origin, sha, &source, &never).unwrap());
    assert!(write_blob(&store, origin, &"1".repeat(64), &source, &never).is_err());
    let known = store_blob(&store, origin, &source, StoreOptions { known: Some(("1".repeat(64), 5)), ..StoreOptions::plain(&never) }).unwrap();
    assert!(!known.stable && !known.created);
    assert!(!blob_path(&store, &"1".repeat(64)).unwrap().exists());
    assert_eq!(repair_blob(&store, origin, sha, &source, &never).unwrap(), Repair::Intact);
    let target = blob_path(&store, sha).unwrap();
    fs::write(&target, "damaged").unwrap();
    assert_eq!(repair_blob(&store, origin, sha, &source, &never).unwrap(), Repair::Repaired);
    assert_eq!(fs::read(&target).unwrap(), b"hello");
    fs::remove_file(&target).unwrap();
    fs::write(&source, "changed").unwrap();
    assert_eq!(repair_blob(&store, origin, sha, &source, &never).unwrap(), Repair::Unstable);
    assert!(!target.exists() && fs::read_dir(store_paths(&store).tmp).unwrap().next().is_none());
    assert!(touch_blob(&root.join("nothing")) == false);
    assert!(blob_path(&store, "xyz").is_err());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_large_blob_is_cloned_or_streamed_and_a_republished_one_is_neither_staged_nor_copied() {
    let (root, origin) = (scratch("large"), "alpha");
    let (store, source) = (root.join("store"), root.join("large"));
    fs::File::create(&source).unwrap().set_len(LARGE_BLOB_BYTES).unwrap();
    let first = store_blob(&store, origin, &source, StoreOptions::plain(&never)).unwrap();
    assert!(first.created && first.stable && first.bytes == LARGE_BLOB_BYTES);
    assert_eq!(fs::metadata(blob_path(&store, &first.sha256).unwrap()).unwrap().len(), LARGE_BLOB_BYTES);
    let second = store_blob(&store, origin, &source, StoreOptions::plain(&never)).unwrap();
    assert_eq!((second.sha256.as_str(), second.created), (first.sha256.as_str(), false));
    assert!(fs::read_dir(store_paths(&store).tmp).unwrap().next().is_none());
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn a_mode_is_applied_to_a_regular_file_only_as_the_shared_vectors_say() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let vectors: Value = serde_json::from_str(include_str!("../../🔏️file-mode/🧬️vectors.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let (kind, before, mode) = (case["kind"].as_str().unwrap(), case["before"].as_u64().unwrap() as u32, case["mode"].as_u64().unwrap() as u32);
        let root = scratch("file-mode");
        let (path, target) = (root.join("subject"), if kind.starts_with("link") { root.join("subject.t") } else { root.join("subject") });
        match kind {
            "file" => { fs::write(&path, "").unwrap(); }
            "directory" => { fs::create_dir(&path).unwrap(); }
            "link-to-directory" => { fs::create_dir(&target).unwrap(); symlink(&target, &path).unwrap(); }
            "link-to-file" => { fs::write(&target, "").unwrap(); symlink(&target, &path).unwrap(); }
            _ => {}
        }
        if target.exists() { fs::set_permissions(&target, fs::Permissions::from_mode(before)).unwrap(); }
        assert_eq!(chmod_file_only(&path, mode), case["changed"].as_bool().unwrap(), "{kind}");
        let after = fs::metadata(&target).map(|info| info.permissions().mode() & 0o7777).unwrap_or(0);
        assert_eq!(after as u64, case["after"].as_u64().unwrap(), "{kind}");
        let _ = fs::set_permissions(&target, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&root);
    }
}
