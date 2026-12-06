use super::*;
use std::fs;

struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Self {
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        fs::create_dir_all(&parent).unwrap();
        let path = parent.canonicalize().unwrap().join(format!("ledger-{label}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn rejects_unknown_directories_without_mutating_them() {
    let scratch = Scratch::new("unknown");
    let root = &scratch.0;
    let result = LedgerTransaction::initialize(&root);
    let count = fs::read_dir(&root).unwrap().count();
    assert!(result.is_err());
    assert_eq!(count, 0);
}

#[test]
fn preserves_other_owners_and_completes_the_queue_to_grant_transition() {
    use serde_json::Value;
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("transition");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let waiter = serde_json::to_vec(&case["waiter"]).unwrap();
    let grant = serde_json::to_vec(&case["grant"]).unwrap();
    let queue_file = root.join("queue").join(case["queueFile"].as_str().unwrap());
    let grant_file = root.join("grants").join(case["grantFile"].as_str().unwrap());
    let format_file = root.join("grants").join(case["formatFile"].as_str().unwrap());
    let mut broken = case["waiter"].clone();
    broken["request"]["preferredJobs"] = "two".into();
    assert!(tx.enqueue(&serde_json::to_vec(&broken).unwrap()).is_err());
    let mut invalid_grant = case["grant"].clone();
    invalid_grant["cpu"] = (-1).into();
    assert!(tx.write_grant("test_job-1", &serde_json::to_vec(&invalid_grant).unwrap()).is_err());
    assert!(!grant_file.exists() && !format_file.exists() && !queue_file.exists());
    tx.enqueue(&waiter).unwrap();
    tx.enqueue(&waiter).unwrap();
    assert_eq!(fs::read(&queue_file).unwrap(), waiter);
    let mut other = case["waiter"].clone();
    other["pid"] = 124.into();
    let other = serde_json::to_vec(&other).unwrap();
    assert!(tx.enqueue(&other).is_err());
    assert!(!tx.withdraw(&other).unwrap());
    let mut changed_request = case["waiter"].clone();
    changed_request["request"]["fixedMegabytes"] = 72.into();
    assert!(!tx.withdraw(&serde_json::to_vec(&changed_request).unwrap()).unwrap());
    let mut wrong_operation = case["grant"].clone();
    wrong_operation["operation"] = "another".into();
    assert!(tx.admit(&waiter, &serde_json::to_vec(&wrong_operation).unwrap()).is_err());
    let mut early_grant = case["grant"].clone();
    early_grant["admittedAtMs"] = 999.into();
    assert!(tx.admit(&waiter, &serde_json::to_vec(&early_grant).unwrap()).is_err());
    assert!(tx.admit(&other, &grant).is_err());
    assert!(!grant_file.exists());
    tx.admit(&waiter, &grant).unwrap();
    tx.admit(&waiter, &grant).unwrap();
    assert!(!queue_file.exists());
    assert_eq!(fs::read(&grant_file).unwrap(), grant);
    let amount = |mb: &Value, revision: &Value| {
        let mut row = case["grant"].clone();
        row["reservedMegabytes"] = mb.clone();
        row["revision"] = revision.clone();
        serde_json::to_vec(&row).unwrap()
    };
    assert!(tx.revise_grant(&grant, &amount(&128.into(), &3.into())).is_err());
    for change in case["grantChanges"].as_array().unwrap() {
        assert_eq!(tx.revise_grant(&amount(&change["base"], &change["fromRevision"]), &amount(&change["want"], &change["revision"])).unwrap(), change["accepted"]);
        let stored: Value = serde_json::from_slice(&fs::read(&grant_file).unwrap()).unwrap();
        assert_eq!(stored["reservedMegabytes"], change["stored"]);
        assert_eq!(stored["revision"], change["storedRevision"]);
    }
    let mut successor = case["grant"].clone();
    successor["admittedAtMs"] = 1500.into();
    let successor = serde_json::to_vec(&successor).unwrap();
    assert!(tx.revise_grant(&grant, &successor).is_err());
    assert!(!tx.retire(&successor).unwrap());
    assert!(tx.retire(&grant).unwrap());
    assert!(!grant_file.exists() && !format_file.exists());
    assert!(!tx.retire(&grant).unwrap());

}

#[test]
fn locked_roster_matches_neutral_states() {
    use serde_json::{json, to_vec, Value};
    let cases: Vec<Value> = serde_json::from_str(include_str!("roster.json")).unwrap();
    let data: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    for case in cases {
        let state = case["state"].as_str().unwrap();
        let scratch = Scratch::new(state);
        let root = scratch.0.join("gate");
        LedgerTransaction::initialize(&root).unwrap();
        let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
        let waiter = to_vec(&data["waiter"]).unwrap();
        let grant = to_vec(&data["grant"]).unwrap();
        if !matches!(state, "empty" | "cancelled") { tx.enqueue(&waiter).unwrap(); }
        match state {
            "published" | "other-waiter" => {
                let mut row = data["grant"].clone();
                if state == "other-waiter" { row["pid"] = json!(321); }
                tx.write_grant("test_job-1", &to_vec(&row).unwrap()).unwrap();
            }
            "admitted" | "bad-format" => {
                tx.admit(&waiter, &grant).unwrap();
                if state == "bad-format" { fs::write(root.join("grants/test_job-1.format"), b"{}").unwrap(); }
            }
            "duplicate-id" => {
                let mut later = data["waiter"].clone();
                later["arrivedAtMs"] = json!(2000);
                assert!(tx.enqueue(&to_vec(&later).unwrap()).is_err());
                fs::write(root.join("queue/000000000002000-test_job-1.json"), to_vec(&later).unwrap()).unwrap();
            }
            "wrong-name" => { fs::write(root.join("queue/misnamed.json"), &waiter).unwrap(); }
            _ => {}
        }
        let result = tx.roster(&|| state == "cancelled");
        if case["error"] == true { assert!(result.is_err(), "{state}"); }
        else {
            let roster = result.unwrap();
            assert_eq!(roster.grants.len(), case["grants"].as_u64().unwrap() as usize, "{state}");
            assert_eq!(roster.waiters.len(), case["waiters"].as_u64().unwrap() as usize, "{state}");
        }
    }
}

#[test]
fn protocol_detection_is_read_only_and_rejects_a_damaged_native_store() {
    let scratch=Scratch::new("recognition");
    let root=scratch.0.join("gate");
    assert!(!LedgerTransaction::recognizes(&root).unwrap());
    assert!(!root.exists());
    fs::create_dir(&root).unwrap();
    assert!(!LedgerTransaction::recognizes(&root).unwrap());
    assert_eq!(fs::read_dir(&root).unwrap().count(),0);
    fs::write(root.join(&LAYOUT.protocol),b"unrecognized").unwrap();
    assert!(LedgerTransaction::recognizes(&root).is_err());
    fs::remove_file(root.join(&LAYOUT.protocol)).unwrap();
    fs::write(root.join(&LAYOUT.lock),b"").unwrap();
    assert!(LedgerTransaction::recognizes(&root).is_err());
    fs::remove_file(root.join(&LAYOUT.lock)).unwrap();
    fs::remove_dir(root.clone()).unwrap();
    LedgerTransaction::initialize(&root).unwrap();
    let _held=LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    assert!(LedgerTransaction::recognizes(&root).unwrap());
    fs::create_dir(root.join("lock")).unwrap();
    assert!(LedgerTransaction::recognizes(&root).is_err());
    assert!(root.join("lock").is_dir());
}

#[test]
fn declared_need_tracks_the_largest_request_only_for_an_existing_grant() {
    let case: Value=serde_json::from_str(include_str!("need.json")).unwrap();
    let fixture: Value=serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch=Scratch::new("declared-need");
    let root=scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let mut tx=LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let row=&fixture["grant"];
    let id=row["id"].as_str().unwrap();
    let bytes=serde_json::to_vec(row).unwrap();
    let suffix=HOST_SCHEMA["definitions"]["Protocol"]["const"]["needSuffix"].as_str().unwrap();
    let sidecar=root.join("grants").join(format!("{id}{suffix}"));
    assert!(!tx.declare_need(id,64).unwrap());
    tx.write_grant(id,&bytes).unwrap();
    for (index,value) in case["declarations"].as_array().unwrap().iter().enumerate() {
        assert!(tx.declare_need(id,value.as_u64().unwrap()).unwrap());
        assert_eq!(fs::read_to_string(&sidecar).unwrap(),case["maximumAfterEach"][index].to_string());
    }
    for value in case["invalid"].as_array().unwrap() {
        assert!(tx.declare_need(id,value.as_u64().unwrap()).is_err());
    }
    assert!(tx.retire(&bytes).unwrap());
    assert!(!sidecar.exists());
    assert!(!tx.declare_need(id,1024).unwrap());
}

#[test]
fn phase_marks_follow_the_current_grant_and_preserve_order() {
    let fixture:Value=serde_json::from_str(include_str!("transitions.json")).unwrap();
    let corpus:Value=serde_json::from_str(include_str!("phase-marks.json")).unwrap();
    let scratch=Scratch::new("phase-marks");
    let root=scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let mut tx=LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let grant=&fixture["grant"];
    let id=grant["id"].as_str().unwrap();
    let bytes=serde_json::to_vec(grant).unwrap();
    assert!(!tx.mark_phase(id,"plan",0).unwrap());
    tx.write_grant(id,&bytes).unwrap();
    for pair in corpus["marks"].as_array().unwrap() {
        assert!(tx.mark_phase(id,pair[0].as_str().unwrap(),pair[1].as_u64().unwrap()).unwrap());
    }
    for pair in corpus["invalid"].as_array().unwrap() {
        assert!(tx.mark_phase(id,pair[0].as_str().unwrap(),pair[1].as_u64().unwrap()).is_err());
    }
    let actual:Vec<_>=tx.read_phase_marks(id).unwrap().into_iter().map(|mark|serde_json::json!([mark.phase,mark.at_ms])).collect();
    assert_eq!(Value::Array(actual),corpus["marks"]);
    assert!(tx.retire(&bytes).unwrap());
    assert!(!tx.mark_phase(id,"execution",999).unwrap());
    assert_eq!(fs::read_dir(root.join("grants")).unwrap().count(),0);
}

#[test]
fn stray_grant_files_follow_the_shared_vector() {
    let fixture:Value=serde_json::from_str(include_str!("../../🧪️tests/🧹️stray-grant-files/🔣️.json")).unwrap();
    let ages=fixture["files"].as_object().unwrap();
    let names:Vec<String>=ages.keys().cloned().collect();
    let strays=super::rows::stray_names(&names,&|name|ages[name].as_u64(),fixture["graceMilliseconds"].as_u64().unwrap());
    let expected:Vec<String>=fixture["expected"].as_array().unwrap().iter().map(|name|name.as_str().unwrap().to_owned()).collect();
    assert_eq!(strays,expected);
}
