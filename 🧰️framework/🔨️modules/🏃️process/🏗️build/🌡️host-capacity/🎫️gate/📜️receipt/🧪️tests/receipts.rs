//! 🧪️ Exercises public receipt issuance, preparation and settlement against held ledger rows.

use std::{fs, io, process::Command, time::{SystemTime, UNIX_EPOCH}};

use semio_framework_capacity_ledger::{AdmissionReceipt, ExecuteError, FootprintSample, HolderSample, LedgerTransaction, Minimum, MonitorPolicy, ScopeError, Stop, Value, fixed_rebuild_scope};
use semio_framework_capacity_run_child as child;
use serde_json::json;

#[path = "../../🧪️tests/support.rs"]
mod support;
use support::*;

#[test]
fn prepares_only_the_current_receipts_exact_child_environment() {
    let fixture: Value = serde_json::from_str(include_str!("prepare-child.json")).unwrap();
    let scratch = Scratch::new("held", "prepared");
    let paid = fixture["paid"].as_u64().unwrap();
    let at: u64 = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().try_into().unwrap();
    let owner = HolderSample { pid: u64::from(std::process::id()), start_ms: at - 1000, boot_at_ms: at - 2000, now_ms: at, footprint: FootprintSample::Unmeasured };
    let observe = |pid| (pid == owner.pid).then_some(owner);
    for (index, row) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let root = scratch.0.join(index.to_string());
        LedgerTransaction::initialize(&root).unwrap();
        let (waiter, wire) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
        let receipt = issue(&root, &waiter, &wire);
        match row["row"].as_str().unwrap() {
            "preempted" => assert!(acquire(&root).mark_preempted(&wire, "waiter-1234", at).unwrap()),
            "missing" => assert!(acquire(&root).retire(&wire).unwrap()),
            _ => {}
        }
        let minimum = Minimum { memory: row["minimum"].as_u64().unwrap(), cpu: 1 };
        let plan = json!({"version":1,"id":"held-1234","jobs":1,"cpu":1,"fixedMegabytes":0,
            "memoryMegabytes":row["offered"],"floorMegabytes":2048}).to_string();
        let mut command = Command::new("not-started");
        command.env("SEMIO_HOST_CAPACITY_HANDOVER", "ambient-unissued-token");
        let prepared = receipt.prepare_child(&plan, minimum, &mut command, &timing(), &observe,
            &|| (row["cancelled"] == true).then_some(Stop::Interrupt));
        let result = match prepared {
            Ok(jobs) => {
                assert_eq!(jobs, 1);
                let env = |name| command.get_envs().find(|(key, _)| *key == std::ffi::OsStr::new(name))
                    .map(|(_, value)| value.map(|value| value.to_str().unwrap()));
                assert_eq!(env("SEMIO_HOST_CAPACITY_GRANT"), Some(Some("held-1234")));
                assert_eq!(env("SEMIO_HOST_CAPACITY_PLAN"), Some(Some(plan.as_str())));
                assert_eq!(env("SEMIO_HOST_CAPACITY_HANDOVER"), Some(None));
                assert_eq!(env("SEMIO_BUILD_PARALLEL"), Some(Some("1")));
                assert_eq!(acquire(&root).roster(&|| false).unwrap().grants[0]["reservedMegabytes"], paid);
                "prepared"
            }
            Err(ScopeError::Child(child::Error::Reservation {..})) => "refused",
            Err(ScopeError::Stopped(_)) => "stopped",
            Err(error) => panic!("{}: {error:?}", row["name"]),
        };
        assert_eq!(result, row["result"].as_str().unwrap(), "{}", row["name"]);
        if result != "prepared" {
            assert!(command.get_envs().all(|(key, _)| key != "SEMIO_HOST_CAPACITY_GRANT"));
        }
        assert_eq!(receipt.retire(&timing()).unwrap(), row["row"] != "missing");
    }
}

#[test]
fn only_fully_booked_native_rebuild_scopes_are_recognized() {
    let corpus: Value = serde_json::from_str(include_str!("scoped-parent.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let mut grant = corpus["base"].clone();
        for (field, value) in case["patch"].as_object().unwrap() {
            if value.is_null() {
                grant.as_object_mut().unwrap().remove(field);
            } else {
                grant[field] = value.clone();
            }
        }
        let admitted = fixed_rebuild_scope(&grant);
        assert_eq!(admitted, case["recognized"] == true, "{}", case["name"]);
    }
}

#[test]
fn conditional_receipts_cannot_be_duplicated_or_retire_a_successor() {
    let scratch = Scratch::new("held", "successor");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let (waiter, first) = wires(u64::from(std::process::id()), 140000, 90000, 150000);
    let mut invalid: Value = serde_json::from_slice(&first).unwrap();
    invalid["reservedMegabytes"] = 63.into();
    let mut tx = acquire(&root);
    tx.enqueue(&waiter).unwrap();
    assert!(matches!(tx.admit_held(&waiter, &serde_json::to_vec(&invalid).unwrap(), None), Err(error) if error.kind() == io::ErrorKind::InvalidData));
    assert!(root.join("queue").read_dir().unwrap().next().is_some());
    assert!(root.join("grants").read_dir().unwrap().next().is_none());
    let old = issue(&root, &waiter, &first);
    let duplicate = acquire(&root).admit_held(&waiter, &first, None);
    assert_eq!(duplicate.err().unwrap().kind(), io::ErrorKind::AlreadyExists);
    assert!(acquire(&root).retire(&first).unwrap());
    let (later, next) = wires(u64::from(std::process::id()), 140000, 90000, 152000);
    let new = issue(&root, &later, &next);
    assert!(!acquire(&root).mark_preempted(&first, "waiter-1234", 153000).unwrap());
    assert!(acquire(&root).mark_preempted(&next, "waiter-1234", 153000).unwrap());
    assert!(!old.retire(&timing()).unwrap());
    assert!(root.join("grants/held-1234.preempt").exists());
    assert!(new.retire(&timing()).unwrap());
    assert!(fs::read_dir(root.join("grants")).unwrap().next().is_none());
}

#[test]
fn replaced_physical_ledger_cannot_be_consumed_by_the_old_receipt() {
    let scratch = Scratch::new("held", "replaced");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let (waiter, first) = wires(u64::from(std::process::id()), 140000, 90000, 150000);
    let original = issue(&root, &waiter, &first);
    fs::rename(&root, scratch.0.join("old")).unwrap();
    LedgerTransaction::initialize(&root).unwrap();
    let successor = issue(&root, &waiter, &first);
    assert!(original.retire(&timing()).is_err());
    assert!(root.join("grants/held-1234.json").exists());
    assert!(successor.retire(&timing()).unwrap());
    assert!(scratch.0.join("old/grants/held-1234.json").exists());
}

#[test]
fn refused_readiness_prevents_owned_spawn_and_retires_its_reservation() {
    let scratch=Scratch::new("held", "not-ready");
    let root=scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let pid=u64::from(std::process::id());
    let sample=|_| Some(HolderSample { pid,start_ms:140000,boot_at_ms:90000,now_ms:150000,footprint: FootprintSample::Unmeasured });
    let (waiter,grant)=wires(pid,140000,90000,150000);
    let admitted=issue(&root,&waiter,&grant);
    let command=Command::new(root.join("never-executes"));
    let plan=r#"{"version":1,"id":"held-1234","jobs":1,"cpu":1,"memoryMegabytes":64,"fixedMegabytes":0,"floorMegabytes":0}"#;
    let started=std::sync::atomic::AtomicBool::new(false);
    let result=admitted.run_with_start(plan,Minimum{memory:64,cpu:1},command,&timing(),&sample,&||None,&||{
        started.store(true,std::sync::atomic::Ordering::Release);
        Err(io::Error::other("refused readiness"))
    });
    assert!(started.load(std::sync::atomic::Ordering::Acquire));
    assert!(matches!(result,Err(ExecuteError::Child(child::Error::Process(error))) if error.to_string()=="refused readiness"));
    assert!(root.join("grants").read_dir().unwrap().next().is_none());
    assert!(root.join("queue").read_dir().unwrap().next().is_none());
}
