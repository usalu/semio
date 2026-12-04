//! 📥️ Validates the bounded wire and physical inputs of an admitted unit plan.

use super::{self as planner,Plan,Source,POLICY,CANCELLED};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::{Component,Path};
use std::sync::LazyLock;

const SCHEMA:&str=include_str!("../../⌨️command/🚏️plan/🔣️.json");
pub static CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("unit plan contract"));
static REQUEST:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(SCHEMA).expect("unit plan request"));

/// 🔌️ The limits and ports of the admitted unit worker.
pub fn port()->&'static Value { &CONTRACT["definitions"]["Worker"]["const"] }

/// ⏳️ The public owner may continue with its complete inventory when the bounded worker defers.
pub fn unavailable()->i32 { port()["unavailable"].as_i64().unwrap() as i32 }

/// 🗂️ Selects language sources with the authored basename policy.
pub fn matches_source(path: &str, language: &str) -> bool {
    let selector=&POLICY["sources"][language];
    let name=path.rsplit('/').next().unwrap();
    selector["names"].as_array().unwrap().iter().any(|value|value==name) ||
        selector["suffixes"].as_array().unwrap().iter().any(|suffix|name.ends_with(suffix.as_str().unwrap())) ||
        selector["foldedSuffixes"].as_array().unwrap().iter().any(|suffix|name.to_lowercase().ends_with(suffix.as_str().unwrap()))
}

fn allowed(path: &str, language: &str) -> bool {
    matches_source(path,language) && !path.contains(['\\','\0',':'])
        && path.split('/').all(|segment|!matches!(segment,""|"."|".."))
        && Path::new(path).components().all(|part|matches!(part,Component::Normal(_)))
}

fn read(root: &Path, path: &str, limit: u64, cancelled: &dyn Fn() -> bool) -> Result<String,i32> {
    let path = root.join(path);
    if path.canonicalize().ok().as_ref()!=Some(&path) || !path.symlink_metadata().is_ok_and(|metadata|metadata.is_file()) {
        return Err(unavailable());
    }
    let mut file = File::open(&path).map_err(|_|unavailable())?;
    let before = file.metadata().map_err(|_|unavailable())?;
    if !before.is_file() || before.len()>limit { return Err(unavailable()); }
    let mut buffer = [0;65536];
    let mut bytes = Vec::new();
    let mut reader = (&mut file).take(limit+1);
    loop {
        if cancelled() { return Err(CANCELLED); }
        let count = reader.read(&mut buffer).map_err(|_|unavailable())?;
        if count==0 { break; }
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() as u64>limit { return Err(unavailable()); }
    }
    let after = file.metadata().map_err(|_|unavailable())?;
    if after.len()!=before.len() || before.modified().ok()!=after.modified().ok() ||
        path.canonicalize().ok().as_ref()!=Some(&path) {
        return Err(unavailable());
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// 🔒️ Plans a physically verified and bounded source inventory.
pub fn plan(root:&Path, paths:Vec<String>, source:Source<'_>, cancelled:&dyn Fn()->bool) -> Result<Plan,i32> {
    let language=source.language();
    let mut seen=HashSet::new();
    for file in &paths {
        if cancelled() { return Err(CANCELLED); }
        if !allowed(file,language) || !seen.insert(file.as_str()) { return Err(unavailable()); }
    }
    if let Source::Go(document)=&source {
        for pair in document["replacements"].as_array().ok_or(2)? {
            if cancelled() { return Err(CANCELLED); }
            let virtual_path=pair[0].as_str().ok_or(2)?;
            let physical_path=pair[1].as_str().ok_or(2)?;
            if !seen.contains(virtual_path) || !allowed(physical_path,language) ||
                !virtual_path.ends_with(".go") || !physical_path.ends_with(".go") { return Err(unavailable()); }
        }
    }
    let maximum_source=port()["maximumSourceBytes"].as_u64().unwrap();
    let mut remaining=port()["maximumTotalSourceBytes"].as_u64().unwrap();
    let depth=port()["maximumItemDepth"].as_u64().unwrap() as usize;
    let read_file=|path: &str|{
        let text=read(&root,path,maximum_source.min(remaining),cancelled)?;
        remaining=remaining.checked_sub(text.len() as u64).ok_or_else(unavailable)?;
        Ok(text)
    };
    super::plan(paths,source,read_file,port()["maximumBytes"].as_u64().unwrap() as usize,depth,cancelled)
}

/// 📜️ Projects a request while the caller retains its cancellation, pipes and resource lease.
pub fn project(root:&Path,request:&str,cancelled:&dyn Fn()->bool) -> Result<String,i32> {
    let maximum=port()["maximumBytes"].as_u64().unwrap();
    if request.len() as u64>maximum { return Err(unavailable()); }
    REQUEST.validate_json(request).map_err(|_|2)?;
    let mut document:Value=serde_json::from_str(request).map_err(|_|2)?;
    let language=document["language"].as_str().unwrap().to_owned();
    let mut files:Vec<_>=document["files"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned).collect();
    if language=="go" && !document["layout"].is_null() {
        for path in &files {
            if cancelled() { return Err(CANCELLED); }
            if !allowed(path,"go") { return Err(unavailable()); }
        }
        let bound=|name:&str|port()[name].as_u64().unwrap() as usize;
        let limits=planner::GoOverlayLimits{entries:bound("maximumGoOverlayEntries"),modules:bound("maximumGoOverlayModules"),
            header:bound("maximumGoPackageHeaderBytes"),headers:bound("maximumGoOverlayHeaderBytes"),
            path_units:CONTRACT["definitions"]["Files"]["items"]["maxLength"].as_u64().unwrap() as usize};
        let (selected,replacements)=planner::go_overlay_inventory(root,files,&document["layout"],limits,cancelled)?;
        if selected.len()>CONTRACT["definitions"]["Files"]["maxItems"].as_u64().unwrap() as usize { return Err(unavailable()); }
        document["replacements"]=replacements;
        files=selected;
    }
    let source=match language.as_str(){
        "tex"=>Source::Tex(document["toolchain"].as_str().ok_or(2)?),
        "dotnet"=>Source::Dotnet(document["toolchain"].as_str().ok_or(2)?),
        "cpp"=>Source::Cpp(&document["project"]),
        "python"=>Source::Python(document["toolchain"].as_str().ok_or(2)?),
        "go"=>Source::Go(&document),
        _=>Source::Wit,
    };
    let plan=plan(root,files,source,cancelled)?;
    let bazel=document["bazelLanguage"].as_str().map(|locale|plan.bazel(document["files"].as_array().unwrap(),locale,
        maximum as usize,port()["maximumBazelVisits"].as_u64().unwrap() as usize,cancelled)).transpose()?;
    let Plan{graph,units,edges,layers,..}=plan;
    let mut bytes=format!(r#"{{"version":1,"graph":{graph},"units":{units},"edges":{edges},"layers":{layers}"#);
    if let Some(bazel)=bazel {
        let rendered=serde_json::to_string(&bazel).map_err(|_|2)?;
        bytes.push_str(r#","bazel":"#);
        bytes.push_str(if bytes.len()+rendered.len()+2<maximum as usize {&rendered} else {"null"});
    }
    bytes.push('}');
    if cancelled() { return Err(CANCELLED); }
    if bytes.len() as u64>=maximum { return Err(unavailable()); }
    Ok(bytes)
}
