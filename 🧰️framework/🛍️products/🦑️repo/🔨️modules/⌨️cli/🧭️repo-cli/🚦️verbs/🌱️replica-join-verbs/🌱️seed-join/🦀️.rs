//! 🌱️ `repo replica seed` and `repo replica join`: seed the store from the first machine and join a machine to an existing store, on the engine of the Rust daemon, with the machine identity written to `.cache/f/machine.json`. Twins of the `seed` and `join` operations of `../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`; the adoption of a differing tree (`join --adopt`) is a verb of its own.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts

use semio_framework_repo_cli_replica_verbs::{both, identity::{engine, identify, locked, write_machine}, notice_languages, parse, status::bytes_text, Context, Voice};
use semio_framework_replica_engine::Replica;
use std::fs;

/// 🌱️ Runs `seed`: creates the store directories and publishes the whole shared tree; 0 when done.
pub fn seed(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("seed", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let identity = identify(context, &parsed)?;
    voice.say(context, "seed.start", &[("worktree", identity.worktree.to_string_lossy().into_owned()), ("store", identity.store.to_string_lossy().into_owned()), ("origin", identity.origin.clone()), ("group", identity.group.clone())])?;
    let store = semio_framework_replica_journal::store::store_paths(&identity.store);
    for directory in [&store.root, &store.origins, &store.blobs, &store.tmp, &store.snapshots] { fs::create_dir_all(directory).map_err(|error| error.to_string())?; }
    write_machine(&identity)?;
    let report = match locked(context, &identity, |replica| replica.publish_all().map_err(engine))? { Ok(report) => report, Err(code) => return Ok(code) };
    voice.say(context, "seed.done", &[("files", report.published.to_string()), ("bytes", bytes_text(report.bytes))])?;
    Ok(0)
}

fn differing(replica: &Replica, cancelled: &dyn Fn() -> bool) -> usize { replica.walk_paths(cancelled).into_iter().filter(|path| !replica.files.contains_key(path)).count() }

/// 🧳️ Runs `join`: folds the journal, adopts the files that match and applies the rest; a fresh worktree whose shared files differ from the store joins receive-only (the rebaseline marker): every differing file is kept under `lost/` and set back to the fleet's head, and nothing is published until the replica caught up, so neither the fleet nor the joining machine loses work; 0 when nothing is left queued, 1 when something is.
pub fn join(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("join", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    if parsed.flags.contains("--adopt") { return crate::adopt::commands::join_adopt(context, &voice, &parsed); }
    if parsed.flags.contains("--dry-run") || parsed.flags.contains("--force") || parsed.values.contains_key("--sample") { return Err(both("error.adopt.options", &[])); }
    let identity = identify(context, &parsed)?;
    voice.say(context, "join.start", &[("worktree", identity.worktree.to_string_lossy().into_owned()), ("store", identity.store.to_string_lossy().into_owned()), ("origin", identity.origin.clone()), ("group", identity.group.clone())])?;
    if !semio_framework_replica_journal::store::store_paths(&identity.store).root.is_dir() { return Err(format!("Replica store not found: {}", semio_framework_replica_journal::store::store_paths(&identity.store).root.display())); }
    write_machine(&identity)?;
    let cancelled = context.cancelled;
    let fresh = !["state.ckp", "state.wal"].iter().any(|name| identity.worktree.join(".cache").join("f").join(name).exists());
    let outcome = locked(context, &identity, |replica| {
        let differs = if fresh { differing(replica, cancelled) } else { 0 };
        if differs > 0 { replica.mark_rebaseline(serde_json::json!({"by": "join", "reason": "differing"})); }
        let total = replica.files.len() + replica.queue.len();
        let adopted = replica.files.len();
        loop {
            if cancelled() { break; }
            let followed = replica.follow_once().map_err(engine)?;
            if replica.queue.is_empty() || followed.applied + followed.dropped + followed.kept == 0 { break; }
        }
        Ok((total, adopted, replica.queue.len(), differs))
    })?;
    let (files, adopted, queued, differs) = match outcome { Ok(result) => result, Err(code) => return Ok(code) };
    if cancelled() { return Ok(130); }
    if differs > 0 { voice.say(context, "join.rebaseline", &[("count", differs.to_string())])?; }
    voice.say(context, "join.done", &[("files", files.to_string()), ("adopted", adopted.to_string()), ("queued", queued.to_string())])?;
    Ok(i32::from(queued > 0))
}
