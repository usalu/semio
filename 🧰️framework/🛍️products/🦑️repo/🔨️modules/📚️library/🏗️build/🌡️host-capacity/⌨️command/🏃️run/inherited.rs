//! 🪢 Runs a nested repo child inside its verified enclosing scheduler job and capacity grant.
use super::{disk_admission,host_capacity,scheduled_run,session_store,POLICY};
use crate::repo_cli::{run_record::Run,scheduler,script_runtime,version};
use semio_framework_capacity_ledger::{LedgerTransaction,Stop};
use semio_framework_capacity_run_admission::GatePolicy;
use semio_framework_capacity_run_request::{self as request,Policy};
use std::{fs,path::Path};

pub(super) fn run(job:&str,parsed:request::RunArguments<'_>,language:&str,root:&Path,cwd:&Path,executable:&Path,env:version::Environment<'_>)->Option<i32>{
    if job.is_empty() || !Run::inherited(env){return None;}
    if fs::canonicalize(std::env::var_os("SEMIO_TOOL_REPO")?).ok()?!=fs::canonicalize(executable).ok()? { return None; }
    scheduler::supports(root,env)?;
    let host=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|key:&str|env(host[key].as_str()?);
    let id=setting("grantEnvironment").filter(|id|!id.is_empty())?;
    if setting("switchEnvironment").as_deref()==Some("off") || setting("handoverEnvironment").is_some_and(|v|!v.is_empty()) { return None; }
    let directory=host_capacity::directory(env)?;
    if !LedgerTransaction::recognizes(&directory).ok()? {return None;}
    scheduler::inherited_runner(env,job)?;
    let gate=GatePolicy::from_document(POLICY["hostCapacity"].clone()).ok()?;
    let priority=std::env::var_os(Policy::priority_environment());
    let stop=script_runtime::observe_cancellation()?;
    let peak=|unit:&str|{
        if !super::unit_registry_holds(root){return Err(request::Error::Deferred);}
        scheduled_run::unit_history::observe(root,env,unit,&stop)
    };
    let prepared=match parsed.prepare(cwd,&id,priority.as_deref(),gate.request_policy(),&peak){
        Ok(prepared)=>prepared,
        Err(request::Error::Cancelled)=>return Some(130),
        Err(error)=>return super::supervisor::usage_fault(root,language,&error),
    };
    match disk_admission::wait_for_child(root,&directory,cwd,prepared.argv().first()?,language,&stop){
        disk_admission::Child::Proceed=>{},
        disk_admission::Child::Cancelled=>return Some(130),
        disk_admission::Child::Retained=>return None,
    }
    semio_framework_repo_profile::mark("capacity.native.inherited-schedule",Some("run"));
    let plan=setting("planEnvironment");
    Some(match scheduled_run::borrowed(&directory,&prepared,&gate,&id,plan.as_deref(),&||stop().then_some(Stop::Interrupt),&||Ok(())){
        Ok(code)=>code,Err(error)=>{eprintln!("Capacity execution failed / Kapazitätsausführung fehlgeschlagen: {error}");2}
    })
}
