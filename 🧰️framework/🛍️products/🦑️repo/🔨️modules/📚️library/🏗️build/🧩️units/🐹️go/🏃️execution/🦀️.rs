//! 🐹️ Compiles artifact-backed Go units through their registered physical tool port.

use super::{digest,limits,relative,texts,Evaluation,Scratch,Sources,Workspace,ACTION_UNSUPPORTED,CANCELLED,RULES};
use semio_framework_io_base64::{base64_standard_decode,base64_standard_encode};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

#[path = "🧭️context/🦀️.rs"]
pub mod context;

pub type Runner<'a> = dyn Fn(&Path,&[String],&BTreeMap<&str,&str>,&str)->Result<(bool,String),i32>+Sync+'a;

#[derive(Default,Deserialize,Serialize)]
struct Artifact{files:BTreeMap<String,String>,std:BTreeSet<String>}

static ARTIFACT:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||
    OwnedJsonSchemaValidator::compile(&RULES["definitions"]["GoArtifact"].to_string()).expect("Go artifact schema"));

fn import_name(name:&str)->bool{
    !name.is_empty()&&!name.starts_with('-')&&name.split('/').all(|part|{
        !matches!(part,""|"."|"..")&&part.chars().all(|c|c.is_alphanumeric()||matches!(c,'-'|'_'|'.'|'~'))
    })
}

pub(super) fn recognized(unit:&Value)->bool{
    if unit["language"]!="go"||unit["kind"]!="library"||unit["interface"]["kind"]!="go-export-data"
        ||unit["outputs"]!=json!(["pkg.a"])||!unit["inputs"].as_array().unwrap().is_empty(){return false;}
    let env=unit["action"]["env"].as_object().unwrap();
    let value=|name:&str|env.get(name).and_then(Value::as_str);
    let Some(import)=value("SEMIO_GO_IMPORT_PATH").filter(|name|import_name(name))else{return false;};
    let targets=[("GOOS","goos"),("GOARCH","goarch"),("CGO_ENABLED","cgo")];
    let parts=texts(&unit["toolchain"]["parts"]);
    let sources=texts(&unit["sources"]);
    let argv=texts(&unit["action"]["argv"]);
    env.len()==8&&value("SEMIO_GO_MODE")==Some("compile")&&value("GOFLAGS")==Some("-mod=readonly")
        &&unit["id"]==format!("go:{import}")&&unit["externals"].as_array().unwrap().is_empty()
        &&value("SEMIO_GO_LANG").is_some_and(|lang|lang.strip_prefix("go1.").is_some_and(|n|!n.is_empty()&&n.bytes().all(|b|b.is_ascii_digit())))
        &&value("SEMIO_GO_STD").is_some_and(|std|std.is_empty()||std.split(',').all(import_name))
        &&targets.into_iter().all(|(name,part)|value(name).is_some_and(|v|!v.is_empty()&&v.bytes().all(|b|b.is_ascii_alphanumeric())
            &&parts.contains(&format!("{part}={}",if name=="CGO_ENABLED"{if v=="0"{"false"}else{"true"}}else{v}).as_str())))
        &&matches!(value("CGO_ENABLED"),Some("0"|"1"))&&unit["toolchain"]["id"].as_str().is_some_and(|version|version.starts_with("go version go"))
        &&matches!(argv.as_slice(),["go","-C",_,"build","-trimpath","-o","{out}/pkg.a",id] if *id==import)
        &&!sources.is_empty()&&sources.iter().all(|name|name.ends_with(".go")&&!name.starts_with('-'))
        &&unit["dependencies"].as_array().unwrap().iter().all(|dep|dep["use"]=="interface"&&dep["unit"].as_str().unwrap().starts_with("go:"))
}

fn archive_export(mut archive:&[u8])->Option<&[u8]>{
    archive=archive.strip_prefix(b"!<arch>\n")?;
    while let Some(header)=archive.get(..60){
        if &header[58..]!=b"`\n"{return None;}
        let size=std::str::from_utf8(&header[48..58]).ok()?.trim().parse::<usize>().ok()?;
        let body=archive.get(60..)?.get(..size)?;
        if std::str::from_utf8(&header[..16]).ok()?.trim().trim_end_matches('/')=="__.PKGDEF"{return Some(body);}
        archive=archive.get(60..)?.get(size.checked_add(size%2)?..)?;
    }
    None
}

fn export_digest(archive:&[u8])->Result<String,i32>{
    let member=archive_export(archive).ok_or(2)?;
    let bytes=member.split_inclusive(|byte|*byte==b'\n').enumerate()
        .filter(|(index,line)|*index>=4||!line.starts_with(b"build id \"")).flat_map(|(_,line)|line).copied().collect::<Vec<_>>();
    Ok(digest(&bytes))
}

fn dependency_artifacts(unit:&Value,dependencies:&[Value],cancelled:&dyn Fn()->bool)->Result<Artifact,i32>{
    let mut result=Artifact::default();
    let primary=unit["action"]["env"]["SEMIO_GO_STD"].as_str().unwrap();
    result.std.extend(primary.split(',').filter(|name|!name.is_empty()).map(str::to_owned));
    for dependency in dependencies{
        if cancelled(){return Err(CANCELLED);}
        let text=dependency.as_str().ok_or(ACTION_UNSUPPORTED)?;
        ARTIFACT.validate_json(text).map_err(|_|2)?;
        let Artifact{files,std}=serde_json::from_str(text).map_err(|_|2)?;
        for (name,archive) in files{
            if !import_name(&name){return Err(2);}
            result.files.insert(name,archive);
        }
        if !std.iter().all(|name|import_name(name)){return Err(2);}
        result.std.extend(std);
    }
    Ok(result)
}

fn failed(output:String)->Evaluation{
    Evaluation{success:false,diagnostics:output.trim().into(),outputs:digest(format!("failed:{output}").as_bytes()),interface:None,artifact:None}
}

pub(super) fn execute(unit:&Value,sources:&Sources<'_>,dependencies:&[Value],runner:&Runner<'_>,cancelled:&dyn Fn()->bool)
    ->Result<Evaluation,i32>{
    let scratch=Scratch::new().map_err(|_|2)?;
    let cwd=scratch.0.join("s");
    let workspace=Workspace::new(&scratch.0).map_err(|_|2)?;
    let mut artifact=dependency_artifacts(unit,dependencies,cancelled)?;
    let env=unit["action"]["env"].as_object().unwrap();
    let mut child_env=["GOOS","GOARCH","CGO_ENABLED","GOFLAGS"].into_iter().map(|name|(name,env[name].as_str().unwrap())).collect::<BTreeMap<_,_>>();
    child_env.extend([("GOENV","off"),("GOWORK","off"),("GOTOOLCHAIN","local")]);
    let import=env["SEMIO_GO_IMPORT_PATH"].as_str().unwrap();
    let mut config=BTreeSet::new();
    let mut staged=Vec::new();
    for (name,encoded) in &artifact.files{
        if cancelled(){return Err(CANCELLED);}
        let bytes=base64_standard_decode(encoded).map_err(|_|2)?;
        if archive_export(&bytes).is_none(){return Err(2);}
        let filename=format!("dep-{}.x",&digest(name.as_bytes())[..16]);
        config.insert(format!("packagefile {name}={}",scratch.0.join(&filename).to_str().ok_or(2)?));
        staged.push((filename,bytes));
    }
    let names=sources.keys().map(|name|format!("s/{name}")).collect::<Vec<_>>();
    let files=names.iter().zip(sources.values().copied()).map(|(name,bytes)|(name.as_str(),bytes))
        .chain(staged.iter().map(|(name,bytes)|(name.as_str(),bytes.as_slice()))).collect::<Vec<_>>();
    workspace.publish_artifacts(&files,cancelled)
        .map_err(|error|if error.kind==super::ErrorKind::Cancelled{CANCELLED}else{2})?;
    drop(staged);
    let version=unit["toolchain"]["id"].as_str().unwrap();
    if !artifact.std.is_empty(){
        let args=["list","-export","-deps","-f","{{if .Export}}packagefile {{.ImportPath}}={{.Export}}{{end}}"].into_iter()
            .map(str::to_owned).chain(artifact.std.iter().cloned()).collect::<Vec<_>>();
        let mut std_env=child_env.clone();
        std_env.insert("GO111MODULE","off");
        let (ok,output)=runner(&scratch.0,&args,&std_env,version)?;
        if !ok{return Ok(failed(output));}
        config.extend(output.lines().filter(|line|line.starts_with("packagefile ")).map(str::to_owned));
    }
    let config=config.into_iter().collect::<Vec<_>>().join("\n")+"\n";
    workspace.publish_artifacts(&[("importcfg",config.as_bytes())],cancelled)
        .map_err(|error|if error.kind==super::ErrorKind::Cancelled{CANCELLED}else{2})?;
    let absolute=|name:&str|scratch.0.join(name).into_os_string().into_string().map_err(|_|2);
    let args=["tool".into(),"compile".into(),"-p".into(),import.into(),"-importcfg".into(),absolute("importcfg")?,"-pack".into(),
        format!("-lang={}",env["SEMIO_GO_LANG"].as_str().unwrap()),format!("-trimpath={}",cwd.to_str().ok_or(2)?),
        "-complete".into(),"-o".into(),absolute("pkg.x")?,"-linkobj".into(),absolute("pkg.a")?];
    let args=args.into_iter().chain(texts(&unit["sources"]).into_iter().map(str::to_owned)).collect::<Vec<_>>();
    let (ok,output)=runner(&cwd,&args,&child_env,version)?;
    if cancelled(){return Err(CANCELLED);}
    if !ok{return Ok(failed(output));}
    let read=|name:&str,maximum:usize|->Result<Vec<u8>,i32>{
        let mut bytes=Vec::new();
        workspace.observe_bytes(&relative(&scratch.0,&scratch.0.join(name))?,maximum as u64,cancelled,&mut|row|bytes.extend_from_slice(row))
            .map_err(|error|if error.kind==super::ErrorKind::Cancelled{CANCELLED}else{2})?;
        Ok(bytes)
    };
    let exported=read("pkg.x",limits("maximumDocumentBytes"))?;
    let interface=export_digest(&exported)?;
    if artifact.files.insert(import.into(),base64_standard_encode(exported)).is_some(){return Err(2);}
    let outputs=digest(&read("pkg.a",limits("maximumTotalBytes"))?);
    Ok(Evaluation{success:true,diagnostics:output.trim().into(),outputs,interface:Some(interface),
        artifact:Some(serde_json::to_string(&artifact).map_err(|_|2)?)})
}
