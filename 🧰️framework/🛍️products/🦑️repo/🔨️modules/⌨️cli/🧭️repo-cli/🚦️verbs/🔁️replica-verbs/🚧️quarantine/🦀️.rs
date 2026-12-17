//! 🚧️ `repo replica quarantine --origin <id>[,<id>] --since <time> [--dry-run] [--release] [--json]` (`--release` queues the genuine puts of held origins instead): finds the paths whose live head is a put of one of the origins inside the window that left content an earlier event or the Git HEAD already held (a republish of old content), keeps the stale bytes in `.cache/f/lost/<hlc>/<path>`, puts the content the put replaced back over the file when it still holds the stale bytes and appends one audit row per path to `.cache/f/quarantine.jsonl`. The Rust twin of the TypeScript quarantine.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts

use super::{locate, notice_languages, parse, time::parse_time, undo::store_of, Context, Voice};
use semio_framework_replica_boundary::hash::hash_file;
use semio_framework_replica_journal::{blob::blob_path, event::{Cursor, Event, Operation}, hlc::parse_hlc, read::{read_event_spans, read_head}, store::list_origins};
use semio_framework_replica_tiers::{held_stays_held, stale_content_is_stale};
use std::{collections::BTreeMap, fs, io::Write, path::Path, process::Command, time::{SystemTime, UNIX_EPOCH}};

const SEGMENTS_READ: u64 = 3;
const HISTORY_MS: u64 = 6 * 3_600_000;

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

fn head_hash(worktree: &Path, path: &str) -> Option<String> {
    let run = Command::new("git").arg("-C").arg(worktree).arg("show").arg(format!("HEAD:{path}")).output().ok().filter(|run| run.status.success())?;
    let temp = worktree.join(".cache").join("f").join("tmp").join(format!("quarantine-head-{}", std::process::id()));
    fs::create_dir_all(temp.parent()?).ok()?;
    fs::write(&temp, &run.stdout).ok()?;
    let hashed = hash_file(&temp).ok().map(|hashed| hashed.sha256);
    let _ = fs::remove_file(&temp);
    hashed
}

/// 🚧️ The base content a put was written on, read from the raw journal line of the event (the typed event drops it): `None` for a put without base or when the line is not found in the newest segments.
fn base_of(store: &Path, origin: &str, hlc: &str) -> Option<String> {
    let dir = store.join("v1").join("origins").join(origin).join("segments");
    let mut files: Vec<_> = fs::read_dir(dir).ok()?.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect();
    files.sort();
    let needle = format!("\"hlc\":\"{hlc}\"");
    files.iter().rev().take(SEGMENTS_READ as usize + 3).find_map(|file| {
        let text = fs::read_to_string(file).ok()?;
        let line = text.lines().find(|line| line.contains(&needle))?;
        let value: serde_json::Value = serde_json::from_str(line).ok()?;
        value["base"].as_str().filter(|base| !base.is_empty()).map(str::to_owned)
    })
}

fn put_of(event: &Event) -> Option<&str> { match &event.operation { Operation::Put { sha256, .. } => Some(sha256), _ => None } }

/// 🚧️ Runs the verb: 0 when done, 1 without `--origin` or `--since`.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("quarantine", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let Some(origins) = parsed.values.get("--origin").map(|text| text.split(',').filter(|name| !name.is_empty()).map(str::to_owned).collect::<Vec<_>>()) else { voice.say(context, "quarantine.origin", &[])?; return Ok(1); };
    let Some(since) = parsed.values.get("--since") else { voice.say(context, "quarantine.window", &[])?; return Ok(1); };
    let since_ms = parse_time(since).ok_or_else(|| "--since".to_owned())?;
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let store = store_of(context, &worktree, parsed.values.get("--store"))?;
    let dry_run = parsed.flags.contains("--dry-run");
    let cancelled = context.cancelled;
    let mut by_path: BTreeMap<String, Vec<Event>> = BTreeMap::new();
    let mut scanned = 0u64;
    for origin in list_origins(&store).map_err(|error| error.to_string())? {
        let Some(head) = read_head(&store, &origin).map_err(|error| error.message(semio_framework_replica_journal::Language::En))? else { continue };
        let after = Cursor { segment: (head.segment + 1).saturating_sub(SEGMENTS_READ), bytes: 0 };
        let Ok(spans) = read_event_spans(&store, &origin, Some(after), Some(SEGMENTS_READ), Some(head), None, cancelled) else { continue };
        for event in spans.events {
            if parse_hlc(&event.hlc).map_or(true, |hlc| hlc.ms + HISTORY_MS < since_ms) { continue; }
            scanned += 1;
            by_path.entry(event.path.clone()).or_default().push(event);
        }
    }
    if parsed.flags.contains("--release") { return release(context, &voice, &parsed.flags, &origins, since_ms, dry_run, &worktree, &store, by_path, scanned); }
    let (mut candidates, mut restored, mut changed, mut missing) = (0u64, 0u64, 0u64, 0u64);
    let mut rows = Vec::new();
    for (path, mut list) in by_path {
        list.sort_by(|left, right| left.hlc.cmp(&right.hlc));
        let [.., previous, live] = list.as_slice() else { continue };
        let (Some(stale), Some(replaced)) = (put_of(live), put_of(previous)) else { continue };
        let origin = live.hlc.splitn(3, '-').nth(2).unwrap_or("").to_owned();
        if !origins.contains(&origin) || parse_hlc(&live.hlc).map_or(true, |hlc| hlc.ms < since_ms) { continue; }
        let earlier: Vec<String> = list[..list.len() - 2].iter().filter_map(|event| put_of(event).map(str::to_owned)).collect();
        if !stale_content_is_stale(&earlier, replaced, stale, head_hash(&worktree, &path).as_deref(), base_of(&store, &origin, &live.hlc).as_deref()) { continue; }
        candidates += 1;
        let target = path.split('/').fold(worktree.clone(), |base, part| base.join(part));
        let outcome = match hash_file(&target) {
            Err(_) => { missing += 1; "missing" }
            Ok(here) if here.sha256 != stale => { changed += 1; "changed" }
            Ok(_) => {
                let blob = blob_path(&store, replaced).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
                if !blob.exists() { missing += 1; "missing" }
                else if dry_run { "would-restore" }
                else {
                    let lost = path.split('/').fold(worktree.join(".cache").join("f").join("lost").join(&live.hlc), |base, part| base.join(part));
                    let staged = target.with_extension(format!("quarantine-{}", std::process::id()));
                    let mode = fs::metadata(&target).map_err(|error| error.to_string())?.permissions();
                    fs::copy(&blob, &staged).map_err(|error| error.to_string())?;
                    fs::set_permissions(&staged, mode).map_err(|error| error.to_string())?;
                    if hash_file(&target).map_or(true, |again| again.sha256 != stale) { let _ = fs::remove_file(&staged); changed += 1; rows.push(serde_json::json!({"path": path, "origin": origin, "hlc": live.hlc, "stale": stale, "restored": replaced, "outcome": "changed"})); continue; }
                    fs::create_dir_all(lost.parent().ok_or("lost")?).map_err(|error| error.to_string())?;
                    fs::copy(&target, &lost).map_err(|error| error.to_string())?;
                    fs::rename(&staged, &target).map_err(|error| { let _ = fs::remove_file(&staged); error.to_string() })?;
                    let audit = worktree.join(".cache").join("f").join("quarantine.jsonl");
                    let row = serde_json::json!({"version": 1, "wallMs": now_ms(), "path": path, "origin": origin, "hlc": live.hlc, "stale": stale, "restored": replaced, "outcome": "restored"});
                    fs::OpenOptions::new().create(true).append(true).open(audit).and_then(|mut file| writeln!(file, "{row}")).map_err(|error| error.to_string())?;
                    restored += 1;
                    "restored"
                }
            }
        };
        rows.push(serde_json::json!({"path": path, "origin": origin, "hlc": live.hlc, "stale": stale, "restored": replaced, "outcome": outcome}));
        voice.say(context, "quarantine.row", &[("path", path.clone()), ("stale", stale[..12.min(stale.len())].to_owned()), ("restored", replaced[..12.min(replaced.len())].to_owned()), ("origin", origin), ("hlc", live.hlc.clone()), ("outcome", outcome.to_owned())])?;
    }
    if parsed.flags.contains("--json") { (context.write)(&serde_json::json!({"version": 1, "dryRun": dry_run, "scanned": scanned, "candidates": candidates, "restored": restored, "changed": changed, "missing": missing, "rows": rows}).to_string()); }
    voice.say(context, "quarantine.report", &[("mode", if dry_run { "@undo.mode.dry" } else { "@undo.mode.apply" }.to_owned()), ("candidates", candidates.to_string()), ("origins", origins.join(", ")), ("restored", restored.to_string()), ("changed", changed.to_string()), ("missing", missing.to_string()), ("scanned", scanned.to_string())])?;
    Ok(0)
}

/// 🔓️ The release sweep (`--release`): queues in `.cache/f/release-queue.jsonl` the live puts of the held origins that are not a stale tree (`held_stays_held`), leaves deletes and stale trees held, audits every row in `.cache/f/release.jsonl`; a dry run writes nothing (twin of `releaseHeldPutsV1`).
#[allow(clippy::too_many_arguments)]
fn release(context: &mut Context<'_>, voice: &Voice, flags: &std::collections::BTreeSet<String>, origins: &[String], since_ms: u64, dry_run: bool, worktree: &Path, store: &Path, by_path: BTreeMap<String, Vec<Event>>, scanned: u64) -> Result<i32, String> {
    let (mut rows, mut queue) = (Vec::new(), Vec::new());
    let (mut released, mut stale_count, mut applied, mut deletes) = (0u64, 0u64, 0u64, 0u64);
    for (path, mut list) in by_path {
        list.sort_by(|left, right| left.hlc.cmp(&right.hlc));
        let Some(live) = list.last() else { continue };
        let origin = live.hlc.splitn(3, '-').nth(2).unwrap_or("").to_owned();
        if !origins.contains(&origin) || parse_hlc(&live.hlc).map_or(true, |hlc| hlc.ms < since_ms) || path.starts_with(".git/") { continue; }
        let Some(sha) = put_of(live) else { if matches!(live.operation, Operation::Delete) { deletes += 1; rows.push(("delete", path, origin, live.hlc.clone(), String::new())); } continue };
        let target = path.split('/').fold(worktree.to_path_buf(), |base, part| base.join(part));
        if hash_file(&target).is_ok_and(|here| here.sha256 == sha) { applied += 1; rows.push(("applied", path, origin, live.hlc.clone(), sha.to_owned())); continue; }
        let mut end = list.len() - 1;
        while end > 0 && origins.contains(&list[end - 1].hlc.splitn(3, '-').nth(2).unwrap_or("").to_owned()) && put_of(&list[end - 1]) == Some(sha) { end -= 1; }
        let head = if end >= 1 { put_of(&list[end - 1]).map(str::to_owned) } else { None };
        let ring: Vec<String> = list[..end].iter().filter_map(|event| put_of(event).map(str::to_owned)).collect();
        let base = base_of(store, &origin, &live.hlc);
        if held_stays_held(&ring, head.as_deref(), sha, base.as_deref(), false) { stale_count += 1; rows.push(("stale", path, origin, live.hlc.clone(), sha.to_owned())); continue; }
        released += 1;
        if !dry_run {
            let raw = {
                let dir = store.join("v1").join("origins").join(&origin).join("segments");
                let mut files: Vec<_> = fs::read_dir(dir).map_err(|error| error.to_string())?.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect();
                files.sort();
                let needle = format!("\"hlc\":\"{}\"", live.hlc);
                files.iter().rev().take(SEGMENTS_READ as usize + 3).find_map(|file| fs::read_to_string(file).ok()?.lines().find(|line| line.contains(&needle)).and_then(|line| serde_json::from_str::<serde_json::Value>(line).ok()))
            };
            if let Some(event) = raw { queue.push(serde_json::json!({"origin": origin, "event": event}).to_string()); }
        }
        rows.push((if dry_run { "would-release" } else { "released" }, path, origin, live.hlc.clone(), sha.to_owned()));
    }
    if !dry_run && !rows.is_empty() {
        let directory = worktree.join(".cache").join("f");
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let append = |name: &str, lines: &[String]| -> Result<(), String> { if lines.is_empty() { return Ok(()); } fs::OpenOptions::new().create(true).append(true).open(directory.join(name)).and_then(|mut file| writeln!(file, "{}", lines.join("\n"))).map_err(|error| error.to_string()) };
        append("release-queue.jsonl", &queue)?;
        let audit: Vec<String> = rows.iter().map(|(outcome, path, origin, hlc, sha)| serde_json::json!({"version": 1, "wallMs": now_ms(), "path": path, "origin": origin, "hlc": hlc, "sha256": sha, "outcome": outcome}).to_string()).collect();
        append("release.jsonl", &audit)?;
    }
    for (outcome, path, origin, hlc, _) in &rows { if !matches!(*outcome, "applied") { voice.say(context, "quarantine.release.row", &[("outcome", (*outcome).to_owned()), ("path", path.clone()), ("origin", origin.clone()), ("hlc", hlc.clone())])?; } }
    if flags.contains("--json") { (context.write)(&serde_json::json!({"version": 1, "dryRun": dry_run, "scanned": scanned, "released": released, "stale": stale_count, "applied": applied, "deletes": deletes, "rows": rows.iter().map(|(outcome, path, origin, hlc, sha)| serde_json::json!({"path": path, "origin": origin, "hlc": hlc, "sha256": sha, "outcome": outcome})).collect::<Vec<_>>()}).to_string()); }
    voice.say(context, "quarantine.release.report", &[("mode", if dry_run { "@undo.mode.dry" } else { "@undo.mode.apply" }.to_owned()), ("origins", origins.join(", ")), ("released", released.to_string()), ("stale", stale_count.to_string()), ("applied", applied.to_string()), ("deletes", deletes.to_string()), ("scanned", scanned.to_string())])?;
    Ok(0)
}
