//! 🔗️ Executes the typed ticket operations through the original physical writer.
use super::{io,optimistic,policy,queue,tick,transact,Path,Value};
use semio_framework_repo_scheduler_ticket as ticket;
use ticket::{Action,Error,Ledger,MergedWorkDone,Notice,Reply,TicketOutcome,TicketPorts,TicketRequest,WorkContext,WorkDone};

type Environment<'a>=&'a(dyn Fn(&str)->Option<String>+Sync);

struct Transactions<'a>{
    directory:&'a Path,
    environment:Environment<'a>,
    process:Value,
    notice:&'a(dyn Fn(Notice)+Sync),
}

impl Ledger for Transactions<'_>{
    fn transact(&self,action:Action<'_>,check:&dyn Fn()->io::Result<()>)->io::Result<Reply>{
        let apply=|state:&mut Value,events:&mut Vec<Value>,at| {
            let reply=action.apply(state,events,at,Some(&self.process),
                &super::super::snapshot::ticket_position,&mut |state,events,event|tick::record(policy(),state,events,event)).ok()?;
            if matches!(reply,Reply::Submitted {attached:true,..}) {(self.notice)(Notice::Attached);}
            if matches!(reply,Reply::Submitted {merged:true,..}) {
                (self.notice)(Notice::Writer {key:"merged".into(),values:serde_json::json!({})});
            }
            Some(reply)
        };
        if action.optimistic(){
            if let Some(reply)=optimistic(self.directory,self.environment,check,apply)? {return Ok(reply);}
        }
        transact(self.directory,self.environment,action.operation(),check,
            |key,values|(self.notice)(Notice::Writer {key:key.into(),values:values.clone()}),apply,|_|Ok(()))
    }
}

/// ▶️ Runs a typed scheduler ticket using the caller's existing request, cancellation and work owner.
pub fn run_ticket<T>(directory:&Path,environment:Environment<'_>,request:TicketRequest,ports:TicketPorts<'_>,
    work:impl FnOnce(WorkContext<'_>)->io::Result<WorkDone<T>>)->Result<TicketOutcome<T>,Error>{
    ticket::run(&transactions(directory,environment,ports.notice)?,request,ports,work)
}

/// 🧩️ Runs the admitted group through the same physical ticket writer.
pub fn run_merged_ticket<T>(directory:&Path,environment:Environment<'_>,request:TicketRequest,ports:TicketPorts<'_>,
    work:impl FnMut(WorkContext<'_>)->io::Result<MergedWorkDone<T>>)->Result<TicketOutcome<T>,Error>{
    ticket::run_merged(&transactions(directory,environment,ports.notice)?,request,ports,work)
}

fn transactions<'a>(directory:&'a Path,environment:Environment<'a>,notice:&'a(dyn Fn(Notice)+Sync))->io::Result<Transactions<'a>> {
    let start=queue::own_start().ok_or_else(||io::Error::other("scheduler ticket requires live owner identity"))?;
    Ok(Transactions{directory,environment,process:serde_json::json!({"pid":std::process::id(),"start":start}),notice})
}
