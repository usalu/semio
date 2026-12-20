//! ⚙️ Runs the admitted TypeScript compiler and returns the bounded original output.

use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_tool_process as owned_child;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

#[path = "result.rs"]
mod result;

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("typecheck compiler contract"));
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("typecheck compiler schema"));

fn port() -> &'static Value { &CONTRACT["definitions"]["Port"]["const"] }

/// 🎟️ Binds the exact native launcher for compiler requests from this public command.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(port()["environment"].as_str().expect("compiler marker"), executable);
}

/// 🧭️ The admitted JavaScript runtime of the checkout that runs the compiler script.
fn runtime(root: &Path) -> Option<std::path::PathBuf> {
    let env = |name: &str| std::env::var(name).ok();
    let registry = version::native_registry(root)?;
    let selection = &registry["cache"];
    if !version::runtime_environment_supported(selection) { return None; }
    let name = selection["runtimeEnvironment"].as_str().and_then(env).filter(|name| !name.is_empty())
        .or_else(|| registry["implementation"]["entries"]["build"]["runtime"].as_str().map(str::to_owned))
        .or_else(|| registry["selected"].as_str().map(str::to_owned))?;
    Some(version::runtime_stores(root, selection, &name, &registry["runtimes"][&name], &env).ok()?.locate(true, None).ok()??)
}

/// 🧠️ The old-space heap the compiler may use in megabytes: the declared maximum cut to the declared share of the host memory, never below the declared minimum.
pub(super) fn heap_megabytes() -> u64 {
    let heap = &super::policy()["compiler"]["heap"];
    let (minimum, maximum) = (heap["minimumMegabytes"].as_u64().unwrap_or(4096), heap["maximumMegabytes"].as_u64().unwrap_or(12000));
    let share = host_megabytes().map_or(maximum, |host| (host as f64 * heap["hostShare"].as_f64().unwrap_or(0.6)).floor() as u64);
    share.min(maximum).max(minimum)
}

#[cfg(target_os = "macos")]
fn host_megabytes() -> Option<u64> {
    unsafe extern "C" { fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, length: *mut usize, new: *const std::ffi::c_void, new_length: usize) -> i32; }
    let (mut total, mut length) = (0u64, size_of::<u64>());
    let result = unsafe { sysctlbyname(c"hw.memsize".as_ptr(), (&mut total as *mut u64).cast(), &mut length, std::ptr::null(), 0) };
    (result == 0 && length == size_of::<u64>()).then_some(total >> 20)
}

#[cfg(target_os = "linux")]
fn host_megabytes() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    Some(text.lines().find_map(|line| line.strip_prefix("MemTotal:"))?.split_whitespace().next()?.parse::<u64>().ok()? >> 10)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn host_megabytes() -> Option<u64> { None }

/// 🏛️ Runs the compiler once over a prepared configuration under the admitted runtime, stopped at the timeout or when the cancellation answers true; the bounded original output is returned.
pub(super) fn library(root: &Path, configuration: &Path, timeout: Duration, heap: u64, cancelled: &(dyn Fn() -> bool + Sync)) -> io::Result<owned_child::CombinedCapture> {
    let unavailable = || io::Error::other("The admitted JavaScript runtime is not available");
    let runtime = version::paired_root(root).ok().flatten().filter(|paired| *paired == root).and_then(|_| runtime(root)).ok_or_else(unavailable)?;
    let options = std::env::var("NODE_OPTIONS").unwrap_or_default();
    let options = if options.contains("--max-old-space-size") { options } else { format!("{options} --max-old-space-size={heap}").trim().to_owned() };
    let mut command = Command::new(runtime);
    command.arg(root.join(super::policy()["compiler"]["script"].as_str().unwrap_or(""))).arg("-p").arg(configuration).current_dir(root).env("NO_COLOR", "1").env("NODE_OPTIONS", options);
    owned_child::capture_combined_scoped(command, timeout, port()["maximumOutputBytes"].as_u64().unwrap_or(16777088) as usize, Some(cancelled), || {})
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
    let runtime = runtime(root)?;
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
    if matches!(mode, "program" | "program-used") {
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
        "program" | "program-used" => { command.arg("--listFilesOnly"); }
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
    let partitioned = !overflow && !output.timed_out && output.signal.is_none() && output.exit.is_some()
        && request["mode"] != "program";
    let parts = partitioned.then(|| result::split_program(&text, |line| {
        let path = Path::new(line);
        let absolute = if cfg!(windows) { path.has_root() } else { path.is_absolute() };
        absolute && fs::metadata(path).is_ok_and(|info| info.is_file())
    }));
    let (files, diagnostics) = parts.as_ref().map_or(("", text.as_ref()), |(files, diagnostics)| (files.as_str(), diagnostics.as_str()));
    let header = json!({"version":1,"status":output.exit,"signal":output.signal,"timedOut":output.timed_out,
        "overflow":overflow,"fileListCharacters":files.encode_utf16().count()});
    let mut stdout = io::stdout().lock();
    Some(if writeln!(stdout, "{header}").and_then(|_| {
        if overflow { return Ok(()); }
        stdout.write_all(files.as_bytes())?;
        stdout.write_all(diagnostics.as_bytes())
    }).is_ok() { 0 } else { 1 })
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
