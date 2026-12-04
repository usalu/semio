//! 🧭️ Connects the public reports to the machine's read-only admission observation.

use crate::repo_cli::{host_capacity,lease_status,owned_child,session_store};
use serde_json::{Value,json};
use std::{collections::HashMap,ffi::OsString,io::{self,Write},path::Path,process::Command,sync::LazyLock,time::{Duration,Instant}};

static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../🔣️policy.json")).unwrap());
const POLICY_PATH:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const SCHEMA_PATH:&str="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json";

fn contract()->&'static Value{&host_capacity::SCHEMA["definitions"]["StatusReader"]["const"]}
fn text(value:&Value)->&str{value.as_str().unwrap_or_default()}

fn policy_holds(root:&Path)->bool{
    let authority=lease_status::snapshot::document(&root.join(POLICY_PATH));
    if authority.as_ref().is_none_or(|policy|policy["hostCapacity"]!=POLICY["hostCapacity"]){return false;}
    let schema=lease_status::snapshot::document(&root.join(SCHEMA_PATH));
    schema.as_ref()==Some(&*host_capacity::SCHEMA)
}

/// 🐹️ Holds the exact native reader's proof for a registered Go test child.
pub(crate) fn verify_test_file_parent(root:&Path)->Option<()> {
    if !policy_holds(root){return None;}
    host_capacity::parent_test_file_grant(&POLICY["hostCapacity"],&|name|std::env::var(name).ok(),session_store::now())
}

fn observe(root:&Path,env:&dyn Fn(&str)->Option<String>,cancelled:&dyn Fn()->bool)->Result<Option<host_capacity::Observation>,i32>{
    if !policy_holds(root){return Ok(None);}
    let Some(directory)=host_capacity::directory(env) else{return Ok(None)};
    let limits=&host_capacity::SCHEMA["definitions"]["Limits"]["const"];
    let timeout=Duration::from_millis(limits["optionalProbeMilliseconds"].as_u64().unwrap());
    let deadline=Instant::now()+Duration::from_millis(limits["commandTimeoutMilliseconds"].as_u64().unwrap());
    let max=limits["commandOutputBytes"].as_u64().unwrap() as usize;
    let interrupted=std::cell::Cell::new(None);
    let query=|binary:&str,args:&[&str]|{
        let mut command=Command::new(binary);
        command.args(args).env("LC_ALL","C");
        let result=owned_child::capture_output(command,timeout,max,||{}).ok()?;
        if let Some(signal)=result.interruption{interrupted.set(Some(signal));}
        (result.exit==Some(0)&&!result.overflow).then(||String::from_utf8_lossy(&result.stdout).into_owned())
    };
    let observation=host_capacity::read(&directory,&POLICY["hostCapacity"],env,&session_store::now,&query,&||cancelled()||interrupted.get().is_some()||Instant::now()>=deadline);
    if let Some(signal)=interrupted.get(){return Err(128+signal);}
    if cancelled()||Instant::now()>=deadline{return Err(1);}
    Ok(observation)
}

/// 📬️ Returns a bounded snapshot to the existing public capacity status presentation.
pub fn try_worker(argv:&[OsString])->Option<i32>{
    let [route,root]=argv else{return None};
    if route!=text(&contract()["argument"]){return None;}
    let root=Path::new(root);
    if !root.is_absolute(){return Some(2);}
    let env=|name:&str|std::env::var(name).ok();
    let observation=match observe(root,&env,&||false){Ok(Some(value))=>value.snapshot,Ok(None)=>return Some(3),Err(code)=>return Some(code)};
    let max=contract()["maximumResponseBytes"].as_u64().unwrap() as usize;
    let data=match serde_json::to_vec(&observation){Ok(data) if data.len()<max=>data,_=>return Some(1)};
    Some(io::stdout().write_all(&data).map_or(1,|_|0))
}

/// 🚪️ Projects the machine snapshot into the lease status admission section.
pub(crate) fn admission(root:&Path,language:&str)->Result<Option<Value>,i32>{
    let at=session_store::now();
    let env=|name:&str|std::env::var(name).ok();
    let Some(observation)=observe(root,&env,&||false)? else{return Ok(None)};
    let snapshot=observation.snapshot;
    let rows=|key:&str|snapshot[key].as_array().map(Vec::as_slice).unwrap_or_default();
    let evaluation=&snapshot["evaluation"];
    let decisions:HashMap<_,_>=evaluation["decisions"].as_array().into_iter().flatten().map(|row|(text(&row["id"]),text(&row["reason"]))).collect();
    let seconds=|value:&Value|at.saturating_sub(value.as_u64().unwrap_or_default())/1000;
    let grants:Vec<_>=rows("grants").iter().map(|grant|json!({"id":grant["id"],"operation":grant["operation"],"pid":grant["pid"],"jobs":grant["jobs"],
        "reservedMegabytes":grant["reservedMegabytes"],"observedMegabytes":grant["observedMegabytes"],"heldSeconds":seconds(&grant["admittedAtMs"])})).collect();
    let waiters:Vec<_>=rows("waiters").iter().map(|waiter|{
        let request=&waiter["request"];
        let reason=decisions.get(text(&request["id"])).copied().unwrap_or("queue-order");
        let words=&host_capacity::SCHEMA["definitions"]["Messages"]["const"][language]["reasons"][reason];
        let field=|key:&str|request[key].as_u64().unwrap_or_default();
        let need=field("minimumJobs").saturating_mul(field("perJobMegabytes")).saturating_add(field("fixedMegabytes"));
        let mut row=json!({"id":request["id"],"operation":request["operation"],"pid":waiter["pid"],"needMegabytes":need,"waitedSeconds":seconds(&waiter["arrivedAtMs"]),"reason":reason});
        if matches!(reason,"fits"|"reduced"|"override"){row["reasonText"]=json!(reason);}
        else if !words.is_null(){row["reasonText"]=words.clone();}
        row
    }).collect();
    let view=json!({"floorMegabytes":evaluation["floorMegabytes"],"headroomMegabytes":evaluation["headroomMegabytes"],"grants":grants,"waiters":waiters});
    let maximum=contract()["maximumResponseBytes"].as_u64().unwrap() as usize;
    if serde_json::to_vec(&view).map_err(|_|1)?.len()>=maximum{return Err(1);}
    Ok(Some(view))
}

#[path="📋️status/🦀️.rs"]
mod status;

fn status_arguments(args:&[String])->Option<bool> {
    let mut args=args.iter().map(String::as_str);
    let mut positional=Vec::new();
    while let Some(word)=args.next() {
        match word {
            "--lang" if matches!(args.next(),Some("en"|"de"))=>{},
            "--lang=en"|"--lang=de"=>{},
            word=>positional.push(word),
        }
    }
    match positional.as_slice(){["capacity","status"]=>Some(false),["capacity","status","--json"]=>Some(true),_=>None}
}

/// 📋️ Renders the public, read-only host capacity report directly from Rust.
pub fn try_run(args:&[String])->Option<i32> {
    use crate::repo_cli::version;
    let json=status_arguments(args)?;
    let env=|name:&str|std::env::var(name).ok();
    let start=version::start_directory(&env).ok()?;
    let root=version::paired_root(&start).ok()??;
    let registry=version::registry(root).ok()?;
    let protocol=version::language_protocol(root,&registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let directory=host_capacity::directory(&env)?;
    let start=Instant::now();
    let progressed=std::cell::Cell::new(false);
    let deadline=Duration::from_millis(host_capacity::SCHEMA["definitions"]["Limits"]["const"]["commandTimeoutMilliseconds"].as_u64()?);
    let cancelled=||{
        let elapsed=start.elapsed();
        if elapsed>=Duration::from_secs(2)&&!progressed.replace(true){
            eprintln!("{}",if language=="de"{"Kapazitätsstatus: Maschinenzustand wird gelesen."}else{"Capacity status: reading machine state."});
        }
        elapsed>=deadline
    };
    let source=match observe(root,&env,&cancelled){Ok(source)=>source?,Err(code)=>return Some(code)};
    let now=session_store::now();
    let render=||->Option<Vec<u8>>{
        let report=status::model(source,&directory,&POLICY["hostCapacity"],&env,now,&cancelled)?;
        let mut bytes=if json{serde_json::to_vec_pretty(&report).ok()?}else{status::lines(&report,language,now,&cancelled)?.join("\n").into_bytes()};
        if bytes.len()>=contract()["maximumResponseBytes"].as_u64()? as usize||cancelled(){return None;}
        bytes.push(b'\n');
        Some(bytes)
    };
    let Some(bytes)=render() else{
        eprintln!("{}",if language=="de"{"Kapazitätsstatus: Berichtsgrenze erreicht."}else{"Capacity status: report budget reached."});
        return Some(1);
    };
    Some(io::stdout().write_all(&bytes).map_or(1,|_|0))
}
