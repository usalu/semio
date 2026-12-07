//! 🔁️ Projects typed operations into the scheduler's existing event reducer.
use super::{io,invalid,policy,timing,Completion,Exit,PartExit,Progress,TicketRequest,Value,SCHEMA};
use serde_json::json;
use std::collections::{BTreeMap,HashSet};

#[derive(Clone,Debug)]
pub struct Ticket {
    id:String,
    job_id:String,
    generation:Option<u64>,
}

impl Ticket {
    pub fn job_id(&self)->&str { &self.job_id }
    pub fn id(&self)->&str { &self.id }
}

pub enum Action<'a> {
    Submit(&'a TicketRequest),
    Observe(&'a Ticket,Option<&'a Progress>),
    Cancel(&'a Ticket),
    Complete(&'a Ticket,&'a Completion),
    CompleteParts(&'a Ticket,&'a Completion,&'a BTreeMap<String,PartExit>),
}

pub enum Reply {
    Submitted { ticket:Ticket,attached:bool,merged:bool },
    Duplicate,
    Busy,
    Observed(Position),
    Committed(bool),
}

pub enum Position {
    Unknown,
    Queued(usize),
    Running { generation:u64,reserve_megabytes:u64,runner:bool,stopping:bool,progress:Option<Progress>,parts:Vec<(String,String)> },
    Finished(Exit),
    Split,
    Cancelled,
}

fn entry<'a>(state:&'a Value,ticket:&Ticket,process:Option<&Value>)->Option<(&'a Value,&'a Value)> {
    if state["ticketJob"][&ticket.id]!=ticket.job_id { return None; }
    let job=state["jobs"].get(&ticket.job_id)?;
    let row=job["tickets"].get(&ticket.id)?;
    if ticket.generation.is_some_and(|generation|job["seq"].as_u64()!=Some(generation)) || row.get("process")!=process {
        return None;
    }
    Some((job,row))
}

fn terminal(state:&Value,ticket:&Ticket)->io::Result<Position> {
    if ticket.generation.is_some() || state["ticketJob"].get(&ticket.id).is_some() { return Ok(Position::Unknown); }
    let rows=state["finished"].as_array().ok_or_else(||invalid("scheduler finished rows"))?;
    let Some(row)=rows.iter().rev().find(|row|row["jobId"]==ticket.job_id
        && row["tickets"].as_array().is_some_and(|list|list.iter().any(|id|id==&ticket.id)))
    else { return Ok(Position::Unknown); };
    if row["cancelledTickets"].as_array().is_some_and(|list|list.iter().any(|id|id==&ticket.id)) {
        return Ok(Position::Cancelled);
    }
    let exit=row["partExits"].get(&ticket.id).unwrap_or(&row["exit"]);
    if exit=="split" { Ok(Position::Split) } else { Ok(Position::Finished(Exit::read(exit)?)) }
}

fn submit(state:&Value,request:&TicketRequest,at:u64,process:Option<&Value>)->io::Result<(Reply,Option<Value>)> {
    let source=&request.0;
    let id=request.id();
    let seen=state["ticketJob"].get(id).is_some() || state["finished"].as_array().ok_or_else(||invalid("scheduler history"))?
        .iter().any(|row|row["tickets"].as_array().is_some_and(|list|list.iter().any(|ticket|ticket==id)));
    if seen { return Ok((Reply::Duplicate,None)); }
    let jobs=state["jobs"].as_object().ok_or_else(||invalid("scheduler jobs"))?;
    let key=source["key"].as_str().expect("validated key");
    let exact=state["keyJob"][key].as_str().and_then(|job|jobs.get(job));
    let group=source["merge"]["group"].as_str().and_then(|name|state["groupJob"][name].as_str()).and_then(|job|jobs.get(job));
    let max_attached=timing("maxAttached") as usize;
    let group=group.filter(|job|job["status"]=="queued" && job["tickets"].as_object().is_some_and(|tickets|{
        tickets.len()<max_attached && tickets.values().filter_map(|row|row["part"].as_str()).collect::<HashSet<_>>().len()<timing("maxMergedParts") as usize
    }));
    if let Some(job)=exact.or(group) {
        let job_id=job["id"].as_str().ok_or_else(||invalid("scheduler job id"))?.to_owned();
        if job["tickets"].as_object().map_or(usize::MAX,|tickets|tickets.len())>=max_attached {
            return Ok((Reply::Busy,None));
        }
        let merged=exact.is_none();
        let mut subscriber=json!({"ticket":id,"agent":source["agent"],"workspace":source["workspace"],
            "priority":source["priority"],"depth":source["depth"]});
        if let Some(process)=process { subscriber["process"]=process.clone(); }
        let part=exact.and_then(|_|job["tickets"][&job_id]["part"].as_str()).or_else(||source["merge"]["part"].as_str());
        if let Some(part)=part { subscriber["part"]=part.into(); }
        if merged { subscriber["reserveMegabytes"]=source["estimate"]["limitMegabytes"].clone(); }
        let event=json!({"type":"attached","at":at,"jobId":job_id,"subscriber":subscriber});
        Ok((Reply::Submitted {ticket:Ticket {id:id.into(),job_id,generation:None},attached:!merged,merged},Some(event)))
    } else {
        if jobs.values().filter(|row|row["status"]=="queued").count()>=timing("maxQueued") as usize {
            return Ok((Reply::Busy,None));
        }
        let mut request=source.clone();
        if let Some(process)=process { request["process"]=process.clone(); }
        Ok((Reply::Submitted {ticket:Ticket {id:id.into(),job_id:id.into(),generation:None},attached:false,merged:false},
            Some(json!({"type":"submitted","at":at,"jobId":id,"request":request}))))
    }
}

fn running_parts(job:&Value)->io::Result<Vec<(String,String)>> {
    if job.get("group").is_none(){return Ok(Vec::new());}
    let tickets=job["tickets"].as_object().ok_or_else(||invalid("scheduler tickets"))?;
    let mut parts:Vec<_>=tickets.iter().filter(|(_,row)|row["state"]=="live")
        .filter_map(|(id,row)|row["part"].as_str().map(|part|(row["order"].as_u64().unwrap_or_default(),id,part))).collect();
    parts.sort_unstable_by_key(|(order,id,_)|{
        let index=id.parse::<u32>().ok().filter(|index|*index!=u32::MAX && index.to_string()==**id);
        (index.is_none(),index.map_or(*order,u64::from))
    });
    Ok(parts.into_iter().map(|(_,id,part)|(id.clone(),part.into())).collect())
}

fn may_complete(job:&Value,row:&Value,ticket:&Ticket)->bool {
    ticket.generation.is_some() && job["status"]=="running" && job["runner"]==ticket.id
        && (row["state"]=="live" || row["state"]=="cancelled" && job["stopping"]==true)
}

fn reason(text:&str)->String {
    let line=text.lines().map(str::trim).find(|line|!line.is_empty()).unwrap_or("error");
    let mut units=0;
    line.chars().take_while(|character|{units+=character.len_utf16();units<=300}).collect()
}

type Record<'a>=dyn FnMut(&mut Value,&mut Vec<Value>,Value)->Option<()>+'a;

impl Action<'_> {
    pub fn operation(&self)->&'static str {
        match self { Self::Submit(_)=>"submit",Self::Observe(..)=>"heartbeat",Self::Cancel(_)=>"cancel",Self::Complete(..)|Self::CompleteParts(..)=>"complete" }
    }
    pub fn optimistic(&self)->bool { matches!(self,Self::Observe(..)) }

    /// 🧾 Produces events only through the transaction's canonical reducer.
    pub fn apply(&self,state:&mut Value,events:&mut Vec<Value>,at:u64,process:Option<&Value>,
        position:&dyn Fn(&Value,&str,u64)->Option<usize>,record:&mut Record<'_>)->io::Result<Reply> {
        let mut emit=|state:&mut Value,event|record(state,events,event).ok_or_else(||invalid("scheduler event"));
        match *self {
            Self::Submit(request)=>{
                let (reply,event)=submit(state,request,at,process)?;
                if let Some(event)=event { emit(state,event)?; }
                Ok(reply)
            }
            Self::Observe(ticket,progress)=>{
                let Some((job,row))=entry(state,ticket,process) else {return Ok(Reply::Observed(terminal(state,ticket)?));};
                let runner=job["runner"]==ticket.id;
                if row["state"]=="cancelled" && (!runner || job["status"]=="queued") { return Ok(Reply::Observed(Position::Cancelled)); }
                let view=if job["status"]=="running" {
                    Position::Running {generation:job["seq"].as_u64().ok_or_else(||invalid("scheduler generation"))?,
                        reserve_megabytes:job["reserveMegabytes"].as_u64().ok_or_else(||invalid("scheduler reservation"))?,
                        runner,stopping:job["stopping"]==true||row["state"]=="cancelled",
                        progress:job.get("progress").map(Progress::read).transpose()?,
                        parts:if runner && ticket.generation.is_none(){running_parts(job)?}else{Vec::new()}}
                } else {
                    Position::Queued(position(state,&ticket.job_id,at).ok_or_else(||invalid("scheduler queue position"))?)
                };
                let divisor=SCHEMA["definitions"]["StoreProtocol"]["const"]["heartbeatJournalDivisor"].as_u64().expect("heartbeat divisor");
                if row["lastSeen"].as_u64().is_none_or(|last|at.saturating_sub(last)>=timing("heartbeatTimeoutMs")/divisor) {
                    emit(state,json!({"type":"heartbeat","at":at,"ticket":ticket.id}))?;
                }
                if let Some(progress)=progress.filter(|_|runner && ticket.generation.is_some()) {
                    emit(state,json!({"type":"progressed","at":at,"ticket":ticket.id,"progress":progress.document()}))?;
                }
                Ok(Reply::Observed(view))
            }
            Self::Cancel(ticket)=>{
                let Some((_,row))=entry(state,ticket,process) else { return Ok(Reply::Committed(false)); };
                if row["state"]=="live" { emit(state,json!({"type":"cancelled","at":at,"ticket":ticket.id}))?; }
                Ok(Reply::Committed(true))
            }
            Self::Complete(ticket,result)|Self::CompleteParts(ticket,result,_)=>{
                let Some((job,row))=entry(state,ticket,process) else { return Ok(Reply::Committed(false)); };
                if !may_complete(job,row,ticket) { return Ok(Reply::Committed(false)); }
                if !matches!(result.exit,Exit::Ok|Exit::Failed|Exit::Cancelled|Exit::MemoryExceeded) {
                    return Err(invalid("scheduler completion result"));
                }
                let mut event=json!({"type":"completed","at":at,"jobId":ticket.job_id,"exit":result.exit.as_str()});
                if let Some(peak)=result.observed_peak_megabytes { event["observedPeakMegabytes"]=peak.into(); }
                if let Some(text)=&result.reason { event["reason"]=reason(text).into(); }
                if let Self::CompleteParts(_,_,parts)=self {
                    event["parts"]=Value::Object(parts.iter().map(|(ticket,exit)|(ticket.clone(),exit.as_str().into())).collect());
                }
                emit(state,event)?;
                Ok(Reply::Committed(true))
            }
        }
    }
}

impl Ticket {
    pub(crate) fn running(mut self,generation:u64)->Self { self.generation=Some(generation); self }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
