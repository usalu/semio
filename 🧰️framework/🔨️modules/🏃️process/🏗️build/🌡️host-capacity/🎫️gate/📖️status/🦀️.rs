//! 📖️ Reads the shared machine admission roster without changing it.

use semio_framework_agent_sessions as session_store;
use semio_framework_process_lease_status::snapshot;
use serde_json::{Value,json};
use std::{collections::{HashMap,HashSet},fs,path::{Path,PathBuf},sync::LazyLock,time::UNIX_EPOCH};

use semio_framework_capacity_decision as decision;
use semio_framework_capacity_sampling as sampling;

#[path = "../🪞️accounting.rs"]
mod accounting;

pub use sampling::{schema_contract,without_annotations,SCHEMA,SCHEMA_SOURCE};
pub static WARDEN:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../🛡️warden/🧬️schema/🔣️.json")).unwrap());

fn integer(row:&Value,key:&str)->u64{row[key].as_u64().unwrap_or_default()}
fn text<'a>(row:&'a Value,key:&str)->&'a str{row[key].as_str().unwrap_or_default()}
fn shape(schema:&Value,kind:&str,row:&Value)->bool{session_store::validates(row,&schema["definitions"][kind],schema)}
fn whole(value:&Value)->Option<u64>{value.as_u64().filter(|&value|value<1<<53)}
fn protocol()->&'static Value{&SCHEMA["definitions"]["Protocol"]["const"]}

/// 🗂️ Resolves the shared gate directory for this user, including a declared override.
pub fn directory(env:&dyn Fn(&str)->Option<String>)->Option<PathBuf>{
    let configured=env(text(protocol(),"directoryEnvironment")).filter(|value|!value.is_empty());
    let root=configured.map(PathBuf::from).unwrap_or_else(||session_store::cache(env).join("host-capacity"));
    let root=std::path::absolute(root).ok()?;
    if root.components().any(|part|matches!(part,std::path::Component::ParentDir)){return None;}
    for path in root.ancestors(){
        match fs::symlink_metadata(path){
            Ok(metadata) if !metadata.is_dir()=>return None,
            Ok(_)=>{},
            Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{},
            Err(_)=>return None,
        }
    }
    Some(root)
}

pub fn declared(env:&dyn Fn(&str)->Option<String>,key:&str,min:usize)->Option<u64>{
    let value=env(text(protocol(),key))?;
    let bytes=value.as_bytes();
    ((min..=9).contains(&bytes.len())&&bytes[0]!=b'0'&&bytes.iter().all(u8::is_ascii_digit)).then(||value.parse().ok()).flatten()
}

use semio_framework_process_identity::uptime;

fn boot(directory:&Path)->Option<u64>{
    let uptime=uptime()?;
    let cached=snapshot::document(&directory.join(text(protocol(),"bootFile")));
    let session=semio_framework_process_identity::boot_session();
    cached.and_then(|row|{
        let own=match session.as_deref(){Some(session)=>row["bootSession"].as_str()==Some(session),None=>whole(&row["uptimeMs"])?<=uptime};
        whole(&row["bootAtMs"]).filter(|_|own)
    }).or_else(semio_framework_process_identity::boot_epoch)
}

/// 📎️ Verifies the spawning process's actual live retained test-file reservation.
pub fn parent_test_file_grant(policy:&Value,env:&dyn Fn(&str)->Option<String>,now:u64)->Option<()> {
    let id=env(text(protocol(),"grantEnvironment"))?;
    let identity=&SCHEMA["definitions"]["Grant"]["properties"]["id"];
    if !session_store::validates(&json!(id),identity,&SCHEMA) { return None; }
    let directory=directory(env)?;
    let grants=directory.join("grants");
    if !grants.symlink_metadata().ok()?.is_dir(){return None;}
    let format=snapshot::document(&grants.join(format!("{id}{}",text(protocol(),"formatSuffix"))))?;
    if !shape(&SCHEMA,"GrantFormat",&format)||integer(&format,"format")!=integer(protocol(),"grantFormat"){
        return None;
    }
    let path=grants.join(format!("{id}.json"));
    let status=path.symlink_metadata().ok()?;
    if !status.is_file(){return None;}
    let touched=status.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
    let grant=snapshot::document(&path)?;
    let pid=session_store::parent_process_id();
    let start=integer(&grant,"startMs");
    let operator=policy["operations"].as_array()?.iter().find(|row|row["name"]=="test-file")?;
    let minimum=operator["minimumMegabytes"].as_u64().unwrap_or(integer(operator,"fixedMegabytes"));
    if pid<1||start==0||!shape(&SCHEMA,"Grant",&grant)||grant["id"]!=id
        ||grant["operation"]!="test-file"||integer(&grant,"pid")!=pid
        ||grant["quiet"]==true||!grant["lentSinceMs"].is_null()||grant["retainReservation"]!=true
        ||minimum==0||integer(&grant,"reservedMegabytes")<minimum
        ||now.saturating_sub(touched)>integer(&policy["wait"],"staleMilliseconds"){
        return None;
    }
    let observed=session_store::usage::process_start(pid)?;
    if observed!=start&&boot(&directory)?.abs_diff(integer(&grant,"bootAtMs"))>integer(protocol(),"bootToleranceMilliseconds"){return None;}
    snapshot::alive(pid,start,&mut HashMap::from([(pid,Some(observed))])).then_some(())
}

fn roster(directory:&Path,cancelled:&dyn Fn()->bool)->Option<Vec<(String,PathBuf,f64)>>{
    match directory.symlink_metadata(){
        Ok(metadata) if !metadata.is_dir()=>return None,
        Ok(_)=>{},
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>return Some(Vec::new()),
        Err(_)=>return None,
    }
    let maximum=SCHEMA["definitions"]["StatusReader"]["const"]["maximumRosterEntries"].as_u64()? as usize;
    let mut rows=Vec::new();
    for (count,entry) in fs::read_dir(directory).ok()?.enumerate(){
        if count>=maximum||cancelled(){return None;}
        let entry=entry.ok()?;
        let Ok(name)=entry.file_name().into_string() else{continue};
        if !name.ends_with(".json"){continue;}
        let Ok(metadata)=entry.metadata() else{continue};
        if !metadata.is_file(){continue;}
        let modified=metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs_f64()*1000.;
        rows.push((name,entry.path(),modified));
    }
    Some(rows)
}

fn foreign(id:&str,row:&Value,format:Option<u64>,modified:f64)->Value{
    let current=integer(protocol(),"grantFormat");
    let relation=match format{None=>"unversioned",Some(format) if format<current=>"older",Some(format) if format>current=>"newer",Some(_)=>"invalid"};
    let declared=whole(&row["reservedMegabytes"]);
    let operation=&SCHEMA["definitions"]["Grant"]["properties"]["operation"];
    let mut substitute=json!({"id":id,"operation":if session_store::validates(&row["operation"],operation,&SCHEMA){text(row,"operation")}else{"foreign"},
        "jobs":whole(&row["jobs"]).filter(|&jobs|jobs>=1&&jobs<=integer(protocol(),"maximumJobs")).unwrap_or(1),
        "cpu":whole(&row["cpu"]).filter(|&cpu|cpu>=1).unwrap_or(1),"reservedMegabytes":declared.unwrap_or_else(||integer(protocol(),"foreignGrantFallbackMegabytes")),
        "admittedAtMs":whole(&row["admittedAtMs"]).unwrap_or(modified.floor() as u64),"observedMegabytes":null,
        "pid":whole(&row["pid"]).unwrap_or_default(),"bootAtMs":whole(&row["bootAtMs"]).unwrap_or_default(),
        "foreign":{"format":format,"relation":relation,"declared":declared.is_some()}});
    if let Some(start)=whole(&row["startMs"]).filter(|&start|start>0){substitute["startMs"]=json!(start);}
    substitute
}

fn grants(directory:&Path,policy:&Value,now:u64,starts:&mut HashMap<u64,Option<u64>>,cancelled:&dyn Fn()->bool)->Option<Vec<Value>>{
    let directory_grants=directory.join("grants");
    let paths=roster(&directory_grants,cancelled)?;
    if paths.is_empty(){return Some(Vec::new());}
    let boot=boot(directory)?;
    let wait=&policy["wait"];
    let ladder=semio_framework_capacity_ledger::grant_ladder::Reader::open(&directory_grants);
    let mut grants=Vec::new();
    for (name,path,modified) in paths{
        if cancelled(){return None;}
        let id=name.strip_suffix(".json")?;
        let mut row=snapshot::document(&path).unwrap_or(Value::Null);
        let mut format=snapshot::document(&directory_grants.join(format!("{id}{}",text(protocol(),"formatSuffix"))))
            .filter(|value|shape(&SCHEMA,"GrantFormat",value)).and_then(|value|whole(&value["format"]));
        let current_format=format==Some(integer(protocol(),"grantFormat"));
        if format==integer(protocol(),"grantFormat").checked_sub(1)&&shape(&SCHEMA,"Grant",&row){format=Some(integer(protocol(),"grantFormat"));}
        else if format==integer(protocol(),"grantFormat").checked_sub(1)&&row.is_object()&&row.get("startMs").is_none(){
            let (pid,admitted)=(integer(&row,"pid"),integer(&row,"admittedAtMs"));
            let start=if pid>0{*starts.entry(pid).or_insert_with(||session_store::usage::process_start(pid))}else{None};
            let Some(start)=start.filter(|&start|start>0&&start<=admitted.saturating_add(5000)) else{continue};
            let mut lifted=row.clone();
            lifted["startMs"]=json!(start);
            if shape(&SCHEMA,"Grant",&lifted){row=lifted;format=Some(integer(protocol(),"grantFormat"));}
        }
        let heartbeat=now as f64-modified;
        let recent=heartbeat<=integer(wait,"staleMilliseconds") as f64;
        let same_owner=|row:&Value,starts:&mut HashMap<u64,Option<u64>>|{
            let pid=integer(row,"pid");
            let start=integer(row,"startMs");
            let boot_ok=integer(row,"bootAtMs").abs_diff(boot)<=integer(protocol(),"bootToleranceMilliseconds")
                ||start>0&&*starts.entry(pid).or_insert_with(||session_store::usage::process_start(pid))==Some(start);
            boot_ok&&snapshot::alive(pid,integer(row,"startMs"),starts)&&!(heartbeat>2.*integer(wait,"heartbeatMilliseconds")as f64
                &&starts.entry(pid).or_insert_with(||session_store::usage::process_start(pid)).is_some_and(|start|start>integer(row,"admittedAtMs").saturating_add(5000)))
        };
        if format==Some(integer(protocol(),"grantFormat"))&&shape(&SCHEMA,"Grant",&row){
            if recent&&text(&row,"id")==id&&same_owner(&row,starts){
                if current_format&&starts.get(&integer(&row,"pid")).is_some_and(Option::is_some){
                    if let Some(reader)=&ladder{let _=reader.project_current(&mut row,now,cancelled);}
                }
                if let Some(stats)=(row["footprintUnknown"]!=true).then(||snapshot::document(&directory_grants.join(format!("{id}.stats")))).flatten().filter(|value|shape(&SCHEMA,"GrantStats",value)){
                    let mut fields=stats.as_object()?.clone();
                    if let Some(tree)=fields.remove("observedTree") {
                        if ["pid","startMs","bootAtMs"].iter().all(|key|row[*key]==tree[*key]) {
                            row["observedMegabytes"]=tree["megabytes"].clone();
                            fields.insert("observedTree".into(),tree);
                        }
                    }
                    row.as_object_mut()?.extend(fields);
                }
                grants.push(row);
            }
        }else if if shape(&SCHEMA,"GrantOwner",&row){same_owner(&row,starts)}else{recent}{
            grants.push(foreign(id,&row,format,modified));
        }
    }
    let mut verified = HashMap::new();
    accounting::retain_charged(&mut grants, |row_boot, pid, start| {
        row_boot.abs_diff(boot) <= integer(protocol(), "bootToleranceMilliseconds") && *verified.entry(pid).or_insert_with(|| session_store::usage::process_start(pid)) == Some(start)
    });
    Some(grants)
}

fn waiters(directory:&Path,policy:&Value,now:u64,starts:&mut HashMap<u64,Option<u64>>,cancelled:&dyn Fn()->bool)->Option<Vec<Value>>{
    let marks=snapshot::document(&directory.join(text(protocol(),"topMarksFile"))).unwrap_or(Value::Null);
    let marks:HashSet<_>=marks["marks"].as_array().into_iter().flatten().rev().filter_map(|row|{
        let target=row["target"].as_str()?;
        (now as f64-row["atMs"].as_f64()?<(integer(protocol(),"topMarkTtlMilliseconds")as f64)).then_some(target)
    }).take(integer(protocol(),"maximumTopMarks")as usize).collect();
    let mut waiters=Vec::new();
    for (_,path,modified) in roster(&directory.join("queue"),cancelled)?{
        if cancelled(){return None;}
        if now as f64-modified>integer(&policy["wait"],"pollMilliseconds")as f64*30.{continue;}
        if let Some(mut row)=snapshot::document(&path).filter(|row|shape(&SCHEMA,"Waiter",row)){
            if !snapshot::alive(integer(&row,"pid"),integer(&row,"startMs"),starts){continue;}
            let request=&row["request"];
            if request["priority"]!="lent"&&[&request["id"],&row["session"],&request["label"],&request["inherit"]].iter()
                .any(|value|value.as_str().is_some_and(|label|marks.contains(label))){row["request"]["priority"]=json!("top");}
            waiters.push(row);
        }
    }
    Some(waiters)
}

/// 📋️ Captures admission and the warden publication that influenced it.
pub struct Observation { pub snapshot:Value,pub warden:Option<Value> }

/// 🚥️ Observes the machine gate and evaluates its next decisions without taking a lease or writing a record.
pub fn read(directory:&Path,policy:&Value,env:&dyn Fn(&str)->Option<String>,now:&dyn Fn()->u64,
    query:&dyn Fn(&str,&[&str])->Option<String>,cancelled:&dyn Fn()->bool)->Option<Observation>{
    read_in(directory,policy,env,now,query,cancelled,false)
}

/// 🧾 Reads the same host and roster with the chosen evaluation's bounded grant charges.
pub fn read_with_charges(directory:&Path,policy:&Value,env:&dyn Fn(&str)->Option<String>,now:&dyn Fn()->u64,
    query:&dyn Fn(&str,&[&str])->Option<String>,cancelled:&dyn Fn()->bool)->Option<Observation>{
    read_in(directory,policy,env,now,query,cancelled,true)
}

fn read_in(directory:&Path,policy:&Value,env:&dyn Fn(&str)->Option<String>,now:&dyn Fn()->u64,
    query:&dyn Fn(&str,&[&str])->Option<String>,cancelled:&dyn Fn()->bool,charges:bool)->Option<Observation>{
    let total=declared(env,"totalEnvironment",4);
    let cores=declared(env,"coresEnvironment",1);
    let part=|value:Option<u64>|value.map_or_else(||"-".to_owned(),|value|value.to_string());
    let declaration=if total.is_none()&&cores.is_none(){String::new()}else{format!("{}/{}",part(total),part(cores))};
    let mut prior = snapshot::document(&directory.join("sample.json")).filter(|value|shape(&SCHEMA,"Host",&value["host"])).unwrap_or(Value::Null);
    let at=now();
    let known=!prior.is_null()&&text(&prior,"declared")==declaration;
    let fresh=known&&at.checked_sub(integer(&prior["host"],"atMs")).is_some_and(|age|age<=integer(&policy["wait"],"sampleMaximumAgeMilliseconds"));
    let host=if fresh{prior["host"].take()}else if let Some(sample)=sampling::sample(policy,sampling::SwapBaseline::from_record(&prior),total,cores,now,query,cancelled){
        let host=sample.host;
        if !shape(&SCHEMA,"Host",&host){return None;}
        host
    }else if known&&!cancelled(){
        let mut host=prior["host"].take();
        host["pressure"]=json!("critical");
        host["counters"]=json!("partial");
        host
    }else{return None};
    let mut starts=HashMap::new();
    let grants=grants(directory,policy,now(),&mut starts,cancelled)?;
    let waiters=waiters(directory,policy,now(),&mut starts,cancelled)?;
    let at=now();
    let warden=warden_state(directory,at);
    let host_for_decision=decision::with_unmanaged(&host,&grants);
    let evaluate=if charges {decision::evaluate_with_charges} else {decision::evaluate};
    let evaluation=evaluate(policy,&host_for_decision,&grants,&waiters,at as f64,cancelled)?;
    Some(Observation{snapshot:json!({"host":host,"grants":grants,"waiters":waiters,"evaluation":evaluation}),warden})
}

/// 📂️ Locates the warden publications in the same machine-wide gate.
pub fn warden_directory(directory:&Path)->PathBuf {
    directory.join(text(&WARDEN["definitions"]["Policy"]["const"],"directory"))
}

/// 🛡️ Reads the warden publication under the same freshness and schema rules used by admission.
pub fn warden_state(directory:&Path,now:u64)->Option<Value> {
    let rules=&WARDEN["definitions"]["Policy"]["const"];
    snapshot::document(&warden_directory(directory).join(text(rules,"stateFile"))).filter(|row|shape(&WARDEN,"State",row)
        &&now.saturating_sub(integer(row,"atMs"))<=integer(rules,"staleMilliseconds"))
}

mod pressure_history;
pub use pressure_history::warden_pressure_history;

pub use decision::{idle_report, reclaim, wait_for_cycles, wait_reports};


