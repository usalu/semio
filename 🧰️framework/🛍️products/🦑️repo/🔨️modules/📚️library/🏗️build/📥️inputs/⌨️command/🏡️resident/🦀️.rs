//! 🛰️ Projects Inputs from the exact selected Graph returned by its resident plan owner.

use crate::TaskInputSelection;
use semio_framework_hash::{hex_lower,Sha256};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::Deserialize;
use serde_json::{value::RawValue,Value};
use std::{borrow::Cow,collections::{BTreeSet,HashSet},sync::LazyLock};

pub const CONTRACT:&str=include_str!("🧬️schema/🔣️.json");
static SCHEMA:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(CONTRACT).expect("resident slice contract"));

static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(CONTRACT).expect("resident slice policy"));

pub(crate) fn transport() -> (&'static str,&'static str) {
    let worker=&POLICY["definitions"]["Worker"]["const"];
    (worker["environment"].as_str().unwrap(),worker["operation"].as_str().unwrap())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request<'a> {
    version:u32,
    #[serde(borrow)]
    operation:Cow<'a,str>,
    #[serde(borrow)]
    target:Cow<'a,str>,
    #[serde(borrow)]
    hash:Cow<'a,str>,
    size:u64,
    #[serde(borrow)]
    slice:&'a RawValue,
}

pub(crate) fn project_request(source:&str, cancelled:&dyn Fn()->bool) -> Result<Vec<u8>,i32> {
    if cancelled(){return Err(130);}
    let request:Request<'_>=serde_json::from_str(source).map_err(|_|75)?;
    if request.version!=1 || request.operation!=transport().1 {return Err(75);}
    let task=TaskInputSelection::parse(&request.target).ok_or(75)?;
    project(request.slice.get().as_bytes(),&request.hash,request.size,&task,cancelled)
}

#[derive(Deserialize)]
struct Slice {
    graph:Value,
}

/// 🔏️ Validates the exact bytes under their authenticated reference and projects the requested task.
pub fn project(source:&[u8], expected_hash:&str, expected_size:u64, task:&TaskInputSelection<'_>, cancelled:&dyn Fn()->bool) -> Result<Vec<u8>,i32> {
    if cancelled(){return Err(130);}
    if expected_size==0 || expected_size>TaskInputSelection::maximum_bytes() || source.len() as u64!=expected_size {return Err(75);}
    let mut digest=Sha256::new();
    for bytes in source.chunks(32*1024) {
        if cancelled(){return Err(130);}
        digest.update(bytes);
    }
    if hex_lower(&digest.finalize())!=expected_hash {return Err(75);}
    let source=std::str::from_utf8(source).map_err(|_|75)?;
    let (slice_document,_)=SCHEMA.validate_document_observing(source,&Default::default(),cancelled)
        .map_err(|error|if matches!(error,semio_framework_schema_validator::SchemaError::Cancelled){130}else{75})?;
    let graph=&slice_document["graph"];
    crate::authority::validate_ordered_graph(graph,cancelled)?;
    let projects=graph["projects"].as_object().ok_or(75)?;
    let external = graph["externalNodes"].as_object();
    let mut endpoints = HashSet::with_capacity(projects.len() + external.map_or(0, |nodes| nodes.len()));
    if let Some(external) = external {
        for (name, _) in external.iter() {
            if cancelled() { return Err(130); }
            endpoints.insert(name);
        }
    }
    let mut project_order=Vec::new();
    let mut target_order=Vec::new();
    let mut roots=BTreeSet::new();
    let mut targets=BTreeSet::new();
    for (name,row) in projects.iter() {
        if cancelled(){return Err(130);}
        if row["name"]!=name || !roots.insert(row["root"].as_str().ok_or(75)?) {return Err(75);}
        endpoints.insert(name);
        project_order.push(name);
        for (target,_) in row["targets"].as_object().ok_or(75)?.iter() {
            if targets.insert(target){target_order.push(target);}
        }
    }
    for edge in graph["dependencies"].as_array().ok_or(75)? {
        if cancelled(){return Err(130);}
        for field in ["source","target"] {
            let name=edge[field].as_str().ok_or(75)?;
            if !endpoints.contains(name){return Err(75);}
        }
    }
    let slice:Slice=serde_json::from_str(source).map_err(|_|75)?;
    let response=task.project_admitted_graph(&slice.graph,&project_order,&target_order,cancelled)?;
    if response.len() as u64>=TaskInputSelection::maximum_output_bytes(){return Err(75);}
    Ok(response)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
