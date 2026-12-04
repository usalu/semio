//! 📡️ Finite stdin worker for projections of an already admitted build graph.

use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError};
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};
use std::collections::BTreeMap;
use std::io::{self, BufWriter, Read, Write};
use std::sync::LazyLock;

#[path = "../../../🔧️tools/🐙️semio/🔑️action-key/🦀️.rs"]
mod action_key;

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).unwrap());
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).unwrap());

fn worker() -> &'static Value { &CONTRACT["definitions"]["Worker"]["const"] }

#[derive(Deserialize)]
struct Operation {
    operation: String,
}

/// 🌱️ Enables graph projection workers for this build invocation.
pub fn configure(command: &mut std::process::Command) {
    command.env(worker()["environment"].as_str().unwrap(), "1").env(worker()["unitLayersEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["taskInputsEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["taskSelectionEnvironment"].as_str().unwrap(), "1");
    let catalogue = &CONTRACT["definitions"]["SealedCatalogue"]["const"];
    command.env(catalogue["environment"].as_str().unwrap(), "1")
        .env(catalogue["presentationEnvironment"].as_str().unwrap(), "1");
    action_key::configure(command);
}

fn render_status(error: super::projection::RenderError) -> i32 {
    use super::projection::RenderError;
    match error {
        RenderError::Cancelled => 130,
        RenderError::Limit => worker()["unavailable"].as_i64().unwrap() as i32,
        RenderError::Invalid => 2,
        RenderError::Output => 1,
    }
}

fn stream_graph(contract: &Value, cancelled: &dyn Fn() -> bool) -> i32 {
    let limit = contract["chunkBytes"].as_u64().unwrap() as usize;
    let depth = contract["maxDepth"].as_u64().unwrap() as usize;
    let mut source = io::stdin().lock();
    let mut target = BufWriter::with_capacity(limit, io::stdout().lock());
    if writeln!(target, "{}", contract["ready"].as_str().unwrap()).and_then(|_| target.flush()).is_err() { return 1; }
    let mut writer = super::projection::JsonProjectionWriter::new(&mut target, depth, usize::MAX);
    let mut buffer = vec![0_u8; limit];
    loop {
        let bytes = match source.read(&mut buffer) { Ok(0) => break, Ok(bytes) => bytes, Err(_) => return 2 };
        if let Err(error) = writer.feed(&buffer[..bytes], cancelled) { return render_status(error); }
    }
    if let Err(error) = writer.finish(cancelled) { return render_status(error); }
    if target.write_all(b"\n").and_then(|_| target.flush()).is_ok() { 0 } else { 1 }
}

/// 📥️ Serves a finite projection request without opening the workspace or running a task.
pub fn try_run(args: &[std::ffi::OsString], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if args.len() != 1 { return None; }
    if let Some(status) = action_key::try_run(&args[0], cancelled) { return Some(status); }
    let assembly = &super::projection::assembly::CONTRACT["definitions"]["Policy"]["const"];
    if args[0] == assembly["argument"].as_str().unwrap() {
        let mut output = BufWriter::with_capacity(assembly["chunkBytes"].as_u64().unwrap() as usize, io::stdout().lock());
        if writeln!(output, "{}", assembly["ready"].as_str().unwrap()).and_then(|_| output.flush()).is_err() { return Some(1); }
        let source = io::BufReader::with_capacity(assembly["chunkBytes"].as_u64().unwrap() as usize, io::stdin().lock());
        return Some(super::projection::assembly::reconstruct(source, output, cancelled).err().unwrap_or(0));
    }
    let stream = &CONTRACT["definitions"]["Stream"]["const"];
    if args[0] == stream["argument"].as_str().unwrap() { return Some(stream_graph(stream, cancelled)); }
    let sealed = &CONTRACT["definitions"]["SealedCatalogue"]["const"];
    let catalogue = args[0] == sealed["argument"].as_str().unwrap();
    if !catalogue && args[0] != worker()["argument"].as_str().unwrap() { return None; }
    let maximum = worker()["maximumBytes"].as_u64().unwrap();
    let unavailable = worker()["unavailable"].as_i64().unwrap() as i32;
    let mut source = String::new();
    if io::stdin().lock().take(maximum + 1).read_to_string(&mut source).is_err() { return Some(2); }
    if source.len() as u64 > maximum { return Some(unavailable); }
    if catalogue {
        let result = super::projection::sealed::project(&source, sealed["maximumHeaderBytes"].as_u64().unwrap() as usize, cancelled);
        return Some(match result {
            Ok(catalogue) => write_projection(serde_json::to_vec(&json!({"version":1,"catalogue":catalogue})).unwrap(), maximum, unavailable, cancelled),
            Err(75) => unavailable,
            Err(code) => code,
        });
    }
    let operation = match serde_json::from_str::<Operation>(&source) {
        Ok(request) => request.operation,
        Err(_) => return Some(2),
    };
    let projector = match operation.as_str() {
        "affected-projects" => semio_framework_repo_task_model::affected,
        "task-plan" => semio_framework_repo_task_model::execution,
        _ => return general_projection(&source, &operation, maximum, unavailable, cancelled),
    };
    Some(projector(&source, unavailable, cancelled)
        .map_or_else(|code| code, |bytes| write_projection(bytes, maximum, unavailable, cancelled)))
}

fn general_projection(source: &str, operation: &str, maximum: u64, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if let Err(error) = VALIDATOR.validate_json(source) {
        return Some(if matches!(error, SchemaError::LimitExceeded(_)) { unavailable } else { 2 });
    }
    if matches!(operation, "dry-run" | "declared-inputs" | "task-inputs" | "task-selection") {
        return Some(semio_framework_repo_task_model::project(source, unavailable, cancelled)
            .map_or_else(|code| code, |bytes| write_projection(bytes, maximum, unavailable, cancelled)));
    }
    let request: Value = match serde_json::from_str(source) { Ok(request) => request, Err(_) => return Some(2) };
    let bytes = if request["operation"] == "unit-layers" {
        match super::unit_graph::layers(&request["dependencies"], cancelled) {
            Ok(layers) => serde_json::to_vec(&json!({"version":1,"layers":layers})).unwrap(),
            Err(code) => return Some(code),
        }
    } else if request["operation"] == "single-project" {
        let request: BTreeMap<&str, &RawValue> = match serde_json::from_str(source) {
            Ok(request) => request,
            Err(_) => return Some(2),
        };
        let document = match super::projection::write_project(request["project"], maximum as usize, cancelled) {
            Ok(document) => document,
            Err(error) => return Some(render_status(error)),
        };
        serde_json::to_vec(&json!({"version":1,"document":document})).unwrap()
    } else if request["operation"] == "catalogue" {
        let rows = request["rows"].as_array().unwrap().iter().flat_map(|row| row.as_array().unwrap()).map(|name| name.as_str().unwrap());
        let Some(names) = super::projection::catalogue_names(rows, cancelled) else { return Some(130); };
        serde_json::to_vec(&json!({"version":1,"names":names})).unwrap()
    } else {
        return Some(2);
    };
    Some(write_projection(bytes, maximum, unavailable, cancelled))
}

fn write_projection(bytes: Vec<u8>, maximum: u64, unavailable: i32, cancelled: &dyn Fn() -> bool) -> i32 {
    if cancelled() { return 130; }
    if bytes.len() as u64 > maximum { return unavailable; }
    let mut output = io::stdout().lock();
    if output.write_all(&bytes).and_then(|_| output.write_all(b"\n")).is_ok() { 0 } else { 1 }
}
