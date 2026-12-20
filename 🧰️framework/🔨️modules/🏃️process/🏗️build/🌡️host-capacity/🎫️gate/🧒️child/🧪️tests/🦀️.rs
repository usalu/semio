//! 🧪️ Checks the launch, inheritance, and stop vectors without manufacturing a gate.
use super::*;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Authority<'a> {
    row: &'a Value,
    plan: String,
    directory: PathBuf,
    observations: AtomicUsize,
    stops: AtomicUsize,
}
impl HeldAdmission for Authority<'_> {
    fn inheritance(&self) -> Inheritance<'_> {
        Inheritance { id: self.row["issued"].as_str().unwrap(), directory: &self.directory, plan: &self.plan, phase_marks: true }
    }
    fn observe(&self) -> Option<Reservation> {
        self.observations.fetch_add(1, Ordering::Relaxed);
        let row = &self.row["reservation"];
        Some(Reservation { id: row["id"].as_str()?.into(), jobs: row["jobs"].as_u64()?, cpu: row["cpu"].as_u64()?,
            memory: row["reservedMegabytes"].as_u64()?, retained: row["retainReservation"].as_bool()? })
    }
    fn stop(&self) -> Option<Stop> {
        self.stops.fetch_add(1, Ordering::Relaxed);
        match self.row["stop"].as_str()? {
            "interrupt" => Some(Stop::Interrupt),
            "terminate" => Some(Stop::Terminate),
            "preempt" => Some(Stop::Preempted),
            _ => panic!("unexpected stop"),
        }
    }
}

#[test]
fn issued_child_preserves_exact_launch_and_refuses_unowned_effects() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in &rows {
        let directory = std::env::temp_dir();
        let authority = Authority { row, plan: row["plan"].to_string(), directory: directory.clone(),
            observations: AtomicUsize::new(0), stops: AtomicUsize::new(0) };
        let minimum = Minimum { memory: row["minimum"]["memory"].as_u64().unwrap(), cpu: row["minimum"]["cpu"].as_u64().unwrap() };
        let mut command = Command::new("not invoked");
        command.current_dir(&directory).args(["", "--flag", "Köln 🎫"]).env("SEMIO_HOST_CAPACITY_GRANT", "forged");
        let mut effects = 0;
        let result = with_child(&authority,Launch{minimum,nominal:None,parallel:true},command, |command, observed| {
            assert!(std::ptr::eq(observed, &authority));
            assert_eq!(command.get_current_dir(), Some(directory.as_path()));
            assert_eq!(command.get_args().collect::<Vec<_>>(), ["", "--flag", "Köln 🎫"].map(OsStr::new));
            let env: std::collections::BTreeMap<_, _> = command.get_envs().collect();
            assert_eq!(env[OsStr::new("SEMIO_HOST_CAPACITY_GRANT")], Some(OsStr::new("owned-1234")));
            assert_eq!(env[OsStr::new("SEMIO_BUILD_PARALLEL")], Some(OsStr::new("1")));
            assert_eq!(env[OsStr::new("SEMIO_HOST_CAPACITY_HANDOVER")], None);
            effects += 1;
            Ok(Settlement::Exited(7))
        });
        match row["expected"].as_str().unwrap() {
            "spawn" => { assert_eq!(result.unwrap(), 7); assert_eq!(effects, 1); }
            "unavailable" => { assert!(matches!(result, Err(Error::Reservation { .. })), "{row}"); assert_eq!(effects, 0); }
            stop => { assert_eq!(result.unwrap(), code(stop), "{row}"); assert_eq!(effects, 0); }
        }
        let attempts = authority.observations.load(Ordering::Relaxed);
        assert_eq!(attempts, if row["stop"].is_string() { 0 } else { 1 });
    }
}

#[test]
fn policy_launch_requires_the_booked_resources_and_issued_nominal_fields() {
    let owned=Nominal{variable:0,fixed:3072};
    let minimum=Minimum{memory:2964,cpu:2};
    let id="owned-1234";
    for (booked,retained,fixed,launch) in [(2964,false,3072,true),(2963,false,3072,false),(2964,true,3072,false),(2964,false,2964,false)] {
        let row=serde_json::json!({"issued":id,"reservation":{"id":id,"jobs":1,"cpu":2,"reservedMegabytes":booked,"retainReservation":retained}});
        let plan=serde_json::json!({"version":1,"id":id,"jobs":1,"cpu":2,"memoryMegabytes":0,"fixedMegabytes":fixed,"floorMegabytes":1536});
        let directory=std::env::temp_dir();
        let authority=Authority{row:&row,plan:plan.to_string(),directory,observations:AtomicUsize::new(0),stops:AtomicUsize::new(0)};
        let mut observed=false;
        let result=with_child(&authority,Launch{minimum,nominal:Some(&owned),parallel:false},Command::new("not invoked"),|command,_|{
            observed=true;
            assert!(command.get_envs().all(|(key,_)|key!="SEMIO_BUILD_PARALLEL"));
            Ok(Settlement::Exited(7))
        });
        assert_eq!(observed,launch);
        assert_eq!(result.ok(),launch.then_some(7));
    }
}

#[test]
fn scoped_capture_fences_each_child_and_the_outer_result(){
    struct Scoped<'a>{authority:Authority<'a>,boundary:u64,fault:&'a str,phase:AtomicUsize}
    impl HeldAdmission for Scoped<'_>{
        fn inheritance(&self)->Inheritance<'_>{self.authority.inheritance()}
        fn observe(&self)->Option<Reservation>{
            if self.phase.load(Ordering::Relaxed) as u64>=self.boundary&&self.fault=="custody"{return None;}
            self.authority.observe()
        }
        fn stop(&self)->Option<Stop>{
            if (self.phase.load(Ordering::Relaxed) as u64)<self.boundary{return None;}
            match self.fault{"preempt"=>Some(Stop::Preempted),"interrupt"=>Some(Stop::Interrupt),_=>None}
        }
    }
    let base:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row=base.iter().find(|row|row["expected"]=="spawn").unwrap();
    let cases:Vec<Value>=serde_json::from_str(include_str!("capture-scope.json")).unwrap();
    for case in cases{
        let authority=Authority{row,plan:row["plan"].to_string(),directory:std::env::temp_dir(),
            observations:AtomicUsize::new(0),stops:AtomicUsize::new(0)};
        let physical=Scoped{authority,boundary:case["boundary"].as_u64().unwrap_or(u64::MAX),
            fault:case["fault"].as_str().unwrap_or_default(),phase:AtomicUsize::new(0)};
        let minimum=Minimum{memory:row["minimum"]["memory"].as_u64().unwrap(),cpu:row["minimum"]["cpu"].as_u64().unwrap()};
        let mut stages=0;
        let result=with_scope(&physical,Launch{minimum,nominal:None,parallel:false},|scope|{
            for phase in 1..=2{
                physical.phase.store(phase,Ordering::Relaxed);
                let mut command=Command::new("not invoked");
                if let Err(error)=scope.prepare(&mut command){return Err(error);}
                assert!(command.get_envs().any(|(name,value)|name=="SEMIO_HOST_CAPACITY_GRANT"&&value==Some(OsStr::new("owned-1234"))));
                stages+=1;
            }
            physical.phase.store(3,Ordering::Relaxed);
            Ok("valid capture")
        });
        let name=match result{
            Ok(Ok(_))=>"completed",
            Err(ScopeError::Stopped(Stop::Preempted))|Ok(Err(ScopeError::Stopped(Stop::Preempted)))=>"preempt",
            Err(ScopeError::Stopped(Stop::Interrupt))|Ok(Err(ScopeError::Stopped(Stop::Interrupt)))=>"interrupt",
            Err(ScopeError::Child(_))|Ok(Err(ScopeError::Child(_)))=>"custody",
            other=>panic!("unexpected capture scope {other:?}"),
        };
        assert_eq!(name,case["settled"].as_str().unwrap(),"{case}");
        assert_eq!(stages,case["stages"].as_u64().unwrap(),"{case}");
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
fn configured_child_observation_requires_custody_and_matches_the_reaped_pid() {
    struct Trial<'a> {
        authority: Authority<'a>,
        state: AtomicUsize,
    }

    impl HeldAdmission for Trial<'_> {
        fn inheritance(&self) -> Inheritance<'_> { self.authority.inheritance() }
        fn observe(&self) -> Option<Reservation> {
            if self.state.load(Ordering::Acquire) == 1 { return None; }
            self.authority.observe()
        }
        fn stop(&self) -> Option<Stop> {
            (self.state.load(Ordering::Acquire) == 2).then_some(Stop::Interrupt)
        }
    }

    let base: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row = base.iter().find(|row| row["expected"] == "spawn").unwrap();
    let cases: Vec<Value> = serde_json::from_str(include_str!("attempt-lifecycle.json")).unwrap();
    for case in cases {
        let minimum = Minimum { memory: row["minimum"]["memory"].as_u64().unwrap(), cpu: row["minimum"]["cpu"].as_u64().unwrap() };
        let trial = Trial {
            authority: Authority { row, plan: row["plan"].to_string(), directory: std::env::temp_dir(),
                observations: AtomicUsize::new(0), stops: AtomicUsize::new(0) },
            state: AtomicUsize::new(0),
        };
        let events = std::cell::RefCell::new(Vec::new());
        let pid = std::cell::Cell::new(None);
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.arg("--list").stdout(std::process::Stdio::null());
        let result = with_scope(&trial, Launch { minimum, nominal: None, parallel: true }, |scope| {
            scope.run_configured_observed(command, |_, _| match case["action"].as_str().unwrap() {
                "complete" => Ok(()),
                "configure-error" => Err(io::Error::other("configuration refused")),
                "custody-lost" => { trial.state.store(1, Ordering::Release); Ok(()) }
                "cancelled" => { trial.state.store(2, Ordering::Release); Ok(()) }
                other => panic!("unexpected action {other}"),
            }, |child| {
                assert_ne!(child, std::process::id());
                pid.set(Some(child));
                events.borrow_mut().push("started");
            }, |child, status| {
                assert_eq!(pid.get(), Some(child));
                assert_eq!(status, 0);
                events.borrow_mut().push("settled");
            })
        }).and_then(|result| result);
        let code = result.unwrap_or_else(|error| error.stopped_status().unwrap_or(-1));
        assert_eq!((code >= 0).then_some(i64::from(code)), case["status"].as_i64());
        assert_eq!(serde_json::json!(events.into_inner()), case["events"]);
    }
}
