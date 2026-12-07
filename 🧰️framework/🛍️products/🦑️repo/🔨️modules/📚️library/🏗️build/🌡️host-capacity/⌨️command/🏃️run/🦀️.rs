//! 🏃 Executes the scheduled repository command under its physically owned capacity grant.
use super::{host_capacity,policy_holds,session_store,POLICY};
use crate::repo_cli::{script_runtime,version};
use semio_framework_capacity_ledger::{LedgerTransaction,Stop};
use semio_framework_capacity_run_admission::{self as admission,GatePolicy,Ports,Session,Wait};
use semio_framework_capacity_run_request::{self as request,Policy};
use serde_json::Value;
use semio_framework_repo_profile as profile;
use std::{ffi::OsString,fs,io::{self,Read},path::Path,sync::LazyLock};

mod graph_plan;

static SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("capacity command protocol"));
static DISPATCH:LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator>=LazyLock::new(||
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&SCHEMA.to_string()).expect("scheduled capacity dispatch schema"));
fn number(key:&str)->u64{SCHEMA["definitions"]["Protocol"]["const"][key].as_u64().expect("capacity command number")}
pub(super) fn protocol(key:&str)->&'static str { SCHEMA["definitions"]["Protocol"]["const"][key].as_str().expect("capacity command field") }
fn invalid()->io::Error { io::ErrorKind::InvalidData.into() }

fn dispatch_record(dir:&Path)->io::Result<Value>{
    let path=dir.join(protocol("request"));
    let limit=SCHEMA["definitions"]["Protocol"]["const"]["maximumBytes"].as_u64().ok_or_else(invalid)?;
    let metadata=path.symlink_metadata()?;
    if !metadata.is_file() || metadata.len()>limit { return Err(invalid()); }
    let mut data=Vec::new();
    fs::File::open(path)?.take(limit+1).read_to_end(&mut data)?;
    if data.len() as u64>limit {return Err(invalid());}
    let document=std::str::from_utf8(&data).map_err(io::Error::other)?;
    DISPATCH.validate_json(document).map_err(io::Error::other)?;
    Ok(serde_json::from_slice(&data)?)
}

pub(crate) struct ToolAdmission{
    directory:std::path::PathBuf,
    gate:GatePolicy,
    request:request::Request,
    cargo_history:Option<(request::Request,Vec<String>)>,
    inherited:Option<String>,
    plan:Option<String>,
    german:bool,
}

/// 🧰 Selects the current checkout policy and its recognized physical tool gate before launching anything.
pub(crate) fn tool_admission(root:&Path,operation:&str,kind:&str,language:&str,cargo:Option<&[String]>)->Option<ToolAdmission>{
    if !cfg!(any(target_os="linux",target_os="macos")) || !matches!(language,"en"|"de"){return None;}
    let env=|name:&str|std::env::var(name).ok();
    let directory=host_capacity::directory(&env)?;
    if !policy_holds(root){return None;}
    let protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|key:&str|protocol[key].as_str().and_then(&env);
    let inherited=setting("grantEnvironment").filter(|id|!id.is_empty());
    if setting("switchEnvironment").as_deref()==Some("off")
        || setting("handoverEnvironment").is_some_and(|value|!value.is_empty())
        || (inherited.is_none() && setting("inheritEnvironment").is_some_and(|job|!job.is_empty())){return None;}
    let host=&POLICY["hostCapacity"];
    if host["enabled"]!=true{return None;}
    let gate=GatePolicy::from_document(host.clone()).ok()?;
    let id=super::supervisor::identifiers().0;
    let priority=std::env::var_os(Policy::priority_environment());
    let physical=crate::repo_cli::host_profile::memory()?.0 >> 20;
    let total=host_capacity::declared(&env,"totalEnvironment",4).unwrap_or(physical).min(physical);
    let (request,cargo_history)=match cargo {
        Some(_) if inherited.is_some()=>(gate.request_policy().borrowed_cargo(&id,priority.as_deref()).ok()?,None),
        Some(args)=>{
            let (sized,lineage)=gate.cargo_request(&directory,&id,priority.as_deref(),total,args,session_store::now())?;
            (sized.request,Some((sized.base,lineage)))
        }
        None=>(gate.request_policy().fixed_tool(&id,operation,kind,priority.as_deref(),total).ok()?,None),
    };
    LedgerTransaction::initialize(&directory).ok()?;
    if let Some(id) = &inherited {
        let transaction = LedgerTransaction::try_acquire(&directory).ok()??;
        if !transaction.versioned_grant(id).ok()? { return None; }
    }
    Some(ToolAdmission{directory,gate,request,cargo_history,inherited,plan:setting("planEnvironment"),german:language=="de"})
}

impl ToolAdmission{
    /// 🚦 Executes the already-resolved command and settles its fresh or inherited physical booking.
    pub(crate) fn run(self,command:std::process::Command,cargo:Option<request::cargo::CargoChild>)->i32{
        let cargo=match (self.inherited.is_some(),cargo) {
            (true,Some(arguments))=>return self.run_scoped(command,|child,scope|(scope.run_configured(child,|command,jobs|{
                arguments.configure(command,jobs)?;
                profile::mark("tools.exec.native-admitted",Some("cargo"));
                Ok(())
            }),0)).map_or_else(|code|code,|result|result.unwrap_or_else(|error|{eprintln!("{error:?}");2})),
            (_,arguments)=>arguments,
        };
        let Some(interrupt)=script_runtime::observe_cancellation() else{return 2;};
        let prepared=match request::Prepared::for_tool(self.request,&command){
            Ok(prepared)=>prepared,Err(error)=>{eprintln!("{error}");return 2;}
        };
        let started=||{profile::mark("tools.exec.native-admitted",None);Ok(())};
        let result=match self.inherited{
            Some(id)=>admission::run_inherited_command(&self.directory,&prepared,command,&self.gate,&id,self.plan.as_deref(),
                &||interrupt().then_some(Stop::Interrupt),&started).map_err(|error|format!("{error:?}")),
            None=>{
                let launch=match (cargo,self.cargo_history) {
                    (Some(arguments),Some((base,lineage)))=>Launch::Cargo{command,arguments,base,lineage},
                    (None,None)=>Launch::Tool(command),
                    _=>return 2,
                };
                owned(&self.directory,&prepared,&self.gate,self.german,launch,&interrupt,&started)
            }
        };
        match result{
            Ok(code)=>code,
            Err(error)=>{eprintln!("{}: {error}",if self.german{"Werkzeugausführung fehlgeschlagen"}else{"Tool execution failed"});2}
        }
    }
}

fn scope_code<T>(outcome:admission::ScopedOutcome<T>)->i32{
    match outcome{admission::ScopedOutcome::Completed(_)=>0,admission::ScopedOutcome::Stopped(code)=>code}
}

impl ToolAdmission{
    /// 🎟️ Holds one verified grant across all child stages and fences their result on settlement.
    pub(crate) fn run_scoped<T>(self,command:std::process::Command,body:impl FnOnce(std::process::Command,&admission::CommandScope<'_>)->(T,i32))->Result<T,i32>{
        let interrupt=script_runtime::observe_cancellation().ok_or(2)?;
        self.run_scoped_with_cancellation(command, &interrupt, body)
    }

    /// 🛑 Applies the caller's existing cancellation observer across consecutive tool scopes.
    pub(crate) fn run_scoped_with_cancellation<T>(self, command: std::process::Command, interrupt: &(dyn Fn() -> bool + Sync), body: impl FnOnce(std::process::Command, &admission::CommandScope<'_>) -> (T, i32)) -> Result<T, i32> {
        let prepared=request::Prepared::for_tool(self.request,&command).map_err(|error|{eprintln!("{error}");2})?;
        let mut captured=None;
        let observe=|scope:&admission::CommandScope<'_>|{let (value,code)=body(command,scope);captured=Some(value);code};
        let stopped=||interrupt().then_some(Stop::Interrupt);
        let result=match self.inherited{
            Some(id)=>admission::run_inherited_scope(&self.directory,&prepared,&self.gate,&id,self.plan.as_deref(),&stopped,observe)
                .map(scope_code).map_err(|error|format!("{error:?}")),
            None=>owned(&self.directory,&prepared,&self.gate,self.german,Launch::Capture{observe:Box::new(observe),history:self.cargo_history,session:None,parent:None},interrupt,&||Ok(())),
        };
        match result{
            Ok(0)=>captured.ok_or(2),
            Ok(code)=>Err(code),
            Err(_) if interrupt()=>Err(130),
            Err(error)=>{
                eprintln!("{}: {error}",if self.german{"Werkzeugausführung fehlgeschlagen"}else{"Tool execution failed"});
                Err(2)
            }
        }
    }
}

pub(super) fn borrowed(directory:&Path, prepared:&request::Prepared, gate:&GatePolicy, id:&str, plan:Option<&str>,
    stop:&(dyn Fn()->Option<Stop>+Sync), started:&dyn Fn()->io::Result<()>) -> Result<i32,String> {
    admission::run_inherited(directory,prepared,gate,id,plan,stop,&||{
        started()?;
        profile::mark("capacity.native.borrowed",Some("run"));
        Ok(())
    }).map_err(|e|format!("{e:?}"))
}

fn run(args:&[OsString])->Result<i32,String>{
    let preparation=profile::enter("capacity.native.prepare",None);
    let env=|name:&str|std::env::var(name).ok();
    let control=Path::new(args.first().ok_or("Missing scheduler handoff")?);
    let directory=host_capacity::directory(&env).ok_or("Missing capacity directory")?;
    if control.parent()!=Some(directory.as_path()) || !control.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.starts_with(protocol("prefix")))
        || !control.symlink_metadata().is_ok_and(|metadata|metadata.is_dir()) {return Err("Invalid scheduler handoff directory".into());}
    if !LedgerTransaction::recognizes(&directory).map_err(|e|format!("capacity store: {e}"))? {return Err("Unrecognized capacity ledger".into());}
    let executable=std::env::current_exe().and_then(fs::canonicalize).map_err(|e|e.to_string())?;
    if std::env::var_os("SEMIO_TOOL_REPO").and_then(|p|fs::canonicalize(p).ok())!=Some(executable){return Err("Unbound repo executable".into());}
    let record=dispatch_record(control).map_err(|e|format!("scheduler handoff: {e}"))?;
    let parent=record["parentPid"].as_u64().ok_or("Missing scheduler owner")?;
    let birth=semio_framework_process_identity::observe(parent).ok_or("Scheduler owner unavailable")?.start_ms;
    if parent!=session_store::parent_process_id(){return Err("Scheduler owner changed".into());}
    let start=version::start_directory(&env).map_err(|e|e.to_string())?;
    let root=version::required_root(&start).map_err(|e|e.to_string())?;
    if !policy_holds(root){return Err("Capacity policy changed".into());}
    let host=&POLICY["hostCapacity"];
    let gate=GatePolicy::from_document(host.clone()).map_err(|e|format!("{e:?}"))?;
    let cwd=std::env::current_dir().map_err(|e|e.to_string())?;
    let priority=std::env::var_os(Policy::priority_environment());
    let host_protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|k:&str|host_protocol[k].as_str().and_then(&env);
    if setting("switchEnvironment").as_deref()==Some("off"){return Err("Exact capacity reservation disabled".into());}
    if setting("handoverEnvironment").is_some_and(|v|!v.is_empty()){return Err("Reservation handover needs its issuing owner".into());}
    let session=Session::new(record["address"].as_str().ok_or("Missing session")?,record["weight"].as_u64().ok_or("Missing weight")?).map_err(|e|format!("{e:?}"))?;
    let interrupt=script_runtime::observe_cancellation().ok_or("Cancellation unavailable")?;
    let cancel_path=control.join(protocol("cancel"));
    let cancelled=||interrupt() || !matches!(cancel_path.symlink_metadata(), Err(e) if e.kind()==io::ErrorKind::NotFound)
        || !semio_framework_process_identity::observe(parent).is_some_and(|owner|owner.start_ms==birth);
    let peak=|unit:&str|{
        if !super::unit_registry_holds(root){return Err(request::Error::Deferred);}
        unit_history::observe(root,&env,unit,&cancelled)
    };
    let prepared=match request::prepare_with_unit_peak(&args[1..],&cwd,record["id"].as_str().ok_or("Missing request id")?,
        priority.as_deref(),gate.request_policy(),&peak){
        Ok(prepared)=>prepared,
        Err(request::Error::Cancelled)=>return Ok(130),
        Err(error)=>return Err(error.to_string()),
    };
    drop(preparation);
    let announced=std::sync::Mutex::new(false);
    let started=||{
        let mut done=announced.lock().expect("capacity readiness");
        if !*done{fs::OpenOptions::new().create_new(true).write(true).open(control.join(protocol("started")))?;*done=true;}
        Ok(())
    };
    let stop=||cancelled().then_some(Stop::Interrupt);
    if let Some(parent_id)=setting("grantEnvironment").filter(|id|!id.is_empty()){
        let plan=setting("planEnvironment");
        return borrowed(&directory,&prepared,&gate,&parent_id,plan.as_deref(),&stop,&started);
    }
    let execute=|job:Option<&str>,stopped:&(dyn Fn()->bool+Sync)|owned(&directory,&prepared,&gate,record["language"]=="de",Launch::Scheduled{session:&session,job},stopped,&started);
    if let Some(scheduling)=record.get("scheduler"){
        return schedule::run(root,&directory,&prepared,&record,scheduling,&cancelled,&started,execute);
    }
    execute(None,&cancelled)
}

pub(super) enum Launch<'a>{
    Scheduled{session:&'a Session,job:Option<&'a str>},
    Tool(std::process::Command),
    Cargo{command:std::process::Command,arguments:request::cargo::CargoChild,base:request::Request,lineage:Vec<String>},
    Capture{observe:Box<dyn FnOnce(&admission::CommandScope<'_>)->i32+'a>,history:Option<(request::Request,Vec<String>)>,session:Option<&'a Session>,parent:Option<&'a semio_framework_capacity_ledger::BorrowedAdmission>},
}

pub(super) fn owned(directory:&Path,prepared:&request::Prepared,gate:&GatePolicy,de:bool,launch:Launch<'_>,
    stopped:&(dyn Fn()->bool+Sync),started:&dyn Fn()->io::Result<()>)->Result<i32,String>{
    let env=|name:&str|std::env::var(name).ok();
    let monitor=gate.monitor().map_err(|e|format!("{e:?}"))?;
    let probe_interrupted=std::sync::atomic::AtomicBool::new(false);
    let cancelled=||stopped() || probe_interrupted.load(std::sync::atomic::Ordering::Relaxed);
    let stop=||cancelled().then_some(Stop::Interrupt);
    let total=host_capacity::declared(&env,"totalEnvironment",4);
    let cores=host_capacity::declared(&env,"coresEnvironment",1);
    let mut previous=Value::Null;
    let query=|binary:&str,args:&[&str]|super::platform_query(binary,args,&|_|probe_interrupted.store(true,std::sync::atomic::Ordering::Relaxed));
    let mut sample=||{
        let measured=profile::phase("capacity.native.sample",None,||gate.sample_host(&previous,total,cores,&session_store::now,&query,&cancelled))?;
        previous=serde_json::json!({"host":{"atMs":measured.host["atMs"]},"swappedOutMegabytes":measured.swapped_out_megabytes});
        Some(measured)
    };
    let mut progress=|wait:&Wait| eprintln!("{}", wait_notice(wait,de));
    let session=match &launch{Launch::Scheduled{session,..}=>Some(*session),Launch::Capture{session,..}=>*session,Launch::Tool(_)|Launch::Cargo{..}=>None};
    let mut granted=match profile::phase("capacity.native.admission",None,||{
        let ports=Ports{session,sample:&mut sample,holder:&admission::observe_holder,now:&session_store::now,
            warden:&||Ok(host_capacity::warden_state(directory,session_store::now())),cancelled:&cancelled,progress:&mut progress,deadline:None};
        match &launch{
            Launch::Scheduled{..}=>admission::wait_command(directory,prepared,gate,ports),
            Launch::Capture{..} if prepared.request.graph_plan_sizing().is_some()=>admission::wait_graph_plan(directory,prepared,gate,ports),
            Launch::Capture{parent,..}=>admission::wait_supplemental(directory,prepared,gate,ports,*parent),
            _=>admission::wait_owned(directory,prepared,gate,ports),
        }
    }){
        Ok(granted)=>granted, Err(admission::Error::Cancelled)=>return Ok(130), Err(error)=>return Err(format!("{error:?}")),
    };
    let previous=std::sync::Mutex::new(previous);
    let pressure=||{
        let mut previous=previous.lock().ok()?;
        let sampled=gate.sample_host(&previous,total,cores,&session_store::now,&query,&cancelled)?;
        let pressured=gate.pressured(&sampled.host);
        *previous=sampled.into_record();
        Some(pressured)
    };
    let scheduled=matches!(&launch,Launch::Scheduled{..});
    if !scheduled {
        if let Some(message)=granted.admission_message(&prepared.request.operation,if de{"de"}else{"en"}){eprintln!("{message}");}
    }
    let command=match launch{
        Launch::Cargo{mut command,arguments,base,lineage}=>{
            if let Err(error)=arguments.configure(&mut command,granted.plan.jobs) {
                if !granted.receipt.retire(&monitor).map_err(|reason|reason.to_string())? {
                    return Err(format!("{error}; Cargo capacity ownership changed during retirement"));
                }
                return Err(error.to_string());
            }
            granted.cargo_history(lineage,&base);
            command
        }
        Launch::Tool(command)=>{
            return granted.run_with_start(command,&monitor,&admission::observe_holder,&stop,started).map_err(|error|format!("{error:?}"));
        }
        Launch::Capture{observe,history,..}=>{
            if let Some((base,lineage))=history {
                granted.cargo_history(lineage,&base);
                let (code,learned)=granted.run_scope_learning(directory,gate,&monitor,&admission::observe_holder,&pressure,&stop,observe)
                    .map_err(|error|format!("{error:?}"))?;
                if learned{profile::mark("capacity.native.estimate-recorded",Some("run"));}
                return Ok(code);
            }
            return granted.run_scope(&monitor,&admission::observe_holder,&stop,observe).map(|outcome| {
                if prepared.request.graph_plan_sizing().is_some() {
                    match outcome { admission::ScopedOutcome::Completed(code) | admission::ScopedOutcome::Stopped(code) => code }
                } else { scope_code(outcome) }
            }).map_err(|error|format!("{error:?}"));
        }
        Launch::Scheduled{job,..}=>{
            let mut command=prepared.command();
            if let Some(job)=job{command.env("SEMIO_SCHEDULED_JOB",job);}
            command
        }
    };
    let (code,learned)=profile::phase("capacity.native.child",None,||granted.run_learning(directory,gate,command,&monitor,&admission::observe_holder,&pressure,&stop,&||{
        started()?;
        if scheduled{semio_framework_repo_profile::mark("capacity.native.executing",Some("run"));}
        Ok(())
    })).map_err(|e|format!("{e:?}"))?;
    if learned {profile::mark("capacity.native.estimate-recorded",Some("run"));}
    Ok(code)
}

fn run_capacity_worker(args: &[OsString], graph: bool) -> Result<i32,String> {
    let env = |key: &str| std::env::var(key).ok();
    let start = version::start_directory(&env).map_err(|e| e.to_string())?;
    let root = version::paired_root(&start)?.ok_or("missing capacity checkout")?;
    let directory = host_capacity::directory(&env).ok_or("missing capacity directory")?;
    let protocol = &host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting = |key: &str| protocol[key].as_str().and_then(&env).filter(|s| !s.is_empty());
    if !policy_holds(root) || POLICY["hostCapacity"]["enabled"] != true || setting("switchEnvironment").as_deref() == Some("off")
        || setting("handoverEnvironment").is_some() || !LedgerTransaction::recognizes(&directory).map_err(|e|e.to_string())? {
        return Err("unavailable physical capacity ledger".into());
    }
    let gate = GatePolicy::from_document(POLICY["hostCapacity"].clone()).map_err(|e|format!("{e:?}"))?;
    let interrupt = script_runtime::observe_cancellation().ok_or("missing cancellation observer")?;
    let registry = script_runtime::native_registry(root).ok_or("missing language registry")?;
    let languages = registry["languages"].as_array().ok_or("missing supported languages")?;
    let german = version::language(&version::language_protocol(root,&registry)?,languages,&[],&env,version::system_languages)? == "de";
    if graph {
        if !args.is_empty() || setting("grantEnvironment").is_some() || setting("planEnvironment").is_some() {
            return Err("independent graph plan required".into());
        }
        let command=graph_plan::command(root,&registry,&env)?;
        return admission::graph_plan::serve(command,&interrupt,
            |prepared,session,stop,observe| owned(&directory,prepared,&gate,german,Launch::Capture{observe,history:None,session,parent:None},stop,&||Ok(())),
            graph_plan::configure);
    }
    admission::growth::serve(args,root,&directory,&gate,setting("grantEnvironment").as_deref(),setting("planEnvironment").as_deref(),&interrupt,
        |prepared,session,parent,stop,hold| owned(&directory,prepared,&gate,german,Launch::Capture{observe:Box::new(hold),history:None,session,parent},stop,&||Ok(())))
}

pub(super) fn dispatch(args:&[OsString])->Option<i32>{
    if args.first().is_some_and(|arg| arg.as_encoded_bytes().starts_with(b"--run-capacity-graph") && arg==admission::graph_plan::worker()) {
        return Some(run_capacity_worker(&args[1..],true).unwrap_or_else(|e|{eprintln!("Graph capacity / Graphkapazität: {e}");2}));
    }
    if args.first().is_some_and(|arg| arg.as_encoded_bytes().starts_with(b"--hold-capacity-") && arg==LedgerTransaction::growth_worker()) {
        return Some(run_capacity_worker(&args[1..],false).unwrap_or_else(|e|{eprintln!("Capacity growth / Kapazitätserweiterung: {e}");2}));
    }
    if let Some(code)=unit_history::dispatch(args){return Some(code);}
    let arg=args.first()?;
    if !arg.as_encoded_bytes().starts_with(b"--execute-scheduled-capacity") || arg!=protocol("worker"){return None;}
    Some(match run(&args[1..]){Ok(code)=>code,Err(reason)=>{eprintln!("Capacity execution failed / Kapazitätsausführung fehlgeschlagen: {reason}");2}})
}

mod schedule;
pub(super) mod unit_history;


fn wait_notice(wait: &Wait, german: bool) -> String {
    let words = match wait {
        Wait::FreshSample => ("fresh host measurement", "aktuelle Hostmessung"),
        Wait::Ledger => ("capacity ledger", "Kapazitätsverzeichnis"),
        Wait::Warden => ("host recovery", "Host-Freigabe"),
        Wait::Capacity(_) => ("host capacity", "Hostkapazität"),
        Wait::Lane => ("execution slot", "Ausführungsplatz"),
        Wait::Loan => ("released memory", "freigegebenen Speicher"),
        Wait::ExactReservation => ("full reservation", "vollständige Reservierung"),
    };
    let (prefix, subject, language) = if german { ("Warte auf", words.1, "de") } else { ("Waiting for", words.0, "en") };
    if let Wait::Capacity(reason) = wait {
        if let Some(detail) = host_capacity::SCHEMA["definitions"]["Messages"]["const"][language]["reasons"][reason].as_str() {
            return format!("{prefix} {subject} ({detail}).");
        }
    }
    format!("{prefix} {subject}.")
}

#[cfg(test)]
#[test]
fn native_capacity_wait_names_the_authored_reason() {
    let cases: Value = serde_json::from_str(include_str!("🧪️tests/wait-reasons.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let wait = Wait::Capacity(row["reason"].as_str().unwrap().to_owned());
        for language in ["en", "de"] {
            assert_eq!(wait_notice(&wait, language == "de"), row[language]);
        }
    }
}
