//! 🔬️ Runs a real inherited exact child under its physically admitted ancestor.
use super::*;
use semio_framework_capacity_ledger::{BorrowedAdmission, BorrowPurpose, Stop};
use std::process::Command;

const MODE: &str = "SEMIO_TEST_EXACT_BORROW";
const ROOT: &str = "SEMIO_TEST_EXACT_LEDGER";

fn cases() -> Vec<Value> { serde_json::from_str(include_str!("inherited.json")).unwrap() }

#[test]
fn command() {
    let Some(mode)=std::env::var_os(MODE) else { return; };
    let root=PathBuf::from(std::env::var_os(ROOT).unwrap());
    assert_eq!(std::env::var("SEMIO_HOST_CAPACITY_GRANT").unwrap(),"borrow-1234");
    let plan:Value=serde_json::from_str(&std::env::var("SEMIO_HOST_CAPACITY_PLAN").unwrap()).unwrap();
    assert_eq!(plan["memoryMegabytes"],64);
    assert_eq!(std::env::current_dir().unwrap().canonicalize().unwrap(),root.canonicalize().unwrap());
    fs::write(root.join("child"),b"launched").unwrap();
    if mode=="preempt" || mode=="replaced" { std::thread::sleep(Duration::from_secs(8)); }
    std::process::exit(7);
}

#[test]
fn borrower() {
    let Some(mode)=std::env::var_os(MODE) else { return; };
    let root=PathBuf::from(std::env::var_os(ROOT).unwrap());
    let (gate,policy)=setup();
    let command=[std::env::current_exe().unwrap().into_os_string(),"--exact".into(),"tests::inherited::command".into()];
    let row=cases().into_iter().find(|row|row["mode"].as_str().is_some_and(|name|name==mode)).unwrap();
    let prepared=if row["fresh"]==true {
        let mut args:Vec<OsString>=vec!["--operation=interactive-service".into(),"--memory=64".into(),"--".into()];
        args.extend(command);
        request::prepare(&args,&root,"pending-1234",None,&policy).unwrap()
    } else { prepare(&policy,&root,row["memory"].as_u64().unwrap(),"batch",&command) };
    let id=row["grant"].as_str().unwrap();
    let plan=(row["plan"]=="invalid").then_some(r#"{"version":1}"#);
    let stop=|| (row["cancelled"]==true).then_some(Stop::Interrupt);
    let started=AtomicBool::new(false);
    let result=run_inherited(&root,&prepared,&gate,id,plan,&stop,&|| {
        started.store(true,Ordering::Release);
        if row["readiness"]==true { Ok(()) } else { Err(io::Error::other("readiness publication refused")) }
    });
    assert_eq!(started.load(Ordering::Acquire),row["launched"]==true || row["readiness"]==false);
    if let Some(expected)=row["exit"].as_i64() {
        assert_eq!(i64::from(result.unwrap()),expected);
    } else {
        assert!(result.is_err(),"{result:?}");
        assert!(BorrowedAdmission::open(&root,id,None,BorrowPurpose::Exact(Minimum {memory:64,cpu:1}),&gate.monitor().unwrap(),&|_|None,&||None).is_err());
    }
}

fn acquire(root:&Path)->LedgerTransaction {
    let deadline=Instant::now()+Duration::from_secs(2);
    loop {
        if let Some(tx)=LedgerTransaction::try_acquire(root).unwrap() { return tx; }
        assert!(Instant::now()<deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn inherited_exact_never_modifies_the_ancestor_or_starts_without_authority() {
    let root=Scratch::new("borrow");
    let owner=observe_holder(u64::from(std::process::id())).unwrap();
    let row=json!({"revision":1,"id":"borrow-1234","operation":"command","jobs":1,"cpu":1,
        "reservedMegabytes":64,"retainReservation":true,"priority":"batch","observedMegabytes":null,
        "admittedAtMs":owner.now_ms,"pid":owner.pid,"startMs":owner.start_ms,"bootAtMs":owner.boot_at_ms});
    let row=serde_json::to_vec(&row).unwrap();
    acquire(&root.0).write_grant("borrow-1234",&row).unwrap();
    let grant=root.0.join("grants/borrow-1234.json");
    let start=|mode:&str| Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::inherited::borrower"])
        .env(MODE,mode).env(ROOT,&root.0).spawn().unwrap();
    for case in cases().into_iter().filter(|row|row["preempt"]==false && row["replaced"]==false) {
        let mode=case["mode"].as_str().unwrap();
        assert!(start(mode).wait().unwrap().success(),"{mode}");
        assert_eq!(fs::read(&grant).unwrap(),row,"{mode}");
        assert_eq!(root.0.join("child").exists(),case["launched"]==true,"{mode}");
    }
    fs::remove_file(root.0.join("child")).unwrap();
    for mode in ["replaced","preempt"] {
        let mut child=start(mode);
        let deadline=Instant::now()+Duration::from_secs(5);
        while !root.0.join("child").exists() {
            assert!(child.try_wait().unwrap().is_none());
            assert!(Instant::now()<deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
        let successor=if mode=="replaced" {
            let mut successor:Value=serde_json::from_slice(&row).unwrap();
            successor["admittedAtMs"]=(clock()+1).into();
            let wire=serde_json::to_vec(&successor).unwrap();
            let mut transaction=acquire(&root.0);
            assert!(transaction.retire(&row).unwrap());
            transaction.write_grant("borrow-1234",&wire).unwrap();
            wire
        } else {
            assert!(acquire(&root.0).mark_preempted(&row,"older-1234",clock()).unwrap());
            row.clone()
        };
        assert!(child.wait().unwrap().success(),"{mode}");
        assert_eq!(fs::read(&grant).unwrap(),successor);
        assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
        if mode=="replaced" {
            let mut transaction=acquire(&root.0);
            assert!(transaction.retire(&successor).unwrap());
            transaction.write_grant("borrow-1234",&row).unwrap();
            fs::remove_file(root.0.join("child")).unwrap();
        }
    }
    assert!(root.0.join("grants/borrow-1234.preempt").exists());
}

#[test]
fn older_nonretained_booking_has_no_authority_for_borrowed_policy_plan() {
    const LEGACY: &str = "SEMIO_TEST_UNBOUND_POLICY_LEDGER";
    if let Some(root)=std::env::var_os(LEGACY).map(PathBuf::from) {
        let (gate,policy)=setup();
        let argv=["--operation=tool-query".into(),"--".into(),root.join("never-runs").into_os_string()];
        let prepared=request::prepare(&argv,&root,"pending-1234",None,&policy).unwrap();
        let fake=r#"{"id":"borrow-1234","version":1,"jobs":1,"cpu":1,"memoryMegabytes":0,"fixedMegabytes":512,"floorMegabytes":2048}"#;
        for plan in [None,Some(fake)] {
            let result=run_inherited(&root,&prepared,&gate,"borrow-1234",plan,&||None,&||panic!("unbound plan launched"));
            assert!(matches!(result,Err(InheritedError::Admission(Error::Ledger(error))) if error.kind()==io::ErrorKind::InvalidData));
        }
        return;
    }
    let root=Scratch::new("unbound");
    let owner=observe_holder(u64::from(std::process::id())).unwrap();
    let row=json!({"revision":1,"id":"borrow-1234","operation":"tool-query","jobs":1,"cpu":1,
        "reservedMegabytes":512,"priority":"batch","observedMegabytes":null,
        "admittedAtMs":owner.now_ms,"pid":owner.pid,"startMs":owner.start_ms,"bootAtMs":owner.boot_at_ms});
    let row=serde_json::to_vec(&row).unwrap();
    acquire(&root.0).write_grant("borrow-1234",&row).unwrap();
    let status=Command::new(std::env::current_exe().unwrap())
        .args(["--exact","tests::inherited::older_nonretained_booking_has_no_authority_for_borrowed_policy_plan"])
        .env(LEGACY,&root.0).status().unwrap();
    assert!(status.success());
    assert_eq!(fs::read(root.0.join("grants/borrow-1234.json")).unwrap(),row);
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
}
