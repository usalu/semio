//! ↩️ `repo replica undo`: takes back the deletes of one origin inside a time window from the store, through the undo crate, with progress every 250 ms and cooperative cancellation.
//! @see ../../../../🤝️shared-worktree/🔁️replica/↩️undo/🦀️.rs

use super::{both, declared, locate, machine_of, notice_languages, parse, time::parse_time, Context, Voice};
use semio_framework_replica_undo::{undo_deletes, Request, Stage};
use serde_json::Value;
use std::{path::PathBuf, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

const TOPOLOGY: &str = include_str!("../../../../../🤝️shared-worktree/🗺️topology/🔣️.json");

/// 🗄️ The store of the machine: `--store`, else `machine.json`, else the mount of the topology for this platform.
pub fn store_of(context: &Context<'_>, worktree: &std::path::Path, given: Option<&String>) -> Result<PathBuf, String> {
    if let Some(given) = given { return Ok(locate(&context.root, given)); }
    if let Some((_, _, store)) = machine_of(worktree)? { return Ok(PathBuf::from(store)); }
    let platform = match std::env::consts::OS { "macos" => "macos", "linux" => "linux", "windows" => "windows", other => return Err(format!("Supported fleet platform required: {other}")) };
    let topology: Value = serde_json::from_str(TOPOLOGY).map_err(|error| error.to_string())?;
    topology["storeMount"][platform].as_str().map(PathBuf::from).ok_or_else(|| "Declared store mount required".to_owned())
}

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// ↩️ Runs the verb: 0 when done, 1 without `--origin` or `--since`, 130 when cancelled; a time that cannot be read, or a window that ends before it starts, is refused in both languages.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("undo", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let Some(origin) = parsed.values.get("--origin").cloned() else { voice.say(context, "undo.origin", &[])?; return Ok(1); };
    let Some(since) = parsed.values.get("--since") else { voice.say(context, "undo.window", &[])?; return Ok(1); };
    let since_ms = parse_time(since).ok_or_else(|| both("undo.window", &[]))?;
    let until_ms = match parsed.values.get("--until") { Some(text) => parse_time(text).ok_or_else(|| both("undo.window", &[]))?, None => now_ms() };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let store = store_of(context, &worktree, parsed.values.get("--store"))?;
    if since_ms > until_ms { return Err(both("undo.window", &[])); }
    let dry_run = parsed.flags.contains("--dry-run");
    let request = Request { origin: origin.clone(), since_ms, until_ms, dry_run };
    let cancelled = context.cancelled;
    let mut last: Option<Instant> = None;
    let interval = Duration::from_millis(declared("Run")["progressMilliseconds"].as_u64().unwrap_or(250));
    let report = undo_deletes(&store, &worktree, &request, cancelled, &mut |stage, done, total| {
        if done >= total || last.is_none_or(|at| at.elapsed() >= interval) {
            last = Some(Instant::now());
            let _ = voice.say(context, if stage == Stage::Scan { "undo.scan" } else { "undo.restore" }, &[("origin", origin.clone()), ("done", done.to_string()), ("total", total.to_string())]);
        }
    }).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
    if parsed.flags.contains("--json") { (context.write)(&report.to_value().to_string()); }
    let count = |value: u64| value.to_string();
    voice.say(context, "undo.report", &[("mode", if dry_run { "@undo.mode.dry" } else { "@undo.mode.apply" }.to_owned()), ("origin", origin.clone()), ("candidates", count(report.candidates)), ("present", count(report.present)), ("restored", count(report.restored)), ("links", count(report.links)), ("blocked", count(report.blocked)), ("missing", count(report.missing_blob)), ("mismatch", count(report.mismatch)), ("unknown", count(report.unknown)), ("scanned", count(report.scanned))])?;
    if report.cancelled { voice.say(context, "undo.cancelled", &[])?; return Ok(130); }
    Ok(0)
}
