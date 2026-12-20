//! 🧭️ The light part of the native fleet status readers: the store gate, the ports of the host program, the texts and the bounded reads every native reader shares.
//!
//! @see ../../🧭️native/🦀️.rs the runner of the private `--read-fleet` worker protocol

use semio_framework_repo_dashboard_fleet::replica_views;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

pub use semio_framework_agent_sessions as session_store;
pub use semio_framework_repo_dashboard_fleet::{physical_observations as observations, store::{format_template, read_parallel}};
pub use semio_framework_repo_fleet_status::text::{policy, SCHEMA};

/// 🚪️ The store gate with the skip texts of both languages the readers report.
pub mod store_gate {
    pub use semio_framework_store_gate::{deadline, probe, probe_observed, read_bounded, read_observed, read_with_deadline};

    pub fn skip(access: &str) -> serde_json::Value {
        let text = |language| semio_framework_store_gate::skip_text(access, language);
        serde_json::json!({"access":access,"en":text("en"),"de":text("de")})
    }
}

/// 🔌️ The readers of the repo CLI that the readers cannot reach by a dependency: the host capacity observation and the scheduler snapshot, installed once by the host program.
#[derive(Clone, Copy)]
pub struct Ports {
    pub capacity: fn(&Path, &dyn Fn(&str) -> Option<String>, &dyn Fn() -> bool) -> Result<Option<crate::host_capacity::Observation>, i32>,
    pub scheduler: fn(&dyn Fn(&str) -> Option<String>) -> Option<Value>,
}

static PORTS: OnceLock<Ports> = OnceLock::new();

/// 🔌️ Installs the ports of the host program; the first installation wins.
pub fn install(ports: Ports) { let _ = PORTS.set(ports); }

/// 🔌️ The installed ports, or none when the host program installed none.
pub fn ports() -> Option<&'static Ports> { PORTS.get() }

pub fn configure_reader(command: &mut std::process::Command, executable: &Path) {
    semio_framework_repo_dashboard_fleet::configure_reader(command, executable);
    command.env("SEMIO_FLEET_NATIVE_REPLICA_HEADS", "1");
}

pub fn worker_options(options: &[std::ffi::OsString]) -> Option<(bool, Option<String>, bool)> {
    let (details, options) = if let [flag, rest @ ..] = options { if flag == "--details" {(true,rest)} else {(false,options)} } else {(false,options)};
    match options {
        [] => Some((details, None, false)),
        [value] if value != "--origin-only" => Some((details, Some(value.to_str()?.to_owned()), false)),
        [flag, value] if !details && flag == "--origin-only" && value.to_str().is_some_and(semio_framework_repo_dashboard_fleet::readiness::valid_origin) => Some((false, Some(value.to_str()?.to_owned()), true)),
        _ => None,
    }
}

/// 🔌️ Runs a private fleet observation task before CLI dispatch.

pub fn observation_directory(workspace: &Path, store: &Path, leaf: &str, slots: usize) -> Option<PathBuf> {
    let env = |name: &str| std::env::var(name).ok();
    observations::directory(&machine_state::path(workspace, [".cache", "f", leaf], &env), store, slots)
}

pub fn collect_replica_views(store: PathBuf, input: impl Read, send: std::sync::mpsc::Sender<Value>) -> io::Result<()> {
    use semio_framework_schema_validator::OwnedJsonSchemaValidator;
    static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        let definitions = &SCHEMA["definitions"];
        let schema = json!({"$ref":"#/definitions/NativeReplicaViewRequest","definitions":{
            "NativeReplicaViewRequest":definitions["NativeReplicaViewRequest"],
            "NativeReplicaViewIdentity":definitions["NativeReplicaViewIdentity"],
        }});
        OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native replica view schema")
    });
    let bounds = &SCHEMA["definitions"]["NativeReplicaViewPolicy"]["const"];
    let limit = |name| bounds[name].as_u64().expect("replica view bound");
    let mut raw = String::new();
    let maximum = limit("maximumInputBytes");
    input.take(maximum+1).read_to_string(&mut raw)?;
    if raw.len() as u64 > maximum || REQUEST.validate_json(&raw).is_err() { return Err(io::Error::other("invalid replica view request")); }
    let request: Value = serde_json::from_str(&raw)?;
    let workspace = Path::new(request["workspace"].as_str().expect("validated workspace"));
    let slots = limit("maximumWitnessSlots") as usize;
    let cache = workspace.is_absolute().then(|| observation_directory(workspace,&store,"mv",slots)).flatten();
    let base = store.join("v1").join("origins");
    let view = |row: &Value| replica_views::View {
        origin:row["origin"].as_str().expect("validated view origin").to_owned(),
        digest:row["digest"].as_str().expect("validated view digest").to_owned(),
    };
    let own = replica_views::ReferenceView::read(&base,view(&request["reference"]),limit("maximumViewBytes"),cache.as_deref())?;
    if send.send(json!({"type":"reference","found":own.is_some()})).is_err() { return Ok(()); }
    let mut complete = true;
    if let Some(own) = own {
        let targets = request["targets"].as_array().expect("validated replica views").iter().map(view).enumerate().collect();
        for reading in read_parallel(targets,limit("parallelOrigins") as usize,move |(index,target)| {
            let slot = cache.as_ref().filter(|_| *index+1 < slots).map(|path| path.join(format!("{}.data",index+1)));
            own.compare(&base,target,slot.as_deref()).map(|(difference,reused)| json!({"type":"view","origin":target.origin,"reused":reused,"difference":difference}))
        }) {
            match reading {
                Ok(frame) => if send.send(frame).is_err() { return Ok(()); },
                Err(_) => complete = false,
            }
        }
    }
    let _ = send.send(json!({"type":"complete","complete":complete}));
    Ok(())
}

pub fn local_workspace() -> Option<PathBuf> {
    let mut workspace = String::new();
    io::stdin().lock().take(1025).read_to_string(&mut workspace).ok()?;
    let path = PathBuf::from(&workspace);
    (path.is_absolute() && workspace.encode_utf16().count() <= 256).then_some(path)
}

pub fn text(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    format_template(SCHEMA["definitions"]["Messages"]["const"][key][language].as_str().expect("fleet status message"), values)
}

pub fn duration(language: &str, seconds: u64) -> String {
    let (key, number) = if seconds < 120 { ("unit.s", seconds.to_string()) }
        else if seconds < 7200 { ("unit.min", ((seconds + 30) / 60).to_string()) }
        else {
            let tenths = (seconds + 180) / 360;
            ("unit.h", format!("{}.{}", tenths / 10, tenths % 10))
        };
    text(language, key, &[("n", &number)])
}

pub fn store_root(root: &Path, env: session_store::Environment<'_>) -> Option<PathBuf> {
    env("SEMIO_FLEET_STORE_ROOT").or_else(|| {
        let path = machine_state::path(root, [".cache", "f", "machine.json"], env);
        let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
        value.get("storeRoot")?.as_str().map(str::to_owned)
    }).filter(|value| !value.is_empty()).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worker_exact_origin_requires_a_valid_name() {
        let args = |values: &[&str]| values.iter().map(|value| std::ffi::OsString::from(*value)).collect::<Vec<_>>();
        assert_eq!(worker_options(&args(&["--origin-only"])), None);
        assert_eq!(worker_options(&args(&["--origin-only", "../other"])), None);
        assert_eq!(worker_options(&args(&["--details", "--origin-only", "worker-1"])), None);
        assert_eq!(worker_options(&args(&["--origin-only", "worker-1"])), Some((false, Some("worker-1".into()), true)));
        assert_eq!(worker_options(&args(&["--details", "worker-1"])), Some((true, Some("worker-1".into()), false)));
    }
}
