use super::*;
use serde_json::json;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNT: AtomicU64 = AtomicU64::new(0);
fn here() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests") }
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("cas-reclaim-{name}-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn digest(seed: u8) -> String { format!("{seed:02x}").repeat(32) }
fn put(store: &Store, hash: &str, bytes: usize, age_ms: u64) -> PathBuf {
    let path = store.object_path(hash);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, vec![1u8; bytes]).unwrap();
    std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_millis(age_ms)).unwrap();
    path
}
fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 }

#[test]
fn the_verdict_answers_every_vector_and_the_python_oracle_agrees() {
    let vectors: Value = serde_json::from_slice(&std::fs::read(here().join("🧫️fixtures/judge.json")).unwrap()).unwrap();
    let mut child = Command::new("python3").arg("-I").arg(here().join("🐍️judge.py")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(vectors.to_string().as_bytes()).unwrap();
    let oracle: Value = serde_json::from_slice(&child.wait_with_output().unwrap().stdout).unwrap();
    for (index, case) in vectors["cases"].as_array().unwrap().iter().enumerate() {
        let f = &case["facts"];
        let facts = Facts { exists: f["exists"].as_bool().unwrap(), is_file: f["isFile"].as_bool().unwrap(), links: f["links"].as_u64().unwrap(), keepers: f["keepers"].as_u64().unwrap(), held: f["held"].as_bool().unwrap(), pinned: f["pinned"].as_bool().unwrap(), leased: f["leased"].as_bool().unwrap(), age_ms: f["ageMs"].as_u64().unwrap() };
        let name = format!("{:?}", judge(&facts, vectors["minimumAgeMs"].as_u64().unwrap())).to_lowercase();
        assert_eq!(json!(name), case["verdict"], "{}", case["name"]);
        assert_eq!(oracle[index], case["verdict"], "{}", case["name"]);
    }
}

#[test]
fn a_reclaim_removes_old_plain_objects_and_keeps_pinned_leased_held_young_and_linked_ones() {
    let root = scratch("reclaim");
    let store = Store::new(&root);
    let at = now();
    let old = (1..=8u8).map(digest).collect::<Vec<_>>();
    let paths: Vec<PathBuf> = old.iter().map(|hash| put(&store, hash, 100, 1_000_000)).collect();
    let (plain, pinned, leased, held, young, ledger, gone) = (&old[0], &old[1], &old[2], &old[3], digest(9), &old[5], digest(10));
    put(&store, &young, 100, 1000);
    let pid = u64::from(std::process::id());
    let start = semio_framework_process_identity::process_start(pid).unwrap_or(0);
    std::fs::create_dir_all(root.join("v1/p")).unwrap();
    std::fs::write(root.join("v1/p/holder.json"), json!({"version": 1, "holder": "holder", "pid": pid, "startMs": start, "expiresAtMs": at + 600_000, "digests": [pinned]}).to_string()).unwrap();
    std::fs::create_dir_all(root.join("v1/x")).unwrap();
    std::fs::write(root.join("v1/x/w.jsonl"), format!("{}\n{}\n", json!({"d": leased, "u": at + 600_000, "a": at}), json!({"d": "z"}))).unwrap();
    let entries = root.join("entries");
    std::fs::create_dir_all(&entries).unwrap();
    std::fs::write(entries.join("one.json"), json!({"outputs": [{"sha256": held}], "stdout": null}).to_string()).unwrap();
    std::fs::create_dir_all(root.join("v1/h")).unwrap();
    std::fs::write(root.join("v1/h/unit-cache-1.json"), json!({"version": 1, "holder": "unit-cache-1", "kind": "unit-cache", "root": entries.to_str().unwrap(), "renewedAtMs": at, "expiresAtMs": at + 600_000, "indexes": [{"directory": entries.to_str().unwrap(), "references": ["outputs.*.sha256", "stdout"]}], "evictionLog": "x"}).to_string()).unwrap();
    std::fs::hard_link(&paths[4], root.join("workspace-link")).unwrap();
    std::fs::create_dir_all(root.join("v1/l").join(&ledger[..2])).unwrap();
    std::fs::write(root.join("v1/l").join(&ledger[..2]).join("w.jsonl"), format!("{}\n", json!({"d": ledger, "t": at}))).unwrap();
    let hashes: Vec<String> = old.iter().cloned().chain([young.clone(), gone.clone(), "not-a-digest".to_owned(), plain.clone()]).collect();
    let dry = reclaim(&store, &hashes, &Options { now_ms: at, dry_run: true, cancelled: &|| false });
    assert!(paths.iter().all(|path| path.exists()));
    let done = reclaim(&store, &hashes, &Options { now_ms: at, dry_run: false, cancelled: &|| false });
    assert_eq!(done, Reclaim { entries: 3, bytes: 300, pinned: 1, held: 1, recent: 2, shared: 1, leased: 1, missing: 1 });
    assert_eq!(dry, done);
    assert!(!paths[0].exists() && paths[1].exists() && paths[2].exists() && paths[3].exists() && paths[4].exists() && paths[5].exists());
    assert!(!paths[6].exists() && !paths[7].exists());
    assert_eq!(reclaim(&store, &hashes, &Options { now_ms: at, dry_run: false, cancelled: &|| true }), Reclaim::default());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_host_root_is_the_named_root_the_local_app_data_one_or_the_cache_of_the_home() {
    let home = Path::new("/home/u");
    let env = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
    assert_eq!(Store::host_root(&env(&[("SEMIO_CAS_ROOT", "/data/cas")]), false, home), PathBuf::from("/data/cas"));
    assert_eq!(Store::host_root(&env(&[("SEMIO_CAS_ROOT", "")]), false, home), PathBuf::from("/home/u/.cache/semio/cas"));
    assert_eq!(Store::host_root(&env(&[("LOCALAPPDATA", "/local")]), true, home), PathBuf::from("/local/semio/cas"));
    assert_eq!(Store::host_root(&env(&[]), true, home), PathBuf::from("/home/u/AppData/Local/semio/cas"));
}

#[test]
fn a_watched_directory_is_read_again_only_after_it_changed() {
    let root = scratch("watched");
    let directory = root.join("v1/x");
    std::fs::create_dir_all(&directory).unwrap();
    let at = now();
    let line = |seed: u8| format!("{}\n", json!({"d": digest(seed), "u": at + 600_000, "a": at}));
    std::fs::write(directory.join("w.jsonl"), line(1)).unwrap();
    let mut leases = Watched::new(directory.clone(), || read_leases(&root));
    assert!(leases.value().contains_key(&digest(1)));
    for _ in 0..50 { assert!(!leases.fresh().contains_key(&digest(2))); }
    assert_eq!(leases.reads, 1);
    let mut file = std::fs::OpenOptions::new().append(true).open(directory.join("w.jsonl")).unwrap();
    file.write_all(line(2).as_bytes()).unwrap();
    assert!(leases.fresh().contains_key(&digest(2)));
    assert_eq!(leases.reads, 2);
    std::fs::write(directory.join("other.jsonl"), line(3)).unwrap();
    assert!(leases.fresh().contains_key(&digest(3)));
    assert_eq!(leases.reads, 3);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_reclaim_reads_an_unchanged_lease_log_once_however_many_objects_it_removes() {
    let root = scratch("once");
    let store = Store::new(&root);
    let at = now();
    std::fs::create_dir_all(root.join("v1/x")).unwrap();
    std::fs::write(root.join("v1/x/w.jsonl"), format!("{}\n", json!({"d": digest(200), "u": at + 600_000, "a": at}))).unwrap();
    let hashes: Vec<String> = (1..=40u8).map(digest).collect();
    for hash in &hashes { put(&store, hash, 10, 1_000_000); }
    let done = reclaim(&store, &hashes, &Options { now_ms: at, dry_run: false, cancelled: &|| false });
    assert_eq!(done.entries, 40);
    std::fs::remove_dir_all(&root).unwrap();
}
