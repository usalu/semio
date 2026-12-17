//! 🧩 Executes one admitted collection of Cargo test requests.
use super::{command, owned_child, planner, POLICY};
use super::super::{scheduler, session_store};
use planner::{Package, Part};
use semio_framework_repo_scheduler_identity as identity;
use semio_framework_repo_scheduler_ticket::{Completion, Exit, MergedWorkDone, Notice, PartExit, Progress, TicketPorts, TicketRequest, WorkContext};
use serde_json::json;
use std::{collections::{BTreeMap, HashMap}, ffi::OsString, io::{self, Write}, path::Path};

pub(super) struct Run<'a> {
    pub root: &'a Path,
    pub executable: &'a Path,
    pub language: &'a str,
    pub test: Option<&'a str>,
    pub workspace: &'a [Package],
}

impl Run<'_> {
    fn valid(&self, part: &Part) -> bool {
        !part.filters.is_empty() && part.filters.iter().all(|filter| {
            if filter.starts_with('-') || filter.contains(char::from(0)) { return false; }
            let path = match self.test {
                Some(name) => format!("{}::{name}::{filter}", part.package),
                None => format!("{}::{filter}", part.package),
            };
            planner::select(&path, self.workspace).is_ok_and(|row| row.package == part.package &&
                row.test.as_deref() == self.test && row.binary == part.binary && row.filter == *filter)
        })
    }

    fn judge(&self, parts: &[Part], job: &str, address: (&str, &str), stopped: &(dyn Fn() -> bool + Sync))
        -> io::Result<HashMap<(String, String), Option<bool>>> {
        let mut child = command(self.executable, self.root, self.language);
        child.args(planner::arguments(self.test, parts)).env("SEMIO_SCHEDULED_JOB",job).env(address.0,address.1);
        let mut evidence: Vec<_> = parts.iter().map(|part| {
            let filters: Vec<_> = part.filters.iter().map(String::as_str).collect();
            planner::HarnessEvidence::new(&part.binary,&filters)
        }).collect();
        let status = owned_child::stream_combined(child,None,Some(stopped),||{},|bytes|{
            let _ = io::stderr().lock().write_all(bytes);
            for harness in &mut evidence { harness.observe(bytes); }
        })?;
        if stopped() || matches!(status.interruption.or(status.child_signal),Some(2 | 15)) || status.exit == Some(130) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let mut verdicts = HashMap::new();
        for (part, mut harness) in parts.iter().zip(evidence) {
            harness.finish();
            for filter in &part.filters {
                verdicts.insert((part.package.clone(),filter.clone()),harness.result(filter));
            }
        }
        if status.exit != Some(0) && verdicts.values().all(|state| *state == Some(true)) {
            for state in verdicts.values_mut() { *state = None; }
        }
        Ok(verdicts)
    }

    fn execute(&self, ctx: WorkContext<'_>, own: &[Part], address: (&str,&str)) -> io::Result<MergedWorkDone<()>> {
        let mut entries = BTreeMap::new();
        let mut results = BTreeMap::new();
        for (ticket, payload) in ctx.parts {
            match serde_json::from_str::<Vec<Part>>(payload) {
                Ok(parts) if !parts.is_empty() && parts.iter().all(|part| self.valid(part)) => { entries.insert(ticket.as_str(),parts); }
                _ => { results.insert(ticket.clone(),PartExit::Failed); }
            }
        }
        let mut requests: Vec<(&str,&[Part])> = entries.iter().map(|(id,parts)| (*id,parts.as_slice())).collect();
        if ctx.parts.is_empty() {
            requests.push((ctx.ticket_id,own));
        }
        let mut groups: Vec<Vec<Part>> = Vec::new();
        for part in requests.iter().flat_map(|(_,parts)| parts.iter()) {
            if let Some(existing) = groups.iter_mut().flatten().find(|row| row.package == part.package && row.binary == part.binary) {
                for filter in &part.filters { if !existing.filters.contains(filter) { existing.filters.push(filter.clone()); } }
                continue;
            }
            let item = Part { package:part.package.clone(), binary:part.binary.clone(), filters:part.filters.clone() };
            if let Some(group) = groups.iter_mut().find(|group| group.iter().all(|row| row.binary != part.binary)) {
                group.push(item);
            } else { groups.push(vec![item]); }
        }
        let mut evidence = HashMap::new();
        for (index, group) in groups.iter().enumerate() {
            (ctx.progress)(Progress { phase:"test-rust".into(), done:index as u64, total:groups.len() as u64 });
            match self.judge(group,ctx.job_id,address,ctx.cancelled) {
                Ok(seen) => evidence.extend(seen),
                Err(error) if error.kind()==io::ErrorKind::Interrupted => return Ok(MergedWorkDone {completion:Completion::from_exit(Exit::Cancelled),parts:BTreeMap::new(),value:()}),
                Err(error) => return Err(error),
            }
        }
        for (ticket, parts) in requests {
            let mut result = PartExit::Ok;
            for part in parts {
                for filter in &part.filters {
                    match evidence.get(&(part.package.clone(),filter.clone())).copied().flatten() {
                        Some(false) => result = PartExit::Failed,
                        None if result != PartExit::Failed => result = if ctx.parts.len()>1 {PartExit::Split} else {PartExit::Failed},
                        _ => {}
                    }
                }
            }
            results.insert(ticket.to_owned(),result);
        }
        Ok(MergedWorkDone {completion:Completion::from_exit(Exit::Ok),parts:results,value:()})
    }
}

/// 🎟️ Submit the selection, or run inside the ticket inherited from the parent.
pub(super) fn schedule(run: &Run<'_>, paths: &[&str], own: &[Part], stopped: &(dyn Fn()->bool+Sync))
    -> io::Result<(Exit,bool,Option<String>)> {
    let env = |name: &str| std::env::var(name).ok();
    let session = session_store::scheduled_session(run.root,&env,semio_framework_repo_workspace::spawn_command)?;
    let address = session.child_environment();
    if let Some(job) = env("SEMIO_SCHEDULED_JOB") {
        let context = WorkContext {job_id:&job,ticket_id:"self",reserve_megabytes:0,parts:&[],cancelled:stopped,progress:&|_|{}};
        let result = run.execute(context,own,address)?;
        let exit = if result.completion.exit == Exit::Cancelled { Exit::Cancelled }
            else if result.parts.get("self")==Some(&PartExit::Ok) { Exit::Ok } else { Exit::Failed };
        return Ok((exit,false,None));
    }
    let root = run.root.to_str().ok_or(io::ErrorKind::InvalidData)?;
    let directory = scheduler::ticket_directory(&env).ok_or(io::ErrorKind::NotFound)?;
    let id = format!("test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_nanos());
    let fingerprint = identity::fingerprint(run.root,&id,0,None,stopped,&mut |_|{})?.unwrap_or_else(|| format!("unresolved:{id}"));
    let args: Vec<OsString> = std::iter::once("test-rust").chain(paths.iter().copied()).map(Into::into).collect();
    let environment: Option<BTreeMap<_,_>> = std::env::vars_os().map(|(k,v)| Some((k.into_string().ok()?,v.into_string().ok()?))).collect();
    let group = environment.and_then(|env| planner::merge_material(root,&env)).map(|input|{
        let target=run.test.map_or_else(|| "lib".to_owned(), |name| format!("test={name}"));
        format!("test-rust:{target}#{}", &semio_framework_hash::sha256_hex(&input)[..24])
    });
    let payload = serde_json::to_string(own)?;
    let key = identity::key(&args,&format!("{fingerprint}/{}",group.as_deref().unwrap_or(&id)));
    let mut request = json!({"id":id,"agent":session.agent_id,"workspace":root,"class":"compile","priority":"agent","depth":0,
        "weight":session.weight,"key":key,"estimate":POLICY["estimate"]});
    if let Some(group) = group.filter(|group| group.encode_utf16().count()<=512 && payload.encode_utf16().count()<=4096) {
        request["merge"]=json!({"group":group,"part":payload});
    }
    let request = TicketRequest::parse(&request.to_string())?;
    let notice = |notice:Notice| {
        let report=|key:&str,fields:&[(&str,String)]|eprintln!("{}",scheduler::ticket_message(run.language,key,fields));
        match notice {
            Notice::Attached=>{},
            Notice::Polled=>{},
            Notice::Queued(position)=>report("queuedAt",&[("position",position.to_string())]),
            Notice::Watching(None)=>report("joined",&[]),
            Notice::Watching(Some(p))=>report("watchProgress",&[("phase",p.phase),("done",p.done.to_string()),("total",p.total.to_string())]),
            Notice::Resubmitted(n)=>report("resubmitted",&[("attempt",n.to_string()),("max",semio_framework_repo_scheduler_ticket::policy()["maxResubmits"].to_string())]),
            Notice::Writer{key,values}=>{
                let fields:Vec<_>=values.as_object().into_iter().flatten().map(|(k,v)|(k.as_str(),v.as_str().map_or_else(||v.to_string(),str::to_owned))).collect();
                report(&key,&fields);
            }
        }
    };
    match scheduler::run_merged_ticket(&directory,&env,request,TicketPorts{cancelled:stopped,notice:&notice},|ctx|run.execute(ctx,own,address)) {
        Ok(outcome)=>Ok((outcome.exit,outcome.shared,Some(outcome.job_id))),
        Err(_) if stopped()=>Ok((Exit::Cancelled,false,None)),
        Err(error)=>Err(io::Error::other(format!("{error:?}"))),
    }
}
