//! 🚧️ Routes the repository source and Cargo limits checks through the native owner.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context::{self as version,observe_cancellation,store_gate};
use semio_framework_repo_limits_inventory as inventory;
use serde_json::{Value,json};
use std::{io::{self,Write},path::{Component,Path,PathBuf},sync::LazyLock};

#[path="📋️report/🦀️.rs"]
mod report;
#[path="📈️peaks/🦀️.rs"]
mod peaks;

#[path="../🔒️lock/🦀️.rs"]
mod cargo_locks;
use semio_framework_repo_limits_inventory::{module_paths,rust_source};
use semio_framework_toml_syntax as toml;

use semio_framework_rust_syntax as rust_syntax;
#[path="../🔁️retire-cold/🦀️.rs"]
mod derive;
#[path="../🐞️probes/🦀️.rs"]
mod rust_probes;
#[path="../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🦀️.rs"]
mod rust_closure;
#[path="../🦀️crates/🦀️.rs"]
mod crates;
#[path="../🚧️boundary/🦀️.rs"]
pub mod boundary;
#[path="../../📜️change-journal/🦀️.rs"]
mod change_journal;
#[path="../👁️watch/🦀️.rs"]
mod watch;

static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../🔣️.json")).unwrap());
const POLICY_PATH:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔣️.json";
fn policy()->&'static Value {&POLICY}

#[derive(Default)]
struct Request<'a>{paths:Vec<&'a str>,all:bool,strict:bool,json:bool,usage:bool,page:usize,watch:usize}

fn arguments(args:&[String])->Option<Request<'_>> {
    let mut words=args.iter().map(String::as_str);
    let mut seen=false;
    let mut result=Request::default();
    while let Some(word)=words.next(){
        match word{
            "--language"=>{ words.next()?; }
            "--language=en"|"--language=de"=>{},
            "limits" if !seen=>seen=true,
            "--watch"=>result.watch+=1,
            "--gate"=>return None,
            value if matches!(value.split('=').next(),Some("--tool"|"--workers"|"--graph-policy"))=>return None,
            "--all"=>result.all=true,
            "--json"=>result.json=true,
            "--strict"=>result.strict=true,
            "--page"=>{
                let value=words.next().and_then(|word|word.parse::<f64>().ok());
                if result.page==0{
                    result.usage|=value.is_none_or(|value|!value.is_finite()||value<1.||value.fract()!=0.);
                    result.page=value.unwrap_or_default() as usize;
                }
            }
            value if value.starts_with("--")=>result.usage=true,
            path if seen=>result.paths.push(path),
            _=>return None,
        }
    }
    result.usage|=if result.watch>0{
        result.watch!=1||result.all||result.strict||result.json||!result.paths.is_empty()
    }else{result.all==!result.paths.is_empty()};
    seen.then_some(result)
}

fn absolute(path:&Path)->Option<PathBuf>{
    let mut target=PathBuf::new();
    for item in std::path::absolute(path).ok()?.components(){
        match item{Component::CurDir=>{},Component::ParentDir=>{target.pop();},component=>target.push(component)}
    }
    Some(target)
}

/// 🔍️ Checks the source and Cargo boundaries without launching a script runtime.
pub fn try_run(args:&[String])->Option<i32> {
    let request=arguments(args)?;
    let env=|name:&str|std::env::var(name).ok();
    let start=version::start_directory(&env).ok()?;
    let root=version::paired_root(&start).ok()??;
    let registry=version::registry(root).ok()?;
    let protocol=version::language_protocol(root,&registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let notice=|key:&str,data:&Value|{
        let line=report::render(language,key,data);
        if request.json{eprintln!("{line}");}else{println!("{line}");}
    };
    if request.usage{notice("usage",&Value::Null);return Some(2);}
    if semio_framework_process_lease_status::snapshot::document(&root.join(POLICY_PATH)).as_ref()!=Some(policy()){return None;}
    let cancelled=observe_cancellation()?;
    let canonical=root.canonicalize().ok()?;
    if request.watch>0{
        let Some(machine)=change_journal::machine(&canonical,&env)else{notice("machine.missing",&Value::Null);return Some(2);};
        let access=store_gate::probe_observed(&machine.store,Some(&cancelled));
        if cancelled(){return Some(0);}
        if access!="ok"{
            println!("{}",report::field(&store_gate::skip(access)[language]));
            notice("machine.missing",&Value::Null);
            return Some(2);
        }
        return Some(watch::run(&canonical,machine,language,&cancelled));
    }
    let current=std::env::current_dir().ok()?;
    let mut selected=Vec::new();
    if request.all{
        selected.extend(policy()["roots"].as_array()?.iter().filter_map(Value::as_str).filter(|path|root.join(path).exists()).map(str::to_owned));
    }
    for path in request.paths {
        let input=Path::new(path);
        let absolute=if input.is_absolute()||current.join(input).exists(){absolute(&current.join(input))?}else{absolute(&root.join(input))?};
        let relative=if let Ok(relative)=absolute.strip_prefix(root){relative.to_str()?}else{notice("path.outside",&json!({"path":path}));return Some(2)};
        let Some(relative)=inventory::relative(relative)else{notice("path.outside",&json!({"path":path}));return Some(2)};
        if !absolute.exists(){notice("path.missing",&json!({"path":path}));return Some(2);}
        selected.push(relative);
    }
    notice("inventory.native",&Value::Null);
    let source=match inventory::collect_progress(&canonical,&selected.iter().map(String::as_str).collect::<Vec<_>>(),
        report::number(&policy()["limits"]["maximumFiles"]) as usize,&cancelled,
        &mut |visited|notice("inventory.listing",&json!({"visited":visited}))){
        Ok(result)=>result,Err(error) if error.kind()==io::ErrorKind::Interrupted=>return Some(130),Err(_)=>return None,
    };
    let now=session_store::now();
    let (fleet,warning)=peaks::fleet(&canonical,&env,now,&cancelled);
    if cancelled(){return Some(130);}
    if let Some(access)=warning.filter(|&access|access!="unconfigured"){
        let skip=store_gate::skip(access);
        let line=report::field(&skip[language]);
        if request.json{eprintln!("{line}");}else{println!("{line}");}
    }
    if warning.is_some(){notice("machine.missing",&Value::Null);}
    let Some(value)=evaluate(&canonical,&source,fleet,now,request.page,&cancelled,&notice)else{return Some(130);};
    if cancelled(){return Some(130);}
    let code=i32::from(report::number(&value["counts"]["over"])>0||request.strict&&report::number(&value["counts"]["near"])>0);
    let output=if request.json{serde_json::to_string(&value).ok()?}else{report::lines(&value,language).join("\n")};
    Some(writeln!(io::stdout().lock(),"{output}").map_or(1,|_|code))
}

fn evaluate(root:&Path,source:&inventory::Inventory,fleet:std::collections::HashMap<String,peaks::Peak>,
    now:u64,page:usize,cancelled:&dyn Fn()->bool,notice:&dyn Fn(&str,&Value))->Option<Value>{
    let observations=peaks::merge_telemetry(root,now,fleet,cancelled)?;
    report::measure(root,source,observations,page,cancelled,
        &mut |visited|notice("inventory.checking",&json!({"visited":visited})),&mut |measured,total|if total>=50&&measured>0&&measured%50==0{
            notice("progress",&json!({"measured":measured,"total":total}));
        })
}
