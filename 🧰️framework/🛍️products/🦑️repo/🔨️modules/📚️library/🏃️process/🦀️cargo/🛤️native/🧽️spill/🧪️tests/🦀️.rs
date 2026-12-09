//! 🧪️ The spill bound and plan of the Rust owner equal the vectors of the TypeScript owner and what it removes from a real folder.

use semio_framework_repo_cargo_spill::{bound_bytes, plan, prune, Entry, Object, Options};

const MINUTE: u64 = 60_000;
fn name(index: u8) -> String { format!("{index:064x}") }
fn object(index: u8, bytes: u64, used_ms: u64) -> Object { Object { sha256: name(index), bytes, used_ms } }

#[test]
fn the_bound_is_the_least_of_the_maximum_the_share_and_what_keeps_the_volume_free() {
    let gib = 1u64 << 30;
    assert_eq!(bound_bytes(30 * gib, 0, 30 * gib), (4294967296u64).min(30 * gib * 15 / 100).min(30 * gib - 30 * gib / 10));
    assert_eq!(bound_bytes(30 * gib, 0, gib), 0);
    assert_eq!(bound_bytes(30 * gib, 30 * gib, 0), 4294967296u64.min(30 * gib * 15 / 100));
}

#[test]
fn a_plan_drops_unreferenced_objects_empty_entries_and_the_least_recently_used_entries() {
    let (now, old) = (600 * MINUTE, 480 * MINUTE);
    let objects = [object(1, 100, old), object(2, 100, old + 5), object(3, 100, old + 9), object(4, 100, old), object(5, 100, now - MINUTE)];
    let entries = [
        Entry { key: "a".into(), used_ms: old, objects: vec![name(1)] },
        Entry { key: "b".into(), used_ms: old + 1, objects: vec![name(2), name(3)] },
        Entry { key: "c".into(), used_ms: old + 2, objects: vec![name(3)] },
        Entry { key: "d".into(), used_ms: now - MINUTE, objects: vec![name(5)] },
        Entry { key: "e".into(), used_ms: old, objects: vec![name(9)] },
    ];
    let planned = plan(now, 200, &objects, &entries);
    assert_eq!(planned.entries, ["e", "a", "b"]);
    assert_eq!(planned.objects, [name(1), name(2), name(4)]);
    assert_eq!(planned.bytes, 300);
    let all = plan(now, 0, &objects, &entries);
    assert!(!all.objects.contains(&name(5)));
    assert_eq!(all.objects, [name(1), name(2), name(3), name(4)]);
}

#[test]
fn pruning_a_folder_removes_the_planned_files_and_keeps_the_waiting_entries() {
    let root = std::env::temp_dir().join(format!("spill-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let folder = semio_framework_repo_cargo_spill::directory(&root);
    std::fs::create_dir_all(folder.join("entries")).unwrap();
    std::fs::write(folder.join(name(1)), vec![0u8; 100]).unwrap();
    std::fs::write(folder.join(name(2)), vec![0u8; 100]).unwrap();
    std::fs::write(folder.join("entries/a.json"), format!("{{\"outputs\":[{{\"sha256\":\"{}\"}}]}}", name(1))).unwrap();
    std::fs::write(folder.join("entries/b.json"), format!("{{\"outputs\":[{{\"sha256\":\"{}\"}}]}}", name(2))).unwrap();
    let keep = std::collections::HashSet::from(["b".to_owned()]);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 + 24 * 60 * MINUTE;
    let done = prune(&root, &Options { now_ms: now, incoming_bytes: 0, bound_bytes: Some(0), keep_keys: Some(&keep) });
    assert_eq!((done.removed_entries, done.removed_objects, done.removed_bytes), (1, 1, 100));
    assert!(!folder.join(name(1)).exists() && folder.join(name(2)).exists() && folder.join("entries/b.json").exists());
    let _ = std::fs::remove_dir_all(&root);
}
