//! 🧪️ Exercises warden, lane and physical exact grant selection.
use super::*;
use semio_framework_capacity_ledger::{Minimum, Roster};
use semio_framework_capacity_decision as decision;
use std::{ffi::{OsStr, OsString}, fs, path::PathBuf, sync::atomic::{AtomicBool, Ordering}, time::{SystemTime, UNIX_EPOCH}};

fn setup() -> (GatePolicy, Policy) {
    let source=include_str!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json");
    let mut build: Value=serde_json::from_str(source).unwrap();
    build["hostCapacity"].as_object_mut().unwrap().remove("lightLane");
    build["hostCapacity"]["wait"]["headOfLineMilliseconds"]=60000.into();
    (GatePolicy::from_host_policy(build["hostCapacity"].to_string().as_bytes()).unwrap(),
        Policy::from_build_policy(build.to_string().as_bytes()).unwrap())
}

fn prepare(policy: &Policy, cwd: &Path, memory:u64, priority:&str, argv:&[OsString]) -> Prepared {
    let mut args=vec![format!("--memory={memory}").into(),"--".into()];
    args.extend_from_slice(argv);
    request::prepare(&args,cwd,"pending-1234",Some(OsStr::new(priority)),policy).unwrap()
}

fn clock() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }

#[test]
fn a_top_marked_row_stays_the_published_waiter_in_the_neutral_cases() {
    let cases:Vec<Value>=serde_json::from_str(include_str!("marked-waiter.json")).unwrap();
    for row in cases { assert_eq!(same_waiter(&row["original"],&row["projected"]), row["same"] == true, "{}", row["name"]); }
}

#[test]
fn warden_predicate_matches_the_neutral_cases() {
    let cases:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in cases {
        let warden=(!row["warden"].is_null()).then_some(&row["warden"]);
        let verdict = policy::warden_admission(warden,row["need"].as_u64().unwrap(),row["operation"].as_str().unwrap(),row["now"].as_u64().unwrap(),row["pressure"].as_str().unwrap_or("normal")).unwrap();
        assert_eq!(verdict.hold, row["hold"] == true, "{}", row["name"]);
        assert_eq!(verdict.held_subjects, row["held"].as_u64().unwrap(), "{}", row["name"]);
        let projected = verdict.project_host(&json!({"availableMegabytes": 4096}));
        assert_eq!(projected["availableMegabytes"], 4096);
        assert_eq!(projected["wardenHeldSubjects"].as_u64(), row["held"].as_u64().filter(|held| *held != 0), "{}", row["name"]);
    }
}

#[test]
fn retained_scheduler_reserve_and_unapplied_idle_loans_stay_effective() {
    let (_, policy) = setup();
    let cases: Vec<Value> = serde_json::from_str(include_str!("decisions.json")).unwrap();
    let root = std::env::temp_dir();
    for row in cases {
        let mut document = policy.document().clone();
        if row["adjustReserve"] == true {
            document["memory"]["interactiveReserveBasisPoints"] = 0.into();
            document["memory"]["interactiveReserveMinimumMegabytes"] = 0.into();
        }
        let gate = GatePolicy::from_policy(Policy::from_document(document).unwrap()).unwrap();
        let n = |name| row[name].as_u64().unwrap();
        let now = n("now");
        let owner = HolderSample { pid: u64::from(std::process::id()), start_ms: now - 50, boot_at_ms: now - 900_000,
            now_ms: now, footprint: FootprintSample::Unmeasured };
        let host = json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":row["total"],
            "availableMegabytes":row["available"],"pressure":"normal","swapUsedMegabytes":0,
            "swapOutMegabytesPerSecond":0,"load":1,"openFiles":100,"openFilesMaximum":250000,"attachedImages":null});
        let mut grant = json!({"revision":1,"id":"running-1234","operation":row["heldOperation"],"jobs":1,"cpu":1,
            "reservedMegabytes":row["held"],"retainReservation":true,"priority":"batch","observedMegabytes":0,
            "admittedAtMs":now-n("heldAge"),"pid":321,"startMs":1000,"bootAtMs":100000});
        if let Some(extra) = row["heldExtra"].as_object() { grant.as_object_mut().unwrap().extend(extra.clone()); }
        let args = [format!("--memory={}", n("wanted")).into(), format!("--operation={}", row["operation"].as_str().unwrap()).into(),
            "--".into(), "tool".into()];
        let prepared = request::prepare(&args, &root, "pending-1234", Some(OsStr::new(row["priority"].as_str().unwrap())), &policy).unwrap();
        let pending = Pending::new(&root, &prepared, owner, None).unwrap();
        let mut waiters = vec![pending.waiter.clone()];
        waiters.extend(row["waitersExtra"].as_array().cloned().unwrap_or_default());
        let mut grants = vec![grant];
        grants.extend(row["grantsExtra"].as_array().cloned().unwrap_or_default());
        let roster = Roster { grants, waiters };
        let result = policy::pick(&gate, &pending, &host, &roster, now, &||false).unwrap();
        let actual = match result {
            policy::Choice::Admit { .. } => "admit".to_owned(),
            policy::Choice::Wait(Wait::Lane) => "lane".to_owned(),
            policy::Choice::Wait(Wait::Loan) => "loan".to_owned(),
            policy::Choice::Wait(Wait::Capacity(capacity)) | policy::Choice::Unreachable { capacity, .. } => { if capacity.reason != row["result"] { eprintln!("{}: {:?}", row["name"], capacity.facts); } capacity.reason }
            policy::Choice::Wait(other) => panic!("{}: {other:?}", row["name"]),
        };
        assert_eq!(actual, row["result"], "{}", row["name"]);
    }
}

#[test]
fn exact_lane_loan_is_stamped_and_excludes_a_light_waiter() {
    let source=include_str!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json");
    let mut build:Value=serde_json::from_str(source).unwrap();
    build["hostCapacity"]["memory"]["floorBasisPoints"]=1250.into();
    build["hostCapacity"]["lightLane"]=json!({"megabytes":2048,"maximumRequestMegabytes":1024});
    let policy=Policy::from_build_policy(build.to_string().as_bytes()).unwrap();
    let gate=GatePolicy::from_host_policy(build["hostCapacity"].to_string().as_bytes()).unwrap();
    let root=std::env::temp_dir();
    let now=1_000_000;
    let owner=HolderSample{pid:u64::from(std::process::id()),start_ms:now-50,boot_at_ms:now-900_000,now_ms:now,footprint: FootprintSample::Unmeasured};
    let prepared=prepare(&policy,&root,5000,"batch",&["tool".into()]);
    let pending=Pending::new(&root,&prepared,owner,None).unwrap();
    let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":16384,"availableMegabytes":9000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":1000,"openFilesMaximum":245760,"attachedImages":null});
    let roster=Roster{grants:vec![],waiters:vec![pending.waiter.clone()]};
    let policy::Choice::Admit{jobs,memory,reason,admission}=policy::pick(&gate,&pending,&host,&roster,now,&||false).unwrap() else { panic!("the full lane loan must be admitted"); };
    assert_eq!((jobs,memory,reason),(1,5000,"lane-loan"));
    let admission=admission.expect("loan must have an admission trace");
    assert_eq!(admission["reason"],"lane-loan");
    assert_ne!(admission["rule"],"lane-loan");
    let schema:Value=serde_json::from_str(include_str!("../../../🧬️schema/🔣️.json")).unwrap();
    assert!(schema["definitions"]["Rule"]["enum"].as_array().unwrap().contains(&admission["rule"]));
    let light=prepare(&policy,&root,256,"batch",&["tool".into()]);
    let light_pending=Pending::new(&root,&light,owner,None).unwrap();
    let light_roster=Roster{grants:vec![],waiters:vec![light_pending.waiter.clone()]};
    let policy::Choice::Admit{memory:light_memory,reason:light_reason,..}=policy::pick(&gate,&light_pending,&host,&light_roster,now,&||false).unwrap() else { panic!("the full light-lane grant must be admitted"); };
    assert_eq!((light_memory,light_reason),(256,"light-lane"));
    let mut waiter=light_pending.waiter;
    waiter["request"]["id"]="light-1234".into();
    let borrower=json!({"id":"borrower-1234","operation":"command","jobs":1,"cpu":1,"reservedMegabytes":5000,"observedMegabytes":0,"admittedAtMs":now,"pid":321,"startMs":1000,"bootAtMs":100000,"priority":"batch","admission":admission});
    let evaluated=decision::evaluate(gate.plan.document(),&decision::with_unmanaged(&host,&[borrower.clone()]),&[borrower],&[waiter],now as f64,&||false).unwrap();
    assert_eq!(evaluated["decisions"][0]["verdict"],"wait");
    assert_eq!(evaluated["decisions"][0]["reason"],"queue-order");
    let scratch=Scratch::new("lane-loan");
    let held=prepare(&policy,&scratch.0,5000,"batch",&["tool".into()]);
    let mut sample=||{let mut current=host.clone();current["atMs"]=clock().into();Some(Sample{host:current,swapped_out_megabytes:None})};
    let booked=wait_owned(&scratch.0,&held,&gate,Ports{session:None,sample:&mut sample,holder:&observe_holder,now:&clock,warden:&||Ok(None),cancelled:&||false,progress:&mut |_|{},deadline:Some(Instant::now()+Duration::from_secs(4))}).unwrap();
    assert_eq!(booked.reserved_megabytes,5000);
    let live=LedgerTransaction::try_acquire(&scratch.0).unwrap().unwrap().roster(&||false).unwrap();
    assert_eq!(live.grants.len(),1);
    assert_eq!(live.grants[0]["admission"]["reason"],"lane-loan");
    drop(booked);
}

#[test]
fn vanished_owners_leave_no_competing_ownership() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("vanished.json")).unwrap();
    for row in cases {
        let dead: Vec<u64> = row["absent"].as_array().unwrap().iter().map(|pid| pid.as_u64().unwrap()).collect();
        let mut roster = Roster { grants: row["grants"].as_array().unwrap().clone(), waiters: row["waiters"].as_array().unwrap().clone() };
        let reclaimed = policy::without_vanished(&mut roster, &|pid| dead.contains(&pid));
        assert_eq!(reclaimed.len(), row["reclaimed"].as_u64().unwrap() as usize, "{}", row["name"]);
        assert_eq!(policy::competing_ownership(&roster, None), row["competing"] == true, "{}", row["name"]);
    }
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let raw=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        fs::create_dir_all(&raw).unwrap();
        let root=raw.canonicalize().unwrap().join(format!("cap-{name}-{}",std::process::id()));
        LedgerTransaction::initialize(&root).unwrap();
        Self(root)
    }
}
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

#[test]
fn exact_selected_child_fixture() {
    let Ok(path)=std::env::var("SEMIO_ADMISSION_SELECTED_MARKER") else { return; };
    let id=std::env::var("SEMIO_HOST_CAPACITY_GRANT").unwrap();
    let directory=PathBuf::from(std::env::var_os("SEMIO_HOST_CAPACITY_DIRECTORY").unwrap());
    let row:Value=serde_json::from_slice(&fs::read(directory.join("grants").join(format!("{id}.json"))).unwrap()).unwrap();
    assert_eq!(row["id"],id);
    assert_eq!(row["retainReservation"],true);
    assert_eq!(row["reservedMegabytes"],64);
    assert_eq!(row["cpu"],1);
    assert_eq!(row["session"],"01ab23cd45ef.agent");
    assert!(row.get("weight").is_none());
    fs::write(path,id).unwrap();
    std::process::exit(7);
}

#[test]
fn real_host_decision_issues_receipt_and_keeps_retained_child_custody() {
    let root=Scratch::new("select");
    let (gate,policy)=setup();
    let marker=root.0.join("child");
    let argv=[std::env::current_exe().unwrap().into_os_string(),"--exact".into(),"tests::exact_selected_child_fixture".into()];
    let prepared=prepare(&policy,&root.0,64,"batch",&argv);
    let mut previous=Value::Null;
    let mut sample=|| {
        let sample=gate.sample_host(&previous,None,None,&clock,&|_,_|None,&||false)?;
        previous=json!({"host":sample.host.clone(),"swappedOutMegabytes":sample.swapped_out_megabytes});
        Some(sample)
    };
    let session=Session::new("01ab23cd45ef.agent", 4).unwrap();
    assert!(Session::new("01ab23cd45ef.AGENT", 4).is_err());
    assert!(Session::new("01ab23cd45ef.agent", 17).is_err());
    let start=Instant::now();
    let timeout=Duration::from_secs(8);
    let result=wait_exact(&root.0,&prepared,&gate,Ports {
        session:Some(&session),sample:&mut sample,holder:&observe_holder,now:&clock,warden:&||Ok(None),cancelled:&||false,progress:&mut |why|eprintln!("{why:?}"),
        deadline:Some(start+timeout),
    }).unwrap();
    let mut command=prepared.command();
    command.env("SEMIO_ADMISSION_SELECTED_MARKER",&marker);
    let code=result.receipt.run(&result.plan.wire().unwrap(),Minimum{memory:64,cpu:1},command,&gate.monitor().unwrap(),&observe_holder,&||None).unwrap();
    assert_eq!(code,7);
    assert_eq!(fs::read_to_string(marker).unwrap(),"pending-1234");
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
    assert!(root.0.join("grants").read_dir().unwrap().next().is_none());

    let stopped=AtomicBool::new(false);
    let guarded=prepare(&policy,&root.0,3072,"batch",&argv);
    let result=wait_exact(&root.0,&guarded,&gate,Ports {
        session:Some(&session),sample:&mut sample,holder:&observe_holder,now:&clock,warden:&||Ok(Some(json!({"atMs":clock(),"hold":true,"level":"danger"}))),
        cancelled:&||stopped.load(Ordering::Acquire),progress:&mut |why|{
            assert_eq!(why,&Wait::Warden);
            let waiter=root.0.join("queue").read_dir().unwrap().next().unwrap().unwrap().path();
            let wire:Value=serde_json::from_slice(&fs::read(waiter).unwrap()).unwrap();
            assert_eq!(wire["session"],"01ab23cd45ef.agent");
            assert_eq!(wire["weight"],4);
            stopped.store(true,Ordering::Release);
        },
        deadline:Some(Instant::now()+timeout),
    });
    assert!(matches!(result,Err(Error::Cancelled)));
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
    assert!(root.0.join("grants").read_dir().unwrap().next().is_none());
}

#[path = "inherited.rs"]
mod inherited;

#[path = "policy-sized.rs"]
mod policy_sized;

#[path = "quoted-ask.rs"]
mod quoted_ask;

#[path = "stress.rs"]
mod stress;

#[path = "unfittable.rs"]
mod unfittable;

#[test]
fn parentless_graph_owner_holds_only_a_physically_paid_floor_and_starts_its_owned_child() {
    let root=Scratch::new("resident-graph");
    let (gate,_)=setup();
    let marker=root.0.join("child");
    let mut command=std::process::Command::new(std::env::current_exe().unwrap());
    command.current_dir(&root.0).args(["--exact","tests::paid_graph_child"]);
    command.env("SEMIO_GRAPH_ADMISSION_TEST_MARK",&marker);
    let request=request::Request::graph_plan("graph-1234",request::GraphPlanSizing{
        wanted_megabytes:6144,minimum_megabytes:Some(3072),floor_megabytes:Some(2048),
        queued_since_ms:Some(clock()-1234),expected_milliseconds:Some(60000),
    }).unwrap();
    let prepared=Prepared::for_tool(request,&command).unwrap();
    let host=||json!({"version":1,"atMs":clock(),"platform":"darwin","cores":8,"totalMegabytes":8192,
        "availableMegabytes":4600,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,
        "load":0,"openFiles":0,"openFilesMaximum":250000,"attachedImages":null});
    let booked=wait_graph_plan(&root.0,&prepared,&gate,Ports{
        session:None,sample:&mut ||Some(Sample{host:host(),swapped_out_megabytes:None}),holder:&observe_holder,
        now:&clock,warden:&||Ok(None),cancelled:&||false,progress:&mut |why|eprintln!("{why:?}"),
        deadline:Some(Instant::now()+Duration::from_secs(8)),
    }).unwrap();
    assert!((2048..6144).contains(&booked.reserved_megabytes));
    assert_eq!(booked.reserved_megabytes,booked.plan.memory_megabytes);
    let path=root.0.join("grants/graph-1234.json");
    let row:Value=serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(row["processAttachmentMode"],"tree-with-attachments");
    assert_eq!(row["label"],"graph-plan");
    assert_eq!(row["plan"]["memoryMegabytes"],booked.reserved_megabytes);
    assert_eq!(row["arrivedAtMs"],prepared.request.graph_plan_sizing().unwrap().queued_since_ms.unwrap());
    assert!(!marker.exists());
    let paid=booked.reserved_megabytes;
    let code=booked.run_with_start(command,&gate.monitor().unwrap(),&observe_holder,&||None,&||Ok(())).unwrap();
    assert_eq!(code,7);
    assert_eq!(fs::read_to_string(marker).unwrap(),paid.to_string());
    assert!(root.0.join("grants").read_dir().unwrap().next().is_none());
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
}

#[test]
fn paid_graph_child() {
    let Ok(path)=std::env::var("SEMIO_GRAPH_ADMISSION_TEST_MARK") else { return; };
    let plan:Value=serde_json::from_str(&std::env::var("SEMIO_HOST_CAPACITY_PLAN").unwrap()).unwrap();
    fs::write(path,plan["memoryMegabytes"].as_u64().unwrap().to_string()).unwrap();
    std::process::exit(7);
}

#[test]
fn cancelled_native_request_conserves_the_active_shared_upgrade() {
    let contract: Value = serde_json::from_str(include_str!("../../🧪️tests/shared-writer.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/transitions.json")).unwrap();
    let root = Scratch::new("shared-upgrade");
    let (gate, policy) = setup();
    let owner = observe_holder(u64::from(std::process::id())).unwrap();
    let mut grant = fixture["grant"].clone();
    grant.as_object_mut().unwrap().remove("revision");
    grant["rebuildScope"] = "retained-scope".into();
    assert!(!policy::competing_ownership(&Roster { grants: vec![grant.clone()], waiters: vec![] }, None));
    let mut active_rebuild = grant.clone();
    active_rebuild["rebuildBookedAtMs"] = clock().into();
    assert!(policy::competing_ownership(&Roster { grants: vec![active_rebuild], waiters: vec![] }, None));
    let mut upgrade = fixture["waiter"].clone();
    for row in [&mut grant, &mut upgrade] {
        row["pid"] = owner.pid.into();
        row["startMs"] = owner.start_ms.into();
    }
    grant["admittedAtMs"] = clock().into();
    grant["bootAtMs"] = owner.boot_at_ms.into();
    upgrade["upgrade"] = true.into();
    upgrade["arrivedAtMs"] = clock().into();
    let protocol = semio_framework_capacity_schema::DOCUMENT["definitions"]["Protocol"]["const"]["grantFormat"].clone();
    let grant_path = root.0.join("grants").join(fixture["grantFile"].as_str().unwrap());
    let upgrade_path = root.0.join("queue").join(format!("{:015}-{}.json",
        upgrade["arrivedAtMs"].as_u64().unwrap(), upgrade["request"]["id"].as_str().unwrap()));
    fs::write(root.0.join("grants").join(fixture["formatFile"].as_str().unwrap()),
        serde_json::to_vec(&json!({"format":protocol})).unwrap()).unwrap();
    fs::write(&grant_path, serde_json::to_vec(&grant).unwrap()).unwrap();
    fs::write(&upgrade_path, serde_json::to_vec(&upgrade).unwrap()).unwrap();
    let argv = [std::env::current_exe().unwrap().into_os_string()];
    let prepared = prepare(&policy, &root.0, 64, "batch", &argv);
    let cancel = AtomicBool::new(false);
    let outcome = wait_exact(&root.0, &prepared, &gate, Ports {
        session: None,
        sample: &mut || Some(Sample {
            host: json!({"version":1,"atMs":clock(),"platform":"darwin","cores":8,"totalMegabytes":16384,
                "availableMegabytes":12000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,
                "load":0,"openFiles":0,"openFilesMaximum":250000,"attachedImages":null}),
            swapped_out_megabytes: None,
        }),
        holder: &observe_holder, now: &clock, warden: &|| Ok(None),
        cancelled: &|| cancel.load(Ordering::Acquire),
        progress: &mut |wait| {
            assert_eq!(wait, &Wait::Loan);
            cancel.store(true, Ordering::Release);
        },
        deadline: Some(Instant::now() + Duration::from_secs(8)),
    });
    assert!(matches!(outcome, Err(Error::Cancelled)));
    let tx = LedgerTransaction::try_acquire(&root.0).unwrap().unwrap();
    let rows = tx.roster(&|| false).unwrap();
    assert_eq!(rows.grants, vec![grant]);
    assert_eq!(rows.grants[0]["reservedMegabytes"], contract["activeMegabytes"]);
    assert_eq!(rows.waiters, vec![upgrade]);
    assert_eq!(fs::read_dir(root.0.join("queue")).unwrap().count(), 1);
}

#[test]
fn the_compiler_grant_of_a_cargo_launch_is_the_whole_reservation_it_holds_and_never_less_than_its_plan() {
    assert_eq!(compiler_grant_megabytes(2048,4027),4027);
    assert_eq!(compiler_grant_megabytes(2048,2048),2048);
    assert_eq!(compiler_grant_megabytes(4096,1024),4096);
    assert_eq!(compiler_grant_megabytes(0,0),0);
}


#[test]
fn stable_contract_refuses_only_readable_matching_observations() {
    let output=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base=output.join(format!("capacity-contract-{}",std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let schema=base.join("schema.json");
    let policy=base.join("policy.json");
    std::fs::write(&schema,br#"{"version":1}"#).unwrap();
    std::fs::write(&policy,br#"{"version":2}"#).unwrap();
    let mismatch=|a:&Value,b:&Value|a["version"]!=b["version"];
    assert!(stable_contract_mismatch(&schema,&policy,mismatch));
    std::fs::write(&policy,br#"{"version":1}"#).unwrap();
    assert!(!stable_contract_mismatch(&schema,&policy,mismatch));
    std::fs::write(&policy,b"{").unwrap();
    assert!(!stable_contract_mismatch(&schema,&policy,mismatch));
    std::fs::remove_file(&policy).unwrap();
    assert!(!stable_contract_mismatch(&schema,&policy,mismatch));
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn small_fixed_requests_the_light_lane_admits_are_never_left_waiting_for_the_exact_reservation() {
    let build: Value=serde_json::from_str(include_str!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    assert!(build["hostCapacity"]["lightLane"].is_object(), "the shipped policy declares the lane");
    let gate=GatePolicy::from_host_policy(build["hostCapacity"].to_string().as_bytes()).unwrap();
    let policy=Policy::from_build_policy(build.to_string().as_bytes()).unwrap();
    let fixture: Value=serde_json::from_str(include_str!("../../../🧪️tests/🧰️small-queries/🧫️fixtures/🔣️.json")).unwrap();
    let root=std::env::temp_dir();
    let now=fixture["nowMs"].as_u64().unwrap();
    let total=fixture["totalMegabytes"].as_u64().unwrap();
    let owner=HolderSample { pid: u64::from(std::process::id()), start_ms: now - 50, boot_at_ms: now - 900_000, now_ms: now, footprint: FootprintSample::Unmeasured };
    let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":total,"availableMegabytes":fixture["availableMegabytes"],"pressure":"normal",
        "swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":100,"openFilesMaximum":250000,"attachedImages":null});
    for row in fixture["cases"].as_array().unwrap() {
        let request=policy.fixed_tool("pending-1234",row["operation"].as_str().unwrap(),row["kind"].as_str().unwrap(),
            Some(OsStr::new(row["priority"].as_str().unwrap())),total).unwrap();
        assert_eq!(request.fixed_megabytes,row["fixedMegabytes"].as_u64().unwrap(),"{}: the fixture books what the shipped policy books",row["name"]);
        let mut command=std::process::Command::new("tool");
        command.current_dir(&root);
        let prepared=Prepared::for_tool(request,&command).unwrap();
        let pending=Pending::new(&root,&prepared,owner,None).unwrap();
        let mut grants: Vec<Value>=fixture["grants"].as_array().unwrap().clone();
        for grant in &mut grants { grant["revision"]=1.into(); grant["priority"]="batch".into(); grant["retainReservation"]=true.into(); }
        let roster=Roster { grants, waiters: vec![fixture["queued"].clone(), pending.waiter.clone()] };
        match policy::pick(&gate,&pending,&host,&roster,now,&||false).unwrap() {
            policy::Choice::Admit { memory, reason, .. } => {
                assert_eq!(memory,row["memory"].as_u64().unwrap(),"{}",row["name"]);
                assert_eq!(reason,row["reason"].as_str().unwrap(),"{}",row["name"]);
            }
            policy::Choice::Wait(wait) => panic!("{}: waits for {wait:?}",row["name"]),
            policy::Choice::Unreachable { capacity, .. } => panic!("{}: unreachable {}",row["name"],capacity.reason),
        }
    }
}

#[path = "../../../🛡️warden/🪓️memory-safety/🧪️tests/final-tick.rs"]
mod warden_final_tick;
