use semio_framework_capacity_ledger::{LedgerTransaction, Stop};
use semio_framework_capacity_run_admission::{self as admission, GatePolicy, Ports};
use semio_framework_capacity_run_request::{self as request, Policy};
use semio_framework_repo_fleet_status_readers::host_capacity;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_tool_process as owned_child;
use serde_json::{json, Value};
use std::{ffi::OsString, path::PathBuf, process::Command, sync::atomic::{AtomicBool, Ordering}, time::{Duration, SystemTime, UNIX_EPOCH}};

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_millis() as u64 }

fn run() -> Result<i32, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?.canonicalize().map_err(|e| e.to_string())?;
    let mut args = std::env::args_os().skip(1);
    let executable = PathBuf::from(args.next().ok_or("missing verified repo executable")?);
    let executable = executable.canonicalize().map_err(|e| e.to_string())?;
    let approved = PathBuf::from(std::env::var_os("HOME").ok_or("missing HOME")?).join(".local/share/semio/repo/g/9cbd239f40743fea3043336f2a87ff76ee46f4041dde9b994c18244ecf730b30/repo").canonicalize().map_err(|e| e.to_string())?;
    if executable != approved { return Err("unverified repo executable".into()); }
    let child: Vec<OsString> = args.collect();
    let cargo = child.first().is_some_and(|arg| arg == "cargo");
    let renderer = child.len() == 8
        && child[0] == "tools" && child[1] == "exec" && child[2] == "--light" && child[3] == "bun" && child[4] == "--"
        && child[6] == "build" && child[7] == "prototype"
        && matches!((PathBuf::from(&child[5]).canonicalize(), root.join(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts").canonicalize()), (Ok(actual), Ok(expected)) if actual == expected);
    if !cargo && !renderer { return Err("only repo cargo or the exact WFC renderer build is supported".into()); }
    let env = |name: &str| std::env::var(name).ok();
    if env("SEMIO_HOST_CAPACITY").as_deref() == Some("off") || ["SEMIO_HOST_CAPACITY_GRANT", "SEMIO_HOST_CAPACITY_PLAN", "SEMIO_HOST_CAPACITY_HANDOVER", "SEMIO_SCHEDULED_JOB"].iter().any(|name| env(name).is_some_and(|value| !value.is_empty())) { return Err("independent capacity authority required".into()); }
    let directory = host_capacity::directory(&env).ok_or("capacity directory unavailable")?;
    let standard = host_capacity::directory(&|name| if name == "SEMIO_HOST_CAPACITY_DIRECTORY" { None } else { env(name) }).ok_or("standard capacity directory unavailable")?;
    if directory != standard { return Err("standard capacity directory required".into()); }
    let host = semio_framework_repo_capacity_command::checkout::bound().ok_or("capacity checkout contract mismatch")?;
    if host["enabled"] != true { return Err("capacity disabled".into()); }
    let gate = GatePolicy::from_document(host.as_ref().clone()).map_err(|e| format!("gate: {e:?}"))?;
    let policy = Policy::from_host_policy(host.to_string().as_bytes()).map_err(|e| e.to_string())?;
    LedgerTransaction::initialize(&directory).map_err(|e| e.to_string())?;
    let mut words = vec![OsString::from("--memory=4096")];
    if cargo { words.push(OsString::from("--queued-since=1797181299253")); }
    words.extend([OsString::from("--"), executable.into_os_string()]);
    words.extend(child);
    let id = format!("wfc-gate-{}-{}", std::process::id(), now());
    let prepared = request::prepare(&words, &root, &id, None, &policy).map_err(|e| e.to_string())?;
    let interrupt = version::observe_cancellation().ok_or("cancellation observer unavailable")?;
    let probe_interrupted = AtomicBool::new(false);
    let cancelled = || interrupt() || probe_interrupted.load(Ordering::Relaxed);
    let stop = || cancelled().then_some(Stop::Interrupt);
    let limits = &host_capacity::SCHEMA["definitions"]["Limits"]["const"];
    let timeout = Duration::from_millis(limits["optionalProbeMilliseconds"].as_u64().ok_or("probe timeout missing")?);
    let max = usize::try_from(limits["commandOutputBytes"].as_u64().ok_or("probe output limit missing")?).map_err(|e| e.to_string())?;
    let query = |binary: &str, args: &[&str]| {
        let mut command = Command::new(binary);
        command.args(args).env("LC_ALL", "C");
        let result = owned_child::capture_output(command, timeout, max, || {}).ok()?;
        if result.interruption.is_some() { probe_interrupted.store(true, Ordering::Relaxed); }
        (result.exit == Some(0) && !result.overflow).then(|| String::from_utf8_lossy(&result.stdout).into_owned())
    };
    let mut previous = Value::Null;
    let mut sample = || {
        let measured = gate.sample_host(&previous, None, None, &now, &query, &cancelled)?;
        previous = json!({"host":{"atMs":measured.host["atMs"]},"swappedOutMegabytes":measured.swapped_out_megabytes});
        Some(measured)
    };
    let mut progress = |wait: &admission::Wait| eprintln!("waiting for capacity: {wait:?}");
    let grant = admission::wait_exact(&directory, &prepared, &gate, Ports {
        session: None, sample: &mut sample, holder: &admission::observe_holder, now: &now,
        warden: &|| Ok(host_capacity::warden_state(&directory, now())), cancelled: &cancelled,
        progress: &mut progress, deadline: None,
    }).map_err(|e| format!("admission: {e:?}"))?;
    eprintln!("capacity admitted: {} MiB", grant.reserved_megabytes);
    let monitor = gate.monitor().map_err(|e| format!("monitor: {e:?}"))?;
    grant.run_with_start(prepared.command(), &monitor, &admission::observe_holder, &stop, &|| Ok(())).map_err(|e| format!("execution: {e:?}"))
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => { eprintln!("native gate launcher: {error}"); std::process::exit(2); }
    }
}
