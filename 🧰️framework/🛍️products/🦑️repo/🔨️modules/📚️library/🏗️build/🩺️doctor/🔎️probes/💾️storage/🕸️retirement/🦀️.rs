//! 🕸️ The doctor's graph retirement check: every retirement intent of the graph image is read against the closed intent schema and the directory it binds; one the current version refuses is removed with its retired data, which is rebuildable cache, so the next graph read starts clean. Nothing of the old intent is converted.
//! @see ../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json (the closed intent schema, `RetirementIntent`)
//! @see ../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts (`RetirementIntentRefusalV1`, the typed refusal this check reproduces)
//! @see ./🧪️tests/🔣️.json (language-agnostic vectors shared with the Ajv test)

use super::{cancelled, grow, image_held, journal, partition_directory, read_storage, Ctx, RepairRun};
use semio_framework_native_image_grow::{ImageLease, Leased};
use semio_framework_repo_doctor::{Json, Q, BUDGET};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, sync::LazyLock};

const SCHEMA: &str = include_str!("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json");

static DOCUMENT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("authored closure schema"));
static INTENT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"$schema": DOCUMENT["$schema"], "definitions": DOCUMENT["definitions"], "$ref": "#/definitions/RetirementIntent"});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("authored retirement intent definition")
});

fn protocol(name: &str) -> &'static Value { &DOCUMENT["definitions"]["Protocol"]["const"][name] }

/// 🧾️ What the retirement catalog of the graph image says: no intent, every intent accepted, or the first intent the current version refuses with its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retirement { None, Ok, Refused(String, &'static str) }

impl Retirement {
    /// 🏷️ The fact value of the doctor contract.
    pub fn name(&self) -> &'static str { match self { Retirement::None => "none", Retirement::Ok => "ok", Retirement::Refused(..) => "refused" } }
}

/// 🛑️ One intent the current version refuses and whether it was committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent { pub id: String, pub reason: &'static str, pub committed: bool }

/// 🔭️ How many well-formed catalog entries were read and which of them are refused, in name order.
#[derive(Debug, Default)]
pub struct Scan { pub seen: usize, pub refused: Vec<Intent> }

#[cfg(unix)]
fn identity_of(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let facts = fs::symlink_metadata(path).ok()?;
    facts.is_dir().then(|| format!("{}:{}", facts.ino(), facts.mode()))
}
#[cfg(not(unix))]
fn identity_of(_: &Path) -> Option<String> { None }

/// 🔒️ Why the current version refuses one intent, `None` when it accepts it: the text must be exactly one closed intent of the schema (a device-bearing identity or stamp of an older generation is no longer part of it), and a retired directory of the same name must be the one the plan binds, by inode and mode, which survive a remount.
pub fn refusal(text: &str, retired: Option<&Path>) -> Option<&'static str> {
    if INTENT.validate_json(text).is_err() { return Some("closed-intent"); }
    let value: Value = serde_json::from_str(text).ok()?;
    let bound = value["plan"]["identity"].as_str()?;
    match retired.and_then(identity_of) { Some(found) if found != bound => Some("bound-namespace"), _ => None }
}

fn catalog(mount: &Path) -> PathBuf { mount.join(protocol("retirementCatalog").as_str().unwrap_or("retired")) }

fn id_of(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".json")?;
    (stem.len() == 64 && stem.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).then_some(stem)
}

/// 📖️ Reads the retirement catalog below a mount point without any lease, write or lock; an entry that is no plain file, above the protocol bound or unreadable is no verdict.
pub fn scan(mount: &Path) -> Scan {
    let directory = catalog(mount);
    let mut found = Scan::default();
    let Ok(rows) = fs::read_dir(&directory) else { return found };
    let mut names: Vec<String> = rows.filter_map(|row| row.ok()?.file_name().into_string().ok()).filter(|name| id_of(name).is_some()).collect();
    names.sort();
    let maximum = protocol("maximumIntentBytes").as_u64().unwrap_or(0);
    for name in names {
        let path = directory.join(&name);
        let Ok(facts) = fs::symlink_metadata(&path) else { continue };
        if !facts.is_file() || facts.len() > maximum { continue; }
        let Ok(bytes) = fs::read(&path) else { continue };
        found.seen += 1;
        let id = name[..64].to_owned();
        let Ok(text) = String::from_utf8(bytes) else { found.refused.push(Intent { id, reason: "closed-intent", committed: false }); continue };
        let retired = directory.join(format!("{id}.d"));
        if let Some(reason) = refusal(&text, Some(retired.as_path())) {
            let committed = serde_json::from_str::<Value>(&text).ok().and_then(|value| value["committed"].as_bool()).unwrap_or(false);
            found.refused.push(Intent { id, reason, committed });
        }
    }
    found
}

/// 🧾️ The verdict of the catalog below a mount point.
pub fn read(mount: &Path) -> Retirement {
    let found = scan(mount);
    match found.refused.into_iter().next() {
        Some(first) => Retirement::Refused(first.id, first.reason),
        None if found.seen > 0 => Retirement::Ok,
        None => Retirement::None,
    }
}

/// 🧭️ The partitions the repair settles: the graph image while its catalog holds a refused intent. Pure and language-agnostic.
pub fn plan(storage: &Json) -> Vec<String> {
    storage.g("partitions").as_array().iter().filter(|row| row.g("id").s() == "graph" && row.g("retirement").s() == "refused" && matches!(row.g("state").s(), "mounted" | "directory")).map(|row| row.g("id").s().to_owned()).collect()
}

enum Settled { Done { pairs: u64, bytes: u64, left: u64 }, Held, Nothing }

fn size_of(path: &Path) -> u64 {
    let Ok(facts) = fs::symlink_metadata(path) else { return 0 };
    if !facts.is_dir() { return facts.len(); }
    fs::read_dir(path).map_or(0, |rows| rows.filter_map(Result::ok).map(|row| size_of(&row.path())).sum())
}

fn remove_pair(directory: &Path, id: &str) -> Result<u64, String> {
    let (data, intent) = (directory.join(format!("{id}.d")), directory.join(format!("{id}.json")));
    let bytes = size_of(&data) + size_of(&intent);
    match fs::symlink_metadata(&data) {
        Ok(facts) => { let removed = if facts.is_dir() { fs::remove_dir_all(&data) } else { fs::remove_file(&data) }; removed.map_err(|error| error.to_string())?; }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }
    fs::remove_file(&intent).map_err(|error| error.to_string())?;
    Ok(bytes)
}

fn graph_directory(ctx: &Ctx) -> Result<PathBuf, String> { fs::canonicalize(partition_directory(&ctx.root, BUDGET.g("partitions").g("graph").g("directory").s())).map_err(|error| error.to_string()) }

fn settle(ctx: &Ctx, stop: &(dyn Fn() -> bool + Sync)) -> Result<Settled, String> {
    let real = graph_directory(ctx)?;
    let lease = grow::leases(ctx).try_exclusive("graph", &real)?;
    if matches!(lease, Leased::Busy) || image_held(ctx, &real) || journal::storage_held(ctx) { return Ok(Settled::Held); }
    let directory = catalog(&real.join("m"));
    let refused = scan(&real.join("m")).refused;
    if refused.is_empty() { return Ok(Settled::Nothing); }
    let (mut pairs, mut bytes, mut left) = (0u64, 0u64, 0u64);
    for intent in refused {
        if stop() { return Err("cancelled".into()); }
        if !intent.committed { left += 1; continue; }
        (ctx.progress)(&format!("removing the retirement intent {} and its retired data", intent.id));
        bytes += remove_pair(&directory, &intent.id)?;
        pairs += 1;
    }
    drop(lease);
    Ok(Settled::Done { pairs, bytes, left })
}

const HELD: &str = "a build, reclaim or opener holds the graph image / ein Build, Reclaim oder eine Öffnung hält das Graph-Image";
const LEFT: &str = "an intent that is not committed stays / eine nicht abgeschlossene Absicht bleibt";

/// 🛠️ Removes every committed retirement pair of the graph image that the current version refuses, the retired data first and the intent last, under the exclusive image lease tried once and with no live native storage holder, with progress and cancellation; a held image, an uncommitted intent and every accepted intent are left alone.
pub fn repair(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    let nothing = RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None };
    if plan(&read_storage(ctx)).is_empty() { return Ok(nothing); }
    if dry {
        let pairs = scan(&graph_directory(ctx)?.join("m")).refused.iter().filter(|intent| intent.committed).count() as u64;
        return Ok(if pairs == 0 { nothing } else { RepairRun { removed: pairs, bytes: 0, status: None, reason: None } });
    }
    (ctx.progress)("removing the graph retirement intents that the current version refuses");
    match settle(ctx, &cancelled(ctx))? {
        Settled::Nothing => Ok(nothing),
        Settled::Held => Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: Some(HELD.to_owned()) }),
        Settled::Done { pairs: 0, left, .. } => Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: (left > 0).then(|| LEFT.to_owned()) }),
        Settled::Done { pairs, bytes, left } => Ok(RepairRun { removed: pairs, bytes, status: None, reason: (left > 0).then(|| LEFT.to_owned()) }),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
