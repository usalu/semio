//! 📡️ Finite request and response for the existing lease report assembler.
use super::{number, report, snapshot, text, POLICY};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::LazyLock;

const CONTRACT: &str = include_str!("🔣️.json");
static PORT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(CONTRACT).unwrap()["definitions"]["Worker"]["const"].clone());
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(CONTRACT).unwrap());

/// 📥️ Reads the same local registry as the reporter and returns the complete observation.
pub fn try_run(arguments: &[std::ffi::OsString], cancelled: &dyn Fn()->bool) -> Option<i32> {
    if arguments.len()!=1||arguments[0]!=text(&PORT["argument"]){return None;}
    let unavailable=number(&PORT["unavailable"]) as i32;
    let env=|name:&str|std::env::var(name).ok();
    if env("SEMIO_LEASE_ORDER_POLICY").is_some_and(|path|!path.is_empty()) || env("SEMIO_LEASE_ORDER").is_some_and(|mode|!matches!(mode.as_str(),""|"off"|"observe"|"enforce")){
        return Some(unavailable);
    }
    let mut payload=String::new();
    let max=number(&PORT["maximumRequestBytes"]);
    if io::stdin().lock().take(max+1).read_to_string(&mut payload).is_err(){return Some(2);}
    if payload.len() as u64>max||VALIDATOR.validate_json(&payload).is_err(){return Some(unavailable);}
    let request:Value=serde_json::from_str(&payload).ok()?;
    let root=snapshot::registry_root(&env);
    let at=number(&request["atMs"]);
    let limit=number(&request["violations"]) as usize;
    let mut reports=Vec::new();
    for directory in super::array(&request["directories"]).iter().map(text) {
        if cancelled(){return Some(130);}
        if !Path::new(directory).is_absolute(){return Some(unavailable);}
        let Some(snapshot)=snapshot::read(&root,directory,&env,at,limit,cancelled) else {return Some(if cancelled(){130}else{unavailable});};
        let Some(row)=report(&snapshot,&POLICY,cancelled)else{return Some(130);};
        reports.push(row);
    }
    let output=if let Some(language)=request["language"].as_str(){
        let mut lines=Vec::new();
        if let Some(admission)=request.get("admission"){if let Some(first)=reports.first_mut(){first["admission"]=admission.clone();}}
        for report in &reports {
            if cancelled(){return Some(130);}
            lines.extend(super::presentation::lines(language,report));
        }
        json!({"version":1,"reports":reports,"lines":lines})
    }else{json!({"version":1,"reports":reports})};
    let output=serde_json::to_string(&output).ok()?;
    if output.len() as u64>=number(&PORT["maximumResponseBytes"]){return Some(unavailable);}
    Some(if writeln!(io::stdout().lock(),"{output}").is_ok(){0}else{1})
}
