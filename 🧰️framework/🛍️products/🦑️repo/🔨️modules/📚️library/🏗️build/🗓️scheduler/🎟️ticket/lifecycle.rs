//! 🔄️ Drives submission, watching, heartbeat, cancellation and scoped completion.
use super::{io,invalid,timing,Action,Completion,Exit,Position,PartExit,Progress,Reply,Ticket,TicketRequest,Value};
use std::collections::BTreeMap;
use std::sync::{Mutex,atomic::{AtomicBool,Ordering}};
use std::time::{Duration,Instant};

/// 📝️ Transacts through one publisher; an attachment notice must fence retries before publication.
pub trait Ledger:Sync {
    fn transact(&self,action:Action<'_>,check:&dyn Fn()->io::Result<()>)->io::Result<Reply>;
}

pub enum Notice {
    Attached,
    Queued(usize),
    Watching(Option<Progress>),
    Polled,
    Resubmitted(u64),
    Writer { key:String, values:Value },
}

pub struct TicketPorts<'a> {
    pub cancelled:&'a(dyn Fn()->bool+Sync),
    pub notice:&'a(dyn Fn(Notice)+Sync),
}

pub struct WorkContext<'a> {
    pub job_id:&'a str,
    pub ticket_id:&'a str,
    pub reserve_megabytes:u64,
    pub parts:&'a [(String,String)],
    pub cancelled:&'a(dyn Fn()->bool+Sync),
    pub progress:&'a dyn Fn(Progress),
}

pub struct WorkDone<T> { pub completion:Completion,pub value:T }

pub struct MergedWorkDone<T> {
    pub completion:Completion,
    pub value:T,
    pub parts:BTreeMap<String,PartExit>,
}

pub struct TicketOutcome<T> { pub exit:Exit,pub shared:bool,pub job_id:String,pub ticket_id:String,pub value:Option<T> }

#[derive(Debug)]
pub enum Error { Store(io::Error), Work(io::Error), Busy, Duplicate, Lost }

impl From<io::Error> for Error {
    fn from(error:io::Error)->Self { Self::Store(error) }
}

fn checkpoint(cancelled:&dyn Fn()->bool)->io::Result<()> {
    if cancelled(){Err(io::ErrorKind::Interrupted.into())}else{Ok(())}
}

fn observe(ledger:&impl Ledger,ticket:&Ticket,progress:Option<&Progress>,check:&dyn Fn()->io::Result<()>)->Result<Position,Error> {
    match ledger.transact(Action::Observe(ticket,progress),check)? {
        Reply::Observed(position)=>Ok(position),
        _=>Err(Error::Store(invalid("scheduler observation"))),
    }
}

fn submit(ledger:&impl Ledger,request:&TicketRequest,ports:&TicketPorts<'_>)->Result<Ticket,Error> {
    match ledger.transact(Action::Submit(request),&||checkpoint(ports.cancelled))? {
        Reply::Submitted {ticket,..}=>Ok(ticket),
        Reply::Busy=>Err(Error::Busy),
        Reply::Duplicate=>Err(Error::Duplicate),
        _=>Err(Error::Store(invalid("scheduler submission"))),
    }
}

fn cancel(ledger:&impl Ledger,ticket:&Ticket)->Result<(),Error> {
    if matches!(ledger.transact(Action::Cancel(ticket),&||Ok(()))?,Reply::Committed(_)){Ok(())}
    else{Err(Error::Store(invalid("scheduler cancellation")))}
}

fn complete(ledger:&impl Ledger,ticket:&Ticket,result:&Completion,parts:Option<&BTreeMap<String,PartExit>>)->Result<(),Error> {
    let action=match parts.filter(|parts|!parts.is_empty()) {
        Some(parts)=>Action::CompleteParts(ticket,result,parts),
        None=>Action::Complete(ticket,result),
    };
    if matches!(ledger.transact(action,&||Ok(()))?,Reply::Committed(true)){Ok(())}
    else{Err(Error::Lost)}
}

fn cancel_before_work(ledger:&impl Ledger,ticket:Ticket)->Result<Ticket,Error> {
    cancel(ledger,&ticket)?;
    if let Position::Running {generation,runner:true,stopping:true,..}=observe(ledger,&ticket,None,&||Ok(()))? {
        complete(ledger,&ticket.clone().running(generation),&Completion::from_exit(Exit::Cancelled),None)?;
    }
    Ok(ticket)
}

fn wait_poll(poll:Duration,cancelled:&dyn Fn()->bool) {
    let end=Instant::now()+poll;
    while !cancelled() {
        let remain=end.saturating_duration_since(Instant::now());
        if remain.is_zero(){break;}
        std::thread::sleep(remain.min(Duration::from_millis(25)));
    }
}

struct Activity {
    done:AtomicBool,
    stopped:AtomicBool,
    latest:Mutex<Option<Progress>>,
}

impl Activity {
    fn done(&self)->bool { self.done.load(Ordering::Acquire) }
    fn stopped(&self)->bool { self.stopped.load(Ordering::Acquire) }
    fn stop(&self) { self.stopped.store(true,Ordering::Release); }
}

struct WakeMonitor<'a>(&'a Activity,std::thread::Thread);

impl Drop for WakeMonitor<'_> {
    fn drop(&mut self){
        self.0.done.store(true,Ordering::Release);
        self.1.unpark();
    }
}

fn heartbeat(ledger:&impl Ledger,ticket:&Ticket,activity:&Activity,poll:Duration,ports:&TicketPorts<'_>)->Result<(),Error>{
    let mut sent=None;
    let mut cancelled=false;
    while !activity.done() {
        std::thread::park_timeout(poll);
        if activity.done(){break;}
        if !cancelled && (ports.cancelled)() {
            activity.stop();
            cancel(ledger,ticket)?;
            cancelled=true;
        }
        let latest=activity.latest.lock().expect("scheduler progress").clone();
        let notice=latest.as_ref().filter(|_|latest!=sent);
        match observe(ledger,ticket,notice,&||checkpoint(&||activity.done())){
            Ok(Position::Running {runner:true,stopping,..})=>{
                if stopping {activity.stop();}
                if notice.is_some(){sent=latest;}
            }
            Err(Error::Store(error)) if error.kind()==io::ErrorKind::Interrupted && activity.done()=>break,
            Ok(_)=>return Err(Error::Lost),
            Err(error)=>return Err(error),
        }
    }
    Ok(())
}

fn execute<T>(ledger:&impl Ledger,ticket:&Ticket,reserve_megabytes:u64,parts:&[(String,String)],ports:&TicketPorts<'_>,
    poll:Duration,work:&mut impl FnMut(WorkContext<'_>)->io::Result<MergedWorkDone<T>>)->Result<(TicketOutcome<T>,bool),Error> {
    let activity=Activity {done:AtomicBool::new(false),stopped:AtomicBool::new(false),latest:Mutex::new(None)};
    let result=std::thread::scope(|scope|{
        let beat=std::thread::Builder::new().name("repo scheduler heartbeat".into()).spawn_scoped(scope,||{
            let result=heartbeat(ledger,ticket,&activity,poll,ports);
            if result.is_err(){activity.stop();}
            result
        })?;
        let wake=WakeMonitor(&activity,beat.thread().clone());
        let done=work(WorkContext {job_id:ticket.job_id(),ticket_id:ticket.id(),reserve_megabytes,parts,
            cancelled:&||activity.stopped()||(ports.cancelled)(),progress:&|progress|*activity.latest.lock().expect("scheduler progress")=Some(progress)});
        drop(wake);
        beat.join().map_err(|_|Error::Store(invalid("scheduler heartbeat stopped")))??;
        Ok::<_,Error>(done)
    });
    let work_result=match result {
        Ok(outcome)=>outcome,
        Err(Error::Store(error)) if !activity.done()=>Err(error),
        Err(error)=>return Err(error),
    };
    if (ports.cancelled)(){cancel(ledger,ticket)?;}
    if activity.stopped() || (ports.cancelled)() {
        complete(ledger,ticket,&Completion::from_exit(Exit::Cancelled),None)?;
        return Ok((outcome(Exit::Cancelled,false,ticket),false));
    }
    match work_result {
        Ok(done)=>{
            complete(ledger,ticket,&done.completion,Some(&done.parts))?;
            let part=done.parts.get(ticket.id()).copied();
            let exit=match part {
                Some(PartExit::Ok)=>Exit::Ok,
                Some(PartExit::Failed|PartExit::Split)=>Exit::Failed,
                None=>done.completion.exit,
            };
            let mut final_outcome=outcome(exit,false,ticket);
            final_outcome.value=Some(done.value);
            Ok((final_outcome,part==Some(PartExit::Split)))
        }
        Err(error)=>{
            complete(ledger,ticket,&Completion {exit:Exit::Failed,reason:Some(error.to_string()),observed_peak_megabytes:None},None)?;
            Err(Error::Work(error))
        }
    }
}

fn outcome<T>(exit:Exit,shared:bool,ticket:&Ticket)->TicketOutcome<T>{
    TicketOutcome {exit,shared,job_id:ticket.job_id().into(),ticket_id:ticket.id().into(),value:None}
}

/// ▶️ Runs one shared scheduler ticket under its physical owner's generation.
pub fn run<T>(ledger:&impl Ledger,request:TicketRequest,ports:TicketPorts<'_>,work:impl FnOnce(WorkContext<'_>)->io::Result<WorkDone<T>>)->Result<TicketOutcome<T>,Error> {
    let mut work=Some(work);
    run_merged(ledger,request,ports,|context|{
        let done=work.take().ok_or_else(||invalid("scheduler repeated ordinary work"))?(context)?;
        Ok(MergedWorkDone {completion:done.completion,value:done.value,parts:BTreeMap::new()})
    })
}

/// 🧩️ Runs the admitted group and asks again alone if its exact part could not be decided.
pub fn run_merged<T>(ledger:&impl Ledger,request:TicketRequest,ports:TicketPorts<'_>,mut work:impl FnMut(WorkContext<'_>)->io::Result<MergedWorkDone<T>>)->Result<TicketOutcome<T>,Error> {
    let mut base=request.clone();
    let mut ticket=submit(ledger,&base,&ports)?;
    let mut retries=0;
    let mut queued=None;
    let mut watched=None;
    let poll=Duration::from_millis(timing("pollMs"));
    loop {
        if (ports.cancelled)(){
            let ticket=cancel_before_work(ledger,ticket)?;
            return Ok(outcome(Exit::Cancelled,false,&ticket));
        }
        let split_shared=match observe(ledger,&ticket,None,&||checkpoint(ports.cancelled)){
            Err(Error::Store(error)) if error.kind()==io::ErrorKind::Interrupted && (ports.cancelled)()=>{
                let ticket=cancel_before_work(ledger,ticket)?;
                return Ok(outcome(Exit::Cancelled,false,&ticket));
            }
            Err(error)=>return Err(error),
            Ok(Position::Unknown)=>return Err(Error::Lost),
            Ok(Position::Cancelled)=>return Ok(outcome(Exit::Cancelled,false,&ticket)),
            Ok(Position::Queued(position))=>{
                if queued!=Some(position){queued=Some(position);(ports.notice)(Notice::Queued(position));}
                None
            }
            Ok(Position::Running {generation,runner:true,stopping:true,..})=>{
                let owner=ticket.running(generation);
                complete(ledger,&owner,&Completion::from_exit(Exit::Cancelled),None)?;
                return Ok(outcome(Exit::Cancelled,false,&owner));
            }
            Ok(Position::Running {generation,reserve_megabytes,runner:true,parts,..})=>{
                let (done,split)=execute(ledger,&ticket.clone().running(generation),reserve_megabytes,&parts,&ports,poll,&mut work)?;
                if !split||!base.may_split()||(ports.cancelled)(){return Ok(done);}
                Some(false)
            }
            Ok(Position::Running {progress,..})=>{
                if watched.as_ref()!=Some(&progress){
                    (ports.notice)(Notice::Watching(progress.clone()));
                    watched=Some(progress);
                }
                (ports.notice)(Notice::Polled);
                None
            }
            Ok(Position::Finished(exit))=>{
                if !matches!(exit,Exit::Cancelled|Exit::RunnerLost) || retries>=timing("maxResubmits") || (ports.cancelled)(){
                    return Ok(outcome(exit,true,&ticket));
                }
                retries+=1;
                (ports.notice)(Notice::Resubmitted(retries));
                ticket=submit(ledger,&base.retry(retries)?,&ports)?;
                queued=None;
                watched=None;
                continue;
            }
            Ok(Position::Split)=>Some(true),
        };
        if let Some(shared)=split_shared {
            if !base.may_split()||(ports.cancelled)(){return Ok(outcome(Exit::Failed,shared,&ticket));}
            (ports.notice)(Notice::Writer {key:"split".into(),values:serde_json::json!({})});
            base=request.split()?;
            ticket=submit(ledger,&base,&ports)?;
            queued=None;
            watched=None;
            continue;
        }
        wait_poll(poll,ports.cancelled);
    }
}
