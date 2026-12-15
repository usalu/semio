//! 📜️ The doctor's native storage journal check: every line of the journal of a mounted image is read against the closed event schema and replayed; a journal the current code refuses is retired with its image, which is a rebuildable cache, so the next build creates it fresh. Nothing of the old journal is converted.
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json (the closed event schema)
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🩹️stale/🟦️.ts (the same retirement under the exclusive journal lease)
//! @see ./🧪️tests/🔣️.json (language-agnostic vectors shared with the Ajv test)

use super::{cancelled, env, grow, image_held, lease_report, partition_directory, pid_of, read_storage, session_store, Ctx, RepairRun};
use semio_framework_native_image_grow::{ImageLease, Leased};
use semio_framework_native_storage_journal::{apply, state, Event};
use semio_framework_repo_doctor::{Json, Q, BUDGET};
use std::{fs, path::Path};

const FILE: &str = "storage-events.jsonl";
const MAXIMUM_BYTES: u64 = 1_048_576;
const CAPACITY: u64 = i64::MAX as u64;

/// 🧾️ What the journal of one mounted image says: absent or not readable as a whole, every line accepted, or the first line the current schema or projection refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Journal { None, Ok, Incompatible(u64) }

impl Journal {
    /// 🏷️ The fact value of the doctor contract.
    pub fn name(self) -> &'static str { match self { Journal::None => "none", Journal::Ok => "ok", Journal::Incompatible(_) => "incompatible" } }
}

/// 🔒️ Reads one line as exactly one event of the closed schema: unknown members, nulls and wrong types are refused like the schema refuses them.
fn closed(line: &str) -> Result<Event, String> {
    let event: Event = serde_json::from_str(line).map_err(|error| error.to_string())?;
    let written = serde_json::to_value(&event).map_err(|error| error.to_string())?;
    let read: serde_json::Value = serde_json::from_str(line).map_err(|error| error.to_string())?;
    if written == read { Ok(event) } else { Err("The event carries members outside the closed schema".to_owned()) }
}

/// 🔭️ Reads the text of a journal like the build does: a torn tail is an unfinished append and no verdict; every other line must parse as one closed event and apply to the projection built so far.
pub fn verdict(text: &str) -> Journal {
    if !text.is_empty() && !text.ends_with('\n') { return Journal::None; }
    if text.is_empty() { return Journal::Ok; }
    let mut projection = state();
    for (index, line) in text[..text.len() - 1].split('\n').enumerate() {
        let accepted = closed(line).and_then(|event| apply(&projection, &event, CAPACITY));
        match accepted {
            Ok(next) => projection = next,
            Err(_) => return Journal::Incompatible(index as u64 + 1),
        }
    }
    Journal::Ok
}

/// 📖️ Reads the journal below a mount point without any lease, write or lock; a journal that is absent, not a plain file, above the protocol bound or unreadable is no verdict.
pub fn read(mount: &Path) -> Journal {
    let path = mount.join(FILE);
    let Ok(facts) = fs::symlink_metadata(&path) else { return Journal::None };
    if !facts.is_file() || facts.len() > MAXIMUM_BYTES { return Journal::None; }
    let Ok(bytes) = fs::read(&path) else { return Journal::None };
    match String::from_utf8(bytes) { Ok(text) => verdict(&text), Err(_) => Journal::Incompatible(1) }
}

/// 🧭️ The partitions the repair retires: a readable mounted partition whose journal is refused; the leases image holds the locks of everything else and is never retired. Pure and language-agnostic.
pub fn plan(storage: &Json) -> Vec<String> {
    storage.g("partitions").as_array().iter().filter(|row| row.g("journal").s() == "incompatible" && row.g("id").s() != "leases" && matches!(row.g("state").s(), "mounted" | "directory")).map(|row| row.g("id").s().to_owned()).collect()
}

enum Retired { Done(u64), Held, Settled }

/// 🔒️ Whether a live process holds any native storage lease; the journal lease names its backing identity, so any live holder keeps every image.
pub fn storage_held(ctx: &Ctx) -> bool {
    let lease = machine_state::path(&ctx.root, [".cache", "b", "l", "m", "data"], &env);
    let Some(report) = lease_report(&lease, &cancelled(ctx)) else { return false };
    report.g("holders").as_array().iter().chain(report.g("waiters").as_array()).any(|row| row.g("resource").s().starts_with("native-storage:") && session_store::alive(pid_of(row.g("pid"))))
}

fn below(inventory: &Json, base: &Path) -> Vec<(usize, String, String)> {
    let mut rows: Vec<(usize, String, String)> = inventory.g("images").as_array().iter().filter_map(|row| {
        let (mounts, device) = super::ports::attached(inventory, row.g("image-path").s())?;
        let depth = mounts.iter().filter(|at| Path::new(at.as_str()).starts_with(base)).map(String::len).max()?;
        Some((depth, device, row.g("image-path").s().to_owned()))
    }).collect();
    rows.sort_by(|left, right| right.0.cmp(&left.0));
    let mut seen = std::collections::HashSet::new();
    rows.retain(|row| seen.insert(row.1.clone()));
    rows
}

fn retire(ctx: &Ctx, id: &str, stop: &(dyn Fn() -> bool + Sync)) -> Result<Retired, String> {
    let real = fs::canonicalize(partition_directory(&ctx.root, BUDGET.g("partitions").g(id).g("directory").s())).map_err(|error| error.to_string())?;
    let lease = grow::leases(ctx).try_exclusive(id, &real)?;
    if matches!(lease, Leased::Busy) || image_held(ctx, &real) || storage_held(ctx) { return Ok(Retired::Held); }
    if !matches!(read(&real.join("m")), Journal::Incompatible(_)) { return Ok(Retired::Settled); }
    let mount = real.join("m");
    if ctx.images.available() {
        for (_, device, image) in below(&ctx.images.inventory(stop)?, &mount) {
            if stop() { return Err("cancelled".into()); }
            ctx.images.detach(&image, &device, false, stop)?;
        }
        if let Some((_, device, _)) = below(&ctx.images.inventory(stop)?, &mount).first() { return Err(format!("The image {device} below {} stays attached / Das Image {device} unter {} bleibt eingehängt", mount.display(), mount.display())); }
    }
    let bytes = fs::metadata(real.join("fixed.dmg")).map_or(0, |facts| facts.len());
    fs::remove_dir_all(&real).map_err(|error| error.to_string())?;
    drop(lease);
    Ok(Retired::Done(bytes))
}

/// 🛠️ Retires the disk image of every partition whose journal the current schema refuses, each under its exclusive image lease tried once, with progress and cancellation; a held image, or one that no longer needs it, is left alone.
pub fn repair(ctx: &Ctx, dry: bool) -> Result<RepairRun, String> {
    let rows = plan(&read_storage(ctx));
    if rows.is_empty() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("nothing"), reason: None }); }
    if dry { return Ok(RepairRun { removed: rows.len() as u64, bytes: 0, status: None, reason: None }); }
    let (mut retired, mut bytes, mut notes, mut failures) = (0u64, 0u64, Vec::<String>::new(), Vec::<String>::new());
    let stop = cancelled(ctx);
    for id in &rows {
        if stop() { return Err("cancelled".into()); }
        (ctx.progress)(&format!("retiring image {id}, its journal is refused by the current schema"));
        match retire(ctx, id, &stop) {
            Ok(Retired::Done(freed)) => { retired += 1; bytes += freed; }
            Ok(Retired::Held) => notes.push(format!("{id}: a build, reclaim or opener holds the image / {id}: ein Build, Reclaim oder eine Öffnung hält das Image")),
            Ok(Retired::Settled) => {}
            Err(error) => failures.push(format!("{id}: {}", error.lines().next().unwrap_or("").chars().take(200).collect::<String>())),
        }
    }
    if !failures.is_empty() { let both = failures.join("; "); return Err(format!("{retired} of {} images retired, not retired: {both} / {retired} von {} Images eingezogen, nicht eingezogen: {both}", rows.len(), rows.len())); }
    if retired == 0 && !notes.is_empty() { return Ok(RepairRun { removed: 0, bytes: 0, status: Some("unavailable"), reason: Some(notes.join("; ")) }); }
    Ok(RepairRun { removed: retired, bytes, status: None, reason: (!notes.is_empty()).then(|| notes.join("; ")) })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
