//! 🧪️ Executes the admitted Python unit and derives receipts from the registered compiler output.

use super::{Evaluation,Scratch,Sources,digest,limits,relative,texts,Workspace,CANCELLED,DEFERRED,POLICY,RULES};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::path::Path;
use std::sync::LazyLock;


#[path = "🔍️interface/🦀️.rs"]
mod interface;

static VALIDATORS:LazyLock<[OwnedJsonSchemaValidator;2]>=LazyLock::new(||["PythonModules","PythonArtifact"]
    .map(|name|OwnedJsonSchemaValidator::compile(&RULES["definitions"][name].to_string()).expect("Python action schema")));

pub type Runner<'a> = dyn Fn(&Path,&[&str],&str,&Path)->Result<(bool,String),i32>+Sync+'a;

fn policy()->&'static Value{&RULES["definitions"]["Python"]["const"]}

pub struct CompilerPolicy{
    pub tool_alias:&'static str,pub timeout:std::time::Duration,pub maximum_output:usize,
    pub cache_variable:&'static str,pub epoch_variable:&'static str,pub epoch_value:&'static str,
}

pub fn compiler_policy()->CompilerPolicy{
    let policy=policy();
    let string=|key:&str|policy[key].as_str().unwrap();
    CompilerPolicy{tool_alias:string("toolAlias"),timeout:std::time::Duration::from_millis(policy["maximumCompilerMilliseconds"].as_u64().unwrap()),
        maximum_output:policy["maximumCompilerOutputBytes"].as_u64().unwrap() as usize,cache_variable:string("cacheVariable"),
        epoch_variable:string("epochVariable"),epoch_value:string("epochValue")}
}

pub fn compiler_arguments(sources:&[&str])->Vec<String>{
    std::iter::once("-P").chain(texts(&policy()["arguments"]))
        .chain(std::iter::once("--")).chain(sources.iter().copied()).map(str::to_owned).collect()
}

pub(super) fn recognized(unit:&Value)->bool{
    if unit["language"]!="python"||unit["kind"]!="library"||unit["interface"]["kind"]!="python-api"||
        unit["outputs"]!=json!(["pyc"])||!unit["id"].as_str().is_some_and(|id|id.starts_with("python:")){return false;}
    let policy=policy();
    let env=unit["action"]["env"].as_object().unwrap();
    let env_value=|key:&str|env.get(policy[key].as_str().unwrap()).and_then(Value::as_str);
    let sources=texts(&unit["sources"]);
    let mut python=sources.iter().copied().filter(|name|name.ends_with(".py")).peekable();
    env.len()==3&&env_value("cacheVariable")==policy["cacheValue"].as_str()
        &&env_value("epochVariable")==policy["epochValue"].as_str()&&env_value("moduleVariable").is_some()
        &&python.peek().is_some()&&sources.iter().all(|name|name.ends_with(".py")||name.ends_with(".pyi"))
        &&texts(&unit["action"]["argv"]).into_iter().eq(std::iter::once(policy["toolAlias"].as_str().unwrap()).chain(texts(&policy["arguments"])).chain(python))
        &&unit["toolchain"]["parts"]==json!([format!("unannotatedReturns={}",POLICY["python"]["unannotatedReturns"].as_str().unwrap())])
        &&unit["dependencies"].as_array().unwrap().iter().all(|dependency|dependency["use"]=="interface")
}

fn cache_hash(root:&Path,cache:&Path,workspace:&Workspace,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let mut directories=vec![cache.to_path_buf()];
    let mut remaining=limits("maximumTotalBytes");
    let mut budget=policy()["maximumCacheFiles"].as_u64().unwrap() as usize;
    let mut hashes=Vec::new();
    while let Some(directory)=directories.pop(){
        if cancelled(){return Err(CANCELLED);}
        if !directory.symlink_metadata().is_ok_and(|stat|stat.is_dir())||
            directory.canonicalize().ok().as_deref()!=Some(&directory){return Err(2);}
        for entry in directory.read_dir().map_err(|_|2)?{
            if cancelled(){return Err(CANCELLED);}
            budget=budget.checked_sub(1).ok_or(2)?;
            let entry=entry.map_err(|_|2)?;
            let kind=entry.file_type().map_err(|_|2)?;
            if kind.is_symlink(){return Err(2);}
            if kind.is_dir(){directories.push(entry.path());continue;}
            if !kind.is_file()||entry.path().extension().and_then(|part|part.to_str())!=Some("pyc"){continue;}
            let mut bytes=Vec::new();
            workspace.observe_bytes(&relative(root,&entry.path())?,limits("maximumSourceBytes").min(remaining) as u64,cancelled,
                &mut |chunk|bytes.extend_from_slice(chunk)).map_err(|error|{
                    if std::env::var("SEMIO_REPO_PROFILE").as_deref()==Ok("1"){
                        eprintln!("units.native-python-exec.cache-refused\t{error}");
                    }
                    match error.kind{semio_framework_filesystem_workspace::ErrorKind::Cancelled=>CANCELLED,_=>2}
                })?;
            remaining-=bytes.len();
            hashes.push(digest(&bytes));
        }
    }
    hashes.sort_unstable();
    Ok(digest(hashes.join("\n").as_bytes()))
}

#[derive(Serialize)]
struct Export{names:BTreeSet<String>,dynamic:bool}

fn facts(unit:&Value,sources:&Sources<'_>,order:&[&str],dependencies:&[Value],cancelled:&dyn Fn()->bool)
    ->Result<(String,String,String),i32>{
    let document=unit["action"]["env"][policy()["moduleVariable"].as_str().unwrap()].as_str().unwrap();
    VALIDATORS[0].validate_json(document).map_err(|_|DEFERRED)?;
    let modules:Value=serde_json::from_str(document).map_err(|_|DEFERRED)?;
    let members=modules.as_object().unwrap();
    if members.keys().any(|name|!name.ends_with(".py")||!sources.contains_key(name.as_str())){return Err(DEFERRED);}
    let read=|name:&str|sources.get(name).map(|body|String::from_utf8_lossy(body)).ok_or(DEFERRED);
    let body_returns=POLICY["python"]["unannotatedReturns"]=="body";
    let mut own=BTreeMap::new();
    let mut externals=BTreeMap::<String,Export>::new();
    for dependency in dependencies{
        if cancelled(){return Err(CANCELLED);}
        let text=dependency.as_str().ok_or(DEFERRED)?;
        VALIDATORS[1].validate_json(text).map_err(|_|DEFERRED)?;
        let value:Value=serde_json::from_str(text).map_err(|_|DEFERRED)?;
        for (name,row) in value["modules"].as_object().unwrap(){
            let dynamic=row["dynamic"].as_bool().unwrap();
            externals.insert(name.clone(),Export{names:texts(&row["names"]).into_iter().map(str::to_owned).collect(),dynamic});
        }
    }
    let mut api=Vec::new();
    let mut artifact=BTreeMap::new();
    for file in order{
        if cancelled(){return Err(CANCELLED);}
        if members.is_empty(){
            api.push(digest(interface::analyze(&read(file)?,false,body_returns,cancelled)?.api.as_bytes()));
            continue;
        }
        let Some(member)=members.get(*file) else{continue;};
        let name=member["name"].as_str().unwrap();
        let package=member["package"].as_bool().unwrap();
        let stub=format!("{file}i");
        let text=read(if sources.contains_key(stub.as_str()){&stub}else{file})?;
        let facts=interface::analyze(&text,package,body_returns,cancelled)?;
        api.push(digest(facts.api.as_bytes()));
        artifact.insert(name,Export{names:if facts.dynamic{BTreeSet::new()}else{facts.names.clone()},dynamic:facts.dynamic});
        own.insert(name,facts);
    }
    let mut diagnostics=Vec::new();
    for file in order{
        let text=read(file)?;
        let uses=interface::analyze(&text,false,false,cancelled)?.imports;
        for row in uses{
            if cancelled(){return Err(CANCELLED);}
            let item=row.import;
            if row.guarded||item.names.is_empty()||item.names[0]=="*"{continue;}
            let base=if item.level==0{item.module}else{
                let mut parts:Vec<&str>=members.get(*file).and_then(|module|module["name"].as_str()).map_or_else(Vec::new,|name|name.split('.').collect());
                if !file.ends_with("/__init__.py")&&*file!="__init__.py"{parts.pop();}
                if item.level-1>parts.len(){continue;}
                parts.truncate(parts.len()-(item.level-1));
                if !item.module.is_empty(){parts.push(&item.module);}
                parts.join(".")
            };
            if base.is_empty(){continue;}
            let names=if let Some(row)=externals.get(&base){(!row.dynamic).then_some(&row.names)}
                else{own.get(base.as_str()).and_then(|row|(!row.dynamic).then_some(&row.names))};
            if let Some(names)=names{
                for name in item.names{
                    if !names.contains(&name){
                        let child=format!("{base}.{name}");
                        if !externals.contains_key(&child)&&!own.contains_key(child.as_str()){
                            diagnostics.push(format!("{file}:{}: cannot import name '{name}' from '{base}'",row.line));
                        }
                    }
                }
            }
        }
    }
    #[derive(Serialize)]
    struct Artifact<'a>{modules:BTreeMap<&'a str,Export>}
    Ok((digest(api.join("\n").as_bytes()),serde_json::to_string(&Artifact{modules:artifact}).map_err(|_|2)?,
        diagnostics.join("\n")))
}

pub(super) fn execute(unit:&Value,sources:&Sources<'_>,dependencies:&[Value],runner:&Runner<'_>,cancelled:&dyn Fn()->bool)
    ->Result<Evaluation,i32>{
    let scratch=Scratch::new()?;
    let workspace=Workspace::new(&scratch.0).map_err(|_|DEFERRED)?;
    let order=texts(&unit["sources"]).into_iter().filter(|name|name.ends_with(".py")).collect::<Vec<_>>();
    let names=order.iter().map(|name|format!("s/{name}")).collect::<Vec<_>>();
    let files=names.iter().zip(&order).map(|(name,source)|(name.as_str(),sources[*source])).collect::<Vec<_>>();
    workspace.publish_artifacts(&files,cancelled).map_err(|error|match error.kind{
        semio_framework_filesystem_workspace::ErrorKind::Cancelled=>CANCELLED,_=>DEFERRED,
    })?;
    let cache=scratch.0.join("c");
    let profile=std::env::var("SEMIO_REPO_PROFILE").as_deref()==Ok("1");
    let (ok,output)=runner(&scratch.0.join("s"),&order,unit["toolchain"]["id"].as_str().unwrap(),&cache)
        .map_err(|code|{if profile{eprintln!("units.native-python-exec.compiler-refused\tstatus={code}");}code})?;
    if profile{eprintln!("units.native-python-exec.compiled\tok={ok}");}
    if cancelled(){return Err(CANCELLED);}
    if !ok{
        return Ok(Evaluation{success:false,diagnostics:output.trim().into(),outputs:digest(format!("failed:{output}").as_bytes()),
            interface:None,artifact:None});
    }
    let outputs=cache_hash(&scratch.0,&cache,&workspace,cancelled)?;
    let (interface,artifact,diagnostics)=facts(unit,sources,&order,dependencies,cancelled)?;
    Ok(Evaluation{success:diagnostics.is_empty(),diagnostics,outputs,interface:Some(interface),artifact:Some(artifact)})
}

/// 🪺️ Reconstructs dependency export names for a warm receipt without starting the compiler.
pub(super) fn artifact(unit:&Value,sources:&Sources<'_>,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let order=texts(&unit["sources"]).into_iter().filter(|name|name.ends_with(".py")).collect::<Vec<_>>();
    facts(unit,sources,&order,&[],cancelled).map(|(_,artifact,_)|artifact)
}
