//! 🧱️ `repo replica compaction`: plans or applies the compaction of the whole store (snapshot, retirement of journal segments, blob reclaim, old snapshots, litter), through the compaction crate, with progress and cooperative cancellation. Twin of the `compaction` operation of `../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`.
//! @see ../../../../../🤝️shared-worktree/🗜️compaction/🟦️.ts

use semio_framework_repo_cli_replica_verbs::{both, locate, machine_of, notice_languages, parse, status::bytes_text, undo::store_of, Context, Voice};
use semio_framework_compaction::{fleet_compact, Event, Mode, Settings, Skipped};
use semio_framework_replica_lock::wall_ms;
use serde_json::Value;
use std::time::{Duration, Instant};

const TOPOLOGY: &str = include_str!("../../../../../🤝️shared-worktree/🗺️topology/🔣️.json");

/// 🧱️ Runs `compaction (--plan | --apply) [--no-blobs] [--json] [--origin <id>] [--store <path>] [--worktree <path>]`: 0 on a finished plan or run (also with nothing to do), 1 when another machine compacts, the store needs a rejoin or the blob reclaim had to stop.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("compaction", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let (plan, apply) = (parsed.flags.contains("--plan"), parsed.flags.contains("--apply"));
    if plan == apply { return Err(both("error.compaction", &[])); }
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let origin = match parsed.values.get("--origin") { Some(origin) => origin.clone(), None => machine_of(&worktree)?.ok_or_else(|| both("error.identity", &[]))?.0 };
    let store = store_of(context, &worktree, parsed.values.get("--store"))?;
    let topology: Value = serde_json::from_str(TOPOLOGY).map_err(|error| error.to_string())?;
    let settings = Settings::from_value(&topology["replica"]["compaction"]).ok_or("Declared compaction settings required")?;
    let cancelled = context.cancelled;
    let (mut last, mut shown) = (None::<Instant>, Vec::<(usize, usize)>::new());
    let mut sink = |event: Event| {
        let (done, total) = match event { Event::Fold(done, total) => (done, total), Event::Retire(done, total) => (done as usize, total as usize), Event::Reclaim { done, total, .. } => (done, total), _ => return };
        if done >= total || last.is_none_or(|at| at.elapsed() >= Duration::from_millis(250)) { last = Some(Instant::now()); shown.push((done, total)); }
    };
    let result = fleet_compact(&store, &origin, &settings, if apply { Mode::Apply } else { Mode::Plan }, !parsed.flags.contains("--no-blobs"), &wall_ms, cancelled, &mut sink);
    let result = match result { Err(semio_framework_replica_journal::Error::Cancelled) => return Ok(130), other => other.map_err(|error| error.message(semio_framework_replica_journal::Language::En))? };
    if !parsed.flags.contains("--json") { for (done, total) in shown { voice.say(context, "progress.fold", &[("done", done.to_string()), ("total", total.to_string())])?; } }
    let code = i32::from(matches!(result.skipped, Some(Skipped::Locked | Skipped::Refused | Skipped::Aborted)));
    if parsed.flags.contains("--json") { (context.write)(&result.to_json().to_string()); return Ok(code); }
    if let Some(why @ (Skipped::Locked | Skipped::Refused | Skipped::Empty | Skipped::NoSnapshot)) = result.skipped { voice.say(context, &format!("compaction.{}", why.word()), &[])?; return Ok(code); }
    for (origin, why) in &result.ignored { voice.say(context, "compaction.ignored", &[("origin", origin.clone()), ("why", format!("@compaction.why.{}", why.word()))])?; }
    voice.say(context, if apply { "compaction.done" } else { "compaction.plan" }, &[("entries", result.entries.to_string()), ("segments", result.segments.to_string()), ("segmentbytes", bytes_text(result.segment_bytes)), ("blobs", result.blobs.to_string()), ("blobbytes", bytes_text(result.blob_bytes)), ("pending", result.pending.to_string()), ("pendingbytes", bytes_text(result.pending_bytes)), ("snapshots", result.snapshots.to_string())])?;
    if result.skipped == Some(Skipped::Aborted) { voice.say(context, "compaction.aborted", &[])?; }
    Ok(code)
}
