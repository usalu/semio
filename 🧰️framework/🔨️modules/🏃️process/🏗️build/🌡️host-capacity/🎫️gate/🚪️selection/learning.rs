//! 📈️ Route-owned learning from a fresh native policy-sized grant and its settled evidence.
use super::{GatePolicy,Grant};
use semio_framework_capacity_estimates::{ClassPolicy,outcome};
use semio_framework_capacity_ledger::{ExecuteError,Finished,FootprintSample,HolderSample,MonitorPolicy,Stop};
use semio_framework_capacity_run_request::{Prepared,ReservationMode};
use serde_json::{json,Value};
use std::io;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool,AtomicU64,Ordering};

/// 🌳 Measures stable owner and attachment births across one bounded process-tree observation.
pub(super) fn measure_attached(owner: HolderSample, attachments: &[semio_framework_capacity_ledger::GrantProcessAttachment], cancelled: &dyn Fn() -> bool) -> Option<u64> {
    use semio_framework_process_identity::{observe, process_is_absent};
    let tolerance = semio_framework_capacity_schema::DOCUMENT["definitions"]["Protocol"]["const"]["bootToleranceMilliseconds"].as_u64()?;
    let same = |pid, start, boot| observe(pid).is_some_and(|now| now.start_ms == start && now.boot_at_ms.abs_diff(boot) <= tolerance);
    let mut births = vec![(owner.pid, owner.start_ms, owner.boot_at_ms)];
    for root in attachments {
        if cancelled() { return None; }
        match observe(root.pid) {
            Some(now) if now.start_ms == root.start_ms && now.boot_at_ms.abs_diff(root.boot_at_ms) <= tolerance => {
                births.push((root.pid, root.start_ms, root.boot_at_ms));
            }
            Some(_) => {}
            None if process_is_absent(root.pid) => {}
            None => return None,
        }
    }
    let roots = births.iter().map(|(pid, _, _)| u32::try_from(*pid).ok()).collect::<Option<Vec<_>>>()?;
    let deadline = semio_framework_capacity_schema::DOCUMENT["definitions"]["Protocol"]["const"]["footprintDeadlineMilliseconds"].as_u64()?;
    let megabytes = outcome::trees(&roots, deadline, cancelled)?;
    births.into_iter().all(|(pid, start, boot)| !cancelled() && same(pid, start, boot)).then_some(megabytes)
}

impl GatePolicy {
    /// 🧮 Uses the checked estimate store and this host's budget for one fresh Cargo invocation.
    pub fn cargo_request(&self,directory:&Path,id:&str,priority:Option<&std::ffi::OsStr>,total:u64,args:&[String],now:u64)
        -> Option<(semio_framework_capacity_run_request::SizedCargo,Vec<String>)> {
        use semio_framework_capacity_run_request::cargo;
        use semio_framework_capacity_estimates::{forecast,history,read_history};
        let lineage=cargo::lineage(args)?;
        let cores=std::thread::available_parallelism().map_or(1,|value|value.get() as u64);
        if let Some(sized)=self.plan.offloaded_cargo(id,priority,args,std::env::var(cargo::fleet_slots_variable()).ok().as_deref(),cores){return Some((sized,lineage));}
        let store=read_history(directory).ok().and_then(|bytes|history(&bytes)).unwrap_or_else(||json!({"version":1,"classes":{}}));
        let estimated=forecast(self.plan.document(),&store,&lineage,now)?;
        let jobs=cargo::preferred_jobs(args,std::env::var("CARGO_BUILD_JOBS").ok().as_deref(),cores);
        let sized=self.plan.size_cargo(id,priority,total,jobs,estimated.ratio_basis_points,estimated.ramp_milliseconds,estimated.measured,cargo::unit_megabytes(&lineage).max(cargo::selection_peak_hint(cargo::peak_hint_of_lineage(directory,&lineage,std::env::current_dir().ok().and_then(|here|cargo::read_lock(&cargo::manifest_directory(args,&here))).as_deref()),ClassPolicy::from_host(self.plan.document()).and_then(|policy|policy.measured(&store,lineage.last()?,now))).unwrap_or(0)),cargo::reduced_start(&lineage)).ok()?;
        let sized=semio_framework_capacity_run_request::SizedCargo{request:sized.request.expecting(estimated.expected_milliseconds),..sized};
        Some((sized,lineage))
    }
}

pub(super) struct Class {
    operation:String,
    default_megabytes:u64,
    ceiling:u64,
    rebuild_ceiling:u64,
    initially_pressured:bool,
    lineage:Option<Vec<String>>,
}

impl Class {
    pub(super) fn new(prepared:&Prepared,gate:&GatePolicy,host:&Value,jobs:u64,total:u64)->Option<Self>{
        let request=&prepared.request;
        if !matches!(prepared.reservation,ReservationMode::Policy) || request.operation=="command" {return None;}
        let floor=semio_framework_capacity_decision::floor(gate.plan.document(),total as f64) as u64;
        let capacity=u128::from(total.saturating_sub(floor));
        let rules=&gate.plan.document()["estimates"];
        let share=|key|u64::try_from(capacity*u128::from(rules[key].as_u64()?)/10_000).ok();
        let host_ceiling=share("maximumShareBasisPoints")?;
        let ceiling=host_ceiling;
        let rebuild_ceiling=share("rebuildShareBasisPoints")?;
        if ceiling==0||rebuild_ceiling==0 {return None;}
        Some(Self {operation:request.operation.clone(),default_megabytes:request.booking(jobs).ok()?.max(1),
            ceiling,rebuild_ceiling,lineage:None,initially_pressured:gate.pressured(host)})
    }
}

fn peak(rows: &[(u64,u64)], near_basis:u64, active:u64)->(u64,u64){
    let high=rows.iter().map(|(_,size)|*size).max().unwrap_or_default();
    let near=rows.iter().find(|(_,size)|u128::from(*size)*10_000>=u128::from(high)*u128::from(near_basis))
        .map_or(active,|(when,_)|*when);
    (high,near)
}

fn event(class:&Class,done:Finished,jobs:u64,code:i32,pressured:bool,near_basis:u64)->Option<Value>{
    let active=done.ended_ms.checked_sub(done.started_ms)?;
    let readings:Vec<_>=done.readings.into_iter().filter_map(|(at,size)|{
        at.checked_sub(done.started_ms).filter(|at|*at<=active).filter(|_|size>0).map(|at|(at,size))
    }).collect();
    if readings.is_empty()&&done.need_megabytes.is_none(){return None;}
    let (size,near)=peak(&readings,near_basis,active);
    let status=match code {0=>"ok",130=>"cancelled",_=>"failed"};
    let overran=size>class.default_megabytes;
    let mut event=json!({"operation":class.operation,"jobs":jobs,"defaultMegabytes":class.default_megabytes,
        "peakMegabytes":size,"activeMilliseconds":active,"peakAtMilliseconds":near,"endedAtMs":done.ended_ms,
        "status":status,"pressured":pressured,"overran":overran,"limited":false,"ceilingMegabytes":class.ceiling,"rebuildCeilingMegabytes":class.rebuild_ceiling});
    if let Some(names)=&class.lineage {
        if code!=0 || (pressured && !overran) || size==0 {return None;}
        event["lineage"]=json!(names);
        return Some(event);
    }
    if let Some(need)=done.need_megabytes {event["needMegabytes"]=need.into();}
    if !done.phases.is_empty(){
        let mut bounds=vec![("assembly",0)];
        for mark in &done.phases{
            let at=mark.at_ms.checked_sub(done.started_ms)?;
            if at>active {return None;}
            let last=bounds.last()?;
            if mark.phase!=last.0 {bounds.push((mark.phase.as_str(),at.max(last.1)));}
        }
        let mut remaining=readings.as_slice();
        let phases:Vec<_>=bounds.iter().enumerate().map(|(index,(phase,at))|{
            let next=bounds.get(index+1).map_or(active,|row|row.1);
            let take=if index+1==bounds.len(){remaining.len()}else{remaining.partition_point(|(when,_)|*when<next)};
            let (phase_rows,rest)=remaining.split_at(take);
            remaining=rest;
            let (peak,near)=peak(phase_rows,near_basis,0);
            json!({"phase":phase,"startMilliseconds":at,"activeMilliseconds":next-at,"peakMegabytes":peak,"peakAtMilliseconds":near})
        }).collect();
        event["phases"]=phases.into();
    }
    Some(event)
}

enum Work<'a> {
    Child(Command),
    Scope(Box<dyn FnOnce(&semio_framework_capacity_ledger::CommandScope<'_>)->i32+'a>),
}

fn scope_codes(result:semio_framework_capacity_ledger::ScopedOutcome<i32>)->(i32,i32) {
    use semio_framework_capacity_ledger::ScopedOutcome;
    match result {ScopedOutcome::Completed(child_code)=>(0,child_code),ScopedOutcome::Stopped(code)=>(code,code)}
}

impl Grant {
    /// 🪜 Applies the unsmoothed Cargo baseline to the selected job count for the eventual sample.
    pub fn cargo_history(&mut self,lineage:Vec<String>,base:&semio_framework_capacity_run_request::Request) {
        if base.offload().is_some(){self.learning=None;return;}
        if let Some(class)=&mut self.learning {
            class.default_megabytes=base.fixed_megabytes.saturating_add(base.per_job_megabytes.saturating_mul(self.plan.jobs)).max(1);
            class.lineage=Some(lineage);
        }
    }

    /// 📬️ Teaches only from this owned nonretained command after its child and physical grant settle.
    pub fn run_learning(
        self,directory:&Path,gate:&GatePolicy,command:Command,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),
        pressure:&(dyn Fn()->Option<bool>+Sync),stop:&(dyn Fn()->Option<Stop>+Sync),
        start:&dyn Fn()->io::Result<()>,
    )->Result<(i32,bool),ExecuteError>{
        self.learn(directory,gate,Work::Child(command),policy,observe,pressure,stop,start)
    }

    /// 📸 Measures a captured Cargo command through final settlement, using the actual child status.
    pub fn run_scope_learning(self,directory:&Path,gate:&GatePolicy,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),pressure:&(dyn Fn()->Option<bool>+Sync),
        stop:&(dyn Fn()->Option<Stop>+Sync),body:impl FnOnce(&semio_framework_capacity_ledger::CommandScope<'_>)->i32,
    )->Result<(i32,bool),ExecuteError>{
        self.learn(directory,gate,Work::Scope(Box::new(body)),policy,observe,pressure,stop,&||Ok(()))
    }

    fn learn(self,directory:&Path,gate:&GatePolicy,work:Work<'_>,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),pressure:&(dyn Fn()->Option<bool>+Sync),
        stop:&(dyn Fn()->Option<Stop>+Sync),start:&dyn Fn()->io::Result<()>,
    )->Result<(i32,bool),ExecuteError>{
        let Some(mut class)=self.learning else {
            return match work {
                Work::Child(command)=>self.run_with_start(command,policy,observe,stop,start).map(|code|(code,false)),
                Work::Scope(body)=>self.run_scope(policy,observe,stop,body).map(|result|(scope_codes(result).0,false)),
            };
        };
        let next=AtomicU64::new(u64::MAX);
        let tainted=AtomicBool::new(class.initially_pressured);
        let since=|milliseconds:u64|milliseconds.saturating_add(1000);
        let holder=|pid|{
            let mut observed=observe(pid)?;
            if observed.now_ms>=next.load(Ordering::Relaxed) && stop().is_none(){
                next.store(since(observed.now_ms),Ordering::Relaxed);
                if pressure()!=Some(false){tainted.store(true,Ordering::Relaxed);}
                observed.footprint=FootprintSample::from_attempt(outcome::trees(&[pid.try_into().ok()?],semio_framework_capacity_schema::DOCUMENT["definitions"]["Protocol"]["const"]["footprintDeadlineMilliseconds"].as_u64()?,&||stop().is_some()));
                if !observe(pid).is_some_and(|after|after.start_ms==observed.start_ms && after.boot_at_ms==observed.boot_at_ms){return None;}
            }
            Some(observed)
        };
        let begin_sampling=||{
            if let Some(owner)=observe(u64::from(std::process::id())) {
                next.store(owner.now_ms.saturating_add(250),Ordering::Relaxed);
            }
        };
        let announce=||{start()?;begin_sampling();Ok(())};
        let (code,child_code,done)=match work {
            Work::Child(command)=>{
                let (code,done)=self.receipt.run_observed(&self.wire_plan,self.minimum,command,policy,&holder,stop,&announce)?;
                (code,code,done)
            }
            Work::Scope(body)=>{
                let (result,done)=self.receipt.run_scope_measuring(&self.wire_plan,self.minimum,policy,&holder,stop,true,|scope|{begin_sampling();body(scope)})?;
                let (code,child_code)=scope_codes(result);
                (code,child_code,done)
            }
        };
        let near=semio_framework_capacity_schema::DOCUMENT["definitions"]["Protocol"]["const"]["peakNearBasisPoints"].as_u64().expect("capacity peak near basis points");
        let applied=done.filter(|done|!done.readings.is_empty()||done.need_megabytes.is_some()).and_then(|done|{
            if class.lineage.is_none() {class.ceiling=ClassPolicy::from_host(gate.plan.document())?.declared(&class.operation).unwrap_or(class.ceiling).min(class.ceiling);}
            event(&class,done,self.plan.jobs,child_code,tainted.load(Ordering::Relaxed),near)
        })
            .and_then(|event|outcome::update(directory,gate.plan.document(),&event)).is_some();
        Ok((code,applied))
    }
}
