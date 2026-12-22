//! 🔷️ Executes an admitted standalone MSBuild unit in a private source tree.

use super::{digest,first_product,hash_product,Evaluation,Scratch,Sources,Workspace,ACTION_UNSUPPORTED,CANCELLED};
use semio_framework_repo_library_build_unit_planner::dotnet_contains_elements;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

pub const SCHEMA:&str=include_str!("🔣️.json");
static CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect(".NET action schema"));
static SCHEMAS:LazyLock<[OwnedJsonSchemaValidator;3]>=LazyLock::new(||["SdkVersion","Configuration","Assembly"].map(|shape|
    OwnedJsonSchemaValidator::compile(&CONTRACT["definitions"][shape].to_string()).expect(".NET action definition")));

pub type Runner<'a>=dyn Fn(&Path,&[String],&BTreeMap<&str,String>,&str)->Result<(bool,String),i32>+Sync+'a;

fn rules()->&'static Value{&CONTRACT["definitions"]["Rules"]["const"]}
fn maximum_path()->usize{rules()["maximumPathBytes"].as_u64().unwrap() as usize}

fn relative(path:&str)->bool{
    path.len()<=maximum_path()&&!path.starts_with('-')&&!path.contains(['\\',':','\0'])
        &&path.split('/').all(|part| !matches!(part,""|"."|".."))
}

struct Project<'a>{path:String,verb:&'static str,configuration:&'a str,assembly:&'a str,version:&'a str}

impl Project<'_>{
    fn arguments(&self,out:&str)->Vec<String>{
        rules()["arguments"].as_array().unwrap().iter().map(|value|{
            let argument=value.as_str().unwrap();
            match argument{
                "{verb}"=>self.verb.to_owned(),"{project}"=>self.path.clone(),"{configuration}"=>self.configuration.into(),
                other=>other.replace("{out}",out),
            }
        }).collect()
    }

    fn environment(&self)->BTreeMap<&'static str,String>{
        rules()["environment"].as_object().unwrap().iter().map(|(key,value)|(key.as_str(),value.as_str().unwrap().to_owned()))
            .chain([(rules()["assemblyVariable"].as_str().unwrap(),self.assembly.to_owned()),("SEMIO_BAZEL_INPUTS","sources".into())]).collect()
    }

    fn directory_imports(&self,source:&Path,inputs:&Sources<'_>)->Result<Vec<String>,i32>{
        rules()["directoryImports"].as_array().unwrap().iter().map(|rule|{
            let file=rule["file"].as_str().unwrap();
            let mut directory=self.path.as_str();
            while let Some((parent,_))=directory.rsplit_once('/'){
                let candidate=format!("{parent}/{file}");
                if inputs.contains_key(candidate.as_str()){return import_argument(rule,source,&candidate);}
                directory=parent;
            }
            if inputs.contains_key(file){import_argument(rule,source,file)}
            else{Ok(format!("-p:{}=false",rule["enabled"].as_str().unwrap()))}
        }).collect()
    }
}

fn import_argument(rule:&Value,source:&Path,name:&str)->Result<String,i32>{
    if name.contains(['=',',',';']){return Err(ACTION_UNSUPPORTED);}
    Ok(format!("-p:{}={}",rule["path"].as_str().unwrap(),source.join(name).display()))
}

fn project(unit:&Value)->Option<Project<'_>>{
    let path=format!("{}.csproj",unit["id"].as_str()?.strip_prefix("dotnet:")?);
    if !relative(&path)||!unit["inputs"].as_array()?.iter().any(|value|value==path.as_str()){return None;}
    let verb=match unit["kind"].as_str()?{"test"=>"test","library"|"binary"=>"build",_=>return None};
    let [frameworks,configuration,nullable,language]=unit["toolchain"]["parts"].as_array()?.as_slice() else{return None;};
    frameworks.as_str()?.strip_prefix("frameworks=")?;
    nullable.as_str()?.strip_prefix("nullable=")?;
    language.as_str()?.strip_prefix("lang=")?;
    let configuration=configuration.as_str()?.strip_prefix("configuration=")?;
    let assembly=unit["action"]["env"][rules()["assemblyVariable"].as_str()?].as_str()?;
    let version=unit["toolchain"]["id"].as_str()?;
    if [version,configuration,assembly].iter().zip(SCHEMAS.iter()).any(|(value,schema)|schema.validate_json(&json!(value).to_string()).is_err())
        || !relative(assembly)||assembly.contains('/') {return None;}
    Some(Project{path,verb,configuration,assembly,version})
}

pub(super) fn recognized(unit:&Value)->bool{
    if unit["language"]!="dotnet"||unit["dependencies"].as_array().is_none_or(|rows|!rows.is_empty()){return false;}
    let Some(project)=project(unit)else{return false;};
    let mut argv=project.arguments("{out}");
    argv.insert(0,rules()["toolAlias"].as_str().unwrap().into());
    let face=if unit["kind"]=="library"{json!({"kind":rules()["interface"]})}else{Value::Null};
    unit["action"]["argv"]==json!(argv)&&unit["action"]["env"]==json!(project.environment())
        && unit["outputs"]==json!([format!("{}.dll",project.assembly)])&&unit["interface"]==face
}

fn failure(diagnostics:String,outputs:String)->Evaluation{
    Evaluation{success:false,diagnostics,outputs,interface:None,artifact:None}
}

/// 🛂️ Refuses a configuration file that is not readable text or widens the project graph beyond the admitted unit.
pub(super) fn validate_configuration(name:&str,bytes:&[u8],cancelled:&dyn Fn()->bool)->Result<(),i32>{
    if cancelled(){return Err(CANCELLED);}
    if !Path::new(name).extension().and_then(|extension|extension.to_str())
        .is_some_and(|extension|matches!(extension.to_ascii_lowercase().as_str(),"csproj"|"props"|"targets")){return Ok(());}
    let text=std::str::from_utf8(bytes).map_err(|_|ACTION_UNSUPPORTED)?;
    match dotnet_contains_elements(text,&super::texts(&rules()["graphElements"]),cancelled){
        Ok(false)=>Ok(()),
        Err(code) if code==CANCELLED=>Err(CANCELLED),
        _=>Err(ACTION_UNSUPPORTED),
    }
}

pub(super) fn execute(unit:&Value,sources:&Sources<'_>,runner:&Runner<'_>,cancelled:&dyn Fn()->bool)->Result<Evaluation,i32>{
    let project=project(unit).ok_or(ACTION_UNSUPPORTED)?;
    let scratch=Scratch::new()?;
    let workspace=Workspace::new(&scratch.0).map_err(|_|2)?;
    let mut names=BTreeSet::new();
    let mut staged=Vec::new();
    for (name,bytes) in sources{
        if cancelled(){return Err(CANCELLED);}
        let destination=format!("source/{name}");
        if !relative(name)||scratch.0.join(&destination).as_os_str().len()>maximum_path()||!names.insert(name.to_lowercase()){return Err(2);}
        validate_configuration(name,bytes,cancelled)?;
        staged.push((destination,*bytes));
    }
    workspace.publish_artifacts(&staged.iter().map(|(name,bytes)|(name.as_str(),*bytes)).collect::<Vec<_>>(),cancelled)
        .map_err(|error|if error.kind==super::ErrorKind::Cancelled{CANCELLED}else{2})?;
    let (source,out,home)=(scratch.0.join("source"),scratch.0.join("out"),scratch.0.join("home"));
    fs::create_dir(&out).map_err(|_|2)?;
    fs::create_dir(&home).map_err(|_|2)?;
    let mapped=source.to_str().ok_or(2)?;
    if mapped.contains(['=',',',';']){return Err(2);}
    let mut tail=project.arguments(out.to_str().ok_or(2)?);
    tail.push(format!("-p:PathMap={mapped}=/src"));
    tail.extend(super::texts(&rules()["standaloneArguments"]).into_iter().map(str::to_owned));
    tail.extend(project.directory_imports(&source,sources)?);
    let mut environment=project.environment();
    environment.insert("DOTNET_CLI_HOME",home.to_str().ok_or(2)?.into());
    let (ok,text)=runner(&source,&tail,&environment,project.version.strip_prefix("dotnet ").ok_or(2)?)?;
    if cancelled(){return Err(CANCELLED);}
    if project.verb=="test"{
        return Ok(Evaluation{success:ok,diagnostics:if ok{String::new()}else{text.trim().into()},
            outputs:digest(if ok{b"ok"}else{b"fail"}),interface:None,artifact:None});
    }
    if !ok{return Ok(failure(text.trim().to_owned(),digest(format!("failed:{text}").as_bytes())));}
    let dll=format!("{}.dll",project.assembly);
    let maximum=rules()["maximumOutputs"].as_u64().unwrap();
    let Some(implementation)=first_product(&scratch.0,"out/bin",maximum,cancelled,|name|name.file_name().is_some_and(|file|file==dll.as_str()))? else{
        return Ok(failure(format!("no {dll} in the compiler output"),digest(b"missing")));
    };
    let outputs=hash_product(&workspace,&implementation,cancelled)?;
    let interface=if unit["interface"].is_null(){None}else{
        let Some(reference)=first_product(&scratch.0,"out/obj",maximum,cancelled,|name|{
            name.file_name().is_some_and(|file|file==dll.as_str())&&name.parent().and_then(Path::file_name).is_some_and(|dir|dir=="ref")
        })? else{
            return Ok(failure(format!("no reference assembly for {}",project.assembly),digest(b"missing")));
        };
        Some(hash_product(&workspace,&reference,cancelled)?)
    };
    Ok(Evaluation{success:true,diagnostics:String::new(),outputs,interface,artifact:None})
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
