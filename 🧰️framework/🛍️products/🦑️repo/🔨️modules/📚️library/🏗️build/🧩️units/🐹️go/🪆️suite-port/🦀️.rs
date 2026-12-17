//! 🧪️ Projects the issued launcher Go suite from its held physical source.

use crate::repo_cli::script_runtime;
use semio_framework_filesystem_workspace::{ErrorKind,Workspace};
use semio_framework_process_identity::observe_ancestor;
use semio_framework_repo_library_build_unit_planner::{admitted::port as unit_limits,go_suite_plan,GoOverlayLimits};
use semio_framework_hash::{Sha256,hex_lower,sha256_hex};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator,ValidationControl};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self,Read,Write};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::{SystemTime,UNIX_EPOCH};

const CONTRACT:&str=include_str!("🔣️.json");
const CHECKOUT:&str=include_str!("../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json");
const GRANT:&str=include_str!("../../../📸️snapshot/🪪️go-grant/🔣️.json");
const EXTENT:&str=include_str!("../../../📸️snapshot/🧊️frozen/🗺️extent/🔣️.json");
const SNAPSHOT:&str=include_str!("../../../📸️snapshot/🔣️.json");
static GRANT_DOCUMENT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(GRANT).expect("Go build lane grant schema"));
static SNAPSHOT_DOCUMENT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SNAPSHOT).expect("build snapshot schema"));
static GRANT_SCHEMA:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(GRANT).expect("Go build lane grant validator"));
static EXTENT_SCHEMA:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(EXTENT).expect("Go build lane extent validator"));
const DECLINE:i32=75;
const CANCELLED:i32=130;
static DOCUMENT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(CONTRACT).expect("Go suite worker schema"));
static CHECKOUT_POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(CHECKOUT).expect("checkout snapshot protocol"));
static REQUEST:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(CONTRACT).expect("Go suite request schema"));

fn policy()->&'static Value { &DOCUMENT["definitions"]["Worker"]["const"] }
fn word(name:&str)->&'static str { policy()[name].as_str().unwrap() }
fn limit(name:&str)->usize { policy()[name].as_u64().unwrap() as usize }
fn interrupted(cancelled:&dyn Fn()->bool)->Result<(),i32>{
    if cancelled(){Err(CANCELLED)}else{Ok(())}
}

pub(super) fn configure(command:&mut Command,executable:&Path) { command.env(word("environment"),executable); }

fn read(workspace:&Workspace,name:&str,maximum:u64,cancelled:&dyn Fn()->bool)->Result<Option<Vec<u8>>,i32>{
    let mut bytes=Vec::new();
    workspace.observe_optional_bytes(name,maximum,cancelled,&mut |part|bytes.extend_from_slice(part))
        .map(|found|found.then_some(bytes)).map_err(|error|match error.kind{ErrorKind::Cancelled=>CANCELLED,_=>DECLINE})
}

fn physical_holder(base:&Path,id:&str,holder:&str)->Option<()>{
    let (pid,_)=holder.split_once('-')?;
    let owner=observe_ancestor(pid.parse().ok()?)?.owner;
    let dir=CHECKOUT_POLICY["definitions"]["Protocol"]["const"]["holdersName"].as_str()?;
    let marker=base.join(dir).join(id).join(holder);
    let facts=fs::symlink_metadata(&marker).ok()?;
    let recorded=facts.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis();
    (facts.is_file()&&facts.len()==0&&marker.canonicalize().ok()?==marker&&recorded.saturating_add(2000)>=owner.start_ms as u128)
        .then_some(())
}

fn physical_error(error:semio_framework_filesystem_workspace::Error)->i32{
    if error.kind==ErrorKind::Cancelled{CANCELLED}else{DECLINE}
}

fn bounded_regular(workspace:&Workspace,path:&str,maximum:u64,cancelled:&dyn Fn()->bool)->Result<Vec<u8>,i32>{
    let mut buffer=Vec::new();
    let facts=workspace.observe_file_bytes(path,maximum,cancelled,&mut |part|buffer.extend_from_slice(part)).map_err(physical_error)?;
    if facts.link_count()!=1{return Err(DECLINE);}
    Ok(buffer)
}

fn extent_matches(workspace:&Workspace,extent:&Value,cancelled:&dyn Fn()->bool)->Result<(),i32>{
    let mut directories:BTreeMap<&str,BTreeSet<&str>>=BTreeMap::new();
    let mut remaining=67108864u64;
    let mut members=0;
    for entry in extent["entries"].as_array().ok_or(DECLINE)?{
        interrupted(cancelled)?;
        let root=entry["path"].as_str().ok_or(DECLINE)?;
        if entry["present"]!=true{
            if workspace.entry_facts(root,cancelled).map_err(physical_error)?.is_some(){return Err(DECLINE);}
            continue;
        }
        let directory=entry["kind"]=="directory";
        for file in entry["files"].as_array().ok_or(DECLINE)?{
            members+=1;
            if members>4096{return Err(DECLINE);}
            let path=file["path"].as_str().ok_or(DECLINE)?;
            if directory {
                if !path.strip_prefix(root).is_some_and(|tail|tail.starts_with('/')){return Err(DECLINE);}
                let mut child=path;
                while child!=root{
                    let (parent,leaf)=child.rsplit_once('/').ok_or(DECLINE)?;
                    directories.entry(parent).or_default().insert(leaf);
                    if directories.len()>4096{return Err(DECLINE);}
                    child=parent;
                }
            }else if path!=root{return Err(DECLINE);}
            let mut checksum=Sha256::new();
            let facts=workspace.observe_file_bytes(path,remaining.min(16777216),cancelled,&mut |part|checksum.update(part)).map_err(physical_error)?;
            let executable=cfg!(unix)&&facts.native_mode()&0o111!=0;
            if facts.link_count()!=1||file["executable"]!=executable||file["sha256"]!=hex_lower(&checksum.finalize()){return Err(DECLINE);}
            remaining=remaining.checked_sub(facts.byte_length()).ok_or(DECLINE)?;
        }
    }
    for (directory,expected) in directories{
        interrupted(cancelled)?;
        let actual=workspace.physical_names(directory,cancelled).map_err(physical_error)?;
        if actual.len()!=expected.len()||actual.iter().any(|name|!expected.contains(name.as_str())){return Err(DECLINE);}
    }
    Ok(())
}

fn exact_extent(entries:&Value,workspace:&Workspace,cancelled:&dyn Fn()->bool)->Result<(),i32>{
    let module=word("module");
    let (parent,_)=module.rsplit_once('/').ok_or(DECLINE)?;
    let (owner,_)=parent.rsplit_once('/').ok_or(DECLINE)?;
    let mut expected=vec![
        (module.to_owned(),"directory",Some(true)),(format!("{owner}/🧪️tests"),"directory",None),
        ("📋️project.json".to_owned(),"file",Some(true)),(word("taxonomy").to_owned(),"file",Some(true)),
        ("go.work".into(),"file",Some(true)),("go.work.sum".into(),"file",None),
    ];
    let mut next=Some(parent);
    while let Some(ancestor)=next{
        for file in ["go.work","go.work.sum"]{
            expected.push((format!("{ancestor}/{file}"),"file",Some(false)));
        }
        next=ancestor.rsplit_once('/').map(|(dir,_)|dir);
    }
    for file in ["go.work","go.work.sum"]{
        if workspace.entry_facts(&format!("{module}/{file}"),cancelled).map_err(physical_error)?.is_some(){return Err(DECLINE);}
    }
    let entries=entries.as_array().ok_or(DECLINE)?;
    if entries.len()!=expected.len()||entries.iter().zip(expected).any(|(row,(path,kind,present))|
        row["path"]!=path||row["kind"]!=kind||present.is_some_and(|present|row["present"]!=present)){return Err(DECLINE);}
    Ok(())
}

fn build_grant(root:&Path,workspace:&Workspace,origin:&str,binding:&Value,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let settings=&GRANT_DOCUMENT["definitions"]["Limits"]["const"];
    let store=&SNAPSHOT_DOCUMENT["storage"];
    let lane=root.file_name().and_then(|part|part.to_str()).ok_or(DECLINE)?;
    let base=root.parent().ok_or(DECLINE)?;
    if base.file_name().and_then(|part|part.to_str())!=store["directory"].as_str(){return Err(DECLINE);}
    let holder=binding["holder"].as_str().ok_or(DECLINE)?;
    let lock_name=format!("{}{}",lane,store["lockSuffix"].as_str().ok_or(DECLINE)?);
    let base=Workspace::new(base).map_err(physical_error)?;
    let lock=base.anchored_directory(&lock_name,cancelled).map_err(physical_error)?;
    let path=format!("{}{}{}",settings["filenamePrefix"].as_str().ok_or(DECLINE)?,holder,settings["filenameSuffix"].as_str().ok_or(DECLINE)?);
    let bytes=bounded_regular(&lock,&path,settings["maximumGrantBytes"].as_u64().ok_or(DECLINE)?,cancelled)?;
    let text=std::str::from_utf8(&bytes).map_err(|_|DECLINE)?;
    GRANT_SCHEMA.validate_json_with_control(text,&ValidationControl::new(limit("maximumValidationNodes"))).map_err(|_|DECLINE)?;
    let grant:Value=serde_json::from_str(text).map_err(|_|DECLINE)?;
    let (device,inode)=lock.root_identity().map_err(physical_error)?;
    let granted_origin=fs::canonicalize(grant["origin"].as_str().ok_or(DECLINE)?).map_err(|_|DECLINE)?;
    if grant["holder"]!=holder||grant["lane"]!=lane||fs::canonicalize(grant["root"].as_str().ok_or(DECLINE)?).map_err(|_|DECLINE)?!=root
        ||granted_origin!=fs::canonicalize(origin).map_err(|_|DECLINE)?
        ||grant["sourceDigest"]!=binding["sourceDigest"]||grant["lockIdentity"]!=json!([device.to_string(),inode.to_string()]){return Err(DECLINE);}
    let owner=&grant["owner"];
    let pid=owner["pid"].as_u64().ok_or(DECLINE)?;
    let birth=owner["startMs"].as_u64().ok_or(DECLINE)?;
    let joined=observe_ancestor(pid).ok_or(DECLINE)?.owner;
    if joined.start_ms.abs_diff(birth)>1500{return Err(DECLINE);}
    for (name,expected) in [("owner",pid.to_string()),("started-at",birth.to_string()),("generation",owner["generation"].as_str().ok_or(DECLINE)?.to_owned())]{
        if bounded_regular(&lock,name,64,cancelled)?!=expected.as_bytes(){return Err(DECLINE);}
    }
    let receipt_name=format!("{lane}.receipt.json");
    let receipt=bounded_regular(&base,&receipt_name,settings["maximumReceiptBytes"].as_u64().ok_or(DECLINE)?,cancelled)?;
    if grant["receiptDigest"]!=sha256_hex(&receipt){return Err(DECLINE);}
    let proof:Value=serde_json::from_slice(&receipt).map_err(|_|DECLINE)?;
    if proof["version"]!=1||proof["mode"]!="root"||proof["digest"]!=grant["sourceDigest"]
        ||fs::canonicalize(proof["snapshotRoot"].as_str().ok_or(DECLINE)?).map_err(|_|DECLINE)?!=root
        ||fs::canonicalize(proof["liveRoot"].as_str().ok_or(DECLINE)?).map_err(|_|DECLINE)?!=granted_origin{return Err(DECLINE);}
    let mut observed=Sha256::new();
    let manifest=format!("{lane}.{}",store["manifestFile"].as_str().ok_or(DECLINE)?);
    let facts=base.observe_file_bytes(&manifest,settings["maximumManifestBytes"].as_u64().ok_or(DECLINE)?,cancelled,&mut |part|observed.update(part)).map_err(physical_error)?;
    if facts.link_count()!=1||grant["manifestDigest"]!=hex_lower(&observed.finalize()){return Err(DECLINE);}
    let extent=grant["extent"].as_str().ok_or(DECLINE)?;
    if grant["extentDigest"]!=sha256_hex(extent.as_bytes()){return Err(DECLINE);}
    EXTENT_SCHEMA.validate_json_with_control(extent,&ValidationControl::new(limit("maximumValidationNodes"))).map_err(|_|DECLINE)?;
    let projected:Value=serde_json::from_str(extent).map_err(|_|DECLINE)?;
    if projected["binding"]["lane"]!=lane||projected["binding"]["manifestDigest"]!=grant["manifestDigest"]{return Err(DECLINE);}
    exact_extent(&projected["entries"],workspace,cancelled)?;
    extent_matches(workspace,&projected,cancelled)?;
    Ok(sha256_hex(&bytes))
}

fn original(envelope:&Value,root:&Path)->Option<String>{
    let deadline=envelope["deadlineEpochMilliseconds"].as_u64()? as u128;
    let now=SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis();
    let caller=&envelope["capabilities"];
    let selection=caller["selection"].as_array()?;
    let maximum=envelope["policy"]["maximumElapsedMilliseconds"].as_u64()? as usize;
    let original=caller["originalRoot"].as_str()?;
    if envelope["version"]!=1||deadline<=now||deadline-now>limit("maximumElapsedMilliseconds") as u128
        ||maximum==0||maximum>limit("maximumElapsedMilliseconds")||caller["tool"]!="semio"||!(3..=4).contains(&selection.len())||selection[0]!="repo"||selection[1]!="run"
        ||selection[2]!=word("task")||selection.get(3).is_some_and(|argument|argument!="--exclude-dependencies")
        ||caller["arguments"]!=caller["selection"]||!caller["launches"].as_array()?.contains(&caller["selection"])||caller["workspaceRoot"]!=caller["codeRoot"]
        ||Path::new(caller["workspaceRoot"].as_str()?).canonicalize().ok()?.as_path()!=root
        ||!Path::new(original).is_absolute()||Path::new(original).canonicalize().ok()?.as_path()==root
        ||caller.get("sourceRoot").is_some_and(|path|path!=&caller["workspaceRoot"]){return None;}
    Some(original.into())
}

fn plain_launcher_module(document:&[u8])->bool{
    let Ok(text)=std::str::from_utf8(document)else{return false;};
    let mut directives=text.lines().map(str::trim).filter(|line|!line.is_empty()&&!line.starts_with("//"));
    directives.next()==Some(word("moduleDirective"))
        &&directives.next().and_then(|line|line.strip_prefix("go ")).is_some_and(|version|{
            let parts:Vec<_>=version.split('.').collect();
            (2..=3).contains(&parts.len())&&parts.iter().all(|part|!part.is_empty()&&part.bytes().all(|byte|byte.is_ascii_digit()))
        })&&directives.next().is_none()
}

fn suite_projection(root:&Path,workspace:&Workspace,request:&Value,cancelled:&dyn Fn()->bool)->Result<Value,i32>{
    interrupted(cancelled)?;
    let module=word("module");
    let binding=&request["binding"];
    let layout=&request["layout"];
    let ordered:BTreeMap<_,_>=layout.as_object().ok_or(2)?.iter().collect();
    if binding["layoutDigest"]!=semio_framework_hash::sha256_hex(&serde_json::to_vec(&ordered).map_err(|_|2)?){return Err(2);}
    let manifest=format!("{module}/go.mod");
    if !read(workspace,&manifest,4096,cancelled)?.is_some_and(|bytes|plain_launcher_module(&bytes)){return Err(DECLINE);}
    let work=read(workspace,"go.work",65536,cancelled)?.ok_or(DECLINE)?;
    let work=std::str::from_utf8(&work).map_err(|_|DECLINE)?;
    if !work.lines().any(|line|line.trim().strip_prefix("./")==Some(module)){return Err(DECLINE);}
    let limits=unit_limits();
    let bound=|name:&str|limits[name].as_u64().unwrap() as usize;
    let plan=go_suite_plan(root,&root.join(module),layout,GoOverlayLimits{entries:bound("maximumGoOverlayEntries"),modules:1,
        header:bound("maximumGoPackageHeaderBytes"),headers:bound("maximumGoOverlayHeaderBytes"),path_units:256},cancelled)?;
    interrupted(cancelled)?;
    if [plan.packages.len(),plan.source_replacements.len(),plan.test_replacements.len()].into_iter().any(|count|count>4096){return Err(DECLINE);}
    Ok(json!({"version":1,"binding":binding,"packages":plan.packages,
        "sourceReplacements":plan.source_replacements,"testReplacements":plan.test_replacements}))
}

fn run(cancelled:&dyn Fn()->bool)->Result<(),i32>{
    interrupted(cancelled)?;
    let executable=std::env::var_os(word("environment")).ok_or(DECLINE)?;
    let registered=Path::new(&executable).canonicalize().map_err(|_|DECLINE)?;
    if registered!=std::env::current_exe().and_then(fs::canonicalize).map_err(|_|DECLINE)?{return Err(DECLINE);}
    let root=std::env::current_dir().and_then(fs::canonicalize).map_err(|_|DECLINE)?;
    let envelope=std::env::var("SEMIO_SCRIPT_PROCESS_INVOCATION").map_err(|_|DECLINE)?;
    if envelope.len()>65536{return Err(DECLINE);}
    let envelope:Value=serde_json::from_str(&envelope).map_err(|_|DECLINE)?;
    let origin=original(&envelope,&root).ok_or(DECLINE)?;

    let mut input=String::new();
    io::stdin().lock().take(limit("maximumRequestBytes") as u64+1).read_to_string(&mut input).map_err(|_|2)?;
    interrupted(cancelled)?;
    if input.len()>limit("maximumRequestBytes"){return Err(DECLINE);}
    REQUEST.validate_json_with_control(&input,&ValidationControl::new(limit("maximumValidationNodes"))).map_err(|_|2)?;
    let request:Value=serde_json::from_str(&input).map_err(|_|2)?;
    let binding=&request["binding"];
    let holder=binding["holder"].as_str().ok_or(2)?;
    let digest=binding["sourceDigest"].as_str().ok_or(2)?;
    let workspace=Workspace::new(&root).map_err(|_|DECLINE)?;
    let build=digest.starts_with("sha256:");
    let base=root.parent().ok_or(DECLINE)?;
    let checkout=&CHECKOUT_POLICY["definitions"]["Protocol"]["const"];
    let id=if build{""}else{digest.get(..checkout["idCharacters"].as_u64().ok_or(2)? as usize).ok_or(2)?};
    let verify=||{
        if build{return build_grant(&root,&workspace,&origin,binding,cancelled);}
        if root.file_name().and_then(|name|name.to_str())!=Some(id)
            ||base.file_name().and_then(|name|name.to_str())!=checkout["directory"].as_str(){return Err(DECLINE);}
        physical_holder(base,id,holder).ok_or(DECLINE)?;
        let receipt=read(&workspace,checkout["receiptName"].as_str().ok_or(2)?,65536,cancelled)?.ok_or(DECLINE)?;
        let receipt:Value=serde_json::from_slice(&receipt).map_err(|_|DECLINE)?;
        if receipt["version"]!=1||receipt["origin"]!=origin||receipt["digest"]!=digest{return Err(DECLINE);}
        Ok(digest.into())
    };
    let before=verify()?;
    let answer=suite_projection(&root,&workspace,&request,cancelled)?;
    let output=serde_json::to_vec(&answer).map_err(|_|2)?;
    if output.len()+1>limit("maximumOutputBytes"){return Err(DECLINE);}
    if verify()?!=before{return Err(DECLINE);}
    interrupted(cancelled)?;
    let mut stdout=io::stdout().lock();
    stdout.write_all(&output).and_then(|_|stdout.write_all(b"\n")).map_err(|_|1)
}

pub(super) fn try_run(arguments:&[OsString])->Option<i32>{
    if arguments.len()!=1||arguments[0]!=word("argument"){return None;}
    let Some(cancelled)=script_runtime::observe_cancellation()else{return Some(DECLINE);};
    Some(run(&cancelled).err().unwrap_or(0))
}
