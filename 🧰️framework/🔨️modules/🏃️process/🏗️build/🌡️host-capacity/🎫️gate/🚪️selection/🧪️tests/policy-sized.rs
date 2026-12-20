//! 🧮️ Checks nominal plans separately from the live nonretained bookings.
use super::*;

fn cases() -> Vec<Value> { serde_json::from_str(include_str!("plan-policy.json")).unwrap() }

#[test]
fn shared_scheduler_books_the_policy_selected_jobs_and_actual_memory() {
    let (gate,policy)=setup();
    let root=std::env::temp_dir();
    let now=1_000_000;
    let owner=HolderSample{pid:u64::from(std::process::id()),start_ms:now-50,boot_at_ms:now-900_000,now_ms:now,footprint: semio_framework_capacity_ledger::FootprintSample::Unmeasured};
    for row in cases() {
        let n=|name|row[name].as_u64().unwrap();
        let args=[format!("--operation={}",row["operation"].as_str().unwrap()).into(),format!("--jobs={}",n("wantedJobs")).into(),
            "--".into(),"tool".into()];
        let prepared=request::prepare(&args,&root,"pending-1234",None,&policy).unwrap();
        let pending=Pending::new(&root,&prepared,owner,None).unwrap();
        assert_eq!(pending.minimum_memory,n("minimum"));
        let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":row["cores"],"totalMegabytes":row["total"],
            "availableMegabytes":row["available"],"pressure":"normal","swapUsedMegabytes":0,
            "swapOutMegabytesPerSecond":0,"load":1,"openFiles":100,"openFilesMaximum":250000,"attachedImages":null});
        let roster=Roster{grants:vec![],waiters:vec![pending.waiter.clone()]};
        let picked=policy::pick(&gate,&pending,&host,&roster,now,&||false).unwrap();
        let policy::Choice::Admit{jobs,memory,..}=picked else { panic!("policy should admit {}",row["name"]); };
        let plan=prepared.request.plan(n("total"),jobs,&gate.plan).unwrap();
        assert_eq!((jobs,memory,plan.cpu,plan.fixed_megabytes,plan.memory_megabytes),
            (n("jobs"),n("booked"),n("cpu"),n("fixed"),n("variable")),"{}",row["name"]);
    }
}

const CHILD: &str = "SEMIO_TEST_POLICY_SIZED_CHILD";

#[test]
fn command() {
    let Some(marker)=std::env::var_os(CHILD) else { return; };
    let id=std::env::var("SEMIO_HOST_CAPACITY_GRANT").unwrap();
    let root=PathBuf::from(std::env::var_os("SEMIO_HOST_CAPACITY_DIRECTORY").unwrap());
    let row:Value=serde_json::from_slice(&fs::read(root.join("grants").join(format!("{id}.json"))).unwrap()).unwrap();
    let plan:Value=serde_json::from_str(&std::env::var("SEMIO_HOST_CAPACITY_PLAN").unwrap()).unwrap();
    assert_eq!(row["operation"],"tool-query");
    assert_eq!(row["reservedMegabytes"],512);
    assert_eq!(row["jobs"],1);
    assert_eq!(row["cpu"],1);
    assert!(row.get("retainReservation").is_none());
    assert_eq!(plan["fixedMegabytes"],512);
    assert_eq!(plan["memoryMegabytes"],0);
    assert_eq!(plan["id"],id);
    assert_eq!(std::env::var("SEMIO_BUILD_PARALLEL").unwrap(),"original");
    let (gate, policy)=setup();
    let nested=prepare(&policy,&root,64,"batch",&[root.join("never-runs").into_os_string()]);
    let inherited=run_inherited(&root,&nested,&gate,&id,None,&||None,&||Ok(()));
    assert!(matches!(inherited,Err(InheritedError::Admission(Error::Ledger(error))) if error.kind()==io::ErrorKind::InvalidData));
    fs::write(marker,id).unwrap();
    std::process::exit(7);
}

#[test]
fn real_policy_run_holds_and_retires_nonretained_booking() {
    let root=Scratch::new("policy");
    let (gate,policy)=setup();
    let marker=root.0.join("child");
    let args=["--operation=tool-query".into(),"--jobs=5".into(),"--".into(),std::env::current_exe().unwrap().into_os_string(),
        "--exact".into(),"tests::policy_sized::command".into()];
    let prepared=request::prepare(&args,&root.0,"policy-1234",None,&policy).unwrap();
    let mut previous=Value::Null;
    let mut sample=|| {
        let sample=gate.sample_host(&previous,None,None,&clock,&|_,_|None,&||false)?;
        previous=json!({"host":sample.host.clone(),"swappedOutMegabytes":sample.swapped_out_megabytes});
        Some(sample)
    };
    let result=wait_owned(&root.0,&prepared,&gate,Ports {
        session:None,sample:&mut sample,holder:&observe_holder,now:&clock,warden:&||Ok(None),cancelled:&||false,progress:&mut |_|{},
        deadline:Some(Instant::now()+Duration::from_secs(8)),
    }).unwrap();
    assert_eq!((result.reserved_megabytes,result.plan.jobs,result.plan.cpu),(512,1,1));
    let mut command=prepared.command();
    command.env(CHILD,&marker).env("SEMIO_BUILD_PARALLEL","original");
    let status=result.run_with_start(command,&gate.monitor().unwrap(),&observe_holder,&||None,&||Ok(())).unwrap();
    assert_eq!(status,7);
    assert_eq!(fs::read_to_string(marker).unwrap(),"policy-1234");
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
    assert!(root.0.join("grants").read_dir().unwrap().next().is_none());
}

#[test]
fn supplemental_booking_charges_the_paid_amount_until_scope_exit() {
    let row: Value = serde_json::from_str(include_str!("supplemental-paid.json")).unwrap();
    let (gate, _) = setup();
    let scratch = Scratch::new("supplemental");
    let text = |key: &str| row[key].as_str().unwrap();
    let number = |key: &str| row[key].as_u64().unwrap();
    let request = request::Request::supplemental(text("id"), None, number("extra"), number("floor")).unwrap();
    let mut worker = std::process::Command::new(std::env::current_exe().unwrap());
    worker.current_dir(&scratch.0);
    let prepared = Prepared::for_tool(request, &worker).unwrap();
    let session = Session::new(text("session"), number("weight")).unwrap();
    let mut sample = || Some(Sample { host: json!({"version":1,"atMs":clock(),"platform":"linux","cores":1,
        "totalMegabytes":row["total"],"availableMegabytes":row["available"],"pressure":"normal",
        "swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":100,"openFilesMaximum":250000,"attachedImages":null}), swapped_out_megabytes:None });
    let grant = wait_owned(&scratch.0, &prepared, &gate, Ports {
        session:Some(&session), sample:&mut sample, holder:&observe_holder, now:&clock, warden:&||Ok(None),
        cancelled:&||false, progress:&mut |_|{}, deadline:Some(Instant::now()+Duration::from_secs(4)),
    }).unwrap();
    let paid = grant.reserved_megabytes;
    assert!((number("floor")..number("extra")).contains(&paid));
    let outcome = grant.run_scope(&gate.monitor().unwrap(), &observe_holder, &||None, |scope| {
        let live = LedgerTransaction::try_acquire(&scratch.0).unwrap().unwrap().roster(&||false).unwrap();
        assert_eq!(live.grants.len(), 1);
        assert_eq!(live.grants[0]["session"], row["session"]);
        assert_eq!(live.grants[0]["label"], "unit-growth");
        assert_eq!(live.grants[0]["reservedMegabytes"], paid);
        assert_eq!(live.grants[0]["plan"]["fixedMegabytes"], row["extra"]);
        scope.reserved_megabytes().unwrap()
    }).unwrap();
    assert!(matches!(outcome, ScopedOutcome::Completed(confirmed) if confirmed == paid));
    assert!(scratch.0.join("grants").read_dir().unwrap().next().is_none());
}
