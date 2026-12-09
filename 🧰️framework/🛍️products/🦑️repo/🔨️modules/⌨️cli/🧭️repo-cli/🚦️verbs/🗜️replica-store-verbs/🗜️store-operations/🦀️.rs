//! 🗜️ `repo replica snapshot` and `repo replica compact`: write the snapshot of the folded store and compact the own part of it, through the operations crate, with progress and cooperative cancellation. Twins of the `snapshot` and `compact` operations of `../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts

use semio_framework_repo_cli_replica_verbs::{both, locate, machine_of, notice_languages, parse, status::bytes_text, undo::store_of, Arguments, Context, Voice};
use semio_framework_replica_lock::wall_ms;
use semio_framework_replica_operations as operations;
use serde_json::Value;
use std::time::{Duration, Instant};

const TOPOLOGY: &str = include_str!("../../../../../🤝️shared-worktree/🗺️topology/🔣️.json");

fn identity(context: &Context<'_>, parsed: &Arguments) -> Result<(std::path::PathBuf, String), String> {
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let (origin, _, _) = machine_of(&worktree)?.ok_or_else(|| both("error.identity", &[]))?;
    Ok((store_of(context, &worktree, parsed.values.get("--store"))?, origin))
}

fn whole(option: &str, text: &str, minimum: u64, maximum: u64) -> Result<u64, String> {
    text.parse::<u64>().ok().filter(|value| (minimum..=maximum).contains(value) && text.bytes().all(|byte| byte.is_ascii_digit())).ok_or_else(|| both("error.number", &[("option", option.to_owned()), ("minimum", minimum.to_string()), ("maximum", maximum.to_string())]))
}

struct Pace { last: Option<Instant>, every: Duration }

impl Pace { fn due(&mut self, done: usize, total: usize) -> bool { if done >= total || self.last.is_none_or(|at| at.elapsed() >= self.every) { self.last = Some(Instant::now()); true } else { false } } }

/// 📸️ Runs `snapshot`: 0 with the snapshot written or already present, or with nothing to write on an empty store.
pub fn snapshot(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("snapshot", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let (store, origin) = identity(context, &parsed)?;
    let cancelled = context.cancelled;
    let mut pace = Pace { last: None, every: Duration::from_millis(250) };
    let mut shown: Vec<(usize, usize)> = Vec::new();
    let made = operations::snapshot(&store, &origin, &wall_ms, cancelled, &mut |done, total| { if pace.due(done, total) { shown.push((done, total)); } }).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
    for (done, total) in shown { voice.say(context, "progress.fold", &[("done", done.to_string()), ("total", total.to_string())])?; }
    if cancelled() { return Ok(130); }
    match made {
        None => voice.say(context, "snapshot.empty", &[])?,
        Some(result) => voice.say(context, "snapshot.done", &[("entries", result.entries.to_string()), ("file", result.file.to_string_lossy().into_owned()), ("state", if result.created { "@snapshot.created" } else { "@snapshot.existing" }.to_owned())])?,
    }
    Ok(0)
}

/// 🗜️ Runs `compact [--retention-days <n>] [--collect-blobs]`: 0 with the counts of what was removed.
pub fn compact(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("compact", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let (store, origin) = identity(context, &parsed)?;
    let topology: Value = serde_json::from_str(TOPOLOGY).map_err(|error| error.to_string())?;
    let days = match parsed.values.get("--retention-days") { Some(text) => whole("--retention-days", text, 0, 3650)?, None => topology["replica"]["retentionDays"].as_u64().ok_or("Declared retention days required")? };
    let cancelled = context.cancelled;
    let mut pace = Pace { last: None, every: Duration::from_millis(250) };
    let mut shown: Vec<(usize, usize)> = Vec::new();
    let done = operations::compact(&store, &origin, days, parsed.flags.contains("--collect-blobs"), &wall_ms, cancelled, &mut |done, total| { if pace.due(done, total) { shown.push((done, total)); } }).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
    for (done, total) in shown { voice.say(context, "progress.fold", &[("done", done.to_string()), ("total", total.to_string())])?; }
    if cancelled() { return Ok(130); }
    voice.say(context, "compact.done", &[("segments", done.segments.to_string()), ("blobs", done.blobs.to_string()), ("snapshots", done.snapshots.to_string()), ("staging", done.staging.to_string()), ("bytes", bytes_text(done.bytes))])?;
    Ok(0)
}
