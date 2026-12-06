//! 🔗️ Executes the typed ticket operations through the original physical writer.
use super::{io,optimistic,policy,queue,tick,transact,Path,Value};
use semio_framework_repo_scheduler_ticket as ticket;
use ticket::{Action,Error,Ledger,Notice,Reply,TicketOutcome,TicketPorts,TicketRequest,WorkContext,WorkDone};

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
    let start=queue::own_start().ok_or_else(||io::Error::other("scheduler ticket requires live owner identity"))?;
    ticket::run(&Transactions{directory,environment,process:serde_json::json!({"pid":std::process::id(),"start":start}),notice:ports.notice},request,ports,work)
}
