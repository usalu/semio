//! 📖️ Reads the shared machine admission roster without changing it.

use crate::repo_cli::{lease_status::snapshot,session_store};
use serde_json::{Value,json};
use std::{collections::{HashMap,HashSet},fs,path::{Path,PathBuf},sync::LazyLock,time::UNIX_EPOCH};

#[path="../../📏️decision/🦀️.rs"]
mod decision;
#[path="../../📡️sampling/🦀️.rs"]
mod sampling;

pub(crate) static SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap());
pub(crate) static WARDEN:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../🛡️warden/🧬️schema/🔣️.json")).unwrap());

fn integer(row:&Value,key:&str)->u64{row[key].as_u64().unwrap_or_default()}
fn text<'a>(row:&'a Value,key:&str)->&'a str{row[key].as_str().unwrap_or_default()}
fn shape(schema:&Value,kind:&str,row:&Value)->bool{session_store::validates(row,&schema["definitions"][kind],schema)}
fn whole(value:&Value)->Option<u64>{value.as_u64().filter(|&value|value<1<<53)}
fn protocol()->&'static Value{&SCHEMA["definitions"]["Protocol"]["const"]}

/// 🗂️ Resolves the shared gate directory for this user, including a declared override.
pub(crate) fn directory(env:&dyn Fn(&str)->Option<String>)->Option<PathBuf>{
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

fn declared(env:&dyn Fn(&str)->Option<String>,key:&str,min:usize)->Option<u64>{
    let value=env(text(protocol(),key))?;
    let bytes=value.as_bytes();
    ((min..=9).contains(&bytes.len())&&bytes[0]!=b'0'&&bytes.iter().all(u8::is_ascii_digit)).then(||value.parse().ok()).flatten()
}

#[cfg(target_os="linux")]
fn uptime()->Option<u64>{
    let text=fs::read_to_string("/proc/uptime").ok()?;
    Some((text.split_whitespace().next()?.parse::<f64>().ok()?*1000.).floor() as u64)
}
#[cfg(target_os="macos")]
fn uptime()->Option<u64>{
    #[repr(C)]
    struct Timebase { numerator:u32, denominator:u32 }
    unsafe extern "C"{fn mach_continuous_time()->u64;fn mach_timebase_info(info:*mut Timebase)->i32;}
    let mut time=Timebase{numerator:0,denominator:0};
    if unsafe{mach_timebase_info(&mut time)}!=0||time.denominator==0{return None;}
    let ns=u128::from(unsafe{mach_continuous_time()})*u128::from(time.numerator)/u128::from(time.denominator);
    u64::try_from(ns/1_000_000).ok()
}
#[cfg(windows)]
fn uptime()->Option<u64>{
    #[link(name="kernel32")]
    unsafe extern "system"{fn GetTickCount64()->u64;}
    Some(unsafe{GetTickCount64()})
}

fn boot(directory:&Path,now:u64)->Option<u64>{
    let uptime=uptime()?;
    let cached=snapshot::document(&directory.join(text(protocol(),"bootFile")));
    Some(cached.and_then(|row|{
        let last=whole(&row["uptimeMs"])?;
        whole(&row["bootAtMs"]).filter(|_|last<=uptime)
    }).unwrap_or_else(||now.saturating_sub(uptime).saturating_add(500)/1000*1000))
}

/// 📎️ Verifies the spawning process's actual live retained test-file reservation.
pub(crate) fn parent_test_file_grant(policy:&Value,env:&dyn Fn(&str)->Option<String>,now:u64)->Option<()> {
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
        ||now.saturating_sub(touched)>integer(&policy["wait"],"staleMilliseconds")
        ||boot(&directory,now)?.abs_diff(integer(&grant,"bootAtMs"))>integer(protocol(),"bootToleranceMilliseconds"){
        return None;
    }
    let observed=session_store::usage::process_start(pid)?;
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
    let boot=boot(directory,now)?;
    let wait=&policy["wait"];
    let mut grants=Vec::new();
    for (name,path,modified) in paths{
        if cancelled(){return None;}
        let id=name.strip_suffix(".json")?;
        let mut row=snapshot::document(&path).unwrap_or(Value::Null);
        let format=snapshot::document(&directory_grants.join(format!("{id}{}",text(protocol(),"formatSuffix"))))
            .filter(|value|shape(&SCHEMA,"GrantFormat",value)).and_then(|value|whole(&value["format"]));
        let heartbeat=now as f64-modified;
        let recent=heartbeat<=integer(wait,"staleMilliseconds") as f64;
        let same_owner=|row:&Value,starts:&mut HashMap<u64,Option<u64>>|{
            let pid=integer(row,"pid");
            let boot_ok=integer(row,"bootAtMs").abs_diff(boot)<=integer(protocol(),"bootToleranceMilliseconds");
            boot_ok&&snapshot::alive(pid,integer(row,"startMs"),starts)&&!(heartbeat>2.*integer(wait,"heartbeatMilliseconds")as f64
                &&starts.entry(pid).or_insert_with(||session_store::usage::process_start(pid)).is_some_and(|start|start>integer(row,"admittedAtMs").saturating_add(5000)))
        };
        if format==Some(integer(protocol(),"grantFormat"))&&shape(&SCHEMA,"Grant",&row){
            if recent&&text(&row,"id")==id&&same_owner(&row,starts){
                if let Some(stats)=snapshot::document(&directory_grants.join(format!("{id}.stats"))).filter(|value|shape(&SCHEMA,"GrantStats",value)){
                    row.as_object_mut()?.extend(stats.as_object()?.clone());
                }
                grants.push(row);
            }
        }else if if shape(&SCHEMA,"GrantOwner",&row){same_owner(&row,starts)}else{recent}{
            grants.push(foreign(id,&row,format,modified));
        }
    }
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
pub(crate) struct Observation { pub snapshot:Value,pub warden:Option<Value> }

/// 🚥️ Observes the machine gate and evaluates its next decisions without taking a lease or writing a record.
pub(crate) fn read(directory:&Path,policy:&Value,env:&dyn Fn(&str)->Option<String>,now:&dyn Fn()->u64,
    query:&dyn Fn(&str,&[&str])->Option<String>,cancelled:&dyn Fn()->bool)->Option<Observation>{
    let total=declared(env,"totalEnvironment",4);
    let cores=declared(env,"coresEnvironment",1);
    let part=|value:Option<u64>|value.map_or_else(||"-".to_owned(),|value|value.to_string());
    let declaration=if total.is_none()&&cores.is_none(){String::new()}else{format!("{}/{}",part(total),part(cores))};
    let mut prior = snapshot::document(&directory.join("sample.json")).filter(|value|shape(&SCHEMA,"Host",&value["host"])).unwrap_or(Value::Null);
    let at=now();
    let known=!prior.is_null()&&text(&prior,"declared")==declaration;
    let fresh=known&&at.checked_sub(integer(&prior["host"],"atMs")).is_some_and(|age|age<=integer(&policy["wait"],"sampleMaximumAgeMilliseconds"));
    let host=if fresh{prior["host"].take()}else if let Some(host)=sampling::sample(policy,&prior,total,cores,now,query,cancelled){
        if !shape(&SCHEMA,"Host",&host){return None;}
        host
    }else if known&&!cancelled(){
        let mut host=prior["host"].take();
        if now().saturating_sub(integer(&host,"atMs"))>integer(protocol(),"staleSampleMilliseconds"){
            if host["pressure"]!="critical"{host["pressure"]=json!("warn");}
            host["counters"]=json!("partial");
        }
        host
    }else{return None};
    let mut starts=HashMap::new();
    let grants=grants(directory,policy,now(),&mut starts,cancelled)?;
    let waiters=waiters(directory,policy,now(),&mut starts,cancelled)?;
    let at=now();
    let warden=warden_state(directory,at);
    let foreign=warden.as_ref().and_then(|row|row["foreign"]["megabytes"].as_f64()).unwrap_or_default();
    let host_for_decision=decision::with_unmanaged(&host,&grants,foreign);
    let evaluation=decision::evaluate(policy,&host_for_decision,&grants,&waiters,at as f64,cancelled)?;
    Some(Observation{snapshot:json!({"host":host,"grants":grants,"waiters":waiters,"evaluation":evaluation}),warden})
}

/// 📂️ Locates the warden publications in the same machine-wide gate.
pub(crate) fn warden_directory(directory:&Path)->PathBuf {
    directory.join(text(&WARDEN["definitions"]["Policy"]["const"],"directory"))
}

/// 🛡️ Reads the warden publication under the same freshness and schema rules used by admission.
pub(crate) fn warden_state(directory:&Path,now:u64)->Option<Value> {
    let rules=&WARDEN["definitions"]["Policy"]["const"];
    snapshot::document(&warden_directory(directory).join(text(rules,"stateFile"))).filter(|row|shape(&WARDEN,"State",row)
        &&now.saturating_sub(integer(row,"atMs"))<=integer(rules,"staleMilliseconds"))
}

pub(crate) use decision::idle_report;
