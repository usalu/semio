//! 🗓️ Runs a capacity command as the physical scheduler ticket owner.
use crate::scheduler;
use super::fingerprint::Fingerprint;
use semio_framework_capacity_run_request::{Prepared,ReservationMode};
use semio_framework_repo_scheduler_identity::{self as identity,task_log};
use semio_framework_repo_scheduler_ticket::{Completion,Exit,Notice,TicketPorts,TicketRequest,WorkDone};
use serde_json::{json,Value};
use std::{io,path::Path,sync::{atomic::{AtomicBool,Ordering},Mutex}};

pub(super) fn run(root:&Path,directory:&Path,prepared:&Prepared,record:&Value,scheduling:&Value,
    stopped:&(dyn Fn()->bool+Sync),started:&(dyn Fn()->io::Result<()>+Sync),
    observe:impl FnOnce(&str)->Result<Fingerprint,String>,
    execute:impl FnOnce(Option<&str>,&(dyn Fn()->bool+Sync))->Result<i32,String>)->Result<i32,String>{
    let env=|name:&str|std::env::var(name).ok();
    let language=record["language"].as_str().ok_or("Missing scheduler language")?;
    scheduler::environment_supported().ok_or("Scheduler environment unsupported")?;
    let program=Path::new(prepared.argv().first().ok_or("Missing child")?);
    let id=scheduling["id"].as_str().ok_or("Missing scheduler ticket")?;
    let cwd=prepared.cwd();
    let options:Vec<String>=serde_json::from_value(scheduling["options"].clone()).map_err(|e|e.to_string())?;
    let mut args=["capacity","run"].map(std::ffi::OsString::from).to_vec();
    args.extend(options.into_iter().map(std::ffi::OsString::from));
    args.push("--".into());
    args.extend_from_slice(prepared.argv());
    let scheduler_directory=scheduler::ticket_directory(&env).ok_or("Missing scheduler directory")?;
    let _phase=semio_framework_repo_profile::enter("capacity.native.scheduler",None);
    let (class,estimate)=match prepared.reservation {
        ReservationMode::Exact{memory,requires_fresh,..} if !prepared.unit_sized=>
            (if requires_fresh{"service"}else{"compile"},json!({"class":"capacity:explicit","floorMegabytes":memory,"limitMegabytes":memory})),
        reservation=>{
            let (floor,class)=match reservation{
                ReservationMode::Policy=>(512,"compile"),
                ReservationMode::Exact{memory,requires_fresh,..}=>(memory.max(512),if requires_fresh{"service"}else{"compile"}),
            };
            let learned=semio_framework_repo_profile::phase("capacity.native.scheduler.estimate",Some("phase:compile"),
                ||scheduler::learned_estimate(directory,"phase:compile",floor,stopped));
            let learned=match learned {
                Err(error) if error.kind()==io::ErrorKind::Interrupted=>return Ok(130),
                result=>result.map_err(|error|error.to_string())?,
            };
            (class,learned.document())
        }
    };
    let fingerprint=match observe(id)?{
        Fingerprint::Ready(value)=>value,
        Fingerprint::Stopped(code)=>return Ok(code),
    };
    let key=identity::key(&args,&fingerprint);
    let log=task_log::path(cwd,&key);
    let run_directory=std::env::var_os("SEMIO_RUN_DIRECTORY");
    let run_directory=run_directory.as_deref().map(Path::new);
    let follower=Mutex::new(task_log::Follower::new(log.clone(),semio_framework_repo_scheduler_ticket::policy()["taskLogTailLines"].as_u64().ok_or("Missing task log tail")? as usize,run_directory));
    let request=TicketRequest::parse(&json!({"id":id,"agent":scheduling["agent"],"workspace":cwd.to_str().ok_or("Unicode workspace required")?,
        "class":class,"priority":"agent","depth":0,"key":key,
        "weight":record["weight"],"estimate":estimate}).to_string()).map_err(|e|e.to_string())?;
    let failed=AtomicBool::new(false);
    let watching=AtomicBool::new(false);
    let cancelled=||stopped()||failed.load(Ordering::Relaxed);
    let report=|key:&str,values:&[(&str,String)]|eprintln!("{}",scheduler::ticket_message(language,key,values));
    let replay=|lines:Vec<String>|for line in lines{eprintln!("{line}");};
    let notice=|notice:Notice| match notice{
        Notice::Attached=>{if started().is_err(){failed.store(true,Ordering::Relaxed);}},
        Notice::Queued(position)=>report("queuedAt",&[("position",position.to_string())]),
        Notice::Watching(progress)=>{
            if !watching.swap(true,Ordering::Relaxed){report("joined",&[]);report("sharedLog",&[("path",log.display().to_string())]);}
            if let Some(p)=progress{report("watchProgress",&[("phase",p.phase),("done",p.done.to_string()),("total",p.total.to_string())]);}
        }
        Notice::Polled=>replay(follower.lock().expect("task log follower").read()),
        Notice::Resubmitted(attempt)=>{
            watching.store(false,Ordering::Relaxed);
            follower.lock().expect("task log follower").reset();
            report("resubmitted",&[("attempt",attempt.to_string()),("max",semio_framework_repo_scheduler_ticket::policy()["maxResubmits"].to_string())]);
        }
        Notice::Writer{key,values}=>{
            let values:Vec<_>=values.as_object().into_iter().flatten().map(|(key,value)|(key.as_str(),value.as_str().map_or_else(||value.to_string(),str::to_owned))).collect();
            report(&key,&values);
        }
    };
    let result=scheduler::run_ticket(&scheduler_directory,&env,request,TicketPorts{cancelled:&cancelled,notice:&notice},|context|{
        use super::super::disk_admission::{self,Child};
        task_log::open(&log,run_directory).map_err(io::Error::other)?;
        let code=match disk_admission::wait_for_child(root,directory,cwd,program.as_os_str(),language,context.cancelled){
            Child::Proceed=>execute(Some(context.job_id),context.cancelled).map_err(io::Error::other)?,
            Child::Cancelled=>130,
            Child::Retained=>{eprintln!("Disk controller changed, retry / Speichersteuerung geändert, erneut versuchen");75}
        };
        let exit=if (context.cancelled)(){Exit::Cancelled}else if code==0{Exit::Ok}else{Exit::Failed};
        let mut completion=Completion::from_exit(exit);
        if exit==Exit::Failed{completion.reason=Some(format!("exit {code}"));let _=task_log::append(&log,&format!("exit {code}"));}
        Ok(WorkDone{completion,value:code})
    });
    if failed.load(Ordering::Relaxed){return Err("Unable to publish scheduler attachment".into());}
    if stopped(){return Ok(130);}
    let outcome=result.map_err(|e|format!("{e:?}"))?;
    if outcome.exit==Exit::Cancelled{return Ok(130);}
    if outcome.shared{
        let mut follower=follower.lock().expect("task log follower");
        replay(follower.flush());
        if outcome.exit==Exit::Failed{
            report("sharedLogFailed",&[("lines",semio_framework_repo_scheduler_ticket::policy()["taskLogTailLines"].to_string()),("path",log.display().to_string())]);
            eprintln!("{}",follower.tail());
            report("sharedFailed",&[]);
        }
    }
    Ok(outcome.value.unwrap_or(if outcome.exit==Exit::Ok{0}else if outcome.exit==Exit::Cancelled{130}else{1}))
}
