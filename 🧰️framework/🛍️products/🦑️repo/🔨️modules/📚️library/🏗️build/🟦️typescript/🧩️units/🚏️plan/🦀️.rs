//! 📡️ The pure projection worker for one compiler-resolved TypeScript program.

use crate::repo_cli::script_runtime;
use semio_framework_repo_library_build_unit_planner::typescript;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator,SchemaError,ValidationControl};
use serde_json::Value;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("TypeScript unit plan transport"));
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("TypeScript unit plan request"));
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("TypeScript unit plan policy"));

fn port() -> &'static Value { &CONTRACT["definitions"]["Worker"]["const"] }

/// 🔑️ Binds the exact native script launcher to the pure TypeScript projection.
pub(crate) fn configure(command: &mut Command, executable: &Path) {
    command.env(port()["environment"].as_str().unwrap(), executable);
}

fn run(cancelled: &dyn Fn()->bool) -> Result<(),i32> {
    let bound=port()["maximumBytes"].as_u64().unwrap() as usize;
    let unavailable=port()["unavailable"].as_i64().unwrap() as i32;
    let mut request=String::new();
    io::stdin().lock().take(bound as u64+1).read_to_string(&mut request).map_err(|_|2)?;
    if request.len()>bound { return Err(unavailable); }
    if cancelled() { return Err(130); }
    let validation=ValidationControl::new(port()["maximumValidationNodes"].as_u64().unwrap() as usize);
    REQUEST.validate_json_with_control(&request,&validation).map_err(|error|match error {
        SchemaError::LimitExceeded(_)=>unavailable,
        SchemaError::Cancelled=>130,
        _=>2,
    })?;
    let value:Value=serde_json::from_str(&request).map_err(|_|2)?;
    if value["policy"]!=*POLICY { return Err(unavailable); }
    let family=value["family"].as_str().unwrap().to_owned();
    let output=value["maximumOutputBytes"].as_u64().unwrap() as usize;
    let input=serde_json::from_value(value).map_err(|_|2)?;
    let plan=typescript::plan(input,family,cancelled)?;
    let mut body=serde_json::to_vec(&plan).map_err(|_|2)?;
    if body.len()+80>output.min(bound) { return Err(unavailable); }
    body.push(0);
    let digest=semio_framework_hash::sha256_hex(&body);
    body.truncate(body.len()-2);
    if cancelled() { return Err(130); }
    let mut stdout=io::stdout().lock();
    stdout.write_all(&body).and_then(|_|writeln!(stdout,",\"digest\":\"{digest}\"}}")).map_err(|_|1)
}

pub(super) fn try_run(arguments: &[OsString]) -> Option<i32> {
    if arguments.len()!=1 || arguments[0]!=port()["argument"].as_str()? { return None; }
    let stop=script_runtime::observe_cancellation()?;
    Some(run(&stop).err().unwrap_or(0))
}
