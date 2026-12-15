use super::{adopt_in, plan_only, settings};
use semio_framework_repo_cli_replica_verbs::{identity::Identity, Context, Voice};
use semio_framework_replica_journal::{append::append_events, blob::{store_blob, StoreOptions}, event::{Entry, Event, Operation}, snapshot::write_snapshot};
use semio_framework_replica_engine::Replica;
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap}, fs};

#[test]
fn adoption_plan_loads_compacted_snapshot() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-adopt-snapshot-{}", std::process::id()));
    let worktree = root.join("worktree");
    let store = root.join("store");
    fs::create_dir_all(&worktree).unwrap();
    fs::create_dir_all(store.join("v1")).unwrap();
    fs::write(worktree.join(fixture["path"].as_str().unwrap()), fixture["content"].as_str().unwrap()).unwrap();
    let hlc = fixture["hlc"].as_str().unwrap();
    let entry = Entry { hlc: hlc.into(), operation: Operation::Put { sha256: fixture["sha256"].as_str().unwrap().into(), bytes: fixture["content"].as_str().unwrap().len() as u64, executable: false } };
    let manifest = HashMap::from([(fixture["path"].as_str().unwrap().to_owned(), entry)]);
    write_snapshot(&store, "g1-server", hlc, &manifest, &BTreeMap::new(), &|| false).unwrap();
    let identity = Identity { worktree, store, origin: "g1-m20".into(), group: "g1".into(), key: "test".into() };
    let plan = plan_only(&identity, 1, &|| false).unwrap();
    assert_eq!(plan["counts"]["same"], fixture["same"]);
    assert_eq!(plan["counts"]["publish"], fixture["publish"]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn adoption_refuses_an_empty_store() {
    let root = std::env::temp_dir().join(format!("semio-adopt-empty-{}", std::process::id()));
    let worktree = root.join("worktree");
    let store = root.join("store");
    fs::create_dir_all(&worktree).unwrap();
    fs::create_dir_all(store.join("v1")).unwrap();
    let identity = Identity { worktree, store, origin: "g1-m20".into(), group: "g1".into(), key: "test".into() };
    assert!(plan_only(&identity, 1, &|| false).unwrap_err().contains("empty or incomplete"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn adoption_applies_a_compacted_snapshot_without_republishing_matching_files() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-adopt-apply-{}", std::process::id()));
    let worktree = root.join("worktree");
    let store = root.join("store");
    fs::create_dir_all(&worktree).unwrap();
    fs::create_dir_all(store.join("v1")).unwrap();
    fs::write(worktree.join(fixture["path"].as_str().unwrap()), fixture["content"].as_str().unwrap()).unwrap();
    let hlc = fixture["hlc"].as_str().unwrap();
    let entry = Entry { hlc: hlc.into(), operation: Operation::Put { sha256: fixture["sha256"].as_str().unwrap().into(), bytes: fixture["content"].as_str().unwrap().len() as u64, executable: false } };
    let manifest = HashMap::from([(fixture["path"].as_str().unwrap().to_owned(), entry)]);
    write_snapshot(&store, "g1-server", hlc, &manifest, &BTreeMap::new(), &|| false).unwrap();
    let identity = Identity { worktree: worktree.clone(), store, origin: "g1-m20".into(), group: "g1".into(), key: "test".into() };
    let mut write = |_: &str| {};
    let mut notice = |_: &str| {};
    let mut context = Context { root: worktree, environment: &|_| None, cancelled: &|| false, write: &mut write, notice: &mut notice };
    let (plan, report, queued) = adopt_in(&mut context, &Voice { languages: vec!["en"] }, &identity, false, 1).unwrap().unwrap();
    assert_eq!(plan["counts"]["same"], fixture["same"]);
    assert_eq!(report["counts"]["publish"], fixture["publish"]);
    assert_eq!(queued, 0, "report: {report}");
    assert!(!identity.store.join("v1/origins/g1-m20/head.json").exists());
    let next = &fixture["next"];
    let source = root.join("next");
    fs::write(&source, next["content"].as_str().unwrap()).unwrap();
    let stored = store_blob(&identity.store, "g1-server", &source, StoreOptions::plain(&|| false)).unwrap();
    assert_eq!(stored.sha256, next["sha256"].as_str().unwrap());
    let event = Event { hlc: next["hlc"].as_str().unwrap().into(), path: fixture["path"].as_str().unwrap().into(), operation: Operation::Put { sha256: stored.sha256.clone(), bytes: stored.bytes, executable: false }, base: Some(fixture["sha256"].as_str().unwrap().into()), kind: None };
    append_events(&identity.store, "g1-server", &[event], &mut |_| {}, &|| false).unwrap();
    let replica = Replica::open(settings(&identity)).unwrap();
    assert!(matches!(&replica.manifest[fixture["path"].as_str().unwrap()].operation, Operation::Put { sha256, .. } if sha256 == &stored.sha256));
    assert!(replica.queue.contains(fixture["path"].as_str().unwrap()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires an explicitly supplied read-only fleet store and worktree"]
fn adoption_plan_against_fleet() {
    let identity = Identity {
        worktree: std::env::var_os("SEMIO_ADOPT_VERIFY_WORKTREE").expect("SEMIO_ADOPT_VERIFY_WORKTREE").into(),
        store: std::env::var_os("SEMIO_ADOPT_VERIFY_STORE").expect("SEMIO_ADOPT_VERIFY_STORE").into(),
        origin: "verification".into(), group: "verification".into(), key: "test".into(),
    };
    let plan = plan_only(&identity, 10, &|| false).unwrap();
    let decisions: Vec<&Value> = plan["decisions"].as_array().unwrap().iter().filter(|row| row["category"] == "conflict" || row["category"] == "edit").collect();
    println!("{}", serde_json::json!({"counts": plan["counts"], "git": plan["git"], "evidence": plan["evidence"], "samples": plan["samples"], "decisions": decisions}));
    assert!(plan["counts"]["publish"].as_u64().unwrap() + plan["counts"]["edit"].as_u64().unwrap() <= 1000);
    assert!(plan["counts"]["conflict"].as_u64().unwrap() <= 50);
}

