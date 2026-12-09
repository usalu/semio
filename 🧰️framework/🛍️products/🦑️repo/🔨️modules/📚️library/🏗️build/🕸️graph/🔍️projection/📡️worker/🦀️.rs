//! 📡️ Finite stdin worker for projections of an already admitted build graph.

use semio_framework_process_stdio::{WorkerInput, WorkerOutput};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError};
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};
use semio_framework_repo_graph_generation_reader::worker as current;
use semio_framework_repo_graph_snapshot_records::inputs as pinned;
use std::io::{self, BufRead, BufWriter, Write};

use std::sync::LazyLock;

#[path = "../../../🔧️tools/🐙️semio/🔑️action-key/🦀️.rs"]
mod action_key;

#[path = "../../../🔧️tools/🐙️semio/📥️cache-inputs/🔍️selection/🦀️.rs"]
mod cache_selection;

#[path = "../../📥️inference/🪪️authored/🦀️.rs"]
mod authored;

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
    current::configure(command);
    pinned::configure(command);
    command.env(crate::resident_inputs::transport().0,"1");
    command.env(worker()["environment"].as_str().unwrap(), "1").env(worker()["unitLayersEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["execArgvEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["execPlanEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["taskInputsEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["taskSelectionEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["taskExecutionEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["runArgvEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["resetPlanEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["productsResetEnvironment"].as_str().unwrap(), "1");
    #[cfg(target_os = "macos")]
    command.env(worker()["productsRetireEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["affectedGitQueryEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["affectedArgvEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["runManyArgvEnvironment"].as_str().unwrap(), "1");
    command.env(worker()["projectSelectionEnvironment"].as_str().unwrap(), "1");
    let catalogue = &CONTRACT["definitions"]["SealedCatalogue"]["const"];
    command.env(catalogue["environment"].as_str().unwrap(), "1")
        .env(catalogue["presentationEnvironment"].as_str().unwrap(), "1");
    action_key::configure(command);
    cache_selection::configure(command);
    authored::configure(command);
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
    let Ok(mut source) = WorkerInput::stdin(limit, cancelled) else { return 1; };
    let Ok(sink) = WorkerOutput::stdout(cancelled) else { return 1; };
    let mut target = BufWriter::with_capacity(limit, sink);
    if writeln!(target, "{}", contract["ready"].as_str().unwrap()).and_then(|_| target.flush()).is_err() { return if cancelled() { 130 } else { 1 }; }
    let mut writer = super::projection::JsonProjectionWriter::new(&mut target, depth, usize::MAX);
    loop {
        let chunk = match source.fill_buf() {
            Ok([]) => break,
            Ok(chunk) => chunk,
            Err(_) if cancelled() => return 130,
            Err(_) => return 2,
        };
        if let Err(error) = writer.feed(chunk, cancelled) { return render_status(error); }
        let length = chunk.len();
        source.consume(length);
    }
    if let Err(error) = writer.finish(cancelled) { return render_status(error); }
    if target.write_all(b"\n").and_then(|_| target.flush()).is_ok() { 0 } else { 1 }
}

/// 📥️ Serves a finite projection request without opening the workspace or running a task.
pub fn try_run(args: &[std::ffi::OsString], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if args.len() != 1 { return None; }
    if let Some(status) = current::try_run(&args[0], cancelled) { return Some(status); }
    if let Some(status) = pinned::try_run(&args[0], cancelled) { return Some(status); }
    if let Some(status) = action_key::try_run(&args[0], cancelled) { return Some(status); }
    if let Some(status) = cache_selection::try_run(&args[0], cancelled) { return Some(status); }
    if let Some(status) = authored::try_run(&args[0], cancelled) { return Some(status); }
    let assembly = &super::projection::assembly::CONTRACT["definitions"]["Policy"]["const"];
    let scoped = args[0] == assembly["projectArgument"].as_str().unwrap();
    if scoped || args[0] == assembly["argument"].as_str().unwrap() {
        let Ok(sink) = WorkerOutput::stdout(cancelled) else { return Some(1); };
        let mut output = BufWriter::with_capacity(assembly["chunkBytes"].as_u64().unwrap() as usize, sink);
        let ready = assembly[if scoped { "projectReady" } else { "ready" }].as_str().unwrap();
        if writeln!(output, "{ready}").and_then(|_| output.flush()).is_err() { return Some(if cancelled() { 130 } else { 1 }); }
        let Ok(source) = WorkerInput::stdin(assembly["chunkBytes"].as_u64().unwrap() as usize, cancelled) else { return Some(1); };
        let status = super::projection::assembly::reconstruct(source, output, scoped, cancelled).err().unwrap_or(0);
        return Some(if cancelled() { 130 } else { status });
    }
    let stream = &CONTRACT["definitions"]["Stream"]["const"];
    if args[0] == stream["argument"].as_str().unwrap() {
        let status = stream_graph(stream, cancelled);
        return Some(if cancelled() { 130 } else { status });
    }
    let sealed = &CONTRACT["definitions"]["SealedCatalogue"]["const"];
    let catalogue = args[0] == sealed["argument"].as_str().unwrap();
    if !catalogue && args[0] != worker()["argument"].as_str().unwrap() { return None; }
    let maximum = worker()["maximumBytes"].as_u64().unwrap();
    let unavailable = worker()["unavailable"].as_i64().unwrap() as i32;
    let duration = std::time::Duration::from_millis(worker()["maximumInputMilliseconds"].as_u64().unwrap());
    let bytes = match semio_framework_process_stdio::read_stdin_prefix(maximum + 1, duration, cancelled) {
        Ok(bytes) => bytes,
        Err(error) => return Some(match error.kind() {
            io::ErrorKind::Interrupted => 130,
            io::ErrorKind::TimedOut => unavailable,
            _ => 2,
        }),
    };
    if bytes.len() as u64 > maximum { return Some(unavailable); }
    let Ok(source) = String::from_utf8(bytes) else { return Some(2); };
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
    if operation == crate::resident_inputs::transport().1 {
        return Some(crate::resident_inputs::project_request(&source,cancelled)
            .map_or_else(|code|code,|bytes|write_projection(bytes,maximum,unavailable,cancelled)));
    }
    let projector = match operation.as_str() {
        "reset-plan" => semio_framework_repo_graph_generation_reader::project_reset,
        "semio-products-reset-plan" => semio_framework_repo_task_model::products_reset::project,
        #[cfg(target_os = "macos")]
        "semio-products-retire-files" => semio_framework_repo_cache_custody::retire_products_files,
        "affected-projects" => semio_framework_repo_task_model::affected,
        "task-plan" | "task-execution-plan" => semio_framework_repo_task_model::execution,
        _ => return general_projection(&source, &operation, maximum, unavailable, cancelled),
    };
    Some(projector(&source, unavailable, cancelled)
        .map_or_else(|code| code, |bytes| write_projection(bytes, maximum, unavailable, cancelled)))
}

fn general_projection(source: &str, operation: &str, maximum: u64, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if let Err(error) = VALIDATOR.validate_document_observing(source, &Default::default(), cancelled) {
        return Some(match error {
            SchemaError::Cancelled => 130,
            SchemaError::LimitExceeded(_) => unavailable,
            _ => 2,
        });
    }
    if matches!(operation, "exec-plan" | "exec-argv" | "affected-git-query" | "dry-run" | "declared-inputs" | "task-inputs" | "task-selection") {
        return Some(semio_framework_repo_task_model::project(source, unavailable, cancelled)
            .map_or_else(|code| code, |bytes| write_projection(bytes, maximum, unavailable, cancelled)));
    }
    if matches!(operation, "single-project" | "select-project") {
        let project = match select_project(source, operation == "select-project") {
            Ok(project) => project,
            Err(code) => return Some(code),
        };
        let document = match project.map(|project| super::projection::write_project(project, maximum as usize, cancelled)).transpose() {
            Ok(document) => document,
            Err(error) => return Some(render_status(error)),
        };
        let bytes = serde_json::to_vec(&json!({"version":1,"document":document})).unwrap();
        return Some(write_projection(bytes, maximum, unavailable, cancelled));
    }
    let request: Value = match serde_json::from_str(source) { Ok(request) => request, Err(_) => return Some(2) };
    let bytes = if operation == "unit-layers" {
        match super::unit_graph::layers(&request["dependencies"], cancelled) {
            Ok(layers) => serde_json::to_vec(&json!({"version":1,"layers":layers})).unwrap(),
            Err(code) => return Some(code),
        }
    } else if operation == "catalogue" {
        let rows = request["rows"].as_array().unwrap().iter().flat_map(|row| row.as_array().unwrap()).map(|name| name.as_str().unwrap());
        let Some(names) = super::projection::catalogue_names(rows, cancelled) else { return Some(130); };
        serde_json::to_vec(&json!({"version":1,"names":names})).unwrap()
    } else {
        return Some(2);
    };
    Some(write_projection(bytes, maximum, unavailable, cancelled))
}

fn select_project(source: &str, named: bool) -> Result<Option<&RawValue>, i32> {
    #[derive(Deserialize)]
    struct Single<'a> { #[serde(borrow)] project: &'a RawValue }
    #[derive(Deserialize)]
    struct Named<'a> {
        name: String,
        #[serde(borrow)]
        projects: std::collections::BTreeMap<String, &'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Identity { name: String }
    if !named { return serde_json::from_str::<Single<'_>>(source).map(|row| Some(row.project)).map_err(|_| 2); }
    let Named { name, projects } = serde_json::from_str(source).map_err(|_| 2)?;
    let Some(project) = projects.get(&name).copied() else { return Ok(None); };
    if serde_json::from_str::<Identity>(project.get()).map_err(|_| 2)?.name != name { return Err(2); }
    Ok(Some(project))
}

fn write_projection(mut bytes: Vec<u8>, maximum: u64, unavailable: i32, cancelled: &dyn Fn() -> bool) -> i32 {
    if cancelled() { return 130; }
    if bytes.len() as u64 > maximum { return unavailable; }
    bytes.push(b'\n');
    let written = WorkerOutput::stdout(cancelled).and_then(|output| output.send(bytes));
    if cancelled() { 130 } else if written.is_ok() { 0 } else { 1 }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
