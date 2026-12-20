//! 🌊️ The replication backlog of the group store as doctor facts: the replicas behind the declared bound with the busiest source of the events they still have to read, and the ticket files that look like tool output; the one native reader of `repo fleet status` answers it.
//! @see ../../../../🚢️fleet-status/📥️readers/🌊️backlog/🦀️.rs

use super::{Ctx, Input, Outcome};
use semio_framework_repo_fleet_status_readers::{self as readers, Base};
use semio_framework_repo_doctor::{Json, Q, POLICY};
use std::{collections::BTreeMap, path::Path, sync::{atomic::{AtomicBool, Ordering}, Arc}, time::Duration};

/// 🧾️ The doctor facts of a fleet reading: its `backlog` fact, or two empty lists when nothing is over; a failed source is the error it reported.
pub fn facts_of(reading: &Json) -> Result<Json, String> {
    if let Some(source) = reading.g("sources").as_array().iter().find(|row| row.g("id").s() == "backlog" && row.g("ok").as_bool() == Some(false)) { return Err(source.g("error").s().to_owned()); }
    let backlog = reading.g("backlog");
    Ok(Json::obj().with("over", Json::Arr(backlog.g("over").as_array().to_vec())).with("toolOutput", Json::Arr(backlog.g("toolOutput").as_array().to_vec())))
}

/// 📋️ Why the store had to be walked in this run: the record that this run published names it, when it was written at or after `since`; nothing when a fresh record served the reading.
pub fn status_of(record: &Path, since: u64) -> Option<Json> {
    let text = std::fs::read_to_string(record).ok()?;
    let row = Json::parse(&text)?;
    (row.g("source").as_str() == Some("reader") && row.g("wallMs").n() >= since as f64).then(|| Json::obj().with("reason", row.g("reason").clone()))
}

/// 📖️ Reads the backlog of the store under the probe deadline; cancelling the run stops the readers.
pub fn read(ctx: &Ctx, input: &Input, store: &Path) -> Result<Outcome, String> {
    let now = crate::repo_cli::session_store::now();
    let timeout = Duration::from_millis(input.deadline_ms.saturating_sub(now).max(1000));
    let mut environment: BTreeMap<String, String> = std::env::vars().collect();
    environment.insert("SEMIO_FLEET_STORE_ROOT".into(), store.to_string_lossy().into_owned());
    let stop = Arc::new(AtomicBool::new(false));
    let base = Base { root: ctx.root.clone(), language: "en".into(), now, origin: None, worker_origin: None, environment: Arc::new(environment), cancelled: stop.clone() };
    let done = AtomicBool::new(false);
    let reading = std::thread::scope(|scope| {
        scope.spawn(|| while !done.load(Ordering::Relaxed) { if (ctx.cancelled)() { stop.store(true, Ordering::Relaxed); } std::thread::sleep(Duration::from_millis(20)); });
        let reading = readers::collect(&base, Some(&["backlog"]), false, timeout);
        done.store(true, Ordering::Relaxed);
        reading
    });
    if (ctx.cancelled)() { return Err("cancelled".into()); }
    let mut facts = facts_of(&reading)?;
    facts.set("mesh", mesh_facts(store, now, &|name| std::env::var(name).ok(), std::env::consts::OS));
    if let Some(status) = status_of(&machine_state::path(&ctx.root, [".cache", "f", "replica-status.json"], &|name| std::env::var(name).ok()), now) { facts.set("status", status); }
    Ok(Outcome::Sections(vec![("replica", facts)]))
}

/// 🕸️ The fleet mesh schema: its policy names the per-account mesh directory and the rotation of the keys.
static MESH_SCHEMA: std::sync::LazyLock<Json> = std::sync::LazyLock::new(|| Json::parse(include_str!("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json")).expect("mesh schema"));

/// 📂️ The mesh directory of this account: `SEMIO_FLEET_MESH_DIR`, else the directory of the mesh policy below the home folder.
pub fn mesh_directory(env: &dyn Fn(&str) -> Option<String>, os: &str) -> Option<std::path::PathBuf> {
    if let Some(directory) = env("SEMIO_FLEET_MESH_DIR").filter(|value| !value.is_empty()) { return Some(directory.into()); }
    let platform = match os { "macos" => "macos", "windows" => "windows", _ => "linux" };
    let home = env("HOME").or_else(|| env("USERPROFILE")).filter(|value| !value.is_empty())?;
    Some(MESH_SCHEMA.g("definitions").g("Policy").g("const").g("directory").g(platform).s().split(['/', '\\']).fold(std::path::PathBuf::from(home), |path, part| path.join(part)))
}

/// 🕸️ The mesh facts of this machine: provisioned (its `origin.json`), the age of the service report (`serve.json`), of the own roster entry in the store, the keys of `keys.json` past `rotateDays` and the peers its last fresh published state could not reach.
pub fn mesh_facts(store: &Path, now: u64, env: &dyn Fn(&str) -> Option<String>, os: &str) -> Json {
    let Some(directory) = mesh_directory(env, os) else { return Json::obj().with("provisioned", Json::Bool(false)).with("directory", Json::str("-")).with("serveAgeSeconds", Json::Null).with("rosterAgeSeconds", Json::Null).with("overdueKeys", Json::Int(0)).with("unreachable", Json::arr([])) };
    let read = |path: &Path| std::fs::read_to_string(path).ok().and_then(|text| Json::parse(&text));
    let age = |row: Option<Json>, key: &str| row.and_then(|row| row.g(key).as_f64()).map_or(Json::Null, |at| Json::Int(((now as f64 - at) / 1000.0).floor().max(0.0) as i64));
    let origin = read(&directory.join("origin.json")).and_then(|row| row.g("originId").as_str().map(str::to_owned));
    let mesh = store.join("v1").join("fleet").join("mesh");
    let rotate = MESH_SCHEMA.g("definitions").g("Policy").g("const").g("rotateDays").n() * 86_400_000.0;
    let keys = read(&directory.join("keys.json")).unwrap_or(Json::Null);
    let overdue = ["user", "host"].iter().flat_map(|kind| keys.g(kind).as_array().iter()).filter(|key| key.g("retiresMs").is_null() && now as f64 - key.g("createdMs").n() >= rotate + 86_400_000.0).count();
    let state = origin.as_ref().and_then(|origin| read(&store.join("v1").join("origins").join(origin).join("mesh.json"))).filter(|row| now as f64 - row.g("wallMs").n() <= POLICY.g("mesh").g("stateStaleSeconds").n() * 1000.0);
    let unreachable = state.map(|row| row.g("peers").entries().iter().filter(|(_, peer)| peer.g("reachable").as_bool() == Some(false)).map(|(name, _)| Json::str(name.clone())).collect::<Vec<_>>()).unwrap_or_default();
    Json::obj().with("provisioned", Json::Bool(origin.is_some())).with("directory", Json::str(directory.to_string_lossy())).with("serveAgeSeconds", age(read(&directory.join("serve.json")), "atMs")).with("rosterAgeSeconds", age(origin.as_ref().and_then(|origin| read(&mesh.join("roster").join(format!("{origin}.json")))), "wallMs")).with("overdueKeys", Json::Int(overdue as i64)).with("unreachable", Json::Arr(unreachable))
}

#[cfg(test)]
#[path = "../../🧪️tests/🌊️replica/🦀️.rs"]
mod tests;
