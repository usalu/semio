//! 🏃 Executes the scheduled repository command under its physically owned capacity grant.
use super::{checkout,host_capacity,session_store};
use crate::{version,Runtime};
use semio_framework_capacity_ledger::{LedgerTransaction,Stop};
use semio_framework_capacity_run_admission::{self as admission,Cadence,GatePolicy,Notice,Ports,Session,Wait};
use semio_framework_capacity_run_request::{self as request,Policy};
use serde_json::Value;
use semio_framework_repo_profile as profile;
use std::{ffi::OsString,fs,io::{self,Read},path::Path,sync::LazyLock};

mod graph_plan;
mod fingerprint;

static RELAY:LazyLock<Value>=LazyLock::new(||serde_json::from_str::<Value>(include_str!("../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧬️schema/📈️progress.json")).expect("progress protocol")["const"]["admissionWait"].clone());
fn relay_policy(key:&str)->&'static str{RELAY[key].as_str().expect("admission wait protocol field")}

/// 📡 Tells the parent process that this process waits for machine admission: a `[script]` record `open` on creation and `close` on drop, only when the parent set the relay variable, so a deadline above never runs while this process is queued.
/// @see ../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧬️schema/📈️progress.json
struct WaitRelay<'a>{emit:Option<&'a dyn Fn(&str)>}
impl<'a> WaitRelay<'a>{
    fn row(edge:&str)->String{format!("[script] {}\n",serde_json::json!({"owner":relay_policy("owner"),"command":relay_policy("command"),"stage":relay_policy("stage"),relay_policy("field"):edge}))}
    fn open(env:&dyn Fn(&str)->Option<String>,emit:&'a dyn Fn(&str))->Self{
        if env(relay_policy("environment")).as_deref()!=Some("1"){return Self{emit:None};}
        emit(&Self::row("open"));
        Self{emit:Some(emit)}
    }
}
impl Drop for WaitRelay<'_>{fn drop(&mut self){if let Some(emit)=self.emit{emit(&Self::row("close"));}}}

static SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("capacity command protocol"));
static DISPATCH:LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator>=LazyLock::new(||
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&SCHEMA.to_string()).expect("scheduled capacity dispatch schema"));
pub(super) fn number(key:&str)->u64{SCHEMA["definitions"]["Protocol"]["const"][key].as_u64().expect("capacity command number")}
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

pub struct ToolAdmission{
    directory:std::path::PathBuf,
    gate:GatePolicy,
    request:request::Request,
    cargo_history:Option<(request::Request,Vec<String>)>,
    inherited:Option<String>,
    carried:Option<(u64,u64)>,
    plan:Option<String>,
    german:bool,
    retry:Option<Retry>,
    bounded:bool,
}

/// 🔁 What re-sizes a Cargo build once after the warden cancelled one of its units above the grant.
struct Retry{total:u64,priority:Option<OsString>,arguments:Vec<String>}

static REFUSALS:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("📖️texts/refusals.json")).expect("capacity refusal texts"));
static STALE_CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("📖️texts/stale-contract.json")).expect("stale binary contract policy"));
static LAST_REFUSAL:std::sync::Mutex<Option<(&'static str,String,String)>>=std::sync::Mutex::new(None);

/// 🚫 Records why the last tool admission was refused (the innermost reason wins: an outer step that refuses after an inner one recorded keeps the inner record), with the offending `path` and `value` its text names, and answers `None`.
pub fn deny<T>(reason:&'static str,path:impl AsRef<std::ffi::OsStr>,value:impl ToString)->Option<T>{
    LAST_REFUSAL.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).get_or_insert_with(||(reason,path.as_ref().to_string_lossy().into_owned(),value.to_string()));
    None
}

/// 🧱 The one typed refusal kind of a binary older than a contract of the checkout: records a capacity refusal whose reason is declared in the stale-contract policy, which marks its text and lets the door reinstall repo.
pub fn deny_stale_binary_contract<T>(reason:&'static str,path:impl AsRef<std::ffi::OsStr>,value:impl ToString)->Option<T>{
    debug_assert!(reason_is_stale_binary_contract(reason),"undeclared stale binary contract reason {reason}");
    deny(reason,path,value)
}

fn reason_is_stale_binary_contract(reason:&str)->bool{STALE_CONTRACT["reasons"].as_array().is_some_and(|rows|rows.iter().any(|row|row.as_str()==Some(reason)))}

/// 🧱 The marker every stale binary contract refusal carries in its text.
pub fn stale_binary_contract_marker()->&'static str{STALE_CONTRACT["marker"].as_str().expect("stale binary contract marker")}

/// 🧱 Whether the recorded refusal is of the stale binary contract kind.
pub fn refusal_is_stale_binary_contract()->bool{
    LAST_REFUSAL.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).as_ref().is_some_and(|(reason,_,_)|reason_is_stale_binary_contract(reason))
}

/// 🧹 Forgets any unread refusal so a stale reason cannot leak into the next admission.
pub fn clear_refusal(){LAST_REFUSAL.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).take();}

/// 🚫 The bilingual text of one refusal reason.
fn refusal_text(reason:&str,path:&str,value:&str)->String{
    if REFUSALS.get(reason).is_none(){return unrecorded_refusal(reason);}
    let say=|language:&str|REFUSALS[reason][language].as_str().expect("refusal text").replace("{path}",path).replace("{value}",value);
    format!("{} / {}",say("en"),say("de"))
}

/// 🐛 The text of a refusal no step recorded: an instrumentation bug that names the call site; it panics under test so the missing record fails the suite.
pub fn unrecorded_refusal(site:&str)->String{
    if cfg!(test){panic!("unrecorded refusal at {site}");}
    format!("{} / {}",REFUSALS["unrecorded"]["en"].as_str().expect("refusal text").replace("{value}",site),REFUSALS["unrecorded"]["de"].as_str().expect("refusal text").replace("{value}",site))
}

/// 🏷️ Names the recorded refusal for diagnostics that do not carry paths or operands.
pub fn refusal_code()->Option<&'static str>{
    LAST_REFUSAL.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).as_ref().map(|(reason,_,_)|*reason)
}

/// 🚫 Takes the bilingual reason the last [`tool_admission`] refused with, `None` when it did not refuse.
pub fn take_refusal()->Option<String>{
    LAST_REFUSAL.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).take().map(|(reason,path,value)|{
        let text=refusal_text(reason,&path,&value);
        if reason_is_stale_binary_contract(reason){format!("{text} [{}]",stale_binary_contract_marker())}else{text}
    })
}

/// 🪢 How a nested tool holds its parent grant: borrowed with a revision fence, or carried by the plan of a holder that publishes no revision.
enum Parent{Fenced,Carried((u64,u64))}

/// 🔐 Takes the ledger writer for one short read, waiting out the other writers (the holder heartbeats its own row every second) until `deadline`.
fn acquire(directory:&Path,deadline:std::time::Instant,stop:&dyn Fn()->bool)->Option<LedgerTransaction>{
    loop{
        match LedgerTransaction::try_acquire(directory){
            Ok(Some(transaction))=>return Some(transaction),
            Ok(None)=>{}
            Err(_)=>return deny("ledgerUnavailable",directory,"ledger writer"),
        }
        if stop(){return deny("cancelled",directory,"ledger read");}
        if std::time::Instant::now()>=deadline{return deny("ledgerBusy",directory,format!("{} ms",number("inheritedWaitMilliseconds")));}
        std::thread::sleep(std::time::Duration::from_millis(number("inheritedPollMilliseconds")));
    }
}

/// 🪢 Reads the parent grant in every phase (queued, growing, upgraded, executing) and retries a row its holder is rewriting at that moment.
fn parent_of(directory:&Path,id:&str,plan:Option<&str>,stop:&dyn Fn()->bool)->Option<Parent>{
    let deadline=std::time::Instant::now()+std::time::Duration::from_millis(number("inheritedWaitMilliseconds"));
    loop{
        let transaction=acquire(directory,deadline,stop)?;
        let read=transaction.versioned_grant(id).and_then(|fenced|if fenced{Ok(Some(None))}else{transaction.unversioned_grant(id).map(|row|row.map(Some))});
        drop(transaction);
        match read{
            Ok(Some(None))=>return Some(Parent::Fenced),
            Ok(Some(Some(row)))=>return Some(Parent::Carried(carried_budget(id,plan,row))),
            Ok(None)=>return deny("grantGone",directory,id),
            Err(error) if error.kind()==io::ErrorKind::WouldBlock=>{}
            Err(_)=>return deny("grantUnreadable",directory,id),
        }
        if stop(){return deny("cancelled",directory,"ledger read");}
        if std::time::Instant::now()>=deadline{return deny("ledgerBusy",directory,format!("{} ms",number("inheritedWaitMilliseconds")));}
        std::thread::sleep(std::time::Duration::from_millis(number("inheritedPollMilliseconds")));
    }
}

/// 🔖 The newest format of a live grant row of the ledger when it is newer than this binary reads (the row has its `.json` beside its `.format` sidecar), so the binary is outdated and the stale-contract door hands it to the active generation.
fn newer_format_row(directory:&Path,protocol:&Value)->Option<u64>{
    let (current,suffix)=(protocol["grantFormat"].as_u64()?,protocol["formatSuffix"].as_str()?);
    let grants=directory.join("grants");
    std::fs::read_dir(&grants).ok()?.flatten().filter_map(|entry|{
        let name=entry.file_name().into_string().ok()?;
        let id=name.strip_suffix(suffix)?;
        if !grants.join(format!("{id}.json")).is_file(){return None;}
        let format=serde_json::from_slice::<Value>(&std::fs::read(entry.path()).ok()?).ok()?["format"].as_u64()?;
        (format>current).then_some(format)
    }).max()
}

/// 🧰 Selects the current checkout policy and its recognized physical tool gate before launching anything; a refusal leaves its reason for [`take_refusal`].
pub fn tool_admission(root:&Path,operation:&str,kind:&str,language:&str,cargo:Option<&[String]>,bounded:bool)->Option<ToolAdmission>{
    if !cfg!(any(target_os="linux",target_os="macos",windows)) || !matches!(language,"en"|"de"){return deny("unsupportedHost",root,format!("{}/{language}",std::env::consts::OS));}
    let env=|name:&str|std::env::var(name).ok();
    let directory=host_capacity::directory(&env).or_else(||deny("noDirectory",root,"machine capacity directory"))?;
    let host=checkout::served(root).or_else(||deny_stale_binary_contract("contractChanged",root,"capacity policy"))?;
    let protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|key:&str|protocol[key].as_str().and_then(&env);
    let inherited=setting("grantEnvironment").filter(|id|!id.is_empty());
    if setting("switchEnvironment").as_deref()==Some("off"){return deny("switchedOff",root,"SEMIO_HOST_CAPACITY=off");}
    if setting("handoverEnvironment").is_some_and(|value|!value.is_empty()){return deny("handover",root,"reservation handover");}
    if inherited.is_none() && setting("inheritEnvironment").is_some_and(|job|!job.is_empty()){return deny("inheritWithoutGrant",root,"inherited job without grant");}
    if host["enabled"]!=true{return deny("disabled",root,"enabled=false");}
    let inherited=inherited.filter(|parent|LedgerTransaction::parent_grant_held(&directory,parent));
    let gate=GatePolicy::from_document(host.as_ref().clone()).ok().or_else(||deny("gatePolicy",root,"gate policy"))?;
    let id=super::supervisor::identifiers().0;
    let priority=std::env::var_os(Policy::priority_environment());
    let physical=crate::host_profile::memory().or_else(||deny("hostMemory",root,"physical memory"))?.0 >> 20;
    let total=host_capacity::declared(&env,"totalEnvironment",4).unwrap_or(physical).min(physical);
    let (request,cargo_history)=match cargo {
        Some(_) if inherited.is_some()=>(gate.request_policy().borrowed_cargo(&id,priority.as_deref()).ok().or_else(||deny("requestSizing",&directory,operation))?,None),
        Some(args)=>{
            let (sized,lineage)=gate.cargo_request(&directory,&id,priority.as_deref(),total,args,session_store::now()).or_else(||deny("requestSizing",&directory,operation))?;
            (sized.request,Some((sized.base,lineage)))
        }
        None=>(gate.request_policy().fixed_tool(&id,operation,kind,priority.as_deref(),total).ok().or_else(||deny("requestSizing",&directory,operation))?,None),
    };
    LedgerTransaction::initialize(&directory).ok().or_else(||deny("ledgerUnavailable",&directory,"initialize"))?;
    if let Some(format)=newer_format_row(&directory,protocol){return deny_stale_binary_contract("binaryOutdated",&directory,format);}
    let plan=setting("planEnvironment");
    let interrupt=version::observe_cancellation().or_else(||deny("cancelled",&directory,operation))?;
    let carried=match &inherited{
        Some(id)=>match parent_of(&directory,id,plan.as_deref(),&interrupt)?{Parent::Fenced=>None,Parent::Carried(budget)=>Some(budget)},
        None=>None,
    };
    let retry=cargo.map(|arguments|Retry{total,priority:priority.clone(),arguments:arguments.to_vec()});
    Some(ToolAdmission{directory,gate,request,cargo_history,inherited,carried,plan,german:language=="de",retry,bounded})
}

/// 🪢 The jobs and memory a nested tool may use under an unversioned grant: the plan its holder carried when it names this grant, else the grant row itself.
fn carried_budget(id:&str,plan:Option<&str>,row:(u64,u64))->(u64,u64){
    plan.and_then(|text|serde_json::from_str::<Value>(text).ok()).filter(|plan|plan["id"]==id)
        .and_then(|plan|Some((plan["jobs"].as_u64().filter(|jobs|*jobs>0)?,plan["memoryMegabytes"].as_u64()?)))
        .unwrap_or(row)
}

/// 🏁 Maps the settlement of a carried child onto the exit statuses of the owned child.
fn carried_status(settlement:semio_framework_process_owned_child::Settlement)->i32{
    use semio_framework_process_owned_child::{Settlement,Stop};
    match settlement{
        Settlement::Exited(code)=>code,
        Settlement::Signaled(2)|Settlement::Stopped(Stop::Interrupt)=>130,
        Settlement::Signaled(0)=>1,
        Settlement::Signaled(_)|Settlement::Stopped(Stop::Terminate)=>143,
        Settlement::Stopped(Stop::Preempted)=>number("preemptedExit") as i32,
    }
}

impl ToolAdmission{
    /// 🚦 Executes the already-resolved command and settles its fresh or inherited physical booking.
    pub fn run(self,command:std::process::Command,cargo:Option<request::cargo::CargoChild>)->i32{
        if let Some((jobs,memory))=self.carried{return Self::run_carried(command,cargo,jobs,memory);}
        let cargo=match (self.inherited.is_some(),cargo) {
            (true,Some(arguments))=>return self.run_scoped(command,|child,scope|{
                let attempt = std::cell::RefCell::new(None::<Box<dyn request::cargo::AttemptObservation>>);
                let result = scope.run_configured_observed(child, |command, jobs| {
                    let memory = scope.reserved_megabytes().unwrap_or(0);
                    let booking = || scope.parent_booking_authority().map_err(|error| io::Error::other(format!("{error:?}")));
                    attempt.replace(arguments.configure_observed(command, jobs, memory, &booking)?);
                    profile::mark("tools.exec.native-admitted", Some("cargo"));
                    Ok(())
                }, |pid| {
                    if let Some(owner) = attempt.borrow_mut().as_mut() { owner.started(pid); }
                }, |pid, status| {
                    if let Some(owner) = attempt.take() { owner.settled(pid, status); }
                });
                (result, 0)
            }).map_or_else(|code|code,|result|result.unwrap_or_else(|error|{eprintln!("{error:?}");2})),
            (_,arguments)=>arguments,
        };
        let Some(interrupt)=version::observe_cancellation() else{return 2;};
        let prepared=match request::Prepared::for_tool(self.request.clone(),&command){
            Ok(prepared)=>prepared,Err(error)=>{eprintln!("{error}");return 2;}
        };
        let started=||{profile::mark("tools.exec.native-admitted",None);Ok(())};
        let result=match self.inherited.clone(){
            Some(id)=>admission::run_inherited_command(&self.directory,&prepared,command,&self.gate,&id,self.plan.as_deref(),
                &||interrupt().then_some(Stop::Interrupt),&started).map_err(|error|format!("{error:?}")),
            None=>{
                let launch=match (cargo,self.cargo_history.clone()) {
                    (Some(arguments),Some((base,lineage)))=>Launch::Cargo{command,arguments,base,lineage},
                    (None,None)=>Launch::Tool(command,self.bounded),
                    _=>return 2,
                };
                let again=match &launch{Launch::Cargo{command,arguments,..}=>Some((copy_command(command),arguments.clone())),_=>None};
                let begun=session_store::now();
                let result=owned(&self.directory,&prepared,&self.gate,self.german,launch,&interrupt,&started);
                match (again,&self.retry){
                    (Some((command,arguments)),Some(retry))=>settle_with_retry(result,&self.directory,u64::from(std::process::id()),begun,interrupt(),
                        |over|self.retried(over,command,arguments,retry,&interrupt,&started)),
                    _=>result,
                }
            }
        };
        match result{
            Ok(code)=>code,
            Err(error)=>{eprintln!("{}: {error}",if self.german{"Werkzeugausführung fehlgeschlagen"}else{"Tool execution failed"});2}
        }
    }
}

impl ToolAdmission{
    /// 🔁 Sizes a Cargo build again after the warden cancelled one of its units above the grant (its peak is already the hint of its package) and runs it through `owned`, which queues until the larger grant fits.
    fn retried(&self,over:&[request::cargo::CancelledUnit],command:std::process::Command,arguments:request::cargo::CargoChild,retry:&Retry,
        interrupt:&(dyn Fn()->bool+Sync),started:&dyn Fn()->io::Result<()>)->Result<i32,String>{
        let failed=||Err(if self.german{"Neuer Versuch nicht möglich".to_owned()}else{"retry impossible".to_owned()});
        let Some((sized,lineage))=self.gate.cargo_request(&self.directory,&super::supervisor::identifiers().0,retry.priority.as_deref(),retry.total,&retry.arguments,session_store::now())
            else{return failed();};
        let Ok(prepared)=request::Prepared::for_tool(sized.request,&command) else{return failed();};
        let names=over.iter().map(|unit|format!("{} {} MB > {} MB",unit.package,unit.megabytes,unit.grant_megabytes)).collect::<Vec<_>>().join(", ");
        eprintln!("{}: {names}",if self.german{"Einheit über ihrer Zusage abgebrochen, neuer Versuch mit größerer Zusage"}else{"Unit cancelled above its grant, retrying once with a larger grant"});
        owned(&self.directory,&prepared,&self.gate,self.german,Launch::Cargo{command,arguments,base:sized.base,lineage},interrupt,started)
    }
}

/// 🔁 Settles a finished Cargo build: when it failed, was not interrupted and the warden cancelled one of its units above the grant it ran under, the peak of that unit is remembered as the hint of its package and `rerun` runs the build once more; a build that cannot be re-sized keeps its first status, every other outcome stays as it is.
/// @see request::cargo::learn_cancelled_units
fn settle_with_retry(first:Result<i32,String>,directory:&Path,pid:u64,begun:u64,interrupted:bool,
    rerun:impl FnOnce(&[request::cargo::CancelledUnit])->Result<i32,String>)->Result<i32,String>{
    let Ok(code)=first else{return first;};
    if code==0 || code==130 || code==143 || interrupted{return first;}
    let over=request::cargo::learn_cancelled_units(directory,pid,begun);
    if over.is_empty(){return first;}
    rerun(&over).or(Ok(code))
}

/// 📋 Copies a command that has not run yet: program, arguments, environment changes and working directory.
fn copy_command(command:&std::process::Command)->std::process::Command{
    let mut copy=std::process::Command::new(command.get_program());
    copy.args(command.get_args());
    for (key,value) in command.get_envs(){match value{Some(value)=>{copy.env(key,value);}None=>{copy.env_remove(key);}}}
    if let Some(directory)=command.get_current_dir(){copy.current_dir(directory);}
    copy
}

impl ToolAdmission{
    /// 🪢 Runs the child inside the live grant of an enclosing directory-lock holder, which measures its whole process tree: the child takes the holder's plan and books nothing.
    fn run_carried(mut command:std::process::Command,cargo:Option<request::cargo::CargoChild>,jobs:u64,memory:u64)->i32{
        if let Some(arguments)=cargo{
            if let Err(error)=arguments.configure(&mut command,jobs,memory){eprintln!("{error}");return 2;}
        }
        let Some(interrupt)=version::observe_cancellation() else{return 2};
        profile::mark("tools.exec.native-carried",None);
        semio_framework_process_owned_child::run_admitted(command,&||interrupt().then_some(semio_framework_process_owned_child::Stop::Interrupt))
            .map_or_else(|error|{eprintln!("{error}");2},carried_status)
    }
}

fn scope_code<T>(outcome:admission::ScopedOutcome<T>)->i32{
    match outcome{admission::ScopedOutcome::Completed(_)=>0,admission::ScopedOutcome::Stopped(code)=>code}
}

impl ToolAdmission{
    /// 🎟️ Holds one verified grant across all child stages and fences their result on settlement.
    pub fn run_scoped<T>(self,command:std::process::Command,body:impl FnOnce(std::process::Command,&admission::CommandScope<'_>)->(T,i32))->Result<T,i32>{
        let interrupt=version::observe_cancellation().ok_or(2)?;
        self.run_scoped_with_cancellation(command, &interrupt, body)
    }

    /// 🛑 Applies the caller's existing cancellation observer across consecutive tool scopes.
    pub fn run_scoped_with_cancellation<T>(self, command: std::process::Command, interrupt: &(dyn Fn() -> bool + Sync), body: impl FnOnce(std::process::Command, &admission::CommandScope<'_>) -> (T, i32)) -> Result<T, i32> {
        let prepared=request::Prepared::for_tool(self.request.clone(),&command).map_err(|error|{eprintln!("{error}");2})?;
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
    if std::env::var_os("SEMIO_TOOL_REPO").and_then(|p|fs::canonicalize(p).ok()).as_deref()!=Some(executable.as_path()){return Err("Unbound repo executable".into());}
    let record=dispatch_record(control).map_err(|e|format!("scheduler handoff: {e}"))?;
    let parent=record["parentPid"].as_u64().ok_or("Missing scheduler owner")?;
    let birth=semio_framework_process_identity::observe(parent).ok_or("Scheduler owner unavailable")?.start_ms;
    if parent!=session_store::parent_process_id(){return Err("Scheduler owner changed".into());}
    let start=version::start_directory(&env).map_err(|e|e.to_string())?;
    let root=version::required_root(&start).map_err(|e|e.to_string())?;
    let host=checkout::served(root).ok_or("capacity contract changed")?;
    let gate=GatePolicy::from_document(host.as_ref().clone()).map_err(|e|format!("{e:?}"))?;
    let cwd=std::env::current_dir().map_err(|e|e.to_string())?;
    let priority=std::env::var_os(Policy::priority_environment());
    let host_protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|k:&str|host_protocol[k].as_str().and_then(&env);
    if setting("switchEnvironment").as_deref()==Some("off"){return Err("Exact capacity reservation disabled".into());}
    if setting("handoverEnvironment").is_some_and(|v|!v.is_empty()){return Err("Reservation handover needs its issuing owner".into());}
    let session=Session::new(record["address"].as_str().ok_or("Missing session")?,record["weight"].as_u64().ok_or("Missing weight")?).map_err(|e|format!("{e:?}"))?;
    let interrupt=version::observe_cancellation().ok_or("Cancellation unavailable")?;
    let cancel_path=control.join(protocol("cancel"));
    let cancelled=||interrupt() || !matches!(cancel_path.symlink_metadata(), Err(e) if e.kind()==io::ErrorKind::NotFound)
        || !semio_framework_process_identity::observe(parent).is_some_and(|owner|owner.start_ms==birth);
    let peak=|unit:&str|{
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
    let german=record["language"]=="de";
    let execute=|job:Option<&str>,stopped:&(dyn Fn()->bool+Sync)|owned(&directory,&prepared,&gate,german,Launch::Scheduled{session:&session,job},stopped,&started);
    if let Some(scheduling)=record.get("scheduler"){
        let observe=|ticket:&str|fingerprint::observe(&directory,&executable,&prepared,&gate,&session,german,ticket,&cancelled);
        return schedule::run(root,&directory,&prepared,&record,scheduling,&cancelled,&started,observe,execute);
    }
    execute(None,&cancelled)
}

pub(super) enum Launch<'a>{
    Scheduled{session:&'a Session,job:Option<&'a str>},
    Tool(std::process::Command,bool),
    Cargo{command:std::process::Command,arguments:request::cargo::CargoChild,base:request::Request,lineage:Vec<String>},
    Capture{observe:Box<dyn FnOnce(&admission::CommandScope<'_>)->i32+'a>,history:Option<(request::Request,Vec<String>)>,session:Option<&'a Session>,parent:Option<&'a semio_framework_capacity_ledger::BorrowedAdmission>},
}

/// ⏱️ How long a fixed small operation (a query or a formatter run) may queue for machine capacity when its caller opted in (`repo tools exec --light`, a probe that must stay quick): it is reported while it waits and refused afterwards, never held indefinitely; `None` for every other operation, which queues as long as the host needs. A caller that did not opt in (`bounded` false) waits like the build it belongs to.
pub(super) fn bounded_wait(operation:&str)->Option<std::time::Duration>{
    SCHEMA["definitions"]["Protocol"]["const"]["boundedWaitOperations"].as_array()?.iter().any(|name|name==operation)
        .then(||std::time::Duration::from_millis(number("boundedWaitMilliseconds")))
}

/// ⏱️ The bound of one launch: a tool launch of a `--light` caller (it asked for a quick probe) queues for the bound of its operation; every other launch (a heavy or a scheduled run, a Cargo build, `repo test-rust` and the other commands) waits like the build it belongs to.
pub(super) fn queue_bound(launch:&Launch<'_>,operation:&str)->Option<std::time::Duration>{
    match launch{Launch::Tool(_,true)=>bounded_wait(operation),_=>None}
}

/// 🚫 The bilingual refusal of a bounded operation whose capacity wait ended without a grant.
/// 🚫️ Writes the typed refusal of a request no release can satisfy to the file the caller named in `SEMIO_CAPACITY_REFUSAL_FILE` (`{kind,requestedMegabytes,grantableMegabytes}`), so a caller sizes its next ask from the number and never from the text; best effort, nothing when no file is named.
fn write_unreachable_refusal(requested_megabytes:u64,grantable_megabytes:u64){
    let Some(path)=std::env::var_os("SEMIO_CAPACITY_REFUSAL_FILE").filter(|path|!path.is_empty()) else{return};
    let row=serde_json::json!({"kind":"unreachable","requestedMegabytes":requested_megabytes,"grantableMegabytes":grantable_megabytes});
    let _=std::fs::write(path,row.to_string());
}

/// 🧶️ The bilingual line of a request that runs with what the host can give out instead of what it asked for: foreign applications kept its need out of reach for the unreachable time.
fn degraded_text(operation:&str,asked:u64,possible:u64,de:bool)->String{
    if de{format!("[capacity] {operation} läuft mit {possible} MB statt der angefragten {asked} MB: selbst wenn jeder Lauf von uns endete, könnte der Rechner nicht mehr geben, Warten hilft nicht")}
    else{format!("[capacity] {operation} runs with {possible} MB instead of the {asked} MB it asked for: even if every run of ours ended the host could give out no more, so waiting cannot help")}
}

fn bounded_wait_text(operation:&str,limit:std::time::Duration,de:bool)->String{
    let seconds=limit.as_secs();
    if de{format!("{operation} erhielt nach {seconds} s keine Hostkapazität und wurde abgebrochen; erneut starten, sobald der Host frei ist")}
    else{format!("{operation} got no machine capacity within {seconds} s and was stopped; retry once the host is free")}
}

pub(super) fn owned(directory:&Path,prepared:&request::Prepared,gate:&GatePolicy,de:bool,launch:Launch<'_>,
    stopped:&(dyn Fn()->bool+Sync),started:&dyn Fn()->io::Result<()>)->Result<i32,String>{
    let bound=queue_bound(&launch,&prepared.request.operation);
    let env=|name:&str|std::env::var(name).ok();
    let monitor=gate.monitor().map_err(|e|format!("{e:?}"))?;
    let probe_interrupted=std::sync::atomic::AtomicBool::new(false);
    let cancelled=||stopped() || probe_interrupted.load(std::sync::atomic::Ordering::Relaxed);
    let stop=||cancelled().then_some(Stop::Interrupt);
    let total=host_capacity::declared(&env,"totalEnvironment",4);
    let cores=host_capacity::declared(&env,"coresEnvironment",1);
    let monitor=monitor.with_rebuild_port(gate.rebuild_port(std::sync::Arc::new(|binary:&str,args:&[&str]|super::platform_query(binary,args,&|_|{})),total,cores));
    let mut previous=Value::Null;
    let query=|binary:&str,args:&[&str]|super::platform_query(binary,args,&|_|probe_interrupted.store(true,std::sync::atomic::Ordering::Relaxed));
    let mut sample=||{
        let measured=profile::phase("capacity.native.sample",None,||gate.sample_host(&previous,total,cores,&session_store::now,&query,&cancelled))?;
        previous=serde_json::json!({"host":{"atMs":measured.host["atMs"]},"swappedOutMegabytes":measured.swapped_out_megabytes});
        Some(measured)
    };
    let language=if de{"de"}else{"en"};
    let mut cadence=Cadence::default();
    let mut progress=|wait:&Wait|{
        if let Wait::Capacity(capacity)=wait{
            if let Some(facts)=&capacity.facts{
                let (blockers,past)=facts.key();
                match cadence.tick(&capacity.reason,&blockers,past,std::time::Instant::now()){
                    Notice::Full=>eprintln!("{}",facts.line(language,&capacity.reason)),
                    Notice::Again=>eprintln!("{}",facts.again(language,&capacity.reason)),
                    Notice::None=>{},
                }
                return;
            }
        }
        eprintln!("{}",wait_notice(wait,de));
    };
    let relay=|row:&str|eprint!("{row}");
    let wait_relay=WaitRelay::open(&env,&relay);
    let session=match &launch{Launch::Scheduled{session,..}=>Some(*session),Launch::Capture{session,..}=>*session,Launch::Tool(..)|Launch::Cargo{..}=>None};
    let hard=gate.request_policy().document()["estimates"]["minimumMegabytes"].as_u64().unwrap_or_default();
    let mut shaped=prepared.clone();
    let reshapes=matches!(prepared.reservation,request::ReservationMode::Policy)&&!matches!(launch,Launch::Capture{..});
    if let (true,Some(total))=(reshapes,total){shaped.request=gate.request_policy().shaped(shaped.request,total);}
    let mut granted=loop{let prepared=&shaped;match profile::phase("capacity.native.admission",None,||{
        let ports=Ports{session,sample:&mut sample,holder:&admission::observe_holder,now:&session_store::now,
            warden:&||Ok(host_capacity::warden_state(directory,session_store::now())),cancelled:&cancelled,progress:&mut progress,deadline:bound.map(|limit|std::time::Instant::now()+limit)};
        match &launch{
            Launch::Scheduled{..}=>admission::wait_command(directory,prepared,gate,ports),
            Launch::Capture{..} if prepared.request.graph_plan_sizing().is_some()=>admission::wait_graph_plan(directory,prepared,gate,ports),
            Launch::Capture{parent,..}=>admission::wait_supplemental(directory,prepared,gate,ports,*parent),
            _=>admission::wait_owned(directory,prepared,gate,ports),
        }
    }){
        Ok(granted)=>{drop(wait_relay);break granted}, Err(admission::Error::Cancelled)=>return Ok(130), Err(admission::Error::Refused(text))=>return Err(text),
        Err(admission::Error::Unreachable{text,requested_megabytes,grantable_megabytes})=>{
            if !reshapes{write_unreachable_refusal(requested_megabytes,grantable_megabytes);return Err(text)}
            if grantable_megabytes>=hard{
                if let Some(smaller)=shaped.request.reshaped(grantable_megabytes,hard){
                    eprintln!("{}",degraded_text(&shaped.request.operation,requested_megabytes,grantable_megabytes,de));
                    shaped.request=smaller;
                }
            }
        },
        Err(admission::Error::Deadline)=>return Err(bounded_wait_text(&prepared.request.operation,bound.unwrap_or_default(),de)), Err(error)=>return Err(format!("{error:?}")),
    }};
    let prepared=&shaped;
    let previous=std::sync::Mutex::new(previous);
    let pressure=||{
        let mut previous=previous.lock().ok()?;
        let sampled=gate.sample_host(&previous,total,cores,&session_store::now,&query,&cancelled)?;
        let pressured=gate.pressured(&sampled.host);
        *previous=sampled.into_record();
        Some(pressured)
    };
    let scheduled=matches!(&launch,Launch::Scheduled{..});
    if let Some(message)=granted.admission_message(&prepared.request.operation,language){eprintln!("{message}");}
    let command=match launch{
        Launch::Cargo{mut command,arguments,base,lineage}=>{
            if let Err(error)=granted.prepare_child(&mut command,&monitor,&admission::observe_holder,&stop) {
                if !granted.receipt.retire(&monitor).map_err(|reason|reason.to_string())? {
                    return Err(format!("{error:?}; Cargo capacity ownership changed during retirement"));
                }
                if let Some(code)=error.stopped_status(){return Ok(code);}
                return Err(format!("{error:?}"));
            }
            let (jobs,compiler)=match (base.offload(),base.offload_jobs(granted.reserved_megabytes)) {
                (Some(offload),Some(jobs))=>(jobs,granted.compiler_megabytes().saturating_sub(offload.orchestration_megabytes+jobs*offload.wrapper_megabytes).max(1)),
                _=>(granted.plan.jobs,granted.compiler_megabytes()),
            };
            if base.offload().is_some(){command.env(request::cargo::local_slots_variable(),request::cargo::offload_local_slots(jobs,std::thread::available_parallelism().map_or(1,|value|value.get() as u64)).to_string());}
            if let Err(error)=arguments.configure(&mut command,jobs,compiler) {
                if !granted.receipt.retire(&monitor).map_err(|reason|reason.to_string())? {
                    return Err(format!("{error}; Cargo capacity ownership changed during retirement"));
                }
                return Err(error.to_string());
            }
            granted.cargo_history(lineage,&base);
            command
        }
        Launch::Tool(command,_)=>{
            return granted.run_with_start(command,&monitor,&admission::observe_holder,&stop,started).map_err(|error|format!("{error}"));
        }
        Launch::Capture{observe,history,..}=>{
            if let Some((base,lineage))=history {
                granted.cargo_history(lineage,&base);
                let (code,learned)=granted.run_scope_learning(directory,gate,&monitor,&admission::observe_holder,&pressure,&stop,observe)
                    .map_err(|error|format!("{error}"))?;
                if learned{profile::mark("capacity.native.estimate-recorded",Some("run"));}
                return Ok(code);
            }
            return granted.run_scope(&monitor,&admission::observe_holder,&stop,observe).map(|outcome| {
                if prepared.request.graph_plan_sizing().is_some() {
                    match outcome { admission::ScopedOutcome::Completed(code) | admission::ScopedOutcome::Stopped(code) => code }
                } else { scope_code(outcome) }
            }).map_err(|error|format!("{error}"));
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

fn run_capacity_worker(runtime: &dyn Runtime, args: &[OsString], graph: bool) -> Result<i32,String> {
    let env = |key: &str| std::env::var(key).ok();
    let start = version::start_directory(&env).map_err(|e| e.to_string())?;
    let root = version::paired_root(&start)?.ok_or("missing capacity checkout")?;
    let directory = host_capacity::directory(&env).ok_or("missing capacity directory")?;
    let protocol = &host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting = |key: &str| protocol[key].as_str().and_then(&env).filter(|s| !s.is_empty());
    let host=checkout::served(root);
    if host.is_none()&&!graph&&checkout::definitive_mismatch(root){
        eprintln!("Capacity growth / Kapazitätserweiterung: capacity contract changed");
        return Ok(semio_framework_capacity_ledger::growth_protocol::contract_mismatch_exit());
    }
    let host=host.ok_or("capacity contract changed")?;
    if host["enabled"] != true || setting("switchEnvironment").as_deref() == Some("off")
        || setting("handoverEnvironment").is_some() || !LedgerTransaction::recognizes(&directory).map_err(|e|e.to_string())? {
        return Err("unavailable physical capacity ledger".into());
    }
    let gate = GatePolicy::from_document(host.as_ref().clone()).map_err(|e|format!("{e:?}"))?;
    let interrupt = version::observe_cancellation().ok_or("missing cancellation observer")?;
    let registry = version::native_registry(root).ok_or("missing language registry")?;
    let languages = registry["languages"].as_array().ok_or("missing supported languages")?;
    let german = version::language(&version::language_protocol(root,&registry)?,languages,&[],&env,version::system_languages)? == "de";
    if graph {
        if !args.is_empty() || setting("grantEnvironment").is_some() || setting("planEnvironment").is_some() {
            return Err("independent graph plan required".into());
        }
        let command=graph_plan::command(runtime,root,&registry,&env)?;
        return admission::graph_plan::serve(command,&interrupt,
            |prepared,session,stop,observe| owned(&directory,prepared,&gate,german,Launch::Capture{observe,history:None,session,parent:None},stop,&||Ok(())),
            graph_plan::configure);
    }
    admission::growth::serve(args,root,&directory,&gate,setting("grantEnvironment").as_deref(),setting("planEnvironment").as_deref(),&interrupt,
        |prepared,session,parent,stop,hold| owned(&directory,prepared,&gate,german,Launch::Capture{observe:Box::new(hold),history:None,session,parent},stop,&||Ok(())))
        .map(|code|if code==semio_framework_capacity_ledger::growth_protocol::contract_mismatch_exit(){2}else{code})
}

pub(super) fn dispatch(runtime:&dyn Runtime,args:&[OsString])->Option<i32>{
    let report=|label:&str,reason:&str|{let _=runtime.diagnostic()(format!("{label}: {reason}\n").as_bytes());2};
    if args.first().is_some_and(|arg| arg.as_encoded_bytes().starts_with(b"--run-capacity-graph") && arg==admission::graph_plan::worker()) {
        return Some(run_capacity_worker(runtime,&args[1..],true).unwrap_or_else(|e|report("Graph capacity / Graphkapazität",&e)));
    }
    if args.first().is_some_and(|arg| arg.as_encoded_bytes().starts_with(b"--hold-capacity-") && arg==LedgerTransaction::growth_worker()) {
        return Some(run_capacity_worker(runtime,&args[1..],false).unwrap_or_else(|e|report("Capacity growth / Kapazitätserweiterung",&e)));
    }
    if let Some(code)=unit_history::dispatch(args){return Some(code);}
    let arg=args.first()?;
    if !arg.as_encoded_bytes().starts_with(b"--execute-scheduled-capacity") || arg!=protocol("worker"){return None;}
    Some(match run(&args[1..]){Ok(code)=>code,Err(reason)=>report("Capacity execution failed / Kapazitätsausführung fehlgeschlagen",&reason)})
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
    if let Wait::Capacity(capacity) = wait {
        if let Some(detail) = host_capacity::SCHEMA["definitions"]["Messages"]["const"][language]["reasons"][capacity.reason.as_str()].as_str() {
            return format!("{prefix} {subject} ({detail}).");
        }
    }
    format!("{prefix} {subject}.")
}

#[cfg(test)]
#[test]
fn a_native_capacity_wait_is_relayed_to_the_parent_deadline_clock_exactly_when_asked() {
    let said = std::cell::RefCell::new(Vec::<String>::new());
    let emit = |row: &str| said.borrow_mut().push(row.to_owned());
    {
        let _wait = WaitRelay::open(&|name| (name == relay_policy("environment")).then(|| "1".to_owned()), &emit);
        assert_eq!(said.borrow().len(), 1);
    }
    let fixture: Vec<String> = serde_json::from_str(include_str!("🧪️tests/wait-relay-rows.json")).unwrap();
    assert_eq!(*said.borrow(), fixture, "the rows the native gate writes are the rows the TS parent test replays");
    let rows: Vec<Value> = said.borrow().iter().map(|row| serde_json::from_str(row.strip_prefix("[script] ").unwrap().trim_end()).unwrap()).collect();
    assert_eq!(rows.iter().map(|row| row["admissionWait"].as_str().unwrap()).collect::<Vec<_>>(), ["open", "close"]);
    assert!(rows.iter().all(|row| row["owner"] == "semio:admission" && row["command"] == "admission-wait" && row["stage"] == "running"));
    said.borrow_mut().clear();
    drop(WaitRelay::open(&|_| None, &emit));
    assert!(said.borrow().is_empty(), "no relay unless the parent asked for it");
}

#[cfg(test)]
#[test]
fn only_fixed_small_operations_queue_with_a_bound_and_name_it_in_both_languages() {
    let law: Value = serde_json::from_str(include_str!("🧪️tests/bounded-wait.json")).unwrap();
    let limit = std::time::Duration::from_millis(law["limitMilliseconds"].as_u64().unwrap());
    for row in law["cases"].as_array().unwrap() {
        let operation = row["operation"].as_str().unwrap();
        assert_eq!(bounded_wait(operation), row["bounded"].as_bool().unwrap().then_some(limit), "{operation}");
        for light in [true, false] {
            let launch = Launch::Tool(std::process::Command::new("tool"), light);
            assert_eq!(queue_bound(&launch, operation), (row["bounded"] == true && light).then_some(limit), "{operation} light={light}: only a caller that opted in is bounded");
        }
        if row["bounded"] == true {
            for language in ["en", "de"] { assert_eq!(bounded_wait_text(operation, limit, language == "de"), row[language].as_str().unwrap()); }
        }
    }
}

#[cfg(test)]
#[test]
fn native_capacity_wait_names_the_authored_reason() {
    let cases: Value = serde_json::from_str(include_str!("🧪️tests/wait-reasons.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let wait = Wait::Capacity(admission::Capacity::new(row["reason"].as_str().unwrap()));
        for language in ["en", "de"] {
            assert_eq!(wait_notice(&wait, language == "de"), row[language]);
        }
    }
}

#[cfg(test)]
#[test]
fn native_tool_preparation_refusals_name_their_reason_in_both_languages() {
    let cases: Value = serde_json::from_str(include_str!("🧪️tests/prepare-refusals.json")).unwrap();
    for row in cases.as_array().unwrap() {
        assert_eq!(refusal_text(row["reason"].as_str().unwrap(), row["path"].as_str().unwrap(), row["value"].as_str().unwrap()), format!("{} / {}", row["en"].as_str().unwrap(), row["de"].as_str().unwrap()));
        for language in ["en", "de"] {
            let text = row[language].as_str().unwrap();
            assert!(text.contains(row["value"].as_str().unwrap()) && (row["reason"] == "unrecorded" || text.contains(row["path"].as_str().unwrap())), "{row}");
        }
    }
}

#[cfg(test)]
#[test]
#[should_panic(expected = "unrecorded refusal at cargo.test")]
fn an_unrecorded_refusal_fails_the_suite_and_names_its_call_site() {
    unrecorded_refusal("cargo.test");
}

#[cfg(test)]
#[test]
fn the_innermost_refusal_wins_and_a_cleared_record_cannot_leak() {
    clear_refusal();
    let _: Option<()> = deny("workspaceDrifted", "/repo/package.json", "/repo");
    let _: Option<()> = deny("workspaceUnprepared", "/repo", "cargo");
    let text = take_refusal().expect("a recorded refusal");
    assert!(text.contains("/repo/package.json") && !text.contains("value: cargo"), "{text}");
    let _: Option<()> = deny("workspaceDetached", "/repo/node_modules", "/repo");
    clear_refusal();
    assert!(take_refusal().is_none());
    let _: Option<()> = deny("workspaceUnprepared", "/repo", "cargo");
    assert!(take_refusal().expect("a fresh record").contains("value: cargo"));
}

#[cfg(test)]
#[test]
fn a_stale_binary_contract_reason_carries_its_marker_in_the_refusal_text() {
    clear_refusal();
    let root=std::env::temp_dir().join(format!("semio-capacity-unfit-{}",std::process::id()));
    let _:Option<()>=deny_stale_binary_contract("contractChanged",&root,"capacity policy");
    assert!(refusal_is_stale_binary_contract());
    let text=take_refusal().expect("a recorded refusal");
    assert!(text.contains("x-contract")&&text.ends_with(&format!("[{}]",stale_binary_contract_marker())));
}

#[cfg(test)]
#[test]
fn a_root_whose_contract_this_binary_does_not_read_is_served_with_the_embedded_policy() {
    let root=std::env::temp_dir().join(format!("semio-capacity-served-{}",std::process::id()));
    let _=std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    assert!(checkout::stale(&root));
    assert!(std::sync::Arc::ptr_eq(&checkout::served(&root).unwrap(),&checkout::embedded()));
    let _=std::fs::remove_dir_all(&root);
}

#[cfg(test)]
#[test]
fn only_declared_reasons_are_stale_binary_contracts_and_others_stay_unmarked() {
    clear_refusal();
    assert!(!refusal_is_stale_binary_contract());
    let _:Option<()>=deny("workspaceDetached","p","v");
    assert!(!refusal_is_stale_binary_contract());
    assert!(!take_refusal().expect("a recorded refusal").contains(stale_binary_contract_marker()));
    assert!(reason_is_stale_binary_contract("contractChanged")&&!reason_is_stale_binary_contract("workspaceDetached"));
}

#[cfg(test)]
#[test]
fn the_unrecorded_text_names_the_call_site_in_both_languages() {
    let texts: Value = serde_json::from_str(include_str!("📖️texts/refusals.json")).unwrap();
    for language in ["en", "de"] { assert!(texts["unrecorded"][language].as_str().unwrap().contains("{value}")); }
}

#[cfg(test)]
#[test]
fn carried_budget_follows_the_holder_plan_of_the_same_grant() {
    let cases: Value = serde_json::from_str(include_str!("🧪️tests/carried-budget.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let pair = |key: &str| (row[key][0].as_u64().unwrap(), row[key][1].as_u64().unwrap());
        assert_eq!(carried_budget(row["id"].as_str().unwrap(), row["plan"].as_str(), pair("row")), pair("expected"), "{}", row["name"]);
    }
}

#[cfg(test)]
#[test]
fn carried_status_maps_every_settlement() {
    use semio_framework_process_owned_child::{Settlement, Stop};
    assert_eq!(carried_status(Settlement::Exited(101)), 101);
    assert_eq!(carried_status(Settlement::Signaled(2)), 130);
    assert_eq!(carried_status(Settlement::Stopped(Stop::Interrupt)), 130);
    assert_eq!(carried_status(Settlement::Signaled(9)), 143);
    assert_eq!(carried_status(Settlement::Stopped(Stop::Terminate)), 143);
    assert_eq!(carried_status(Settlement::Stopped(Stop::Preempted)), 75);
}

#[cfg(test)]
#[test]
fn every_refusal_reason_has_an_english_and_a_german_text() {
    let source = concat!(include_str!("🦀️.rs"), include_str!("../🦀️.rs"), include_str!("../../../../../⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs"), include_str!("../../../../../⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs"));
    let raised = |key: &str| ["deny(\"", "deny_stale_binary_contract(\""].iter().any(|site| source.contains(&format!("{site}{key}\",")));
    let mut named = 0;
    for site in ["deny(\"", "deny_stale_binary_contract(\""] {
        for part in source.split(site).skip(1) {
            let reason = part.split('"').next().unwrap();
            for language in ["en", "de"] {
                assert!(REFUSALS[reason][language].as_str().is_some_and(|text| !text.is_empty()), "{reason} {language}");
            }
            named += 1;
        }
    }
    assert!(named >= 15);
    assert_eq!(REFUSALS.as_object().unwrap().keys().filter(|key| *key != "unrecorded").count(), REFUSALS.as_object().unwrap().keys().filter(|key| raised(key)).count());
}

#[cfg(test)]
mod retry_tests{
    use super::*;
    use std::cell::Cell;

    fn cancelled(directory:&Path,at:u64){
        let folder=directory.join("warden").join("cancelled");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("1.json"),serde_json::json!({"version":1,"pid":1,"kind":"local-unit","owner":"rustc --crate-name semio_hub_dag_component x.rs","megabytes":7112,"atMs":at,"reason":"danger","ancestors":[7,1],"grantMegabytes":6144}).to_string()).unwrap();
    }

    fn directory(name:&str)->std::path::PathBuf{
        let directory=std::env::temp_dir().join(format!("semio-retry-{}-{name}",std::process::id()));
        let _=fs::remove_dir_all(&directory);
        directory
    }

    #[test]
    fn a_build_that_failed_after_a_cancelled_unit_runs_once_more_with_the_raised_hint() {
        let directory=directory("raised");
        cancelled(&directory,2000);
        let runs=Cell::new(0);
        let result=settle_with_retry(Ok(101),&directory,7,1000,false,|over|{
            runs.set(runs.get()+1);
            assert_eq!(over.len(),1);
            assert_eq!(request::cargo::read_peak_hint(&directory,request::cargo::UnitKind::Linked,"semio-hub-dag-component"),Some(7112));
            Ok(0)
        });
        assert_eq!((result,runs.get()),(Ok(0),1));
        let _=fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_retry_that_cannot_be_sized_keeps_the_first_status() {
        let directory=directory("unsized");
        cancelled(&directory,2000);
        assert_eq!(settle_with_retry(Ok(101),&directory,7,1000,false,|_|Err("retry impossible".into())),Ok(101));
        let _=fs::remove_dir_all(&directory);
    }

    #[test]
    fn nothing_else_is_retried() {
        let directory=directory("others");
        cancelled(&directory,2000);
        let refused=|_:&[request::cargo::CancelledUnit]|->Result<i32,String>{panic!("must not run again")};
        assert_eq!(settle_with_retry(Ok(101),&directory,7,1000,true,refused),Ok(101),"an interrupt");
        for code in [0,130,143]{assert_eq!(settle_with_retry(Ok(code),&directory,7,1000,false,refused),Ok(code),"status {code}");}
        assert_eq!(settle_with_retry(Err("spawn".into()),&directory,7,1000,false,refused),Err("spawn".into()),"an execution error");
        assert_eq!(settle_with_retry(Ok(101),&directory,7,5000,false,refused),Ok(101),"a cancellation before the build began");
        assert_eq!(settle_with_retry(Ok(101),&directory,8,1000,false,refused),Ok(101),"a cancellation of another build");
        assert_eq!(request::cargo::read_peak_hint(&directory,request::cargo::UnitKind::Linked,"semio-hub-dag-component"),None,"nothing learned");
        let other=self::directory("plain");
        assert_eq!(settle_with_retry(Ok(101),&other,7,1000,false,refused),Ok(101),"an ordinary failure");
        let _=fs::remove_dir_all(&directory);
    }
}


#[cfg(test)]
#[test]
fn a_live_row_of_a_newer_format_makes_this_binary_outdated_and_hands_it_to_the_door() {
    let protocol=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let current=protocol["grantFormat"].as_u64().unwrap();
    let root=std::env::temp_dir().join(format!("semio-capacity-outdated-{}",std::process::id()));
    let _=std::fs::remove_dir_all(&root);
    let grants=root.join("grants");
    std::fs::create_dir_all(&grants).unwrap();
    std::fs::write(grants.join("aaaaaaaa.format"),format!("{{\"format\":{}}}",current+1)).unwrap();
    assert_eq!(newer_format_row(&root,protocol),None,"a sidecar without its row is not a live row");
    std::fs::write(grants.join("aaaaaaaa.json"),"{}").unwrap();
    std::fs::write(grants.join("bbbbbbbb.format"),format!("{{\"format\":{current}}}")).unwrap();
    std::fs::write(grants.join("bbbbbbbb.json"),"{}").unwrap();
    assert_eq!(newer_format_row(&root,protocol),Some(current+1));
    clear_refusal();
    let _:Option<()>=deny_stale_binary_contract("binaryOutdated",&root,current+1);
    assert!(refusal_is_stale_binary_contract());
    assert!(take_refusal().expect("a recorded refusal").contains(&(current+1).to_string()));
    let _=std::fs::remove_dir_all(&root);
}
