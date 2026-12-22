//! 🧭️ Connects the public reports to the machine's read-only admission observation.

use semio_framework_agent_sessions as session_store;
use semio_framework_process_lease_status as lease_status;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_fleet_status_readers::host_capacity;
use semio_framework_repo_tool_process as owned_child;
use semio_framework_capacity_sampling::profile as host_profile;
use semio_framework_repo_run_record as run_record;
use semio_framework_repo_scheduler_command as scheduler;
use serde_json::{Value,json};
use std::{collections::HashMap,ffi::OsString,io::{self,Write},path::{Path,PathBuf},process::Command,time::{Duration,Instant}};

/// 🧳️ The launcher input one capacity run is admitted from: the launcher arguments, the options before the operands and the operating-system operands after them.
pub struct Invocation<'a> {
    pub arguments: &'a [String],
    pub options: &'a [String],
    pub tail: &'a [OsString],
}

/// 📣️ Writes one diagnostic line of the capacity commands to the owner's terminal and reports a refused write instead of panicking.
pub type Diagnostic = fn(&[u8]) -> io::Result<()>;

/// 🛤️ The runtime preparation the owning command line supplies to the capacity commands, so that this crate never reaches back into the script runtime that dispatches to it.
pub trait Runtime {
    fn diagnostic(&self) -> Diagnostic;
    fn executable(&self, root: &Path, registry: &Value, name: &str, env: version::Environment<'_>) -> Option<PathBuf>;
    fn prepare_workspace(&self, root: &Path, registry: &Value, args: &[String], env: version::Environment<'_>) -> Option<Result<(), i32>>;
    fn configure_build_executable(&self, command: &mut Command, executable: &Path);
    fn configure_capacity_program(&self, command: &mut Command, root: &Path, registry: &Value, launcher: &Path, args: &[String], env: version::Environment<'_>) -> Option<Result<(), i32>>;
}

use semio_framework_repo_disk_admission as disk_admission;
pub use disk_admission::{cargo_host_room, state_once as disk_state_once};

#[path="📜️contract/🦀️.rs"]
pub mod checkout;

fn contract()->&'static Value{&host_capacity::SCHEMA["definitions"]["StatusReader"]["const"]}
fn text(value:&Value)->&str{value.as_str().unwrap_or_default()}

/// 🔍️ Keeps a current Graph reader under its verified physical ancestor's issued booking.
pub fn inherited_graph_read<T>(root:&Path,env:version::Environment<'_>,grant:&str,plan:&str,
    cancelled:&(dyn Fn()->bool+Sync),body:impl FnOnce(&dyn Fn()->bool,&dyn Fn()->bool)->T,
)->Option<Result<semio_framework_capacity_run_admission::ScopedOutcome<T>,semio_framework_capacity_run_admission::InheritedError>>{
    use semio_framework_capacity_run_admission::{with_inherited_observation,GatePolicy};
    use semio_framework_capacity_ledger::Stop;
    let protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|key:&str|protocol[key].as_str().and_then(env);
    let host=checkout::served(root)?;
    if setting("switchEnvironment").as_deref()==Some("off")
        || setting("handoverEnvironment").is_some_and(|value|!value.is_empty()){return None;}
    let directory=host_capacity::directory(env)?;
    let policy=GatePolicy::from_document(host.as_ref().clone()).ok()?;
    Some(with_inherited_observation(&directory,&policy,grant,plan,&||cancelled().then_some(Stop::Interrupt),|scope|{
        body(&||scope.stop().is_some(),&||checkout::served(root).is_some()&&scope.reserved_megabytes().is_ok())
    }))
}

/// 🐹️ Holds the exact native reader's proof for a registered Go test child.
pub fn verify_test_file_parent(root:&Path)->Option<()> {
    let policy=checkout::served(root).or_else(||scheduled_run::deny("contractChanged",root,"capacity policy"))?;
    host_capacity::parent_test_file_grant(&*policy,&|name|std::env::var(name).ok(),session_store::now()).or_else(||scheduled_run::deny("testFileParentUnverified",root,"parent test-file grant"))
}

fn platform_query(binary:&str,args:&[&str],interrupted:&dyn Fn(i32))->Option<String>{
    let limits=&host_capacity::SCHEMA["definitions"]["Limits"]["const"];
    let timeout=Duration::from_millis(limits["optionalProbeMilliseconds"].as_u64()?);
    let max=usize::try_from(limits["commandOutputBytes"].as_u64()?).ok()?;
    let mut command=Command::new(binary);
    command.args(args).env("LC_ALL","C");
    let result=owned_child::capture_output(command,timeout,max,||{}).ok()?;
    if let Some(signal)=result.interruption{interrupted(signal);}
    (result.exit==Some(0)&&!result.overflow).then(||String::from_utf8_lossy(&result.stdout).into_owned())
}

/// 🩹 Whether the checkout's capacity contract is one this binary does not read (it then serves with the contract it embeds).
pub fn contract_stale(root:&Path)->bool{checkout::stale(root)}

pub fn idle(root:&Path,grant:&Value,now:u64)->Option<Value>{host_capacity::idle_report(&*checkout::served(root)?,grant,now)}

/// 🩺️ Reads the machine admission snapshot for the doctor.
pub fn observe(root:&Path,env:&dyn Fn(&str)->Option<String>,cancelled:&dyn Fn()->bool)->Result<Option<host_capacity::Observation>,i32>{
    let Some(policy)=checkout::served(root) else{return Ok(None)};
    let Some(directory)=host_capacity::directory(env) else{return Ok(None)};
    observe_with_policy(&directory,&policy,env,cancelled,false)
}

fn observe_with_policy(directory:&Path,policy:&Value,env:&dyn Fn(&str)->Option<String>,cancelled:&dyn Fn()->bool,charges:bool)->Result<Option<host_capacity::Observation>,i32>{
    let limits=&host_capacity::SCHEMA["definitions"]["Limits"]["const"];
    let deadline=Instant::now()+Duration::from_millis(limits["commandTimeoutMilliseconds"].as_u64().unwrap());
    let interrupted=std::cell::Cell::new(None);
    let query=|binary:&str,args:&[&str]|platform_query(binary,args,&|sig|interrupted.set(Some(sig)));
    let read=if charges {host_capacity::read_with_charges} else {host_capacity::read};
    let observation=read(directory,policy,env,&session_store::now,&query,&||cancelled()||interrupted.get().is_some()||Instant::now()>=deadline);
    if let Some(signal)=interrupted.get(){return Err(128+signal);}
    if cancelled()||Instant::now()>=deadline{return Err(1);}
    Ok(observation)
}

enum GrantEvent<'a> {
    Need(u64),
    Phase(&'a str, u64),
    Attach(u64),
    VerifyAttachment(u64, u64),
}

fn publish_grant_event(event:GrantEvent<'_>)->i32{
    use semio_framework_capacity_ledger::LedgerTransaction;
    let env=|name:&str|std::env::var(name).ok();
    let Some(directory)=host_capacity::directory(&env) else{return 2;};
    let protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let Some(id)=protocol["grantEnvironment"].as_str().and_then(env) else{return 2;};
    if matches!(event,GrantEvent::Phase(..)) && protocol["marksEnvironment"].as_str().and_then(env).as_deref()==Some("off"){return 1;}
    let Some(policy)=checkout::bound() else{return 2;};
    let Some(cancelled)=version::observe_cancellation() else{return 2;};
    let limit=host_capacity::SCHEMA["definitions"]["Limits"]["const"]["commandTimeoutMilliseconds"].as_u64().expect("capacity command timeout");
    let deadline=Instant::now()+Duration::from_millis(limit);
    let acquire=||loop{
        if cancelled(){return Err(130);}
        match LedgerTransaction::try_acquire(&directory){
            Ok(Some(transaction))=>return Ok(transaction),
            Err(_)=>return Err(1),
            Ok(None) if Instant::now()>=deadline=>return Err(75),
            Ok(None)=>std::thread::sleep(Duration::from_millis(10)),
        }
    };
    let report=||{
        use semio_framework_capacity_ledger::GrantProcessAttachment;
        use semio_framework_process_identity::{OwnerObservation, observe, observe_ancestor, process_is_absent};
        let mut transaction = acquire()?;
        let identity = transaction.grant_identity(&id).map_err(|_| 1)?.ok_or(1)?;
        let ancestor = observe_ancestor(identity.pid).ok_or(1)?.owner;
        let tolerance = protocol["bootToleranceMilliseconds"].as_u64().expect("grant boot tolerance");
        if ancestor.start_ms != identity.start_ms || ancestor.boot_at_ms.abs_diff(identity.boot_at_ms) > tolerance { return Err(1); }
        let attachment = |OwnerObservation { pid, start_ms, boot_at_ms, .. }| GrantProcessAttachment { pid, start_ms, boot_at_ms };
        let stale = policy["wait"]["staleMilliseconds"].as_u64().ok_or(1)?;
        let maximum_age = || Duration::from_millis(stale);
        let target = |pid| observe(pid).map(attachment).ok_or(1);
        let published=match event{
            GrantEvent::Need(value)=>transaction.declare_need(&id,value),
            GrantEvent::Phase(phase,at)=>transaction.mark_phase(&id,phase,at),
            GrantEvent::Attach(pid) => {
                let root = target(pid)?;
                transaction.attach_process(&id, identity, root, maximum_age(), |entry| {
                    match observe(entry.pid) {
                        Some(now) => !entry.same_process(attachment(now)),
                        None => process_is_absent(entry.pid),
                    }
                })
            }
            GrantEvent::VerifyAttachment(pid, minimum) => {
                transaction.verify_process_attachment(&id, identity, target(pid)?, minimum, maximum_age())
            }
        };
        if matches!(published,Ok(true)){Ok(())}else{Err(1)}
    };
    report().err().unwrap_or(0)
}

/// 📬️ Returns a bounded snapshot to the existing public capacity status presentation.
pub fn try_worker(runtime:&dyn Runtime,argv:&[OsString])->Option<i32>{
    use semio_framework_capacity_ledger::LedgerTransaction;
    let option=argv.first().and_then(|arg|arg.to_str()).unwrap_or_default();
    if option.starts_with("--declare-capacity-") && option==LedgerTransaction::need_worker(){
        let [_,amount]=argv else{return Some(2);};
        return Some(amount.to_str().and_then(|s|s.parse().ok()).map_or(2,|mb|publish_grant_event(GrantEvent::Need(mb))));
    }
    if option.starts_with("--mark-capacity-") && option==LedgerTransaction::phase_worker(){
        let [_,phase,at]=argv else{return Some(2);};
        let event=phase.to_str().zip(at.to_str().and_then(|value|value.parse().ok()));
        return Some(event.map_or(2,|(phase,at)|publish_grant_event(GrantEvent::Phase(phase,at))));
    }
    let positive = |raw: &OsString| raw.to_str()?.parse::<u64>().ok().filter(|value| *value > 0);
    if option == LedgerTransaction::attach_worker() {
        let [_, pid] = argv else { return Some(2); };
        return Some(positive(pid).map_or(2, |pid| publish_grant_event(GrantEvent::Attach(pid))));
    }
    if option == LedgerTransaction::verify_attachment_worker() {
        let [_, pid, minimum] = argv else { return Some(2); };
        return Some(positive(pid).zip(positive(minimum)).map_or(2, |(pid, minimum)| {
            publish_grant_event(GrantEvent::VerifyAttachment(pid, minimum))
        }));
    }
    if let Some(code)=scheduled_run::dispatch(runtime,argv){return Some(code);}
    let [route,root]=argv else{return None};
    if route!=text(&contract()["argument"]){return None;}
    let root=Path::new(root);
    if !root.is_absolute(){return Some(2);}
    let env=|name:&str|std::env::var(name).ok();
    let observation=match observe(root,&env,&||false){Ok(Some(value))=>value.snapshot,Ok(None)=>return Some(3),Err(code)=>return Some(code)};
    let max=contract()["maximumResponseBytes"].as_u64().unwrap() as usize;
    let data=match serde_json::to_vec(&observation){Ok(data) if data.len()<max=>data,_=>return Some(1)};
    Some(io::stdout().write_all(&data).map_or(1,|_|0))
}

/// 🚪️ Projects the machine snapshot into the lease status admission section.
pub fn admission(root:&Path,language:&str)->Result<Option<Value>,i32>{
    let at=session_store::now();
    let env=|name:&str|std::env::var(name).ok();
    let Some(observation)=observe(root,&env,&||false)? else{return Ok(None)};
    let snapshot=observation.snapshot;
    let rows=|key:&str|snapshot[key].as_array().map(Vec::as_slice).unwrap_or_default();
    let evaluation=&snapshot["evaluation"];
    let decisions:HashMap<_,_>=evaluation["decisions"].as_array().into_iter().flatten().map(|row|(text(&row["id"]),text(&row["reason"]))).collect();
    let seconds=|value:&Value|at.saturating_sub(value.as_u64().unwrap_or_default())/1000;
    let grants:Vec<_>=rows("grants").iter().map(|grant|json!({"id":grant["id"],"operation":grant["operation"],"pid":grant["pid"],"jobs":grant["jobs"],
        "reservedMegabytes":grant["reservedMegabytes"],"observedMegabytes":grant["observedMegabytes"],"heldSeconds":seconds(&grant["admittedAtMs"])})).collect();
    let waiters:Vec<_>=rows("waiters").iter().map(|waiter|{
        let request=&waiter["request"];
        let reason=decisions.get(text(&request["id"])).copied().unwrap_or("queue-order");
        let words=&host_capacity::SCHEMA["definitions"]["Messages"]["const"][language]["reasons"][reason];
        let field=|key:&str|request[key].as_u64().unwrap_or_default();
        let need=field("minimumJobs").saturating_mul(field("perJobMegabytes")).saturating_add(field("fixedMegabytes"));
        let mut row=json!({"id":request["id"],"operation":request["operation"],"pid":waiter["pid"],"needMegabytes":need,"waitedSeconds":seconds(&waiter["arrivedAtMs"]),"reason":reason});
        if matches!(reason,"fits"|"reduced"|"override"){row["reasonText"]=json!(reason);}
        else if !words.is_null(){row["reasonText"]=words.clone();}
        row
    }).collect();
    let view=json!({"floorMegabytes":evaluation["floorMegabytes"],"headroomMegabytes":evaluation["headroomMegabytes"],"grants":grants,"waiters":waiters});
    let maximum=contract()["maximumResponseBytes"].as_u64().unwrap() as usize;
    if serde_json::to_vec(&view).map_err(|_|1)?.len()>=maximum{return Err(1);}
    Ok(Some(view))
}

#[path="📋️status/🦀️.rs"]
mod status;
#[path="📋️status/arguments.rs"]
mod status_arguments;
use status_arguments::{Mode,status_arguments};

/// 📋️ Renders the public, read-only host capacity report directly from Rust.
pub fn try_run(args:&[String])->Option<i32> {
    let mode=status_arguments(args)?;
    let env=|name:&str|std::env::var(name).ok();
    let start=version::start_directory(&env).ok()?;
    let root=version::paired_root(&start).ok()??;
    let registry=version::registry(root).ok()?;
    let protocol=version::language_protocol(root,&registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let directory=host_capacity::directory(&env)?;
    let start=Instant::now();
    let progressed=std::cell::Cell::new(false);
    let deadline=Duration::from_millis(host_capacity::SCHEMA["definitions"]["Limits"]["const"]["commandTimeoutMilliseconds"].as_u64()?);
    let cancelled=||{
        let elapsed=start.elapsed();
        if elapsed>=Duration::from_secs(2)&&!progressed.replace(true){
            eprintln!("{}",if language=="de"{"Kapazitätsstatus: Maschinenzustand wird gelesen."}else{"Capacity status: reading machine state."});
        }
        elapsed>=deadline
    };
    let mut bytes=if mode==Mode::PressureHistory {
        host_capacity::warden_pressure_history(&directory,session_store::now(),&cancelled)
            .and_then(|report|serde_json::to_vec(&report).ok())
    }else{
        let policy=checkout::served(root)?;
        let source=match observe_with_policy(&directory,&policy,&env,&cancelled,mode==Mode::Charges){Ok(source)=>source?,Err(code)=>return Some(code)};
        let now=session_store::now();
        if mode==Mode::Summary {
            serde_json::to_vec(&status::compact(source,&directory,now,&policy)).ok()
        }else if mode==Mode::Charges {
            serde_json::to_vec(&status::charges(source)?).ok()
        }else{
            status::model(source,&directory,root,&policy,&env,now,mode,&cancelled).and_then(|report| {
                if mode==Mode::Json{serde_json::to_vec_pretty(&report).ok()}
                else{Some(status::lines(&report,language,now,&cancelled)?.join("\n").into_bytes())}
            })
        }
    };
    let Some(bytes)=bytes.as_mut().filter(|bytes|bytes.len()<contract()["maximumResponseBytes"].as_u64().unwrap_or_default() as usize&&!cancelled()) else{
        eprintln!("{}",if language=="de"{"Kapazitätsstatus: Berichtsgrenze erreicht."}else{"Capacity status: report budget reached."});
        return Some(1);
    };
    bytes.push(b'\n');
    Some(io::stdout().write_all(bytes).map_or(1,|_|0))
}

#[path="🏃️run/🦀️.rs"]
mod scheduled_run;
pub use scheduled_run::{clear_refusal,deny as refuse,deny_stale_binary_contract,refusal_code,refusal_is_stale_binary_contract,stale_binary_contract_marker,take_refusal,unrecorded_refusal,tool_admission,ToolAdmission};

#[path="🏃️run/inherited.rs"]
mod inherited;

pub fn scheduler_environment()->&'static str { scheduled_run::protocol("schedulerEnvironment") }

#[path="🏃️run/supervisor.rs"]
mod supervisor;
pub use supervisor::try_run as try_capacity_run;

#[cfg(test)]
mod authority_tests{
    use super::*;

    #[test]
    fn native_status_keeps_the_registered_semio_tool_prefix() {
        let cases: Value = serde_json::from_str(include_str!("📋️status/🧪️tests/arguments.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let arguments: Vec<_> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
            let expected=if row["charges"]==true {Some(Mode::Charges)}
                else if row["summary"]==true {Some(Mode::Summary)}
                else if row["pressureHistory"]==true {Some(Mode::PressureHistory)}
                else {row["json"].as_bool().map(|json|if json{Mode::Json}else{Mode::Text})};
            assert_eq!(status_arguments(&arguments), expected, "{}", row["name"]);
        }
    }
    #[test]
    fn only_full_json_reads_the_estimate_store() {
        let cases: Value = serde_json::from_str(include_str!("📋️status/🧪️tests/estimates.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let arguments: Vec<_> = case["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
            let mut reads = 0;
            let estimates = status_arguments(&arguments).unwrap().estimate_store(|| { reads += 1; });
            assert_eq!(Some(reads), case["estimateReads"].as_u64(), "{arguments:?}");
            assert_eq!(estimates.is_some(), reads != 0);
        }
    }

    #[test]
    fn source_agreement_preserves_semantic_checks_for_changed_documents(){
        let corpus:Value=serde_json::from_str(include_str!("🏃️run/🧪️tests/source-agreement.json")).unwrap();
        let source=corpus["source"].as_str().unwrap().as_bytes();
        for case in corpus["cases"].as_array().unwrap(){
            let compared=std::cell::Cell::new(false);
            let live=case["live"].as_str().unwrap().as_bytes();
            let accepted=lease_status::snapshot::agrees(live,source,|value|{compared.set(true);value["active"]==1});
            assert_eq!(accepted,case["accepted"].as_bool().unwrap());
            assert_eq!(compared.get(),case["compared"].as_bool().unwrap());
        }
    }
}
