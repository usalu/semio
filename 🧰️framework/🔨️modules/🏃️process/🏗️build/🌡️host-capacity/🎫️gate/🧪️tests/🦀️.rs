use super::*;
use std::{fs, time::Duration};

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
fn locked_roster_and_read_only_projection_follow_serving_and_rebuild() {
    use serde_json::json;
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("resident-ladder");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let mut row = case["grant"].clone();
    row["operation"] = "interactive-service".into();
    row["admittedAtMs"] = now().saturating_sub(10000).into();
    let id = row["id"].as_str().unwrap();
    let grants = root.join(&LAYOUT.grants);
    let sidecar_file = grants.join(format!("{id}.ladder"));
    let reader = grant_ladder::Reader::open(&grants).unwrap();
    tx.write_grant(id, &serde_json::to_vec(&row).unwrap()).unwrap();

    let serving_since = now().saturating_sub(5000);
    let sidecar = json!({"servingSinceMs": serving_since, "heavy": true});
    fs::write(&sidecar_file, serde_json::to_vec(&sidecar).unwrap()).unwrap();
    let mut resident = row.clone();
    resident["servingSinceMs"] = serving_since.into();
    resident["heavy"] = true.into();
    assert_eq!(tx.roster(&|| false).unwrap().grants, vec![resident.clone()]);
    let mut public = row.clone();
    reader.project_current(&mut public, now(), &|| false).unwrap();
    assert_eq!(public, resident);

    let mut wrong_receipt = row.clone();
    wrong_receipt["startMs"] = 42.into();
    assert!(reader.project_current(&mut wrong_receipt, now(), &|| false).is_none());
    assert!(wrong_receipt.get("servingSinceMs").is_none());

    let request = grants.join(format!("{id}.rebuild"));
    fs::write(&request, b"").unwrap();
    assert_eq!(tx.roster(&|| false).unwrap().grants, vec![resident]);
    fs::write(&sidecar_file, br#"{"heavy":true}"#).unwrap();
    fs::remove_file(&request).unwrap();
    let mut rebuilt = row.clone();
    rebuilt["heavy"] = true.into();
    assert_eq!(tx.roster(&|| false).unwrap().grants, vec![rebuilt.clone()]);
    let mut public = row.clone();
    reader.project_current(&mut public, now(), &|| false).unwrap();
    assert_eq!(public, rebuilt);
    fs::hard_link(&sidecar_file, grants.join("ladder-proof")).unwrap();
    assert_eq!(tx.roster(&|| false).unwrap().grants, vec![row.clone()]);
    let mut public = row.clone();
    assert!(reader.project_current(&mut public, now(), &|| false).is_none());
    assert_eq!(public, row);
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(grants.join(format!("{id}.json"))).unwrap()).unwrap(), row);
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

/// 🪦 The id of a process that has already ended: a reaped child of this test binary.
fn ended_pid() -> u32 {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap()).arg("--list").stdout(std::process::Stdio::null()).spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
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
            "admitted" | "bad-format" | "bad-format-ended" => {
                tx.admit(&waiter, &grant).unwrap();
                if state != "admitted" {
                    let mut row = data["grant"].clone();
                    row["pid"] = json!(if state == "bad-format" { std::process::id() } else { ended_pid() });
                    fs::write(root.join("grants/test_job-1.json"), to_vec(&row).unwrap()).unwrap();
                    fs::write(root.join("grants/test_job-1.format"), b"{}").unwrap();
                }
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
    fs::write(root.join(&LAYOUT.exclusive_protocol),b"unrecognized").unwrap();
    assert!(LedgerTransaction::recognizes(&root).is_err());
    fs::remove_file(root.join(&LAYOUT.exclusive_protocol)).unwrap();
    fs::write(root.join(&LAYOUT.exclusive_lock),b"").unwrap();
    assert!(LedgerTransaction::recognizes(&root).is_err());
    fs::remove_file(root.join(&LAYOUT.exclusive_lock)).unwrap();
    fs::remove_dir(root.clone()).unwrap();
    LedgerTransaction::initialize(&root).unwrap();
    let _held=LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    assert!(LedgerTransaction::recognizes(&root).unwrap());
    assert!(root.join(&LAYOUT.lock).is_dir());
    assert!(LedgerTransaction::try_acquire(&root).unwrap().is_none());
    drop(_held);
    assert!(!root.join(&LAYOUT.lock).exists());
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
fn a_foreign_unmarked_or_invalid_grant_row_is_isolated_for_every_caller() {
    use serde_json::Value;
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let variants: Vec<Value> = serde_json::from_str(include_str!("foreign-rows.json")).unwrap();
    let current = HOST_SCHEMA["definitions"]["Protocol"]["const"]["grantFormat"].to_string();
    let grant = serde_json::to_vec(&case["grant"]).unwrap();
    let waiter = serde_json::to_vec(&case["waiter"]).unwrap();
    let mut revised = case["grant"].clone();
    revised["revision"] = 2.into();
    let revised = serde_json::to_vec(&revised).unwrap();
    for variant in &variants {
        let scratch = Scratch::new("foreign");
        let root = scratch.0.join("gate");
        LedgerTransaction::initialize(&root).unwrap();
        let grants = root.join("grants");
        let mut other = case["grant"].clone();
        other["id"] = "other_id".into();
        match variant["row"].as_str() {
            Some("valid") => fs::write(grants.join("test_job-1.json"), &grant).unwrap(),
            Some("other_id") => fs::write(grants.join("test_job-1.json"), serde_json::to_vec(&other).unwrap()).unwrap(),
            Some(text) => fs::write(grants.join("test_job-1.json"), text).unwrap(),
            None => {}
        }
        match variant["marker"].as_str() {
            Some("current") => fs::write(grants.join("test_job-1.format"), format!("{{\"format\":{current}}}")).unwrap(),
            Some(text) => fs::write(grants.join("test_job-1.format"), text).unwrap(),
            None => {}
        }
        let name = variant["name"].as_str().unwrap();
        let expect = variant["expect"].as_str().unwrap();
        assert_eq!(LedgerTransaction::parent_grant_held(&root, "test_job-1"), expect == "held", "a child borrows only a current parent grant: {name}");
        let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
        assert!(LedgerTransaction::parent_grant_held(&root, "test_job-1"), "a busy ledger keeps the inheritance: {name}");
        assert_eq!(tx.read_grant("test_job-1").unwrap().is_some(), expect == "held", "{name}");
        assert_eq!(tx.grant_identity("test_job-1").unwrap().is_some(), expect == "held", "{name}");
        assert_eq!(tx.versioned_grant("test_job-1").unwrap(), expect == "held", "{name}");
        assert_eq!(tx.unversioned_grant("test_job-1").unwrap(), None, "{name}");
        assert_eq!(tx.grant_present("test_job-1").unwrap(), expect != "absent", "{name}");
        assert!(tx.roster(&|| false).is_ok(), "{name}");
        if expect == "held" { continue; }
        assert!(!tx.revise_grant(&grant, &revised).unwrap(), "{name}");
        assert!(!tx.declare_need("test_job-1", 10).unwrap(), "{name}");
        assert!(!tx.mark_phase("test_job-1", "plan", 0).unwrap(), "{name}");
        assert!(!tx.retire(&grant).unwrap(), "{name}");
        if expect == "isolated" {
            assert_eq!(tx.write_grant("test_job-1", &grant).unwrap_err().kind(), io::ErrorKind::AlreadyExists, "{name}");
            assert_eq!(tx.enqueue(&waiter).unwrap_err().kind(), io::ErrorKind::AlreadyExists, "{name}");
        }
    }
}

#[test]
fn a_foreign_waiter_row_is_skipped_by_the_roster() {
    use serde_json::Value;
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("foreign-waiter");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let queue = root.join("queue");
    let mut extra = case["waiter"].clone();
    extra["request"]["fromAnotherFormat"] = true.into();
    fs::write(queue.join("000000000001000-test_job-1.json"), serde_json::to_vec(&extra).unwrap()).unwrap();
    fs::write(queue.join("000000000002000-other_job-2.json"), "{not json").unwrap();
    let mut anonymous = case["waiter"].clone();
    anonymous["request"].as_object_mut().unwrap().remove("id");
    fs::write(queue.join("000000000003000-nameless.json"), serde_json::to_vec(&anonymous).unwrap()).unwrap();
    let valid = serde_json::to_vec(&case["waiter"]).unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    assert!(tx.roster(&|| false).unwrap().waiters.is_empty());
    fs::remove_file(queue.join("000000000001000-test_job-1.json")).unwrap();
    tx.enqueue(&valid).unwrap();
    assert_eq!(tx.roster(&|| false).unwrap().waiters.len(), 1);
    let own = queue.read_dir().unwrap().map(|entry| entry.unwrap().path()).find(|path| path.to_str().unwrap().contains("test_job")).unwrap();
    fs::write(queue.join("000000000009000-test_job.json"), "{not json").unwrap();
    assert!(tx.roster(&|| false).is_ok());
    fs::write(&own, "{not json").unwrap();
    assert_eq!(tx.enqueue(&valid).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
    assert!(!tx.withdraw(&valid).unwrap());
    assert!(tx.roster(&|| false).unwrap().waiters.is_empty());
}

#[test]
fn retiring_a_row_without_a_revision_or_of_a_foreign_owner_retires_nothing_and_fails_nothing() {
    use serde_json::Value;
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("retire-foreign");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let mut grant = case["grant"].clone();
    grant.as_object_mut().unwrap().remove("revision");
    assert!(!tx.retire(&serde_json::to_vec(&grant).unwrap()).unwrap());
    grant["foreign"] = serde_json::json!({"format": 7, "relation": "newer", "declared": false});
    assert!(!tx.retire(&serde_json::to_vec(&grant).unwrap()).unwrap());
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

#[test]
fn shared_writer_contends_with_the_directory_owner_wire() {
    let contract: Value = serde_json::from_str(include_str!("shared-writer.json")).unwrap();
    let scratch = Scratch::new("shared");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let lock = root.join(contract["lock"].as_str().unwrap());
    let owner = lock.join(contract["ownerFile"].as_str().unwrap());
    fs::create_dir(&lock).unwrap();
    let template = contract["owner"].as_str().unwrap();
    let live_owner = template.replacen("123", &std::process::id().to_string(), 1);
    fs::write(&owner, &live_owner).unwrap();
    assert_eq!(LedgerTransaction::try_acquire(&root).unwrap().is_some(), contract["contended"]);
    assert_eq!(fs::read_to_string(&owner).unwrap(), live_owner);
    fs::remove_dir_all(&lock).unwrap();
    let holder = LedgerTransaction::try_acquire(&root).unwrap();
    assert_eq!(holder.is_some(), contract["unlocked"]);
    assert!(owner.is_file());
    assert!(LedgerTransaction::try_acquire(&root).unwrap().is_none());
    drop(holder);
    assert!(!lock.exists());
}

#[test]
fn shared_roster_preserves_the_live_grant_while_its_upgrade_waits() {
    let contract: Value = serde_json::from_str(include_str!("shared-writer.json")).unwrap();
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("shared-upgrade");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let grant = case["grant"].clone();
    let mut active = grant.clone();
    active.as_object_mut().unwrap().remove("revision");
    let mut upgrade = case["waiter"].clone();
    upgrade["upgrade"] = true.into();
    upgrade["arrivedAtMs"] = (grant["admittedAtMs"].as_u64().unwrap() + 1).into();
    let grant_file = root.join(&LAYOUT.grants).join(case["grantFile"].as_str().unwrap());
    let format_file = root.join(&LAYOUT.grants).join(case["formatFile"].as_str().unwrap());
    let queue_file = root.join(&LAYOUT.queue).join(rows::waiter_name(&upgrade).unwrap());
    fs::write(&format_file, &LAYOUT.format).unwrap();
    fs::write(&grant_file, serde_json::to_vec(&active).unwrap()).unwrap();
    fs::write(&queue_file, serde_json::to_vec(&upgrade).unwrap()).unwrap();
    let observed = tx.roster(&|| false).unwrap();
    assert_eq!(observed.grants, vec![active.clone()]);
    assert_eq!(observed.grants[0]["reservedMegabytes"], contract["activeMegabytes"]);
    assert_eq!(observed.waiters, vec![upgrade.clone()]);
    assert!(!tx.retire(&serde_json::to_vec(&grant).unwrap()).unwrap());
    assert_eq!(tx.roster(&|| true).err().unwrap().kind(), io::ErrorKind::Interrupted);
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(grant_file).unwrap()).unwrap(), active);
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(queue_file).unwrap()).unwrap(), upgrade);
}

#[test]
fn shared_writer_peer_entry() {
    let Some(root) = std::env::var_os("SEMIO_TEST_GATE_PATH").map(PathBuf::from) else { return };
    if std::env::var_os("SEMIO_TEST_GATE_READ_ONLY").is_some() {
        println!("recognized={}", LedgerTransaction::recognizes(&root).unwrap());
        return;
    }
    let guard = LedgerTransaction::try_acquire(&root).unwrap();
    println!("writer={}", if guard.is_some() { "held" } else { "busy" });
    if guard.is_some() && std::env::var_os("SEMIO_TEST_GATE_HOLD").is_some() {
        let mut release = [0];
        std::io::Read::read_exact(&mut std::io::stdin(), &mut release).unwrap();
    }
}

fn anchor_cases() -> Value { serde_json::from_str(include_str!("../../🧪️tests/⚓️boot-anchor/reconcile.json")).unwrap() }

#[test]
fn boot_anchor_reconciliation_follows_the_shared_vector() {
    let cases = anchor_cases();
    let tolerance = cases["toleranceMilliseconds"].as_u64().unwrap();
    assert_eq!(tolerance, HOST_SCHEMA["definitions"]["Protocol"]["const"]["bootToleranceMilliseconds"].as_u64().unwrap());
    for row in cases["reconcile"].as_array().unwrap() {
        let stored = (!row["stored"].is_null()).then(|| BootAnchor { boot_at_ms: row["stored"]["bootAtMs"].as_u64().unwrap(), uptime_ms: row["stored"]["uptimeMs"].as_u64().unwrap(), boot_session: row["stored"]["bootSession"].as_str().map(str::to_owned) });
        let expected = (!row["expected"].is_null()).then(|| BootAnchor { boot_at_ms: row["expected"]["bootAtMs"].as_u64().unwrap(), uptime_ms: row["expected"]["uptimeMs"].as_u64().unwrap(), boot_session: row["expected"]["bootSession"].as_str().map(str::to_owned) });
        assert_eq!(BootAnchor::reconciled(stored, row["bootAtMs"].as_u64().unwrap(), row["uptimeMs"].as_u64().unwrap(), tolerance, row["session"].as_str()), expected, "{}", row["name"]);
    }
}

#[test]
fn a_stale_boot_anchor_is_repaired_once_under_the_writer_lock() {
    let scratch = Scratch::new("anchor");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let file = root.join(HOST_SCHEMA["definitions"]["Protocol"]["const"]["bootFile"].as_str().unwrap());
    let boot = semio_framework_process_identity::boot_epoch().unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    for stale in [&b"{\"bootAtMs\":1000000000000,\"uptimeMs\":115000}"[..], b"not json", b""] {
        fs::write(&file, stale).unwrap();
        assert!(tx.reconcile_boot(boot).unwrap());
        let stored = BootAnchor::parse(&fs::read(&file).unwrap()).unwrap();
        assert!(stored.boot_at_ms.abs_diff(boot) <= 500 && stored.uptime_ms > 0);
        assert!(!tx.reconcile_boot(boot).unwrap());
    }
    assert!(fs::read_dir(&root).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with(".ledger-")));
}

#[test]
fn a_waiter_row_is_refreshed_without_the_writer_lock_and_only_while_it_exists() {
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("touch");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let waiter = serde_json::to_vec(&case["waiter"]).unwrap();
    assert!(!LedgerTransaction::keep_waiter(&root, &waiter).unwrap());
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    tx.enqueue(&waiter).unwrap();
    let file = root.join("queue").join(case["queueFile"].as_str().unwrap());
    let old = std::time::SystemTime::now() - Duration::from_secs(3600);
    fs::OpenOptions::new().write(true).open(&file).unwrap().set_modified(old).unwrap();
    assert!(LedgerTransaction::keep_waiter(&root, &waiter).unwrap());
    assert!(fs::metadata(&file).unwrap().modified().unwrap().duration_since(old).unwrap() > Duration::from_secs(3000));
    assert_eq!(fs::read(&file).unwrap(), waiter);
    assert!(tx.withdraw(&waiter).unwrap());
    assert!(!LedgerTransaction::keep_waiter(&root, &waiter).unwrap());
}

#[test]
fn a_lock_owner_that_is_still_being_published_is_contention_and_a_stuck_one_is_a_bilingual_refusal() {
    let contract: Value = serde_json::from_str(include_str!("shared-writer.json")).unwrap();
    let scratch = Scratch::new("torn-owner");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let lock = root.join(contract["lock"].as_str().unwrap());
    let owner = lock.join(contract["ownerFile"].as_str().unwrap());
    fs::create_dir(&lock).unwrap();
    for torn in ["", "123", "123:100000"] {
        fs::write(&owner, torn).unwrap();
        assert!(LedgerTransaction::try_acquire(&root).unwrap().is_none(), "{torn:?}");
    }
    let old = std::time::SystemTime::now() - LAYOUT.owner_grace - Duration::from_secs(5);
    fs::OpenOptions::new().write(true).open(&owner).unwrap().set_modified(old).unwrap();
    let error = LedgerTransaction::try_acquire(&root).err().unwrap();
    let text = error.to_string();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(text.contains("owner") && text.contains("Besitzer"), "{text}");
}

#[test]
fn an_upgraded_grant_without_a_revision_is_carried_with_its_sidecars() {
    use serde_json::Value;
    let case: Value = serde_json::from_str(include_str!("upgraded-unversioned-grant.json")).unwrap();
    let id = case["id"].as_str().unwrap();
    let scratch = Scratch::new("upgraded");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let grants = root.join("grants");
    let current = HOST_SCHEMA["definitions"]["Protocol"]["const"]["grantFormat"].to_string();
    fs::write(grants.join(format!("{id}.json")), serde_json::to_vec(&case["row"]).unwrap()).unwrap();
    fs::write(grants.join(format!("{id}.format")), format!("{{\"format\":{current}}}")).unwrap();
    for (suffix, text) in case["sidecars"].as_object().unwrap() { fs::write(grants.join(format!("{id}.{suffix}")), text.as_str().unwrap()).unwrap(); }
    assert!(LedgerTransaction::parent_grant_held(&root, id));
    let tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    assert!(!tx.versioned_grant(id).unwrap());
    let expected = (case["expected"][0].as_u64().unwrap(), case["expected"][1].as_u64().unwrap());
    assert_eq!(tx.unversioned_grant(id).unwrap(), Some(expected));
}

#[cfg(unix)]
#[test]
fn an_owner_replaced_while_a_waiter_inspects_it_is_contention_and_a_hard_link_stays_refused() {
    let contract: Value = serde_json::from_str(include_str!("shared-writer.json")).unwrap();
    let case = &contract["replacedWhileWaiting"];
    let scratch = Scratch::new("replaced-owner");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let lock = root.join(contract["lock"].as_str().unwrap());
    let owner = lock.join(contract["ownerFile"].as_str().unwrap());
    fs::create_dir(&lock).unwrap();
    let mut finished = std::process::Command::new("true").spawn().unwrap();
    let dead = finished.id();
    finished.wait().unwrap();
    let with_pid = |template: &str, pid: u32| template.replacen("123", &pid.to_string(), 1);
    fs::write(&owner, with_pid(case["predecessor"].as_str().unwrap(), dead)).unwrap();
    let held = physical::PhysicalLock::open_existing(&owner).unwrap();
    fs::remove_file(&owner).unwrap();
    let heir = with_pid(case["successor"].as_str().unwrap(), std::process::id());
    fs::write(&owner, &heir).unwrap();
    let outcome = writer::Writer::reclaim_opened(&lock, &owner, &held);
    assert_eq!(outcome.is_ok(), case["successorContends"]);
    assert_eq!(fs::read_to_string(&owner).unwrap(), heir);
    drop(held);
    fs::remove_file(&owner).unwrap();
    fs::write(&owner, with_pid(case["predecessor"].as_str().unwrap(), dead)).unwrap();
    let held = physical::PhysicalLock::open_existing(&owner).unwrap();
    fs::hard_link(&owner, lock.join(case["hardLinkName"].as_str().unwrap())).unwrap();
    let refused = writer::Writer::reclaim_opened(&lock, &owner, &held).unwrap_err();
    assert_eq!(!physical::PhysicalLock::is_replaced(&refused) && refused.kind() == io::ErrorKind::InvalidData, case["hardLinkRefused"]);
    assert!(owner.exists());
}


#[test]
fn growth_contract_exit_matches_the_shared_fixture() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../🌱️growth-worker/🧪️tests/contract-exit.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mismatch=row["exit"].as_i64().unwrap()==i64::from(growth_protocol::contract_mismatch_exit());
        assert_eq!(mismatch,row["reason"]=="contract-mismatch");
    }
}
#[test]
fn a_live_top_mark_gives_the_roster_waiter_the_class_top_like_the_status_and_the_typescript_gate() {
    use serde_json::{json, Value};
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("top-mark");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let waiter = serde_json::to_vec(&case["waiter"]).unwrap();
    let id = case["waiter"]["request"]["id"].as_str().unwrap().to_owned();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    tx.enqueue(&waiter).unwrap();
    let priority = |tx: &LedgerTransaction| tx.roster(&|| false).unwrap().waiters[0]["request"]["priority"].clone();
    let before = priority(&tx);
    assert_ne!(before, json!("top"));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let marks = |target: &str, at: u64| serde_json::to_vec(&json!({"version": 1, "marks": [{"target": target, "atMs": at}]})).unwrap();
    fs::write(root.join("top-marks.json"), marks("another-request", now)).unwrap();
    assert_eq!(priority(&tx), before, "a mark of another target changes nothing");
    fs::write(root.join("top-marks.json"), marks(&id, now - 10 * 24 * 3_600_000)).unwrap();
    assert_eq!(priority(&tx), before, "an expired mark changes nothing");
    fs::write(root.join("top-marks.json"), marks(&id, now)).unwrap();
    assert_eq!(priority(&tx), json!("top"));
    fs::write(root.join("top-marks.json"), "{not json").unwrap();
    assert_eq!(priority(&tx), before, "an unreadable marks file marks nobody");
}

/// 🍽️ The serve marker of a resident service equals the shared vectors and the independent Python oracle.
/// @see ../../🧪️tests/🍽️serve-marker/🔣️.json
#[test]
fn the_serve_marker_equals_the_vectors_and_the_python_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🍽️serve-marker/🔣️.json")).unwrap();
    let script = format!("{}/../../../🧪️tests/🍽️serve-marker/🐍️.py", env!("CARGO_MANIFEST_DIR"));
    let mut run = std::process::Command::new("python3").args(["-I", &script]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    std::io::Write::write_all(&mut run.stdin.take().unwrap(), fixture.to_string().as_bytes()).unwrap();
    let oracle: Value = serde_json::from_slice(&run.wait_with_output().unwrap().stdout).unwrap();
    for (at, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        assert_eq!(Value::Bool(may_serve(&case["grant"])), case["serves"], "{}", case["name"]);
        assert_eq!(oracle[at], case["serves"], "{}", case["name"]);
    }
}

/// 🧗️ The ladder a request declares equals the shared vectors (the twin of `splitHostGrantLadderV1`).
/// @see ../../🧪️tests/🧗️declare-ladder/🔣️.json
#[test]
fn the_declared_ladder_equals_the_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧗️declare-ladder/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (row, ladder) = AdmissionReceipt::declared_ladder(&case["request"]);
        assert_eq!(row, case["rowPriority"], "{}", case["name"]);
        assert_eq!(ladder, case["ladder"], "{}", case["name"]);
    }
}

#[cfg(unix)]
#[test]
fn a_row_replaced_under_its_reader_is_contention_and_a_stable_hard_link_stays_refused() {
    use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
    let scratch = Scratch::new("replaced-row");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let grants = root.join("grants");
    let target = grants.join("test_job-1.json");
    fs::write(&target, b"{}").unwrap();
    let running = Arc::new(AtomicBool::new(true));
    let writer = {
        let (running, grants, target) = (running.clone(), grants.clone(), target.clone());
        std::thread::spawn(move || {
            let mut turn = 0u64;
            while running.load(Ordering::Acquire) {
                let stage = grants.join(format!("stage-{turn}.tmp"));
                fs::write(&stage, b"{}").unwrap();
                fs::rename(&stage, &target).unwrap();
                turn += 1;
            }
            turn
        })
    };
    let tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    for _ in 0..20_000 {
        match tx.read_stamped_row("grants", "test_job-1.json", 1024) {
            Ok(_) => {}
            Err(error) => assert_eq!(error.kind(), io::ErrorKind::WouldBlock, "a replaced row is contention, never a boundary refusal: {error}"),
        }
    }
    running.store(false, Ordering::Release);
    assert!(writer.join().unwrap() > 0);
    fs::hard_link(&target, grants.join("test_job-1.alias")).unwrap();
    let refused = tx.read_stamped_row("grants", "test_job-1.json", 1024).unwrap_err();
    assert_ne!(refused.kind(), io::ErrorKind::WouldBlock, "a stable second link is refused: {refused}");
}

#[test]
fn footprint_sample_matches_neutral_vectors() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("footprint-sample.json")).unwrap();
    for case in cases {
        let sample = if case["state"] == "unmeasured" { FootprintSample::Unmeasured }
            else { FootprintSample::from_attempt(case["attempt"].as_u64()) };
        assert_eq!(sample.attributable(case["overlap"].as_bool().unwrap()), case["attributable"].as_u64(), "{}", case["id"]);
        if case["state"] == "attempt" {
            assert_eq!(sample, case["attempt"].as_u64().map_or(FootprintSample::Unknown, FootprintSample::Measured));
        } else { assert_ne!(sample, FootprintSample::Unknown); }
    }
}

#[test]
fn waiter_unreachable_transition_preserves_identity_and_conditional_custody() {
    let case: Value = serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch = Scratch::new("unreachable-wire");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let original = case["waiter"].clone();
    let old = serde_json::to_vec(&original).unwrap();
    let mut unreachable = original.clone();
    unreachable["unreachableSinceMs"] = 1000.into();
    let next = serde_json::to_vec(&unreachable).unwrap();
    let mut tx = LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    tx.enqueue(&old).unwrap();
    assert!(tx.revise_waiter(&old, &next).unwrap());
    assert!(!tx.revise_waiter(&old, &next).unwrap());
    assert!(!tx.withdraw(&old).unwrap());
    let mut forged = unreachable.clone();
    forged["pid"] = 99999.into();
    assert!(tx.revise_waiter(&next, &serde_json::to_vec(&forged).unwrap()).is_err());
    assert!(tx.revise_waiter(&next, &old).unwrap());
    assert!(tx.withdraw(&old).unwrap());
}
