//! 🔒️ Owns the public lease status query and requests admission from the machine capacity reader.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_process_lease_status as lease_status;
use semio_framework_repo_tool_process as owned_child;
use serde_json::Value;
use std::io::{self,Write};
use std::path::{Component,Path,PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::{Duration,Instant};

static WORKER:LazyLock<Value>=LazyLock::new(||serde_json::from_str::<Value>(include_str!("../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/📡️worker/🔣️.json")).unwrap()["definitions"]["Worker"]["const"].clone());
const STATUS_SCHEMA:&str="🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🧬️schema/🔣️.json";
const ORDER_SCHEMA:&str="🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🧬️schema/🔣️.json";
const ORDER_POLICY:&str="🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json";
const STANDING_SCHEMA:&str="🧰️framework/🔨️modules/🏃️process/🔒️leases/📈️standing/🧬️schema/🔣️.json";

#[derive(Default)]
struct Options<'a>{json:bool,all:bool,directory:Option<&'a str>,violations:Option<usize>}

fn arguments(args:&[String])->Option<Options<'_>>{
    let mut args=args.iter().map(String::as_str);
    let mut words=Vec::new();
    while let Some(word)=args.next(){
        match word {
            "--language" if matches!(args.next(),Some("en"|"de"))=>{},
            "--language=en"|"--language=de"=>{},
            word=>words.push(word),
        }
    }
    let tail=match words.as_slice(){["leases","status",tail @ ..]|["build","leases","status",tail @ ..]=>tail,_=>return None};
    let mut options=Options::default();
    for &word in tail{
        if word=="--json"{options.json=true;}
        else if word=="--all"{options.all=true;}
        else if let Some(directory)=word.strip_prefix("--lease-directory=").filter(|path|!path.is_empty()){
            options.directory.get_or_insert(directory);
        }else if let Some(limit)=word.strip_prefix("--violations="){
            options.violations.get_or_insert(limit.parse().ok()?);
        }else{return None;}
    }
    Some(options)
}

fn absolute(path:&str)->Option<String>{
    let mut out=PathBuf::new();
    for component in std::path::absolute(path).ok()?.components(){
        match component{Component::CurDir=>{},Component::ParentDir=>{out.pop();},component=>out.push(component)}
    }
    out.into_os_string().into_string().ok()
}

fn authority(root:&Path)->Option<()>{
    for (path,embedded) in [(STATUS_SCHEMA,&*lease_status::STATUS),(ORDER_SCHEMA,&*lease_status::ORDER),(ORDER_POLICY,&*lease_status::POLICY),(STANDING_SCHEMA,&*lease_status::STANDING)] {
        let facts=root.join(path).symlink_metadata().ok()?;
        if !facts.is_file()||facts.len()>1<<20{return None;}
        let live:Value=serde_json::from_slice(&std::fs::read(root.join(path)).ok()?).ok()?;
        if &live!=embedded{return None;}
    }
    Some(())
}

fn capacity(root:&Path,language:&str)->Result<Value,i32>{
    if let Some(snapshot)=semio_framework_repo_capacity_command::admission(root,language)?{return Ok(snapshot);}
    let mode=lease_status::text(&WORKER["admissionEnvironment"]);
    let mut command=Command::new(std::env::current_exe().map_err(|_|1)?);
    command.arg("--repo").arg(root).args(["leases","status","--json"]).current_dir(root)
        .env(mode,lease_status::text(&WORKER["admissionMode"])).env("SEMIO_LANGUAGE",language);
    let start=Instant::now();
    let mut signalled=false;
    let progress=move||{
        if !signalled&&start.elapsed()>=Duration::from_secs(2){
            eprintln!("{}",if language=="de"{"Lease-Status: Maschinenzulassung wird gelesen."}else{"Lease status: reading machine admission."});
            signalled=true;
        }
    };
    let result=owned_child::capture_output(command,Duration::from_millis(lease_status::number(&WORKER["admissionMilliseconds"])),
        lease_status::number(&WORKER["maximumAdmissionBytes"]) as usize,progress).map_err(|_|1)?;
    if let Some(signal)=result.interruption{return Err(128+signal);}
    if result.exit!=Some(0)||result.overflow{
        if !result.stderr.is_empty(){let _=io::stderr().write_all(&result.stderr);}
        return Err(1);
    }
    let value:Value=serde_json::from_slice(&result.stdout).map_err(|_|1)?;
    if value["version"]!=1||value.as_object().is_none_or(|fields|fields.len()!=2)||value.get("admission").is_none(){return Err(1);}
    Ok(value["admission"].clone())
}

/// 📋️ Runs the Rust report path when its on-disk policy matches this executable.
pub fn try_run(args:&[String])->Option<i32>{
    let options=arguments(args)?;
    let env=|name:&str|std::env::var(name).ok();
    if env(lease_status::text(&WORKER["admissionEnvironment"])).is_some()
        ||env("SEMIO_LEASE_ORDER_POLICY").is_some_and(|path|!path.is_empty())
        ||env("SEMIO_LEASE_ORDER").is_some_and(|mode|!matches!(mode.as_str(),""|"off"|"observe"|"enforce")){return None;}
    let start=version::start_directory(&env).ok()?;
    let root=version::paired_root(&start).ok()??;
    authority(root)?;
    let registry=version::registry(root).ok()?;
    let protocol=version::language_protocol(root,&registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let default=machine_state::path(root,[".cache","b","l","m","data"],&env);
    let default=absolute(default.to_str()?)?;
    let registry=lease_status::snapshot::registry_root(&env);
    let at=session_store::now();
    let limit=options.violations.unwrap_or_else(||lease_status::number(&lease_status::STATUS["definitions"]["Protocol"]["const"]["defaultViolations"]) as usize);
    let all=options.all;
    let first=if all {default}else{options.directory.map(absolute).unwrap_or(Some(default))?};
    let (writer,reader)=std::sync::mpsc::sync_channel(1);
    let stop=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let observation_stop=stop.clone();
    let millis=lease_status::number(&WORKER["admissionMilliseconds"]);
    let deadline=Instant::now()+Duration::from_millis(millis);
    std::thread::Builder::new().name("lease-status-observation".into()).spawn(move||{
        let cancelled=&||observation_stop.load(std::sync::atomic::Ordering::Relaxed)||Instant::now()>=deadline;
        let observe=||->Option<Vec<Value>>{
            let mut directories=vec![first];
            if all{
                for directory in lease_status::snapshot::directories(&registry,cancelled)?{
                    if !directories.contains(&directory){directories.push(directory);}
                }
            }
            if directories.len()>4096{return None;}
            let mut reports=Vec::new();
            let maximum=lease_status::number(&WORKER["maximumResponseBytes"]) as usize;
            let mut bytes=0usize;
            for directory in directories{
                let snapshot=lease_status::snapshot::read(&registry,&directory,&env,at,limit,cancelled)?;
                let report=lease_status::report(&snapshot,&lease_status::POLICY,cancelled)?;
                bytes=bytes.checked_add(serde_json::to_vec(&report).ok()?.len())?;
                if bytes>maximum{return None;}
                reports.push(report);
            }
            Some(reports)
        };
        let _=writer.send(observe());
    }).ok()?;
    let admission=match capacity(root,language){
        Ok(value)=>value,
        Err(code)=>{
            stop.store(true,std::sync::atomic::Ordering::Relaxed);
            if code<128 {eprintln!("{}",if language=="de"{"Lease-Status: Maschinenzulassung konnte nicht gelesen werden."}else{"Lease status: could not read machine admission."});}
            return Some(code);
        }
    };
    let mut reports=match reader.recv_timeout(deadline.saturating_duration_since(Instant::now())){
        Ok(Some(reports))=>reports,
        Ok(None) if Instant::now()<deadline=>{
            eprintln!("{}",if language=="de"{"Lease-Status: Lease-Daten überschreiten die Berichtsgrenze."}else{"Lease status: lease observations exceed the report budget."});
            return Some(1);
        }
        _=>{
            stop.store(true,std::sync::atomic::Ordering::Relaxed);
            eprintln!("{}",if language=="de"{"Lease-Status: Zeitlimit beim Lesen der Lease-Daten erreicht."}else{"Lease status: lease observation reached its deadline."});
            return Some(1);
        }
    };
    if !admission.is_null(){reports.first_mut()?["admission"]=admission;}
    let stdout=io::stdout();
    let mut stdout=stdout.lock();
    let written=if options.json {
        let view=if options.all{Value::Array(reports)}else{reports.pop()?};
        serde_json::to_string_pretty(&view).ok().is_some_and(|line|writeln!(stdout,"{line}").is_ok())
    }else{
        reports.iter().flat_map(|report|lease_status::presentation::lines(language,report)).all(|line|writeln!(stdout,"{line}").is_ok())
    };
    Some(if written{0}else{1})
}
