use semio_framework_replica_engine::{Replica, Settings};
use semio_framework_replica_join_verbs::adopt::steps::{adopt, Options};
use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Event, Operation}, hlc};
use std::{cell::Cell, fs, path::PathBuf, rc::Rc, time::{SystemTime, UNIX_EPOCH}};

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("sandbox"));
    let tree = root.join("tree");
    let store = root.join("store");
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let folded = semio_framework_replica_operations::fold_store(&store, &now, &|| false, &mut |_, _| {}).unwrap();
    assert!(!folded.incomplete);
    let before = match &folded.manifest["example.txt"].operation { Operation::Put { sha256, .. } => sha256.clone(), _ => panic!("expected file") };
    let source = root.join("concurrent-content");
    fs::write(&source, "concurrent fleet version\n").unwrap();
    let stored = store_blob(&store, "g1-server", &source, StoreOptions::plain(&|| false)).unwrap();
    let stamp = format!("{:013}-000000-g1-server", now().saturating_sub(1000));
    assert!(stamp > folded.hlc);
    let event = Event { hlc: stamp, path: "example.txt".into(), operation: Operation::Put { sha256: stored.sha256.clone(), bytes: stored.bytes, executable: false }, base: Some(before.clone()), kind: None };
    let settings = Settings { worktree: tree, store: store.clone(), origin: "g1-m20".into(), group: "g1".into(), key: Some("fixture".into()), modeless: false, now: Rc::new(now), kill: None };
    let mut replica = Replica::open(settings).unwrap();
    replica.clock = hlc::merge(replica.clock, &folded.hlc, now()).unwrap();
    replica.manifest = folded.manifest;
    replica.cursors = folded.cursors;
    let injected = Cell::new(false);
    let fault = |step: &str| { if step == "planned" && !injected.replace(true) { append_events(&store, "g1-server", std::slice::from_ref(&event), &mut |_| {}, &|| false).unwrap(); } false };
    let done = adopt(&mut replica, &Options { force: true, sample: 10, fault: &fault }, &|| false).unwrap().unwrap();
    assert!(injected.get());
    assert_eq!(done.report["counts"]["edit"].as_u64(), Some(1));
    let after = semio_framework_replica_operations::fold_store(&store, &now, &|| false, &mut |_, _| {}).unwrap();
    assert!(!after.incomplete);
    let final_sha = match &after.manifest["example.txt"].operation { Operation::Put { sha256, .. } => sha256.clone(), _ => panic!("expected file") };
    println!("before\t{before}\nconcurrent\t{}\nafter\t{final_sha}\nreport\t{}", stored.sha256, done.report);
}
