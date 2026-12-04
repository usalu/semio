//! ⚒️ Executes admitted C and C++ source units through registered compiler tools.

use super::{digest,hash_product,limits,texts,Evaluation,Scratch,Sources,Workspace,ACTION_UNSUPPORTED,CANCELLED};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json,Value};
use std::borrow::Cow;
use std::collections::{BTreeMap,BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Component,Path};
use std::sync::LazyLock;

#[path="🧾️surface/🦀️.rs"]
mod surface;

pub const SCHEMA:&str=include_str!("🔣️.json");
static SCHEMAS:LazyLock<[OwnedJsonSchemaValidator;2]>=LazyLock::new(||{
    let root:Value=serde_json::from_str(SCHEMA).expect("C++ action schema");
    ["Plan","Artifact"].map(|name|OwnedJsonSchemaValidator::compile(
        &json!({"$ref":format!("#/definitions/{name}"),"definitions":root["definitions"]}).to_string()).expect("C++ action definition"))
});

pub type Runner<'a>=dyn Fn(&Path,&str,&[String],&str)->Result<(bool,String),i32>+Sync+'a;

pub(super) fn recognized(unit:&Value)->bool{
    unit["language"]=="cpp"
        &&unit["action"]["env"].as_object().is_some_and(|env|env.keys().all(|name|matches!(name.as_str(),"SEMIO_CPP_PLAN"|"SEMIO_BAZEL_INPUTS")))
        &&unit["action"]["env"]["SEMIO_CPP_PLAN"].as_str().is_some_and(|text|SCHEMAS[0].validate_json(text).is_ok())
}

pub(super) fn artifact(text:&str)->Result<Value,i32>{
    SCHEMAS[1].validate_json(text).map_err(|_|ACTION_UNSUPPORTED)?;
    let value:Value=serde_json::from_str(text).map_err(|_|ACTION_UNSUPPORTED)?;
    for path in value["headers"].as_object().unwrap().keys(){validate_path(path,false)?;}
    for path in texts(&value["includeDirectories"]){validate_path(path,true)?;}
    Ok(value)
}

fn validate_path(path:&str,root_allowed:bool)->Result<&str,i32>{
    if path=="."&&root_allowed{return Ok(path);}
    if path.is_empty()||path.contains(['\\',':','\0'])||path.starts_with('-')||!Path::new(path).components().all(|part|matches!(part,Component::Normal(_)))
        ||path.split('/').any(|part|part.is_empty()||part=="."){return Err(ACTION_UNSUPPORTED);}
    Ok(path)
}

fn extension(name:&str)->String{Path::new(name).extension().and_then(|part|part.to_str()).unwrap_or_default().to_ascii_lowercase()}
fn header(name:&str)->bool{matches!(extension(name).as_str(),"h"|"hh"|"hpp"|"hxx"|"h++"|"inl"|"ipp"|"tpp")}
fn source(name:&str)->bool{matches!(extension(name).as_str(),"c"|"cc"|"cpp"|"cxx"|"c++"|"m"|"mm")}
fn plusplus(name:&str)->bool{!matches!(extension(name).as_str(),"c"|"m")}

fn c_probe<'a>(compiler:&str,version:&'a str)->Cow<'a,str>{
    match version.split_once(' '){
        Some(("c++"|"g++",rest)) if matches!(compiler,"cc"|"gcc")=>format!("{compiler} {rest}").into(),
        _=>version.into(),
    }
}

fn failure(diagnostics:String)->Evaluation{
    Evaluation{success:false,outputs:digest(format!("failed:{diagnostics}").as_bytes()),diagnostics:diagnostics.trim().into(),interface:None,artifact:None}
}

pub(super) fn execute(root:&Path,unit:&Value,sources:&Sources<'_>,artifacts:&[Value],runner:&Runner<'_>,cancelled:&dyn Fn()->bool)->Result<Evaluation,i32>{
    let plan:Value=serde_json::from_str(unit["action"]["env"]["SEMIO_CPP_PLAN"].as_str().ok_or(ACTION_UNSUPPORTED)?).map_err(|_|ACTION_UNSUPPORTED)?;
    let output=unit["outputs"].as_array().and_then(|rows|{(rows.len()==1).then(||rows[0].as_str()).flatten()}).ok_or(ACTION_UNSUPPORTED)?;
    if output.contains('/')||unit["toolchain"]["parts"].as_array().is_none_or(|rows|!rows.is_empty()){return Err(ACTION_UNSUPPORTED);}
    validate_path(output,false)?;
    let compiler=plan["compiler"].as_str().unwrap();
    let c_compiler=plan["cCompiler"].as_str().unwrap();
    let driver_version=unit["toolchain"]["id"].as_str().ok_or(ACTION_UNSUPPORTED)?;
    let c_version=c_probe(c_compiler,driver_version);
    let executable=plan["kind"]=="executable";
    let scratch=Scratch::new()?;
    let workspace=Workspace::new(&scratch.0).map_err(|_|2)?;
    let mut own_headers=BTreeMap::new();
    let mut include_directories=Vec::new();
    let mut seen_includes=BTreeSet::new();
    let mut headers=BTreeMap::new();
    let from_artifacts=!artifacts.is_empty();
    for artifact in artifacts{
        for (path,text) in artifact["headers"].as_object().ok_or(ACTION_UNSUPPORTED)?{
            validate_path(path,false)?;
            headers.insert(path.to_owned(),text.as_str().ok_or(ACTION_UNSUPPORTED)?.to_owned());
        }
        for dir in texts(&artifact["includeDirectories"]){
            if seen_includes.insert(dir){include_directories.push(dir);}
        }
    }
    let mut filenames=sources.keys().copied().collect::<Vec<_>>();
    filenames.sort_unstable();
    let mut staged=Vec::new();
    for name in filenames{
        validate_path(name,false)?;
        staged.push((format!("src/{name}"),sources[name]));
        if header(name)&&unit["sources"].as_array().unwrap().iter().any(|row|row==name){
            own_headers.insert(name.to_owned(),surface::normalize(std::str::from_utf8(sources[name]).map_err(|_|ACTION_UNSUPPORTED)?,cancelled)?);
        }
    }
    staged.extend(headers.iter().map(|(name,text)|(format!("deps/{name}"),text.as_bytes())));
    for (name,body) in staged{
        if cancelled(){return Err(CANCELLED);}
        let target=scratch.0.join(name);
        if target.as_os_str().len()>256{return Err(ACTION_UNSUPPORTED);}
        fs::create_dir_all(target.parent().unwrap()).map_err(|_|2)?;
        let mut file=fs::OpenOptions::new().create_new(true).write(true).open(target).map_err(|_|2)?;
        for chunk in body.chunks(64*1024){if cancelled(){return Err(CANCELLED);}file.write_all(chunk).map_err(|_|2)?;}
    }
    let work=scratch.0.join("src");
    if !work.is_dir(){fs::create_dir(&work).map_err(|_|2)?;}
    let mut includes=Vec::new();
    for dir in texts(&plan["includeDirectories"]){includes.push(format!("-I{}",work.join(validate_path(dir,true)?).display()));}
    if from_artifacts{
        for dir in &include_directories{includes.push(format!("-I{}",scratch.0.join("deps").join(validate_path(dir,true)?).display()));}
    }else{
        for dir in texts(&plan["dependencyIncludeDirectories"]){includes.push(format!("-I{}",work.join(validate_path(dir,true)?).display()));}
    }
    let mut compile=plan["sources"].as_array().unwrap().iter().map(|row|row["path"].as_str().unwrap()).collect::<Vec<_>>();
    if executable{compile.extend(texts(&plan["dependencySources"]).into_iter().filter(|name|source(name)));}
    let max_objects=limits("maximumTokenCount");
    if compile.len()>max_objects||compile.iter().any(|name|!source(name)||!sources.contains_key(name)){return Err(ACTION_UNSUPPORTED);}
    let flags=texts(&plan["flags"]);
    let defines=texts(&plan["defines"]).into_iter().map(|row|format!("-D{row}")).collect::<Vec<_>>();
    let mut objects=Vec::new();
    let mut digests=Vec::new();
    for (index,name) in compile.into_iter().enumerate(){
        if cancelled(){return Err(CANCELLED);}
        let object=format!("{index:04}.o");
        let plus=plusplus(name);
        let mut args=vec!["-c".into()];
        args.extend(flags.iter().filter(|flag|**flag!="-c"&&!flag.starts_with("-o")&&(!flag.starts_with("-std=")||flag.contains("++")==plus)).map(|flag|(*flag).to_owned()));
        args.push(format!("-ffile-prefix-map={}={}",work.display(),root.display()));
        args.push(format!("-ffile-prefix-map={}={}",scratch.0.join("deps").display(),root.display()));
        args.extend(defines.iter().chain(&includes).cloned());
        args.extend(["-o".into(),scratch.0.join(&object).to_string_lossy().into_owned(),name.to_owned()]);
        let (program,version)=if plus{(compiler,driver_version)}else{(c_compiler,c_version.as_ref())};
        let (ok,text)=runner(&work,program,&args,version)?;
        if !ok{return Ok(failure(text));}
        if !executable{digests.push(hash_product(&workspace,&object,cancelled)?);}
        objects.push(scratch.0.join(&object).to_string_lossy().into_owned());
    }
    if cancelled(){return Err(CANCELLED);}
    let output_path=scratch.0.join(output).to_string_lossy().into_owned();
    let outputs=if executable{
        objects.extend(["-o".into(),output_path]);
        let (ok,text)=runner(&work,compiler,&objects,driver_version)?;
        if !ok{return Ok(failure(text));}
        hash_product(&workspace,output,cancelled)?
    }else{
        if !objects.is_empty(){
            let (archive,mut args)=if cfg!(target_os="macos") {("libtool",vec!["-static".into(),"-D".into(),"-o".into(),output_path])}
                else {("ar",vec!["rcsD".into(),output_path])};
            args.extend(objects);
            let (ok,text)=runner(&work,archive,&args,"")?;
            if !ok{return Ok(failure(text));}
        }
        digest(digests.join("\n").as_bytes())
    };
    if unit["interface"].is_null(){return Ok(Evaluation{success:true,diagnostics:String::new(),outputs,interface:None,artifact:None});}
    let mut rows=Vec::new();
    for (header,text) in &own_headers{
        if cancelled(){return Err(CANCELLED);}
        rows.push(format!("{header}\0{}",digest(surface::normalize(text,cancelled)?.as_bytes())));
    }
    headers.extend(own_headers);
    seen_includes.extend(texts(&plan["publicIncludeDirectories"]));
    for dir in &seen_includes{validate_path(dir,true)?;}
    let artifact=format!("{{\"headers\":{},\"includeDirectories\":{}}}",json!(headers),json!(seen_includes));
    Ok(Evaluation{success:true,diagnostics:String::new(),outputs,interface:Some(digest(rows.join("\n").as_bytes())),artifact:Some(artifact)})
}
