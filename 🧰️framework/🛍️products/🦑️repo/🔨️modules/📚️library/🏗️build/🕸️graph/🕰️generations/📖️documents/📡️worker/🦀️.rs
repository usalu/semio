//! 📡️ Serves a current catalogue from the store selected by the repository invocation.

use super::{current_catalogue,document,HeadError,WorkspaceImplementation,POLICY};
use semio_framework_repo_cache_custody::{GraphStoreBackend, GraphStoreRequest};
use semio_framework_repo_graph_registry::RegistryAuthority;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json,Value};
use std::{borrow::Cow,ffi::OsStr};
use semio_framework_process_stdio::WorkerOutput;
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration,Instant};

static WIRE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("current graph worker schema"));
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema=WIRE.clone();
    schema["$ref"]="#/definitions/Request".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("current graph request")
});
pub(super) fn wire() -> &'static Value { &WIRE }
fn policy() -> &'static Value { &WIRE["definitions"]["Policy"]["const"] }

/// 🌱️ Publishes support for this worker to the repository invocation.
pub fn configure(command: &mut std::process::Command) {
    command.env(policy()["environment"].as_str().unwrap(), policy()["version"].to_string());
    command.env(policy()["workspaceEnvironment"].as_str().unwrap(), "1");
    command.env(policy()["preflightEnvironment"].as_str().unwrap(), "1");
    command.env(policy()["projectEnvironment"].as_str().unwrap(), policy()["projectProtocol"].to_string());
}

/// 🔎️ Projects names and unresolved-owner notices through a completely verified local generation.
pub fn try_run(argument: &OsStr, cancelled: &dyn Fn()->bool) -> Option<i32> {
    if argument!=policy()["argument"].as_str().unwrap() {return None;}
    Some(run(cancelled).err().unwrap_or(0))
}

fn run(cancelled: &dyn Fn()->bool) -> Result<(),i32> {
    let limits = policy();
    let max = limits["maximumInputBytes"].as_u64().unwrap();
    let limit = Duration::from_millis(limits["maximumMilliseconds"].as_u64().unwrap());
    let deadline = Instant::now() + limit;
    let buffer = semio_framework_process_stdio::read_stdin_prefix(max + 1, limit, cancelled)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::Interrupted => 130,
            std::io::ErrorKind::TimedOut => 75,
            _ => 2,
        })?;
    if buffer.len() as u64>max {return Err(2);}
    let interrupted = || cancelled() || Instant::now()>=deadline;
    let row = document(&buffer,&REQUEST,&interrupted)
        .map_err(|_| if cancelled() { 130 } else if interrupted() { 75 } else { 2 })?;
    let text = |key:&str|row[key].as_str().unwrap();
    let bytes = |key: &str| row[key].as_f64().map(|number| number as u64).ok_or(2);
    let backend = match text("backend") {
        "directory" => GraphStoreBackend::Directory,
        "mounted" => GraphStoreBackend::Mounted,
        _ => return Err(2),
    };
    let request = GraphStoreRequest {backend,
        image:Path::new(text("image")),namespace:Path::new(text("namespace")),capacity_bytes:bytes("capacityBytes")?,
        filesystem_bytes:bytes("filesystemBytes")?,artifact_bytes:bytes("artifactBytes")?};
    let input=&row["implementation"];
    let workspace=Path::new(text("workspace"));
    if std::env::current_dir().ok().as_deref()!=Some(workspace) { return Err(75); }
    let missing=||if cancelled(){130}else{75};
    let implementation_failure=|error| if cancelled(){130}else if interrupted()||error==HeadError::Unsupported{75}else{2};
    let mode=input["mode"].as_str().ok_or(2)?;
    if mode!="captured"&&buffer.len() as u64>limits["maximumRetainedInputBytes"].as_u64().unwrap() { return Err(2); }
    let project_name=row["name"].as_str();
    let expected=row["witness"].as_str();
    let read_names=|key:&str|row[key].as_array().into_iter().flatten().map(|name|name.as_str().ok_or(2)).collect::<Result<Vec<_>,_>>();
    let select_names=read_names("selectMembers")?;
    let attest_names=read_names("attestMembers")?;
    let maximum=limits["maximumProjectMembers"].as_u64().unwrap() as usize;
    if [select_names.as_slice(),attest_names.as_slice()].iter().any(|names|names.len()>=maximum||project_name.is_some_and(|anchor|names.contains(&anchor))) {
        return Err(2);
    }
    let maximum=limits["maximumProjectInventories"].as_u64().unwrap() as usize;
    let select_inputs=super::inventory::references(&row["selectInputs"],maximum)?;
    let attest_inputs=super::inventory::references(&row["attestInputs"],maximum)?;
    let input_limits=super::inventory::Limits{
        leaf:limits["maximumProjectInventoryBytes"].as_u64().unwrap(),
        total:limits["maximumProjectInventoryTotalBytes"].as_u64().unwrap(),
    };
    let probe=project_name.is_some()&&(expected.is_none()||!select_names.is_empty()||!select_inputs.is_empty());
    let observe_preflight = mode == "workspace-preflight";
    let preflight = if observe_preflight {
        Some(semio_framework_repo_suites_aggregate::AggregateAuthority::capture(workspace, &interrupted).ok_or_else(missing)?)
    } else { None };
    let source=if (mode=="workspace"||observe_preflight)&&!probe {
        Some(WorkspaceImplementation::capture(workspace,&interrupted).map_err(|_|missing())?)
    } else { None };
    let implementation=match mode {
        "workspace"|"workspace-preflight"=>Cow::Borrowed(source.as_ref().map(WorkspaceImplementation::digest).unwrap_or("")), 
        "captured"=>{
            let facts=super::classification::project(input,&interrupted).map_err(implementation_failure)?;
            Cow::Owned(super::implementation::digest(&facts,&interrupted).map_err(implementation_failure)?)
        }
        "retained"=>Cow::Owned(super::implementation::digest(&input["rows"],&interrupted).map_err(implementation_failure)?),
        _=>return Err(2),
    };
    let registry = RegistryAuthority::capture(workspace,&interrupted).map_err(|_|missing())?;
    let result = request.read_document(deadline,&interrupted,&|_|(),|store|store.with_generations(&interrupted,|files|{
        let read=if let Some(name)=project_name {
            let limit=limits["maximumProjectPackedBytes"].as_u64().unwrap();
            if let Some(expected)=expected {
                if !select_inputs.is_empty() {
                    super::inventory::read_current(files,registry.identity(),name,expected,&select_inputs,input_limits,&interrupted)
                        .map(|(head,inputs)|(head,Some(("inventorySources",inputs))))
                } else if !select_names.is_empty() {
                    super::project::read_members(files,registry.identity(),name,expected,&select_names,limit,limits["maximumProjectTransferBytes"].as_u64().unwrap() as usize,&interrupted)
                        .map(|(head,members)|(head,Some(("memberSources",members))))
                } else {
                    super::project::attest_current(files,registry.identity(),&implementation,name,expected,&attest_names,limit,&interrupted)
                        .and_then(|head|{
                            super::inventory::recheck(files,&attest_inputs,input_limits,&interrupted)?;
                            Ok((head,None))
                        })
                }
            } else {
                super::project::read_current(files,registry.identity(),&implementation,name,limit,&interrupted)
                    .map(|(head,fragments)|(head,Some(("projectSource",fragments))))
            }
        } else {
            current_catalogue(files,registry.identity(),&implementation,&interrupted).map(|head|(head,None))
        };
        Ok(read.and_then(|(head,project)|{
            let modified=files.modified_ms(&format!("{}/{}.json",POLICY.manifests,head.digest));
            if let Some(source)=&source { source.recheck(&interrupted)?; }
            Ok((head,modified,project))
        }))
    }));
    let (head,modified,project) = result.ok().and_then(Result::ok).ok_or_else(missing)?;
    let owners = head.document["owners"].as_object().ok_or(75)?;
    let mut current = json!({"generation":head.document["generation"].as_u64(),"owners":owners.len(),"modifiedMs":modified});
    if !probe { current["stale"]=head.stale.into(); }
    if project_name.is_some() {
        current["witness"]=head.digest.into();
        if let Some((field,value))=project { current[field]=value; }
    } else {
        current["catalogue"]=super::catalogue::project(&head.document,text("subject"),Some(text("presentation")),&interrupted).map_err(|_|missing())?;
    }
    let answer=json!({"version":limits["version"],"current":current});
    let mut bytes=serde_json::to_vec(&answer).map_err(|_|75)?;
    bytes.push(b'\n');
    if bytes.len() as u64>limits["maximumOutputBytes"].as_u64().unwrap() {return Err(75);}
    if interrupted() { return Err(if cancelled() { 130 } else { 75 }); }
    registry.recheck(&interrupted).map_err(|_|missing())?;
    if preflight.is_some_and(|authority| !authority.recheck(&interrupted)) { return Err(missing()); }
    WorkerOutput::stdout(&interrupted).and_then(|output| output.send(bytes))
        .map_err(|_| if cancelled() { 130 } else if interrupted() { 75 } else { 1 })
}
