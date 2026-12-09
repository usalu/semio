//! 🏃️ Executes a physically scoped WIT spec with its declared dependency receipts.

use semio_framework_filesystem_workspace::{Workspace,ErrorKind};
use semio_framework_repo_library_build_unit_planner::{execute_wit,unit_target_name,POLICY,UNIT_SCHEMA};
use semio_framework_hash::{hex_lower,sha256_hex,Sha256};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,HashSet};
use std::fs::{self,Metadata};
use std::io;
use std::path::{Component,Path,PathBuf};
use std::sync::{atomic::{AtomicU64,Ordering},LazyLock};
use std::time::Instant;

#[path = "../🏃️engine/🦀️.rs"]
pub mod engine;
#[path = "../🐍️python/🏃️execution/🦀️.rs"]
pub mod python;

#[path = "../🐹️go/🏃️execution/🦀️.rs"]
pub mod go;

#[path = "../🛠️cpp/🏃️execution/🦀️.rs"]
pub mod cpp;
#[path = "../📓️tex/🏃️execution/🦀️.rs"]
pub mod tex;
#[path = "../🔷️dotnet/🏃️execution/🦀️.rs"]
pub mod dotnet;
#[path = "../../🧰️tool-registry/⌨️command/📥️capture/🦀️.rs"]
pub mod tool_capture;
#[path = "../../🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs"]
pub mod tool_admission;

const ACTION_UNSUPPORTED:i32=76;
static SERIAL:AtomicU64=AtomicU64::new(0);
enum Mode{Wit,Python,Go,Cpp,Tex,Dotnet}


pub const DEFERRED:i32=75;
pub const CANCELLED:i32=130;
pub const SCHEMA:&str=include_str!("🔣️.json");
static RULES:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("unit action contract"));
static SCHEMAS:LazyLock<[OwnedJsonSchemaValidator;4]>=LazyLock::new(||{
    let document:Value=serde_json::from_str(UNIT_SCHEMA).expect("unit schema");
    ["Unit","InterfaceFile","OutFile","Receipt"].map(|name|OwnedJsonSchemaValidator::compile(
        &json!({"$ref":format!("#/definitions/{name}"),"definitions":document["definitions"]}).to_string()).expect("unit action schema"))
});
static ARTIFACT:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||
    OwnedJsonSchemaValidator::compile(&RULES["definitions"]["Artifact"].to_string()).expect("WIT artifact"));

#[derive(Default)]
pub struct Options<'a>{
    spec:Option<&'a str>,root:Option<&'a str>,out:Option<&'a str>,out_root:Option<&'a str>,
    iface:Option<&'a str>,interfaces:Vec<&'a str>,outputs:Vec<&'a str>,language:Option<&'a str>,
}

/// 🧷️ Selects the public unit action without consuming unrelated operations.
pub fn arguments(args:&[String])->Option<Options<'_>>{
    let mut args=args.iter().map(String::as_str);
    let command=args.next()?;
    if (if command=="build" {args.next()?} else {command})!="units" || args.next()!=Some("exec") {return None;}
    let mut options=Options::default();
    while let Some(word)=args.next(){
        let (key,inline)=word.split_once('=').map_or((word,None),|(key,value)|(key,Some(value)));
        let value=inline.or_else(||args.next()).filter(|value|!value.is_empty()&&!value.starts_with("--"))?;
        match key{
            "--spec" if options.spec.is_none()=>options.spec=Some(value),
            "--root" if options.root.is_none()=>options.root=Some(value),
            "--out" if options.out.is_none()=>options.out=Some(value),
            "--out-root" if options.out_root.is_none()=>options.out_root=Some(value),
            "--iface" if options.iface.is_none()=>options.iface=Some(value),
            "--iface-dep"=>options.interfaces.push(value),
            "--impl-dep"=>options.outputs.push(value),
            "--language" if options.language.is_none()&&matches!(value,"en"|"de")=>options.language=Some(value),
            _=>return None,
        }
    }
    (options.spec.is_some() && (options.out.is_some()^options.out_root.is_some())
        && (options.out_root.is_none() || options.interfaces.is_empty()&&options.outputs.is_empty()&&options.iface.is_none())).then_some(options)
}

/// ⏳️ Returns the authored progress interval for lengthy unit actions.
pub fn progress_milliseconds()->u64{limits("progressMilliseconds") as u64}

fn limits(key:&str)->usize{RULES["definitions"]["Limits"]["const"][key].as_u64().unwrap() as usize}

fn rooted_path(root:&Path,value:&Path)->Result<PathBuf,i32>{
    if let Ok(relative)=value.strip_prefix(root){return Ok(relative.to_path_buf());}
    #[cfg(windows)]
    if let Some(normal)=root.to_str().and_then(|path|path.strip_prefix(r"\\?\")){
        let spelling=normal.strip_prefix(r"UNC\").map_or_else(||normal.to_owned(),|unc|format!(r"\\{unc}"));
        return value.strip_prefix(Path::new(&spelling)).map(Path::to_path_buf).map_err(|_|DEFERRED);
    }
    Err(DEFERRED)
}

fn path(root:&Path,value:&Path)->Result<PathBuf,i32>{
    let relative=if value.is_absolute(){rooted_path(root,value)?}else{value.to_path_buf()};
    if relative.as_os_str().is_empty()||relative.components().any(|part|!matches!(part,Component::CurDir|Component::Normal(_))){return Err(DEFERRED);}
    Ok(root.join(relative))
}

fn metadata(path:&Path)->Result<Option<Metadata>,i32>{
    match path.symlink_metadata(){
        Ok(stat)=>Ok(Some(stat)),
        Err(error) if error.kind()==io::ErrorKind::NotFound=>Ok(None),
        Err(_)=>Err(DEFERRED),
    }
}

fn parents(path:&Path,anchor:&Path)->Result<(),i32>{
    for ancestor in path.ancestors(){
        if !ancestor.starts_with(anchor){return Err(DEFERRED);}
        if let Some(stat)=metadata(ancestor)?{
            if !stat.is_dir()||ancestor.canonicalize().ok().as_deref()!=Some(ancestor){return Err(DEFERRED);}
            return Ok(());
        }
    }
    Err(DEFERRED)
}

fn regular(stat:&Metadata)->bool{
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    #[cfg(unix)]
    if stat.nlink()!=1{return false;}
    stat.is_file()
}

fn relative(root:&Path,path:&Path)->Result<String,i32>{
    path.strip_prefix(root).map_err(|_|DEFERRED)?.components().map(|component|match component {
        Component::Normal(name)=>name.to_str().filter(|name|!name.contains('\\')).ok_or(DEFERRED),
        _=>Err(DEFERRED),
    }).collect::<Result<Vec<_>,_>>().map(|parts|parts.join("/"))
}

struct Inputs<'a>{workspace:Workspace,anchor:&'a Path,remaining:usize,cancelled:&'a dyn Fn()->bool}

impl Inputs<'_>{
    fn bytes(&mut self,path:&Path,maximum:usize)->Result<Option<Vec<u8>>,i32>{
        self.observe(path,maximum,0)
    }

    fn observe(&mut self,path:&Path,maximum:usize,mut retries:u8)->Result<Option<Vec<u8>>,i32>{
        let name=relative(self.anchor,path)?;
        loop {
            let mut output=Vec::new();
            match self.workspace.observe_optional_bytes(&name,maximum.min(self.remaining) as u64,self.cancelled,
                &mut |chunk|output.extend_from_slice(chunk)){
                Ok(found)=>{self.remaining-=output.len();return Ok(found.then_some(output));}
                Err(error) if error.kind==ErrorKind::Cancelled=>return Err(CANCELLED),
                Err(error) if error.kind==ErrorKind::Conflict&&retries>0=>retries-=1,
                Err(_)=>return Err(DEFERRED),
            }
        }
    }

    fn document(&mut self,path:&Path,schema:&OwnedJsonSchemaValidator)->Result<Value,i32>{
        let body=self.bytes(path,limits("maximumDocumentBytes"))?.ok_or(DEFERRED)?;
        let text=std::str::from_utf8(&body).map_err(|_|DEFERRED)?;
        schema.validate_json(text).map_err(|_|DEFERRED)?;
        serde_json::from_str(text).map_err(|_|DEFERRED)
    }
}

fn directory(path:&str)->&str{path.rsplit_once('/').map_or("",|(dir,_)|dir)}

fn texts(value:&Value)->Vec<&str>{value.as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect()}

fn recognized(unit:&Value)->bool{
    if !unit["id"].as_str().is_some_and(|id|id.starts_with("wit:")) || unit["language"]!="wit" || unit["kind"]!="library" || unit["interface"]["kind"]!="wit-world"
        || unit["toolchain"]["id"]!="owned wit parser v1" || unit["outputs"]!=json!(["package.json"]) {return false;}
    let env=&unit["action"]["env"];
    let sources=texts(&unit["sources"]);
    let Some(dir)=env["SEMIO_WIT_DIRECTORY"].as_str() else{return false;};
    !sources.is_empty()&&env.as_object().unwrap().len()==1&&sources.iter().all(|path|path.ends_with(".wit")&&directory(path)==dir)
        && texts(&unit["action"]["argv"]).into_iter().eq(["wit","check"].into_iter().chain(sources))
}

fn sorted(value:&Value)->Vec<&str>{let mut sorted=texts(value);sorted.sort_unstable();sorted}
fn digest(data:&[u8])->String{sha256_hex(data)}
fn hash_product(workspace:&Workspace,path:&str,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let mut hash=Sha256::new();
    workspace.observe_bytes(path,limits("maximumTotalBytes") as u64,cancelled,&mut |part|hash.update(part))
        .map_err(|error|if error.kind==ErrorKind::Cancelled{CANCELLED}else{2})?;
    Ok(hex_lower(&hash.finalize()))
}
fn first_product(root:&Path,output:&str,maximum:u64,cancelled:&dyn Fn()->bool,accept:impl Fn(&Path)->bool)->Result<Option<String>,i32>{
    let mut pending=vec![root.join(output)];
    let mut product:Option<String>=None;
    let mut entries=0;
    while let Some(directory)=pending.pop(){
        let rows=match fs::read_dir(directory){
            Ok(rows)=>rows,
            Err(error) if error.kind()==io::ErrorKind::NotFound=>continue,
            Err(_)=>return Err(2),
        };
        for item in rows{
            if cancelled(){return Err(CANCELLED);}
            entries+=1;
            if entries>maximum{return Err(2);}
            let item=item.map_err(|_|2)?;
            let kind=item.file_type().map_err(|_|2)?;
            let name=item.path();
            if kind.is_dir(){pending.push(name);}
            else if kind.is_file()&&accept(&name){
                let relative=name.strip_prefix(root).map_err(|_|2)?.to_str().ok_or(2)?.replace('\\',"/");
                if product.as_ref().is_none_or(|prior|relative<*prior){product=Some(relative);}
            }
        }
    }
    Ok(product)
}
fn same_path(left:&Path,right:&Path)->bool{
    left.components().eq(right.components())||left.to_string_lossy().eq_ignore_ascii_case(&right.to_string_lossy())
}
fn key(value:Value)->String{digest(value.to_string().as_bytes())}
fn content_key(unit:&Value,sources:Vec<Value>,inputs:Vec<Value>,dependencies:Vec<Value>)->String{
    key(json!({"v":1,"id":unit["id"],"language":unit["language"],"kind":unit["kind"],"toolchain":unit["toolchain"],
        "action":unit["action"],"interface":unit["interface"]["kind"],"outputs":sorted(&unit["outputs"]),
        "sources":sources,"inputs":inputs,"externals":sorted(&unit["externals"]),"dependencies":dependencies}))
}
fn encoded(value:&impl Serialize)->Result<String,i32>{serde_json::to_string(value).map(|body|body+"\n").map_err(|_|2)}

#[derive(Serialize)]
struct Out<'a>{version:u8,unit:&'a str,key:String,ok:bool,diagnostics:&'a str,outputs:String,closure:String}
#[derive(Serialize)]
struct Interface<'a>{version:u8,unit:&'a str,kind:&'a str,interface:String,closure:String,artifact:Option<String>}

struct Scratch(PathBuf);

impl Scratch{
    fn new()->Result<Self,i32>{
        let directory=std::env::temp_dir().canonicalize().map_err(|_|DEFERRED)?;
        let mut builder=fs::DirBuilder::new();
        #[cfg(unix)]{
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        for _ in 0..16{
            let path=directory.join(format!("u{:x}-{:x}",std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed)));
            match builder.create(&path){
                Ok(())=>return Ok(Self(path)),
                Err(error) if error.kind()==io::ErrorKind::AlreadyExists=>continue,
                Err(_)=>return Err(DEFERRED),
            }
        }
        Err(DEFERRED)
    }
}
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

type Sources<'a>=BTreeMap<&'a str,&'a [u8]>;

struct Evaluation{success:bool,diagnostics:String,outputs:String,interface:Option<String>,artifact:Option<String>}

/// 📦️ A completed action ready for publication to its original destinations.
pub struct Action {
    pub message:String,pub diagnostics:String,pub success:bool,
    workspace:Workspace,output:(String,String),interface:Option<(String,String)>,
}

impl Action {
    /// 📬️ Publishes the original unit receipts with anchored replacement.
    pub fn publish(&self,cancelled:&dyn Fn()->bool)->Result<(),i32>{
        let files=std::iter::once(&self.output).chain(self.interface.iter())
            .map(|(name,body)|(name.as_str(),body.as_bytes())).collect::<Vec<_>>();
        self.workspace.publish_artifacts(&files,cancelled).map_err(|error|match error.kind{
            ErrorKind::Cancelled=>CANCELLED,
            _=>2,
        })
    }
}

fn receipts(options:&Options<'_>,files:&mut Inputs<'_>,
    deps:&[&Value])->Result<(BTreeMap<String,Value>,BTreeMap<String,Value>,HashSet<PathBuf>),i32>{
    let mut interfaces=BTreeMap::new();
    let mut outputs=BTreeMap::new();
    let mut inputs=HashSet::new();
    if let Some(base)=options.out_root{
        for dependency in deps{
            let id=dependency["unit"].as_str().unwrap();
            let name=unit_target_name(id).ok_or(ACTION_UNSUPPORTED)?;
            let kind=dependency["use"].as_str().unwrap();
            for (file,destination,schema) in [("iface.json",&mut interfaces,1),("out.json",&mut outputs,2)]{
                if kind!="both"&&kind!=if schema==1{"interface"}else{"implementation"}{continue;}
                let path=path(files.anchor,&Path::new(base).join(&name).join(file))?;
                let value=files.document(&path,&SCHEMAS[schema])?;
                if value["unit"]!=id||schema==2&&value["ok"]!=true{return Err(DEFERRED);}
                destination.insert(id.to_owned(),value);inputs.insert(path);
            }
        }
    }else{
        for (paths,schema,into) in [(&options.interfaces,1,&mut interfaces),(&options.outputs,2,&mut outputs)]{
            for input in paths{
                let path=path(files.anchor,Path::new(input))?;
                let value=files.document(&path,&SCHEMAS[schema])?;
                if schema==2&&value["ok"]!=true{return Err(DEFERRED);}
                if into.insert(value["unit"].as_str().unwrap().to_owned(),value).is_some(){return Err(DEFERRED);}
                inputs.insert(path);
            }
        }
    }
    Ok((interfaces,outputs,inputs))
}

/// 🧰️ Carries the process interfaces for the compilers used by native unit actions.
pub struct Runners<'a>{
    pub python:&'a python::Runner<'a>,
    pub go:&'a go::Runner<'a>,
    pub cpp:&'a cpp::Runner<'a>,
    pub tex:&'a tex::Runner<'a>,
    pub dotnet:&'a dotnet::Runner<'a>,
}

/// 🔐️ Verifies input and output roots and prepares the action receipts before publication.
pub fn prepare(anchor:&Path,options:Options<'_>,language:&str,cancelled:&dyn Fn()->bool,
    progress:&dyn Fn(&str),runners:&Runners<'_>)->Result<Action,i32>{
    let workspace=Workspace::new(anchor).map_err(|_|DEFERRED)?;
    let mut files=Inputs{workspace,anchor,remaining:limits("maximumTotalBytes"),cancelled};
    let spec=path(anchor,Path::new(options.spec.ok_or(DEFERRED)?))?;
    let unit=files.document(&spec,&SCHEMAS[0])?;
    let mode=if python::recognized(&unit){Mode::Python}else if go::recognized(&unit){Mode::Go}else if cpp::recognized(&unit){Mode::Cpp}
        else if tex::recognized(&unit){Mode::Tex}
        else if dotnet::recognized(&unit){Mode::Dotnet}
        else if recognized(&unit){Mode::Wit}else{return Err(DEFERRED);};
    prepare_action(options,files,spec,unit,mode,language,progress,runners)
        .map_err(|code|match code{DEFERRED=>2,ACTION_UNSUPPORTED=>DEFERRED,_=>code})
}

fn prepare_action(options:Options<'_>,mut files:Inputs<'_>,spec:PathBuf,unit:Value,mode:Mode,language:&str,
    progress:&dyn Fn(&str),runners:&Runners<'_>)->Result<Action,i32>{
    let anchor=files.anchor;
    let root=options.root.map_or_else(||Ok(anchor.to_path_buf()),|root|{
        let root=Path::new(root);
        if root.is_absolute()&&rooted_path(anchor,root).is_ok_and(|relative|relative.as_os_str().is_empty()){Ok(anchor.to_path_buf())}
        else{path(anchor,root)}
    })?;
    if !root.is_dir()||root.canonicalize().ok().as_deref()!=Some(root.as_path()){return Err(DEFERRED);}
    let id=unit["id"].as_str().unwrap();
    progress(id);
    let mut deps:Vec<_>=unit["dependencies"].as_array().unwrap().iter().collect();
    deps.sort_by(|left,right|left["unit"].as_str().cmp(&right["unit"].as_str()));
    let (interfaces,outputs,mut inputs)=receipts(&options,&mut files,&deps)?;
    inputs.insert(spec);
    let (out,iface)=if let Some(base)=options.out_root{
        let directory=Path::new(base).join(unit_target_name(id).ok_or(ACTION_UNSUPPORTED)?);
        (path(anchor,&directory.join("out.json"))?,Some(path(anchor,&directory.join("iface.json"))?))
    }else{
        (path(anchor,Path::new(options.out.ok_or(DEFERRED)?))?,options.iface.map(|value|path(anchor,Path::new(value))).transpose()?)
    };
    if iface.as_ref().is_some_and(|iface|same_path(iface,&out))
        || deps.windows(2).any(|pair|pair[0]["unit"]==pair[1]["unit"]) { return Err(DEFERRED); }
    for output in std::iter::once(&out).chain(iface.iter()){
        if inputs.iter().any(|input|same_path(input,output))||metadata(output)?.is_some_and(|stat|!regular(&stat)){return Err(DEFERRED);}
        parents(output.parent().ok_or(DEFERRED)?,anchor)?;
    }
    let mut source_text=BTreeMap::new();
    let mut digest_rows=|field:&str|->Result<Vec<Value>,i32>{
        let mut rows=Vec::new();
        for input in sorted(&unit[field]){
            let input_path=path(&root,Path::new(input))?;
            if same_path(&input_path,&out)||iface.as_ref().is_some_and(|iface|same_path(iface,&input_path)){return Err(DEFERRED);}
            let body=files.bytes(&input_path,limits("maximumSourceBytes"))?;
            let digest=body.as_ref().map_or_else(||"absent".into(),|bytes|digest(bytes));
            if field=="sources"{
                if source_text.insert(input.to_owned(),body.ok_or(DEFERRED)?).is_some(){return Err(DEFERRED);}
            }else if matches!(mode,Mode::Cpp|Mode::Tex|Mode::Dotnet){
                if let Some(body)=body{source_text.entry(input.to_owned()).or_insert(body);}
            }
            rows.push(json!([input,digest]));
        }
        Ok(rows)
    };
    let source_keys=digest_rows("sources")?;
    let input_keys=digest_rows("inputs")?;

    let mut keys=Vec::new();
    let mut iface_deps=Vec::new();
    let mut impl_deps=Vec::new();
    let mut artifacts=BTreeMap::new();
    for dependency in deps{
        let id=dependency["unit"].as_str().unwrap();
        let kind=dependency["use"].as_str().unwrap();
        let face=match kind{
            "interface"|"both"=>{
                let face=interfaces.get(id).ok_or(DEFERRED)?;
                let closure=face["closure"].as_str().unwrap();
                iface_deps.push(json!([id,closure]));
                if matches!(mode,Mode::Tex){
                    if face["kind"]!="tex-aux"{return Err(DEFERRED);}
                    let text=face["artifact"].as_str().ok_or(DEFERRED)?;
                    artifacts.insert(id,tex::artifact(id,text,files.cancelled).map_err(|code|if code==ACTION_UNSUPPORTED{DEFERRED}else{code})?);
                }else if let Some(artifact)=face["artifact"].as_str(){
                    if !artifact.is_empty(){
                        let value=if matches!(mode,Mode::Python|Mode::Go){
                            let kind=if matches!(mode,Mode::Python){"python-api"}else{"go-export-data"};
                            if face["kind"]!=kind{return Err(DEFERRED);}
                            Value::String(artifact.into())
                        }else if matches!(mode,Mode::Cpp){
                            if face["kind"]!="cpp-public-headers"{return Err(DEFERRED);}
                            cpp::artifact(artifact)?
                        }else{
                            ARTIFACT.validate_json(artifact).map_err(|_|DEFERRED)?;
                            let value:Value=serde_json::from_str(artifact).map_err(|_|DEFERRED)?;
                            if !value["package"].is_string(){return Err(DEFERRED);}
                            value
                        };
                        artifacts.insert(id,value);
                    }else if !matches!(mode,Mode::Wit){return Err(ACTION_UNSUPPORTED);}
                }else if !matches!(mode,Mode::Wit){
                    return Err(ACTION_UNSUPPORTED);
                }
                closure
            }
            _=>"",
        };
        let implementation=match kind{
            "implementation"|"both"=>{
                let closure=outputs.get(id).ok_or(DEFERRED)?["closure"].as_str().unwrap();
                impl_deps.push(json!([id,closure]));
                closure
            }
            _=>"",
        };
        let closure=match kind{
            "both"=>format!("{face}|{implementation}"),
            "interface"=>face.into(),
            "implementation"=>implementation.into(),
            "declared"=>String::new(),
            _=>return Err(DEFERRED),
        };
        keys.push(json!([id,kind,closure]));
    }
    let content_key=content_key(&unit,source_keys,input_keys,keys);
    let artifacts=unit["dependencies"].as_array().unwrap().iter()
        .filter_map(|dependency|artifacts.remove(dependency["unit"].as_str().unwrap())).collect::<Vec<_>>();
    let began=Instant::now();
    let evaluation=if matches!(mode,Mode::Python){
        let sources=source_text.iter().map(|(name,body)|(name.as_str(),body.as_slice())).collect();
        python::execute(&unit,&sources,&artifacts,runners.python,files.cancelled)
            .map_err(|code|if code==DEFERRED{ACTION_UNSUPPORTED}else{code})?
    }else if matches!(mode,Mode::Go){
        let sources=source_text.iter().map(|(name,body)|(name.as_str(),body.as_slice())).collect();
        go::execute(&unit,&sources,&artifacts,runners.go,files.cancelled)?
    }else if matches!(mode,Mode::Cpp){
        let sources=source_text.iter().map(|(name,body)|(name.as_str(),body.as_slice())).collect();
        cpp::execute(&root,&unit,&sources,&artifacts,runners.cpp,files.cancelled).map_err(|code|if code==DEFERRED{ACTION_UNSUPPORTED}else{code})?
    }else if matches!(mode,Mode::Tex){
        let sources=source_text.iter().map(|(name,body)|(name.as_str(),body.as_slice())).collect();
        tex::execute(&unit,&sources,&artifacts,runners.tex,files.cancelled)?
    }else if matches!(mode,Mode::Dotnet){
        let sources=source_text.iter().map(|(name,body)|(name.as_str(),body.as_slice())).collect();
        dotnet::execute(&unit,&sources,runners.dotnet,files.cancelled)?
    }else{
        let sources=texts(&unit["sources"]).into_iter().map(|input|String::from_utf8_lossy(&source_text[input]).into_owned())
            .collect::<Vec<_>>();
        let (text,artifact,diagnostics)=execute_wit(&sources,&artifacts,&RULES["definitions"]["Limits"]["const"],files.cancelled)?;
        Evaluation{success:diagnostics.is_empty(),diagnostics,outputs:digest(text.as_bytes()),
            interface:Some(digest(format!("polyglot-wit-world-v1\n{text}").as_bytes())),artifact:Some(artifact)}
    };
    let Evaluation{success,diagnostics,outputs,interface,artifact}=evaluation;
    let output=encoded(&Out{version:1,unit:id,key:content_key,ok:success,diagnostics:&diagnostics,
        closure:key(json!({"o":outputs,"d":impl_deps})),outputs})?;
    if POLICY["interfaceKinds"][unit["interface"]["kind"].as_str().unwrap_or_default()]["closure"]=="direct"{iface_deps.clear();}
    let face=iface.zip(interface).map(|(path,face)|Ok::<_,i32>((relative(anchor,&path)?,encoded(&Interface{
        version:1,unit:id,kind:unit["interface"]["kind"].as_str().unwrap(),closure:key(json!({"i":face,"d":iface_deps})),
        interface:face,artifact})?))).transpose()?;
    if output.len()>limits("maximumDocumentBytes")||face.as_ref().is_some_and(|(_,text)|text.len()>limits("maximumDocumentBytes")){return Err(DEFERRED);}
    let name=if success{"ran"}else{"failed"};
    let message=POLICY["messages"]["texts"][name][language].as_str().ok_or(DEFERRED)?.replace("{unit}",id)
        .replace("{milliseconds}",&((began.elapsed().as_secs_f64()*1000.).round() as u64).to_string());
    Ok(Action{workspace:files.workspace,message,diagnostics,success,output:(relative(anchor,&out)?,output),interface:face})
}
