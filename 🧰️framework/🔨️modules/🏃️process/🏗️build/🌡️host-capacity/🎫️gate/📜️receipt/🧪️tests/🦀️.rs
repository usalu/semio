//! 🧪️ Exercises conditional custody and the owning child against physical ledger rows.
use super::*;

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        fs::create_dir_all(&artifacts).unwrap();
        let directory = artifacts.canonicalize().unwrap().join(format!("held-{name}-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn acquire(root: &Path) -> LedgerTransaction {
    let end = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(tx) = LedgerTransaction::try_acquire(root).unwrap() { return tx; }
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn timing() -> MonitorPolicy {
    MonitorPolicy::new(Duration::from_millis(20), Duration::from_millis(10), Duration::from_secs(5), Duration::from_secs(2), Duration::from_secs(4)).unwrap()
}

#[test]
fn custody_is_lost_only_after_the_custody_window_not_after_the_lock_wait() {
    let scratch = Scratch::new("custody");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
    let receipt = issue(&root, &waiter, &grant);
    let policy = MonitorPolicy::new(Duration::from_millis(20), Duration::from_millis(10), Duration::from_secs(5), Duration::from_millis(100), Duration::from_secs(4)).unwrap();
    assert!(MonitorPolicy::new(Duration::from_millis(20), Duration::from_millis(10), Duration::from_secs(5), Duration::from_secs(2), Duration::from_secs(1)).is_err(), "the custody window is never shorter than the lock wait");
    assert!(MonitorPolicy::new(Duration::from_millis(20), Duration::from_millis(10), Duration::from_secs(5), Duration::from_secs(2), Duration::from_secs(6)).is_err(), "the custody window never outlives the stale window");
    let stop = || None::<Stop>;
    let runtime = receipt.runtime("plan", &policy, &physical_sample, &stop, false);
    let lock = acquire(&root);
    let mut pulse = runtime.pulse.lock().unwrap();
    let base = pulse.checked;
    assert!(runtime.apply(&mut pulse, base + Duration::from_secs(1), false).is_none());
    assert!(pulse.lost.is_none(), "a ledger lock busy for ten lock waits does not end custody");
    assert!(runtime.apply(&mut pulse, base + Duration::from_secs(3), false).is_none());
    assert!(pulse.lost.is_none());
    assert!(runtime.apply(&mut pulse, base + Duration::from_secs(5), false).is_none());
    assert_eq!(pulse.lost.as_ref().map(io::Error::kind), Some(io::ErrorKind::TimedOut), "custody is lost once the window has passed");
    drop(pulse);
    drop(lock);
}

fn wires(pid: u64, start: u64, boot: u64, at: u64) -> (Vec<u8>, Vec<u8>) {
    let row = json!({"revision":1,"id":"held-1234","operation":"command","priority":"batch","jobs":1,"cpu":1,
        "reservedMegabytes":64,"retainReservation":true,"observedMegabytes":null,"pid":pid,"startMs":start,"bootAtMs":boot,"admittedAtMs":at});
    let waiter = json!({"pid":pid,"startMs":start,"arrivedAtMs":at,
        "request":{"id":"held-1234","operation":"command","priority":"batch","minimumJobs":1,"preferredJobs":1,"cpuPerJob":1,
            "fixedMegabytes":0,"perJobMegabytes":64,"minimumMegabytes":64,"retainReservation":true}});
    (serde_json::to_vec(&waiter).unwrap(), serde_json::to_vec(&row).unwrap())
}

fn issue(root: &Path, waiter: &[u8], grant: &[u8]) -> AdmissionReceipt {
    let mut tx = acquire(root);
    tx.enqueue(waiter).unwrap();
    tx.admit_held(waiter, grant, None).unwrap()
}


#[test]
fn prepares_only_the_current_receipts_exact_child_environment() {
    let fixture: Value = serde_json::from_str(include_str!("prepare-child.json")).unwrap();
    let scratch = Scratch::new("prepared");
    let paid = fixture["paid"].as_u64().unwrap();
    let at = wall().unwrap();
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
                assert_eq!(acquire(&root).read_grant("held-1234").unwrap().unwrap()["reservedMegabytes"], paid);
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
fn preemption_is_closed_and_matches_the_exact_admitted_birth() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let actual = if row["operation"] == "closed" { closed_marker(&row["marker"]) }
            else { matches_marker(&row["marker"], &fixture["identity"]) };
        assert_eq!(actual, row["expected"] == true, "{}", row["name"]);
    }
}

#[test]
fn conditional_receipts_cannot_be_duplicated_or_retire_a_successor() {
    let scratch = Scratch::new("successor");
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
    let scratch = Scratch::new("replaced");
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
fn physical_held_child_fixture() {
    let Ok(mode) = std::env::var("SEMIO_HELD_RECEIPT_MODE") else { return; };
    let folder = PathBuf::from(std::env::var_os("SEMIO_HOST_CAPACITY_DIRECTORY").unwrap());
    let mark = PathBuf::from(std::env::var_os("SEMIO_HELD_RECEIPT_MARK").unwrap());
    let id = std::env::var("SEMIO_HOST_CAPACITY_GRANT").unwrap();
    assert_eq!(id, "held-1234");
    let plan: Value = serde_json::from_str(&std::env::var("SEMIO_HOST_CAPACITY_PLAN").unwrap()).unwrap();
    assert_eq!(plan["id"], id);
    assert_eq!(plan["memoryMegabytes"], 64);
    assert_eq!(std::env::var("SEMIO_BUILD_PARALLEL").unwrap(), "1");
    assert!(std::env::var_os("SEMIO_HOST_CAPACITY_HANDOVER").is_none());
    let physical = folder.join("grants").join(format!("{id}.json"));
    let grant: Value = serde_json::from_slice(&fs::read(physical).unwrap()).unwrap();
    assert_eq!(grant["id"], id);
    assert_eq!(grant["retainReservation"], true);
    assert_eq!(grant["reservedMegabytes"], 64);
    fs::write(folder.join("grants").join(format!("{id}.phases")), b"execution 1\n").unwrap();
    fs::write(folder.join("grants").join(format!("{id}.wait.{}", std::process::id())), b"owned").unwrap();
    fs::write(mark.with_extension("tmp"), std::process::id().to_string()).unwrap();
    fs::rename(mark.with_extension("tmp"), &mark).unwrap();
    if mode == "normal" { std::process::exit(7); }
    std::thread::sleep(Duration::from_secs(30));
}

#[cfg(target_os="macos")]
fn physical_sample(pid: u64) -> Option<HolderSample> {
    use std::{ffi::c_void, mem::size_of};
    #[repr(C)]
    struct Process { ids: [u32; 12], names: [u8; 48], groups: [u32; 6], secs: u64, micros: u64 }
    #[repr(C)]
    struct Timebase { numerator: u32, denominator: u32 }
    unsafe extern "C" {
        fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, buffer: *mut c_void, size: i32) -> i32;
        fn mach_continuous_time() -> u64;
        fn mach_timebase_info(info: *mut Timebase) -> i32;
    }
    let mut process = Process { ids: [0; 12], names: [0; 48], groups: [0; 6], secs: 0, micros: 0 };
    let mut base = Timebase { numerator: 0, denominator: 0 };
    let size = size_of::<Process>() as i32;
    if unsafe { proc_pidinfo(i32::try_from(pid).ok()?, 3, 0, (&mut process as *mut Process).cast(), size) } != size
        || unsafe { mach_timebase_info(&mut base) } != 0 || base.denominator == 0 { return None; }
    let uptime = u128::from(unsafe { mach_continuous_time() }) * u128::from(base.numerator) / u128::from(base.denominator) / 1_000_000;
    let now = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()?;
    Some(HolderSample { pid, start_ms: process.secs * 1000 + process.micros / 1000,
        boot_at_ms: now.checked_sub(uptime.try_into().ok()?)?, now_ms: now, footprint: FootprintSample::Unmeasured })
}

#[cfg(target_os="macos")]
#[test]
fn real_admission_heartbeat_and_preemption_do_not_hold_the_ledger_during_child_work() {
    let scratch = Scratch::new("physical");
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    for (mode, wanted) in [("normal", 7), ("preempt", 75), ("wrong-plan", 0)] {
        let root = scratch.0.join(mode);
        LedgerTransaction::initialize(&root).unwrap();
        let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
        let receipt = issue(&root, &waiter, &grant);
        let rollback_check=Instant::now()+Duration::from_secs(2);
        loop {
            match receipt.check(&timing(),&physical_sample,false,2,&||false) {
                Err(_) => break,
                Ok(Some(_)) => panic!("a rolled back revision supplied authority"),
                Ok(None) => {
                    assert!(Instant::now()<rollback_check,"ledger contention outlived the verification");
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }
        let marker = root.join("child");
        let minimum = Minimum {memory:64,cpu:1};
        let plan = json!({"version":1,"id":"held-1234","jobs":1,"cpu":1,"fixedMegabytes":0,
            "memoryMegabytes":if mode == "wrong-plan" { 128 } else { 64 },"floorMegabytes":2048}).to_string();
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact","receipt::tests::physical_held_child_fixture"]).current_dir(&root)
            .env("SEMIO_HELD_RECEIPT_MODE", mode).env("SEMIO_HELD_RECEIPT_MARK", &marker)
            .env("SEMIO_HOST_CAPACITY_HANDOVER", "ambient-unissued-token");
        let deadline = Instant::now() + Duration::from_secs(4);
        let result = std::thread::scope(|scope| {
            if mode == "preempt" {
                scope.spawn(|| loop {
                    if marker.is_file() {
                        let mut tx = acquire(&root);
                        let current = tx.read_grant("held-1234").unwrap().unwrap();
                        if current["revision"].as_u64().unwrap() > 1 {
                            assert!(tx.mark_preempted(&grant, "waiter-1234", physical_sample(owner.pid).unwrap().now_ms).unwrap());
                            break;
                        }
                    }
                    assert!(Instant::now() < deadline, "child grant heartbeat unavailable");
                    std::thread::sleep(Duration::from_millis(10));
                });
            }
            receipt.run(&plan, minimum, command, &timing(), &physical_sample,
                &|| (Instant::now() >= deadline).then_some(Stop::Terminate))
        });
        if mode == "wrong-plan" {
            assert!(matches!(result, Err(ExecuteError::Child(child::Error::Reservation {..}))));
            assert!(!marker.exists());
        } else {
            assert_eq!(result.unwrap(), wanted);
            let pid = fs::read_to_string(marker).unwrap().parse::<i32>().unwrap();
            unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
            assert_ne!(unsafe { kill(pid, 0) }, 0, "child must be reaped before retirement");
        }
        assert!(fs::read_dir(root.join("queue")).unwrap().next().is_none());
        assert!(fs::read_dir(root.join("grants")).unwrap().next().is_none());
    }
}

#[cfg(target_os="macos")]
#[test]
fn cancelled_before_launch_while_the_ledger_is_busy() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let scratch = Scratch::new("busy");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
    let receipt = issue(&root, &waiter, &grant);
    let lock = acquire(&root);
    let cancellation = AtomicBool::new(false);
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact","receipt::tests::physical_held_child_fixture"])
        .env("SEMIO_HELD_RECEIPT_MODE", "normal").env("SEMIO_HELD_RECEIPT_MARK", root.join("child"));
    let plan = json!({"version":1,"id":"held-1234","jobs":1,"cpu":1,"fixedMegabytes":0,"memoryMegabytes":64,"floorMegabytes":2048}).to_string();
    let result = std::thread::scope(|scope| {
        let signal = &cancellation;
        scope.spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            signal.store(true, Ordering::Release);
            std::thread::sleep(Duration::from_millis(50));
            drop(lock);
        });
        receipt.run(&plan, Minimum{memory:64,cpu:1}, command, &timing(), &physical_sample,
            &|| cancellation.load(Ordering::Acquire).then_some(Stop::Interrupt))
    });
    assert_eq!(result.unwrap(), 130);
    assert!(!root.join("child").exists());
    assert!(fs::read_dir(root.join("grants")).unwrap().next().is_none());
}

#[cfg(target_os="macos")]
#[test]
fn replacement_during_execution_stops_child_and_keeps_successor() {
    let scratch = Scratch::new("running-successor");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
    let receipt = issue(&root, &waiter, &grant);
    let marker = root.join("child");
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact","receipt::tests::physical_held_child_fixture"])
        .env("SEMIO_HELD_RECEIPT_MODE", "preempt").env("SEMIO_HELD_RECEIPT_MARK", &marker);
    let (next_waiter, next) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms + 1);
    let plan = json!({"version":1,"id":"held-1234","jobs":1,"cpu":1,"fixedMegabytes":0,"memoryMegabytes":64,"floorMegabytes":2048}).to_string();
    let deadline = Instant::now()+Duration::from_secs(4);
    let next_receipt = std::thread::scope(|scope| {
        let competitor = scope.spawn(|| {
            while !marker.is_file() {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(10));
            }
            let mut tx = acquire(&root);
            assert!(tx.retire(&grant).unwrap());
            tx.enqueue(&next_waiter).unwrap();
            let next_receipt = tx.admit_held(&next_waiter, &next, None).unwrap();
            assert!(acquire(&root).mark_preempted(&next,"waiter-1234",owner.now_ms+2).unwrap());
            next_receipt
        });
        let result = receipt.run(&plan, Minimum{memory:64,cpu:1}, command, &timing(), &physical_sample,
            &|| (Instant::now() >= deadline).then_some(Stop::Terminate));
        assert!(matches!(result, Err(ExecuteError::Custody(_))), "{result:?}");
        competitor.join().unwrap()
    });
    let row = acquire(&root).read_grant("held-1234").unwrap().unwrap();
    assert_eq!(row["admittedAtMs"].as_u64(), Some(owner.now_ms+1));
    assert!(root.join("grants/held-1234.preempt").exists());
    assert!(next_receipt.retire(&timing()).unwrap());
    assert!(fs::read_dir(root.join("grants")).unwrap().next().is_none());
}

#[test]
fn refused_readiness_prevents_owned_spawn_and_retires_its_reservation() {
    let scratch=Scratch::new("not-ready");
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

#[test]
fn learned_request_separates_the_paid_booking_from_the_declared_envelope() {
    let cases:Value=serde_json::from_str(include_str!("../../../📏️decision/🧭️run/🧪️tests/cargo-tools.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let expected=&case["expected"];
        let request=&expected["request"];
        let plan=&expected["one"];
        let waiter=json!({"request":request});
        let mut grant=json!({"operation":"cargo","id":plan["id"],"jobs":1,"cpu":plan["cpu"],"plan":plan,
            "reservedMegabytes":request["fixedMegabytes"].as_u64().unwrap()+request["perJobMegabytes"].as_u64().unwrap()});
        assert!(admitted_request(&waiter,&grant,ReceiptKind::Planned).is_ok(),"{}",case["id"]);
        grant["plan"]["memoryMegabytes"]=(plan["memoryMegabytes"].as_u64().unwrap()+1).into();
        assert!(admitted_request(&waiter,&grant,ReceiptKind::Planned).is_err(),"{}",case["id"]);
    }
}

#[test]
fn attachment_heartbeat_commits_only_the_measured_roster() {
    use crate::{GrantIdentity, GrantProcessAttachment};
    let scratch = Scratch::new("attachment-heartbeat");
    let root = scratch.0.join("ledger");
    LedgerTransaction::initialize(&root).unwrap();
    let at = wall().unwrap();
    let sample = HolderSample { pid: u64::from(std::process::id()), start_ms: 2, boot_at_ms: 1, now_ms: at, footprint: FootprintSample::Measured(999) };
    let (waiter, grant) = wires(sample.pid, sample.start_ms, sample.boot_at_ms, at);
    let mut request: Value = serde_json::from_slice(&waiter).unwrap();
    let mut row: Value = serde_json::from_slice(&grant).unwrap();
    request["request"]["operation"] = "graph-plan".into();
    row["operation"] = "graph-plan".into();
    let waiter = serde_json::to_vec(&request).unwrap();
    let mut tx = acquire(&root);
    tx.enqueue(&waiter).unwrap();
    let receipt = tx.admit_held(&waiter, &serde_json::to_vec(&row).unwrap(),
        Some(|_, roots, stopped| (!stopped()).then_some(17 * roots.len() as u64))).unwrap();
    let identity = GrantIdentity::from_grant(&row).unwrap();
    let attach = |pid| {
        let process = GrantProcessAttachment { pid, start_ms: 3, boot_at_ms: sample.boot_at_ms };
        assert!(acquire(&root).attach_process(receipt.id(), identity.clone(), process, timing().stale, |_| false).unwrap());
    };
    let read = || acquire(&root).read_grant(receipt.id()).unwrap().unwrap();
    attach(101);
    let check = |during: &dyn Fn() -> bool| receipt.check(&timing(), &|_| Some(sample), true, 1, during).unwrap();
    assert_eq!(check(&|| false).unwrap().reading.unwrap().1, 17);
    assert_eq!(read()["observedMegabytes"], 17);
    assert!(check(&|| { attach(102); false }).is_none());
    assert!(read()["observedMegabytes"].is_null());
    assert_eq!(check(&|| false).unwrap().reading.unwrap().1, 34);
    assert!(check(&|| true).unwrap().reading.is_none());
    assert!(read()["observedMegabytes"].is_null());
    assert!(receipt.retire(&timing()).unwrap());
}

#[test]
fn nested_holders_share_one_physical_credit_until_its_owner_retires() {
    if std::env::var_os("SEMIO_NESTED_CREDIT_LEAF").is_some() {
        std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink()).unwrap();
        return;
    }
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🚪️gate/nested-base-credit.json")).unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap()).arg("nested_holders_share_one_physical_credit")
        .env("SEMIO_NESTED_CREDIT_LEAF","1").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null())
        .spawn().unwrap();
    let owners = [std::process::id(),child.id()].map(|pid| semio_framework_process_identity::observe(u64::from(pid)).unwrap());
    let scratch = Scratch::new("nested-credit");
    let root = scratch.0.join("ledger");
    LedgerTransaction::initialize(&root).unwrap();
    let at = wall().unwrap();
    let sample = HolderSample {pid:owners[0].pid, start_ms:owners[0].start_ms, boot_at_ms:owners[0].boot_at_ms,
        now_ms:at, footprint: FootprintSample::Measured(fixture["outerMiB"].as_u64().unwrap())};
    let (waiter, grant) = wires(sample.pid,sample.start_ms,sample.boot_at_ms,at);
    let parent = issue(&root,&waiter,&grant);
    let (_, inner) = wires(owners[1].pid,owners[1].start_ms,owners[1].boot_at_ms,at);
    let mut inner: Value = serde_json::from_slice(&inner).unwrap();
    inner["id"] = "inner-credit".into();
    inner["observedMegabytes"] = fixture["innerMiB"].clone();
    let inner = serde_json::to_vec(&inner).unwrap();
    acquire(&root).write_grant("inner-credit",&inner).unwrap();
    let beat = || {
        assert!(parent.check(&timing(), &|_|Some(sample),true,1,&||false).unwrap().is_some());
        let tx = acquire(&root);
        let readings = [parent.id(),"inner-credit"].map(|id| tx.read_grant(id).unwrap().and_then(|row|row["observedMegabytes"].as_u64()));
        let credited = readings.iter().flatten().count() as u64;
        assert!(credited >= fixture["minimumCreditedOwners"].as_u64().unwrap() && credited <= fixture["maximumCreditedOwners"].as_u64().unwrap());
        readings
    };
    assert_eq!(beat(),[None,fixture["innerMiB"].as_u64()]);
    let retired = std::cell::Cell::new(false);
    let during = || {
        if !retired.replace(true) { assert!(acquire(&root).retire(&inner).unwrap()); }
        false
    };
    assert!(parent.check(&timing(), &|_|Some(sample),true,1,&during).unwrap().is_none());
    assert!(retired.get());
    assert_eq!(beat(),[fixture["outerMiB"].as_u64(),None]);
    assert!(parent.retire(&timing()).unwrap());
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
}

#[cfg(unix)]
#[test]
fn holder_lends_while_its_whole_tree_waits_and_resumes_when_a_process_runs_again() {
    let scratch = Scratch::new("lend");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms - 60_000);
    let receipt = issue(&root, &waiter, &grant);
    let mut child = Command::new("/bin/sleep").arg("30").spawn().unwrap();
    let pid = u64::from(child.id());
    let marker = root.join("grants").join(format!("held-1234.wait.{pid}"));
    static HOLDER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static KID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    HOLDER.store(owner.pid, std::sync::atomic::Ordering::SeqCst);
    KID.store(pid, std::sync::atomic::Ordering::SeqCst);
    let policy = timing().with_lend_after(Duration::from_millis(1)).unwrap().with_process_table(|| {
        Some(super::super::holder_lend::Children::from([(HOLDER.load(std::sync::atomic::Ordering::SeqCst), vec![KID.load(std::sync::atomic::Ordering::SeqCst)])]))
    });
    let read = || acquire(&root).read_grant(receipt.id()).unwrap().unwrap();
    let step = |policy: &MonitorPolicy| receipt.check(policy, &physical_sample, false, 1, &|| false).unwrap().unwrap().revision;

    let before = step(&policy);
    assert!(read().get("lentSinceMs").is_none(), "a tree without a marker is running");
    let start = semio_framework_process_identity::process_start(pid).unwrap();
    fs::write(&marker, json!({"since": owner.now_ms - 30_000, "start": "unused", "startMs": start}).to_string()).unwrap();
    assert!(step(&timing().with_process_table(|| None)) == before, "a holder policy without a lend bound never lends");
    assert!(read().get("lentSinceMs").is_none());
    assert!(step(&policy) > before);
    let lent = read();
    assert!(lent["lentSinceMs"].as_u64().is_some() && lent.get("resumedAtMs").is_none());
    assert_eq!(lent["reservedMegabytes"], 64, "the reservation itself is untouched, the ledger charges a lent grant nothing");
    fs::write(&marker, json!({"since": owner.now_ms - 30_000, "start": "unused", "startMs": start + 1}).to_string()).unwrap();
    step(&policy);
    let resumed = read();
    assert!(resumed.get("lentSinceMs").is_none() && resumed["resumedAtMs"].as_u64().is_some(), "the marker of another process incarnation does not hold the lend");
    fs::write(&marker, json!({"since": owner.now_ms - 30_000, "start": "unused", "startMs": start}).to_string()).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    step(&policy);
    assert!(read()["lentSinceMs"].as_u64().is_some());
    fs::remove_file(&marker).unwrap();
    step(&policy);
    assert!(read().get("lentSinceMs").is_none());
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(receipt.retire(&policy).unwrap());
}

fn owned_sample(pid: u64) -> Option<HolderSample> {
    let owner = semio_framework_process_identity::observe(pid)?;
    Some(HolderSample { pid: owner.pid, start_ms: owner.start_ms, boot_at_ms: owner.boot_at_ms, now_ms: owner.now_ms, footprint: FootprintSample::Unmeasured })
}

static CPU_USED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn cpu_idle() -> Option<u64> { Some(1_000) }
fn cpu_working() -> Option<u64> { Some(CPU_USED.fetch_add(10_000_000, std::sync::atomic::Ordering::SeqCst)) }
fn no_children() -> Option<super::super::holder_lend::Children> { Some(Default::default()) }
fn one_child() -> Option<super::super::holder_lend::Children> { Some([(u64::from(std::process::id()), vec![1])].into()) }

fn idle_release(cpu: fn() -> Option<u64>, released: &std::sync::Arc<Mutex<Vec<Value>>>) -> IdleRelease {
    let build: Value = serde_json::from_str(include_str!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = build["hostCapacity"].clone();
    let idle = &policy["memory"]["idle"];
    let seen = released.clone();
    IdleRelease {
        observed_basis_points: idle["observedBasisPoints"].as_u64().unwrap(), release_basis_points: idle["releaseBasisPoints"].as_u64().unwrap(),
        busy_basis_points: idle["ownBusyBasisPoints"].as_u64().unwrap_or(1000),
        reclaimable: std::sync::Arc::new(move |row, now| semio_framework_capacity_decision::reclaim(&policy, row, now, true) == Some("idle")),
        released: std::sync::Arc::new(move |row, _| seen.lock().unwrap().push(row.clone())), cpu,
    }
}

#[test]
fn the_holder_releases_an_orphaned_empty_grant_at_its_heartbeat_exactly_when_the_ledger_would_reclaim_it() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/♻️reclaim/🔣️.json")).unwrap();
    let scratch = Scratch::new("idle-release");
    let owner = owned_sample(u64::from(std::process::id())).unwrap();
    for (index, row) in fixture["cases"].as_array().unwrap().iter().enumerate().filter(|(_, row)| row["alive"] == true && row.get("lentAgeMilliseconds").is_none()) {
        let table: fn() -> Option<super::super::holder_lend::Children> = if row["childlessAgeMilliseconds"].is_null() { one_child } else { no_children };
        for (name, cpu, wanted) in [("idle", cpu_idle as fn() -> Option<u64>, row["expected"] == "idle"), ("working", cpu_working as fn() -> Option<u64>, false)] {
            let root = scratch.0.join(format!("{index}-{name}"));
            LedgerTransaction::initialize(&root).unwrap();
            let operation = row.get("operation").and_then(Value::as_str).unwrap_or("command");
            let reserved = fixture["reservedMegabytes"].as_u64().unwrap();
            let grant = json!({"revision":1,"id":"held-1234","operation":operation,"priority":"batch","jobs":1,"cpu":1,"reservedMegabytes":reserved,
                "retainReservation":true,"observedMegabytes":null,"pid":owner.pid,"startMs":owner.start_ms,"bootAtMs":owner.boot_at_ms,"admittedAtMs":owner.now_ms.saturating_sub(3_600_000)});
            let at = owner.now_ms;
            let waiter = json!({"pid":owner.pid,"startMs":owner.start_ms,"arrivedAtMs":owner.now_ms.saturating_sub(3_600_000),"request":{"id":"held-1234","operation":operation,"priority":"batch","minimumJobs":1,"preferredJobs":1,"cpuPerJob":1,
                "fixedMegabytes":0,"perJobMegabytes":reserved,"minimumMegabytes":reserved,"retainReservation":true}});
            let receipt = issue(&root, &serde_json::to_vec(&waiter).unwrap(), &serde_json::to_vec(&grant).unwrap());
            let held = row["observedMegabytes"].as_u64().unwrap();
            if let Some(age) = row["lowAgeMilliseconds"].as_u64() {
                let mut stats = json!({"peakMegabytes":held,"observations":1,"deviationMegabytes":0,"lowSinceMs":at - age});
                if let Some(age) = row["childlessAgeMilliseconds"].as_u64() { stats["childlessSinceMs"] = json!(at - age); }
                fs::write(root.join("grants").join("held-1234.stats"), serde_json::to_vec(&stats).unwrap()).unwrap();
            }
            let released = std::sync::Arc::new(Mutex::new(Vec::new()));
            let policy = timing().with_process_table(table).with_idle_release(idle_release(cpu, &released));
            let sample = move |pid: u64| owned_sample(pid).map(|sample| HolderSample { footprint: FootprintSample::Measured(held), ..sample });
            let stop = || None::<Stop>;
            let runtime = receipt.runtime("plan", &policy, &sample, &stop, false);
            let mut pulse = runtime.pulse.lock().unwrap();
            let base = pulse.checked;
            runtime.apply(&mut pulse, base + Duration::from_millis(30), true);
            assert!(!pulse.released, "{} / {name}: the first heartbeat only marks the process time", row["name"]);
            std::thread::sleep(Duration::from_millis(5));
            runtime.apply(&mut pulse, base + Duration::from_millis(60), true);
            assert_eq!(pulse.released, wanted, "{} / {name}", row["name"]);
            assert_eq!(released.lock().unwrap().len(), usize::from(wanted), "{} / {name}", row["name"]);
            let gone = LedgerTransaction::try_acquire(&root).unwrap().unwrap().read_grant("held-1234").unwrap().is_none();
            assert_eq!(gone, wanted, "{} / {name}", row["name"]);
            assert!(pulse.lost.is_none());
            if wanted { assert!(runtime.apply(&mut pulse, base + Duration::from_millis(90), true).is_none()); }
            drop(pulse);
        }
    }
}

#[test]
fn custody_retry_decisions_follow_the_language_agnostic_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("custody-retry.json")).unwrap();
    let window = Duration::from_millis(100);
    for case in fixture["cases"].as_array().unwrap() {
        let kind = case["kind"].as_str().unwrap();
        let error = match kind { "none" => None, "would-block" => Some(io::Error::from(io::ErrorKind::WouldBlock)), _ => Some(io::Error::from(io::ErrorKind::PermissionDenied)) };
        let retried = custody_retries(error.as_ref(), Duration::from_millis(case["elapsed"].as_u64().unwrap()), window);
        let expected = case["expected"].as_str().unwrap();
        assert_eq!(retried, expected == "retry", "{}", case["id"]);
    }
}

#[test]
fn lost_custody_names_the_grant_and_its_holder() {
    let scratch = Scratch::new("holder-named");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
    let receipt = issue(&root, &waiter, &grant);
    let policy = timing();
    let stop = || None::<Stop>;
    let runtime = receipt.runtime("plan", &policy, &physical_sample, &stop, false);
    let error = runtime.holder_context(io::ErrorKind::WouldBlock.into());
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
    let text = ExecuteError::Custody(error).to_string();
    assert!(text.contains(receipt.id()) && text.contains(&owner.pid.to_string()), "{text}");
}

#[test]
fn custody_diagnostics_distinguish_missing_sample_and_revision_without_changing_retry() {
    let scratch = Scratch::new("custody-stage");
    let root = scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let owner = physical_sample(u64::from(std::process::id())).unwrap();
    let (waiter, grant) = wires(owner.pid, owner.start_ms, owner.boot_at_ms, owner.now_ms);
    let receipt = issue(&root, &waiter, &grant);
    let sample_error = match receipt.check(&timing(), &|_| None, false, 1, &|| false) { Err(error) => error, _ => panic!("missing sample must fail") };
    assert_eq!(sample_error.kind(), io::ErrorKind::InvalidData);
    assert!(sample_error.to_string().contains("holder sample"));
    assert!(!custody_retries(Some(&sample_error), Duration::ZERO, Duration::from_secs(1)));
    let error = custody_stage("grant read", io::ErrorKind::WouldBlock.into());
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
    assert!(custody_retries(Some(&error), Duration::ZERO, Duration::from_secs(1)));
    let revision_error = match receipt.check(&timing(), &physical_sample, false, 2, &|| false) { Err(error) => error, _ => panic!("revision rollback must fail") };
    assert_eq!(revision_error.kind(), io::ErrorKind::InvalidData);
    assert!(revision_error.to_string().contains("grant revision"));
}

#[test]
fn holder_footprint_records_unknown_and_withholds_overlapping_observations() {
    let cases: Value = serde_json::from_str(include_str!("memory-observation.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let footprint = match row["kind"].as_str().unwrap() {
            "unmeasured" => FootprintSample::Unmeasured,
            "unknown" => FootprintSample::Unknown,
            "measured" => FootprintSample::Measured(row["megabytes"].as_u64().unwrap()),
            _ => panic!("invalid test case"),
        };
        let observed = footprint.attributable(row["overlap"].as_bool().unwrap());
        let next = if footprint == FootprintSample::Unmeasured { row["previous"].clone() } else { json!(observed) };
        assert_eq!(next, row["expected"]);
        assert_eq!(json!(observed), row["learned"]);
    }
}

#[test]
fn non_heartbeat_reading_does_not_publish_stale_credit() {
    let scratch = Scratch::new("footprint-phase");
    let root = scratch.0.join("ledger");
    LedgerTransaction::initialize(&root).unwrap();
    let at = wall().unwrap();
    let sample = HolderSample { pid:u64::from(std::process::id()), start_ms:2, boot_at_ms:1, now_ms:at, footprint:FootprintSample::Measured(45) };
    let (waiter, grant) = wires(sample.pid, sample.start_ms, sample.boot_at_ms, at);
    let receipt = issue(&root, &waiter, &grant);
    let check = |sample, beat| receipt.check(&timing(), &|_| Some(sample), beat, 1, &|| false).unwrap().unwrap().reading;
    let read = || acquire(&root).read_grant(receipt.id()).unwrap().unwrap();
    assert_eq!(check(sample, false), Some((at,45)));
    assert!(read()["observedMegabytes"].is_null());
    assert_eq!(check(HolderSample { footprint: FootprintSample::Unmeasured, ..sample }, true), None);
    assert!(read()["observedMegabytes"].is_null());
    assert!(receipt.retire(&timing()).unwrap());
}

#[test]
fn an_unknown_footprint_invalidates_old_credit_in_the_live_grant() {
    let scratch = Scratch::new("footprint-credit");
    let root = scratch.0.join("ledger");
    LedgerTransaction::initialize(&root).unwrap();
    let at = wall().unwrap();
    let mut sample = HolderSample { pid:u64::from(std::process::id()), start_ms:2, boot_at_ms:1, now_ms:at, footprint:FootprintSample::Measured(45) };
    let (waiter, grant) = wires(sample.pid, sample.start_ms, sample.boot_at_ms, at);
    let receipt = issue(&root, &waiter, &grant);
    let beat = |sample| receipt.check(&timing(), &|_| Some(sample), true, 1, &|| false).unwrap().unwrap().reading;
    let read = || acquire(&root).read_grant(receipt.id()).unwrap().unwrap();
    assert_eq!(beat(sample), Some((at,45)));
    assert_eq!(read()["observedMegabytes"], 45);
    sample.footprint = FootprintSample::Unmeasured;
    assert_eq!(beat(sample), None);
    assert_eq!(read()["observedMegabytes"], 45);
    sample.footprint = FootprintSample::Unknown;
    assert_eq!(beat(sample), None);
    assert!(read()["observedMegabytes"].is_null());
    assert_eq!(read()["footprintUnknown"], true);
    assert!(beat(HolderSample { footprint: FootprintSample::Unmeasured, ..sample }).is_none());
    assert_eq!(read()["footprintUnknown"], true);
    assert_eq!(beat(HolderSample { footprint: FootprintSample::Measured(70), ..sample }), Some((at,70)));
    assert_eq!(read()["observedMegabytes"], 70);
    assert!(read().get("footprintUnknown").is_none());
    assert!(receipt.retire(&timing()).unwrap());
}

