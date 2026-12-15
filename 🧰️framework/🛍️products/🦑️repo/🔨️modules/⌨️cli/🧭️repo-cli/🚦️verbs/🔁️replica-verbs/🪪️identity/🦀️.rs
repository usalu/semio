//! 🪪️ The identity of a machine for the verbs that open a replica: the group, origin, store and key from the options or `.cache/f/machine.json`, the lock around one unit of work and the settings of the engine.
//! @see ../../../../../🤝️shared-worktree/🗺️topology/🔣️.json

use crate::{both, locate, Arguments, Context};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::Settings;
use semio_framework_replica_lock::{acquire, paths, wall_ms, Refusal};
use serde_json::{json, Value};
use std::{collections::hash_map::RandomState, fs, hash::{BuildHasher, Hasher}, path::PathBuf, rc::Rc};

const TOPOLOGY: &str = include_str!("../../../../../🤝️shared-worktree/🗺️topology/🔣️.json");

pub struct Identity { pub worktree: PathBuf, pub store: PathBuf, pub origin: String, pub group: String, pub key: String }

fn random_key() -> String {
    (0..2).map(|round| { let mut hasher = RandomState::new().build_hasher(); hasher.write_u64(round ^ u64::from(std::process::id()) ^ wall_ms()); format!("{:016x}", hasher.finish()) }).collect()
}

fn platform_store(topology: &Value) -> Result<PathBuf, String> {
    let platform = match std::env::consts::OS { "macos" => "macos", "linux" => "linux", "windows" => "windows", other => return Err(format!("Supported fleet platform required: {other}")) };
    topology["storeMount"][platform].as_str().map(PathBuf::from).ok_or_else(|| "Declared store mount required".to_owned())
}

pub fn identify(context: &Context<'_>, parsed: &Arguments) -> Result<Identity, String> {
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let held = crate::machine_of(&worktree)?;
    let topology: Value = serde_json::from_str(TOPOLOGY).map_err(|error| error.to_string())?;
    let group = parsed.values.get("--group").cloned().or(held.as_ref().map(|(_, group, _)| group.clone()));
    let origin = parsed.values.get("--origin").cloned().or(held.as_ref().map(|(origin, _, _)| origin.clone()));
    let (Some(group), Some(origin)) = (group, origin) else { return Err(both("error.identity", &[])) };
    if !topology["groups"].as_array().into_iter().flatten().any(|row| row["id"] == group.as_str()) { return Err(format!("Declared fleet group required: {group}")); }
    let store = match parsed.values.get("--store") { Some(given) => locate(&context.root, given), None => match &held { Some((_, _, store)) => PathBuf::from(store), None => platform_store(&topology)? } };
    let key = fs::read_to_string(worktree.join(".cache").join("f").join("machine.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["key"].as_str().map(str::to_owned)).unwrap_or_else(random_key);
    Ok(Identity { worktree, store, origin, group, key })
}

pub fn write_machine(identity: &Identity) -> Result<(), String> {
    let file = identity.worktree.join(".cache").join("f").join("machine.json");
    if let Some(parent) = file.parent() { fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
    let text = json!({"version": 1, "originId": identity.origin, "groupId": identity.group, "storeRoot": identity.store.to_string_lossy(), "key": identity.key}).to_string();
    fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, &file)).map_err(|error| error.to_string())
}

pub fn settings(identity: &Identity) -> Settings {
    Settings { worktree: identity.worktree.clone(), store: identity.store.clone(), origin: identity.origin.clone(), group: identity.group.clone(), key: Some(identity.key.clone()), modeless: cfg!(windows), now: Rc::new(wall_ms), kill: None }
}

pub fn engine(error: impl std::fmt::Debug) -> String { format!("{error:?}") }

pub fn locked<T>(context: &Context<'_>, identity: &Identity, work: impl FnOnce(&mut Replica) -> Result<T, String>) -> Result<Result<T, i32>, String> {
    let local = paths(&identity.worktree);
    fs::create_dir_all(&local.directory).map_err(|error| error.to_string())?;
    let guard = match acquire(&local, &identity.origin, context.cancelled) {
        Ok(guard) => guard,
        Err(Refusal::Busy(pid)) => { return Err(both("error.busy", &[("pid", pid.to_string())])); }
        Err(Refusal::Cancelled) => return Ok(Err(130)),
        Err(Refusal::Io(error)) => return Err(error.to_string()),
    };
    let outcome = Replica::open(settings(identity)).map_err(engine).and_then(|mut replica| { let done = work(&mut replica); let saved = replica.save_state(&|| false).map_err(engine); done.and_then(|value| saved.map(|_| value)) });
    guard.release();
    outcome.map(Ok)
}

