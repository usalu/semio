//! 🧭️ Binds Go planning to the registered tool and the current canonical source layout.

use super::{digest,Runner,Workspace,CANCELLED};
use crate::{path,relative,DEFERRED};
use semio_framework_filesystem_workspace::ErrorKind;
use semio_framework_repo_library_build_unit_planner::{admitted::port,go_overlay_inventory,GoOverlayLimits};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::env;
use std::path::{Path,PathBuf};
use std::sync::LazyLock;

const CONTRACT:&str=include_str!("🔣️.json");
const LAYOUT:&str=include_str!("../../../../../🔍️discovery/🐹️go-layout/🧬️schema/🔣️.json");
static RULES:LazyLock<Value>=LazyLock::new(||serde_json::from_str(CONTRACT).unwrap());
static CONFIG:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(CONTRACT).unwrap());
static TAXONOMY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(LAYOUT).unwrap());

fn maximum(name:&str)->u64{RULES["definitions"]["Limits"]["const"][name].as_u64().unwrap()}

fn read(workspace:&Workspace,name:&str,maximum:u64,cancelled:&dyn Fn()->bool)->Result<Option<Vec<u8>>,i32>{
    let mut bytes=Vec::new();
    workspace.observe_optional_bytes(name,maximum,cancelled,&mut|row|bytes.extend_from_slice(row))
        .map(|found|found.then_some(bytes)).map_err(|error|match error.kind{ErrorKind::Cancelled=>CANCELLED,_=>DEFERRED})
}

fn json_file(workspace:&Workspace,name:&str,maximum:u64,cancelled:&dyn Fn()->bool)->Result<Value,i32>{
    let bytes=read(workspace,name,maximum,cancelled)?.ok_or(DEFERRED)?;
    serde_json::from_slice(&bytes).map_err(|_|DEFERRED)
}

fn layout(workspace:&Workspace,cancelled:&dyn Fn()->bool)->Result<Value,i32>{
    let manifest=json_file(workspace,"📋️project.json",maximum("taxonomyBytes"),cancelled)?;
    let name=manifest["metadata"]["semio"]["taxonomy"].as_str().ok_or(DEFERRED)?;
    if name.split('/').any(|part|matches!(part,""|"."|"..")||part.eq_ignore_ascii_case("compose")){return Err(DEFERRED);}
    let taxonomy=json_file(workspace,name,maximum("taxonomyBytes"),cancelled)?;
    let protocol=&TAXONOMY["$defs"]["Protocol"]["const"];
    let language=protocol["languageDirectory"].as_str().unwrap();
    let kind=taxonomy["testAdapterFileKinds"][language].as_str().ok_or(DEFERRED)?;
    let file=&taxonomy["fileKinds"][kind];
    let chain=file["extensionChains"].as_array().filter(|items|items.len()==1).ok_or(DEFERRED)?;
    let filename=format!("{}{}",file["emoji"].as_str().ok_or(DEFERRED)?,chain[0].as_str().ok_or(DEFERRED)?);
    let source_kind=protocol["sourceDirectoryKind"].as_str().unwrap();
    Ok(json!({
        "testsDirectory":taxonomy["testsDirName"],"implementationFilename":filename,"packagesDirectory":taxonomy["packagesDirName"],
        "languageDirectory":language,"opaqueDirectoryNames":[taxonomy["testFixturesDirName"],taxonomy["testOraclesDirName"],taxonomy["packagesDirName"]],
        "sourceDirectoryNames":taxonomy["semanticDirectoryMemberKinds"][source_kind]["memberNames"],
    }))
}

pub struct Context{
    pub files:Vec<String>,
    pub request:Value,
    pending:Option<(String,Vec<u8>)>,
}

impl Context{
    /// 💾️ Retains the validated Go query alongside the run's ordinary receipt store.
    pub fn persist(&self,root:&Path,cancelled:&dyn Fn()->bool)->Result<(),i32>{
        if let Some((name,body))=&self.pending{
            let workspace=Workspace::new(root).map_err(|_|2)?;
            workspace.publish_artifacts(&[(name,body)],cancelled)
                .map_err(|error|if error.kind==ErrorKind::Cancelled{CANCELLED}else{2})?;
        }
        Ok(())
    }
}

fn executable_signature()->Vec<(String,Option<u64>,Option<u128>,Option<bool>)>{
    let Some(paths)=env::var_os("PATH") else{return Vec::new();};
    env::split_paths(&paths).filter(|path|path.is_absolute()).flat_map(|path|{
        (if cfg!(windows){["gcc.exe","clang.exe"]}else{["gcc","clang"]}).into_iter().map(move|name|{
            let path=path.join(name);
            let metadata=path.metadata().ok().filter(|file|file.is_file());
            #[cfg(unix)]
            let executable={use std::os::unix::fs::PermissionsExt;metadata.as_ref().map(|file|file.permissions().mode()&0o111!=0)};
            #[cfg(not(unix))]
            let executable=metadata.as_ref().map(|_|true);
            (path.to_string_lossy().into_owned(),metadata.as_ref().map(|file|file.len()),metadata.and_then(|file|{
                file.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|time|time.as_nanos())
            }),executable)
        })
    }).collect()
}

fn environment()->Result<BTreeMap<String,String>,i32>{
    let mut variables=BTreeMap::new();
    for (name,value) in env::vars_os(){
        let (Ok(name),Ok(value))=(name.into_string(),value.into_string())else{continue;};
        if matches!(name.as_str(),"GOOS"|"GOARCH"|"CGO_ENABLED"){variables.insert(name,value);}
        else if matches!(name.as_str(),"GOENV"|"GOTOOLCHAIN"|"GOWORK"|"GOFLAGS"|"GOROOT"|"GOEXPERIMENT"|"GOAMD64"|"GOARM64"|"CC"|"CXX")&&
            !value.is_empty()&&!matches!((name.as_str(),value.as_str()),("GOENV","off")|("GOTOOLCHAIN","local")|("GOWORK","off")){
            return Err(DEFERRED);
        }
    }
    let unset=env::var("GOENV").as_deref()!=Ok("off");
    if unset{
        let directory=if cfg!(windows){env::var_os("APPDATA").map(PathBuf::from)}
          else if cfg!(target_os="macos"){env::home_dir().map(|home|home.join("Library/Application Support"))}
          else{env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(||env::home_dir().map(|home|home.join(".config")))};
        let config=directory.ok_or(DEFERRED)?.join("go/env");
        if !config.symlink_metadata().is_err_and(|error|error.kind()==std::io::ErrorKind::NotFound){return Err(DEFERRED);}
    }
    variables.extend([("GOENV".into(),"off".into()),("GOTOOLCHAIN".into(),"local".into()),("GOWORK".into(),"off".into())]);
    Ok(variables)
}

/// 🔎️ Projects the ordinary Go layout and selects an observed configuration for the pinned compiler.
pub fn prepare(root:&Path,source:&Path,files:Vec<String>,store:Option<&str>,version:&str,binding:&str,program:&Path,
    run:&Runner<'_>,cancelled:&dyn Fn()->bool)->Result<Context,i32>{
    let refuse=|phase:&str,code|{
        if env::var("SEMIO_REPO_PROFILE").as_deref()==Ok("1"){eprintln!("units.native-go-context.refused\tphase={phase}\tstatus={code}");}
        code
    };
    let workspace=Workspace::new(root).map_err(|_|DEFERRED)?;
    let variables=environment().map_err(|code|refuse("environment",code))?;
    let home=program.parent().and_then(Path::parent).ok_or(DEFERRED)?;
    let installation=Workspace::new(home).map_err(|_|DEFERRED)?;
    let defaults=read(&installation,"go.env",maximum("defaultFileBytes"),cancelled)?.ok_or(DEFERRED)?;
    let identity=digest(json!({"binding":binding,"defaults":digest(&defaults),"environment":variables,"cc":executable_signature()}).to_string().as_bytes());
    let saved=store.map(|base|path(root,&Path::new(base).join("toolchains").join(format!("go-{identity}.json"))))
        .transpose()?.map(|file|relative(root,&file)).transpose()?;
    let parse=|bytes:&[u8]|->Option<Value>{
        let text=std::str::from_utf8(bytes).ok()?;
        CONFIG.validate_json(text).ok()?;
        serde_json::from_str(text).ok()
    };
    let cached=match &saved{
        Some(name)=>read(&workspace,name,maximum("configurationBytes"),cancelled)?.as_deref().and_then(parse),
        None=>None,
    };
    let (observed,pending)=if let Some(cached)=cached{(cached,None)}else{
        let environment=variables.iter().map(|(key,value)|(key.as_str(),value.as_str())).collect();
        let args=["env","-json","GOOS","GOARCH","CGO_ENABLED"].map(str::to_owned);
        let (success,text)=run(source,&args,&environment,version)?;
        if !success{return Err(DEFERRED);}
        (parse(text.as_bytes()).ok_or_else(||refuse("query-result",DEFERRED))?,saved.map(|name|(name,text.into_bytes())))
    };
    let minor=version.split(' ').nth(2).and_then(|version|version.split('.').nth(1))
        .and_then(|value|value.parse::<u32>().ok()).ok_or(DEFERRED)?;
    let bounds=|name:&str|port()[name].as_u64().unwrap() as usize;
    let limits=GoOverlayLimits{entries:bounds("maximumGoOverlayEntries"),modules:bounds("maximumGoOverlayModules"),
        header:bounds("maximumGoPackageHeaderBytes"),headers:bounds("maximumGoOverlayHeaderBytes"),path_units:256};
    let layout=layout(&workspace,cancelled).map_err(|code|refuse("taxonomy",code))?;
    let (files,replacements)=go_overlay_inventory(source,files,&layout,limits,cancelled).map_err(|code|refuse("source-overlay",code))?;
    let request=json!({"toolchain":version,"context":{"goos":observed["GOOS"],"goarch":observed["GOARCH"],
        "cgo":observed["CGO_ENABLED"]=="1","goMinor":minor,"tags":[]},"replacements":replacements});
    Ok(Context{files,request,pending})
}
