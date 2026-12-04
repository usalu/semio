//! ⚙️ Runs the admitted TypeScript compiler and returns the bounded original output.

use crate::repo_cli::{owned_child, script_runtime, version};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("typecheck compiler contract"));
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("typecheck compiler schema"));

fn port() -> &'static Value { &CONTRACT["definitions"]["Port"]["const"] }

/// 🎟️ Binds the exact native launcher for compiler requests from this public command.
pub(crate) fn configure(command: &mut Command, executable: &Path) {
    command.env(port()["environment"].as_str().expect("compiler marker"), executable);
}

fn native_request(root: &Path, request: &Value) -> Option<(Command, Duration)> {
    let rules = super::policy();
    let env = |name: &str| std::env::var(name).ok();
    let root_marker = version::paired_root(root).ok()??;
    if root_marker != root {
        return None;
    }
    let project = request["project"].as_str()?;
    if rules["fallback"]["id"] != project &&
        !rules["projects"].as_array()?.iter().any(|row| row["id"] == project) {
        return None;
    }
    let config = Path::new(request["configuration"].as_str()?);
    let cache = super::planner::cache(root, root, rules, &env)?.canonicalize().ok()?;
    let expected = super::configuration::config(&cache,project,request["selection"].as_str()?);
    if !fs::symlink_metadata(config).ok()?.is_file() || config.canonicalize().ok()? != expected {
        return None;
    }
    let registry = script_runtime::native_registry(root)?;
    let selection = &registry["cache"];
    if !script_runtime::runtime_environment_supported(selection) { return None; }
    let name = selection["runtimeEnvironment"].as_str().and_then(env).filter(|name| !name.is_empty())
        .or_else(|| registry["implementation"]["entries"]["build"]["runtime"].as_str().map(str::to_owned))
        .or_else(|| registry["selected"].as_str().map(str::to_owned))?;
    let runtime = version::runtime_stores(root, selection, &name, &registry["runtimes"][&name], &env).ok()?.locate(true, None).ok()??;
    if Path::new(request["runtime"].as_str()?).canonicalize().ok()? != runtime.canonicalize().ok()? {
        return None;
    }
    let script = root.join(rules["compiler"]["script"].as_str()?);
    if !script.is_file() {
        return None;
    }
    let milliseconds = request["timeoutMilliseconds"].as_u64()?;
    if milliseconds > rules["budgetMs"].as_u64()? { return None; }
    let heap = request["heapMegabytes"].as_u64()?;
    if heap > rules["compiler"]["heap"]["maximumMegabytes"].as_u64()? { return None; }
    let options = env("NODE_OPTIONS").unwrap_or_default();
    let options = if options.contains("--max-old-space-size") { options }
        else { format!("{options} --max-old-space-size={heap}").trim().to_owned() };
    let mut command = Command::new(runtime);
    command.arg(script).arg("-p").arg(config).current_dir(root).env("NO_COLOR", "1").env("NODE_OPTIONS", options);
    let mode=request["mode"].as_str()?;
    if mode=="program" {
        if request["attempt"].is_string(){return None;}
    } else {
        let working=super::configuration::attempt(&cache,request["attempt"].as_str()?);
        match fs::symlink_metadata(&working){
            Ok(metadata) if !metadata.is_file()=>return None,
            Err(error) if error.kind()!=io::ErrorKind::NotFound=>return None,
            _=>{},
        }
        command.arg("--tsBuildInfoFile").arg(working);
    }
    match mode {
        "program" => { command.arg("--listFilesOnly"); }
        "used" => { command.arg("--listFiles"); }
        "diagnostics" => (),
        _ => return None,
    }
    Some((command, Duration::from_millis(milliseconds)))
}

fn run(request: &Value) -> Option<i32> {
    let root = std::env::current_dir().ok()?.canonicalize().ok()?;
    let (command, limit) = native_request(&root, request)?;
    let maximum = port()["maximumOutputBytes"].as_u64()? as usize;
    let output = owned_child::capture_combined(command, limit, maximum);
    let Ok(output) = output else { return Some(1); };
    let text = String::from_utf8_lossy(&output.output);
    let overflow = output.overflow || text.len() > maximum;
    let header = json!({"version":1,"status":output.exit,"signal":output.signal,"timedOut":output.timed_out,"overflow":overflow});
    let mut stdout = io::stdout().lock();
    Some(if writeln!(stdout, "{header}").and_then(|_| if overflow { Ok(()) } else { stdout.write_all(text.as_bytes()) }).is_ok() { 0 } else { 1 })
}

/// 🧪️ Accepts only the bounded compiler request and never evaluates a caller-supplied executable.
pub fn try_run(args: &[OsString]) -> Option<i32> {
    if args.len() != 1 || args[0] != port()["argument"].as_str()? { return None; }
    let maximum = port()["maximumRequestBytes"].as_u64()?;
    let mut bytes = String::new();
    if io::stdin().lock().take(maximum + 1).read_to_string(&mut bytes).is_err() ||
        bytes.len() as u64 > maximum || VALIDATOR.validate_json(&bytes).is_err() {
        return Some(2);
    }
    let request = serde_json::from_str(&bytes).ok()?;
    run(&request).or_else(|| port()["unavailable"].as_i64().map(|value| value as i32))
}
