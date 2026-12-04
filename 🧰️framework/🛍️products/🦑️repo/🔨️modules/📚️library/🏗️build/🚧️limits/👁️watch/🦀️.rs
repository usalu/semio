//! 👁️ Debounces own-origin writes and publishes the bounded native limits report.

use super::{change_journal::{self,Change,Cursor,Machine},evaluate,inventory,policy,report,session_store,store_gate};
use serde_json::{Value,json};
use std::{collections::{BTreeMap,HashMap},fs,io::{self,Write},path::Path,sync::mpsc,time::{Duration,Instant}};

enum Request {Read(usize),Publish(u64,usize,Value)}
enum Reply {Read(Vec<Change>),Published}

fn publish(root:&Path,origin:&str,at:u64,paths:usize,report:Value)->io::Result<()>{
    let dir=change_journal::origin(origin);
    if !inventory::physical_directory(root,&dir){return Err(io::Error::other("origin directory unavailable"));}
    let base=root.join(dir);
    let name=report::field(&policy()["watch"]["file"]);
    let target=base.join(name);
    let temporary=base.join(format!("{name}.{}.{}.tmp",std::process::id(),at));
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&temporary)?;
    let saved=serde_json::to_writer(&mut file,&json!({"version":1,"origin":origin,"atMs":at,"paths":paths,"report":report}))
        .map_err(io::Error::other).and_then(|_|file.sync_all());
    drop(file);
    let result=saved.and_then(|_|fs::rename(&temporary,&target));
    if result.is_err(){let _=fs::remove_file(temporary);}
    result
}

fn worker(machine:Machine,requests:mpsc::Receiver<Request>,results:mpsc::SyncSender<io::Result<Reply>>){
    let mut cursor=Cursor::default();
    let mut bound_store=None;
    while let Ok(request)=requests.recv(){
        let result=machine.store.canonicalize().and_then(|store|{
            if bound_store.as_ref()!=Some(&store){cursor=Cursor::default();bound_store=Some(store.clone());}
            match request{
                Request::Read(maximum)=>{
                    let mut next=cursor.clone();
                    let changes=next.read(&store,&machine.origin,maximum)?;
                    cursor=next;
                    Ok(Reply::Read(changes))
                }
                Request::Publish(at,paths,report)=>publish(&store,&machine.origin,at,paths,report).map(|_|Reply::Published),
            }
        });
        if results.send(result).is_err(){break;}
    }
}

fn receive(results:&mpsc::Receiver<io::Result<Reply>>,cancelled:&dyn Fn()->bool,language:&str)->Option<io::Result<Reply>>{
    let start=Instant::now();
    let mut warned=false;
    while !cancelled(){
        match results.recv_timeout(Duration::from_millis(25)){
            Ok(result)=>return Some(result),
            Err(mpsc::RecvTimeoutError::Disconnected)=>return Some(Err(io::Error::other("limits store reader exited"))),
            Err(mpsc::RecvTimeoutError::Timeout) if !warned&&start.elapsed()>=store_gate::deadline()=>{
                println!("{}",report::field(&store_gate::skip("stalled")[language]));warned=true;
            }
            Err(mpsc::RecvTimeoutError::Timeout)=>{}
        }
    }
    None
}

fn fault(language:&str,key:&str,error:io::Error){
    let reason=error.to_string().chars().take(200).collect::<String>();
    println!("{}",report::render(language,key,&json!({"reason":reason})));
}

/// ⏱️ Keeps one cancellable store observation in flight and never starts a duplicate watcher step.
pub(super) fn run(root:&Path,machine:Machine,language:&str,cancelled:&dyn Fn()->bool)->i32{
    let origin=machine.origin.clone();
    let (writer,requests)=mpsc::sync_channel(1);
    let (results,reader)=mpsc::sync_channel(1);
    if let Err(error)=std::thread::Builder::new().name("limits-watch".into()).spawn(move||worker(machine,requests,results)){
        fault(language,"watch.error",error);return 1;
    }
    let rules=&policy()["watch"];
    let maximum=report::number(&rules["maximumPaths"]) as usize;
    let quiet=report::number(&rules["quietMilliseconds"]);
    let interval=Duration::from_secs(report::number(&rules["pollSeconds"]));
    let mut pending=BTreeMap::<Vec<u16>,(String,u64)>::new();
    let maximum_pending=maximum.saturating_mul(64);
    let mut publication=None;
    let mut ready=false;
    while !cancelled(){
        let now=session_store::now();
        if pending.len()<maximum_pending {
            if writer.send(Request::Read(maximum_pending-pending.len())).is_err(){break;}
            match receive(&reader,cancelled,language){
                Some(Ok(Reply::Read(changes)))=>{
                    if !ready{
                        println!("{}",report::render(language,"watch.ready",&json!({"origin":origin})));
                        ready=true;
                    }
                    for Change{path,at} in changes{
                        let (_,saved)=pending.entry(path.encode_utf16().collect()).or_insert((path,at));
                        *saved=(*saved).max(at);
                    }
                }
                Some(Err(error))=>fault(language,"watch.error",error),
                _=>break,
            }
        }
        let due:Vec<_>=pending.iter().filter(|(_,(_,at))|now.saturating_sub(*at)>=quiet)
            .take(maximum).map(|(key,(path,_))|(key.clone(),path.clone())).collect();
        if !due.is_empty()&&publication.is_none(){
            let paths:Vec<_>=due.iter().map(|(_,path)|path.as_str()).collect();
            match inventory::collect(root,&paths,report::number(&policy()["limits"]["maximumFiles"]) as usize,cancelled){
                Ok(source)=>{
                    let Some(row)=evaluate(root,&source,HashMap::new(),now,1,cancelled,&|_,_|{})else{break};
                    for (key,_) in &due{pending.remove(key);}
                    publication=Some((now,due.len(),row));
                }
                Err(error) if error.kind()==io::ErrorKind::Interrupted=>break,
                Err(error)=>fault(language,"watch.error",error),
            }
        }
        if let Some((at,paths,row))=&publication{
            if cancelled()||writer.send(Request::Publish(*at,*paths,row.clone())).is_err(){break;}
            match receive(&reader,cancelled,language){
                Some(Ok(Reply::Published))=>{
                    if row["rows"].as_array().is_some_and(|rows|!rows.is_empty()){
                        for line in report::lines(row,language){println!("{line}");}
                    }
                    publication=None;
                }
                Some(Err(error))=>fault(language,"watch.publish.error",error),
                _=>break,
            }
        }
        let until=Instant::now()+interval;
        while !cancelled()&&Instant::now()<until{
            std::thread::sleep(until.saturating_duration_since(Instant::now()).min(Duration::from_millis(25)));
        }
    }
    if cancelled(){0}else{1}
}
