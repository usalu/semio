//! 🌱️ `repo replica seed` and `repo replica join`: seed the store from the first machine and join a machine to an existing store, on the engine of the Rust daemon, with the machine identity written to `.cache/f/machine.json`. Twins of the `seed` and `join` operations of `../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`; `relocate` joins the new tree through `join_in`.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts

use semio_framework_repo_cli_replica_verbs::{identity::{engine, identify, locked, write_machine, Identity}, notice_languages, parse, status::bytes_text, Context, Voice};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::{absolute, wall};
use semio_framework_replica_engine_refresh::{follow::Follow, publish::Publish};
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

fn modified_ms(replica: &Replica, path: &str) -> u64 {
    fs::symlink_metadata(absolute(&replica.settings.worktree, path)).ok().and_then(|meta| meta.modified().ok()).and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |span| span.as_millis() as u64)
}

fn differing(replica: &Replica, cancelled: &dyn Fn() -> bool) -> (usize, u64) {
    replica.walk_paths(cancelled).into_iter().filter(|path| !replica.files.contains_key(path)).fold((0, 0), |(count, newest), path| (count + 1, newest.max(modified_ms(replica, &path))))
}

/// ⏸️ How often and how long a join waits when a pass applied nothing while entries stay queued (a ref whose objects are not there yet, a file inside the racy window): the queue mostly drains before the join returns, and an entry that stays is left to the daemon.
const JOIN_IDLE_ROUNDS: u32 = 4;
const JOIN_IDLE_MILLISECONDS: u64 = 500;

/// 🧾️ What a join did: the paths it knows, those that already matched, those still queued and the shared files that differed from the store (a positive count means the machine joined receive-only).
#[derive(Clone, Copy, Debug)]
pub struct Joined { pub files: usize, pub adopted: usize, pub queued: usize, pub differing: usize }

/// 🧳️ Joins the worktree of `identity` to its store: folds the journal, keeps the files that match and applies the rest; a fresh worktree whose shared files differ from the store joins receive-only (the rebaseline marker): every differing file is kept under `lost/` and set back to the fleet's head, and nothing is published until the replica caught up, so neither the fleet nor the joining machine loses work. A worktree is fresh while it has no replica state (`state.ckp`, `state.wal`), also when a carried `machine.json` is there already, or while its replica holds no file and no queue (a first join that stopped before it surveyed). The marker is stamped after the newest differing file, so a pre-existing file with a modification time in the future never counts as an edit on top. `Err(code)` when the lock is held or the call was cancelled.
pub fn join_in(context: &mut Context<'_>, identity: &Identity) -> Result<Result<Joined, i32>, String> {
    let store = semio_framework_replica_journal::store::store_paths(&identity.store).root;
    if !store.is_dir() { return Err(format!("Replica store not found: {}", store.display())); }
    write_machine(identity)?;
    let cancelled = context.cancelled;
    let fresh = !["state.ckp", "state.wal"].iter().any(|name| identity.worktree.join(".cache").join("f").join(name).exists());
    let outcome = locked(context, identity, |replica| {
        let (differing, newest) = if fresh || replica.files.len() + replica.queue.len() == 0 { differing(replica, cancelled) } else { (0, 0) };
        if differing > 0 { replica.mark_rebaseline(serde_json::json!({"by": "join", "reason": "differing", "atMs": wall(&replica.settings).max(newest + 1)})); }
        let (files, adopted) = (replica.files.len() + replica.queue.len(), replica.files.len());
        let mut idle = 0;
        loop {
            if cancelled() { break; }
            let followed = replica.follow_once().map_err(engine)?;
            if replica.queue.is_empty() { break; }
            if followed.applied + followed.dropped > 0 { idle = 0; continue; }
            idle += 1;
            if idle > JOIN_IDLE_ROUNDS { break; }
            std::thread::sleep(std::time::Duration::from_millis(JOIN_IDLE_MILLISECONDS));
        }
        Ok(Joined { files, adopted, queued: replica.queue.len(), differing })
    })?;
    Ok(match outcome { Ok(_) if cancelled() => Err(130), other => other })
}

/// 🧳️ Runs `join` (`join_in` with the identity of the arguments); 0 when nothing is left queued, 1 when something is.
pub fn join(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("join", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let identity = identify(context, &parsed)?;
    voice.say(context, "join.start", &[("worktree", identity.worktree.to_string_lossy().into_owned()), ("store", identity.store.to_string_lossy().into_owned()), ("origin", identity.origin.clone()), ("group", identity.group.clone())])?;
    let joined = match join_in(context, &identity)? { Ok(joined) => joined, Err(code) => return Ok(code) };
    if joined.differing > 0 { voice.say(context, "join.rebaseline", &[("count", joined.differing.to_string())])?; }
    voice.say(context, "join.done", &[("files", joined.files.to_string()), ("adopted", joined.adopted.to_string()), ("queued", joined.queued.to_string())])?;
    Ok(i32::from(joined.queued > 0))
}
