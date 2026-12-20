//! 🔍️ `repo replica verify`: rehashes the shared tree and compares it with the persisted state and the folded store; the drift list is empty exactly when all three agree on every shared path. Twin of `verifyV1` of `../../../../../🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts` (the git index check stays with the daemon).
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json `VerifyReport`

use semio_framework_repo_cli_replica_verbs::{both, identity::{locked, Identity}, locate, machine_of, notice_languages, parse, Context, Voice};
use semio_framework_replica_boundary::{hash::hash_file, policy::shared, scan::scan_shared};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::absolute;
use semio_framework_replica_engine_refresh::stage::Hosted;
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_lock::{acquire, paths, wall_ms, Refusal};
use semio_framework_replica_git::{runner::Process, stage::Stage};
use serde_json::{json, Value};
use std::{collections::{hash_map::RandomState, BTreeSet}, fs, hash::{BuildHasher, Hasher}, io::Write, path::{Path, PathBuf}, process::{Command, Stdio}, thread, time::Duration};

const LIMIT: usize = 1000;

fn drift(path: &str, kind: &str, expected: Option<String>, actual: Option<String>) -> Value {
    let mut row = json!({"path": path, "kind": kind});
    if let Some(expected) = expected { row["expected"] = Value::from(expected); }
    if let Some(actual) = actual { row["actual"] = Value::from(actual); }
    row
}

/// 🔃️ Sorts drift rows: worktree paths first, `.git/` paths last, each group by path; twin of the sort of `verifyV1`.
pub fn sort_rows(rows: &mut [Value]) {
    rows.sort_by(|left, right| { let key = |row: &Value| (row["path"].as_str().unwrap_or_default().starts_with(".git/"), row["path"].as_str().map(str::to_owned)); key(left).cmp(&key(right)) });
}

/// 🔍️ Compares the tree, the state and the folded manifest of an open replica; returns the sorted drift rows and how many shared paths were checked.
pub fn compare(replica: &Replica, cancelled: &dyn Fn() -> bool) -> (Vec<Value>, usize, Vec<(String, String)>) {
    let rules = replica.rules();
    let scan = scan_shared(&replica.settings.worktree, &rules, cancelled, None, None).ok();
    let refused: Vec<(String, String)> = scan.as_ref().map(|scan| scan.refused.iter().map(|(path, why)| (path.clone(), why.name().to_owned())).collect()).unwrap_or_default();
    let mut found: Vec<String> = scan.map(|scan| scan.entries.into_iter().map(|entry| entry.path).collect()).unwrap_or_default();
    found.extend(replica.files.iter().filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).map(|(path, _)| path.clone()));
    found.sort();
    found.dedup();
    let (mut rows, mut seen) = (Vec::new(), BTreeSet::new());
    for path in &found {
        seen.insert(path.clone());
        let target = absolute(&replica.settings.worktree, path);
        let meta = fs::symlink_metadata(&target).ok();
        let entry = replica.manifest.get(path);
        if meta.is_none() { seen.remove(path); continue; }
        match entry.map(|entry| &entry.operation) {
            None | Some(Operation::Delete) => rows.push(drift(path, "extra-local", Some("absent".to_owned()), None)),
            Some(Operation::Link { target: expected }) => {
                let actual = meta.as_ref().filter(|meta| meta.file_type().is_symlink()).and_then(|_| fs::read_link(&target).ok()).map(|link| link.to_string_lossy().into_owned());
                if actual.as_deref() != Some(expected.as_str()) { rows.push(drift(path, "target", Some(expected.clone()), Some(actual.unwrap_or_else(|| "file".to_owned())))); }
            }
            Some(Operation::Put { sha256, .. }) => {
                let hashed = meta.as_ref().filter(|meta| meta.is_file()).and_then(|_| hash_file(&target).ok()).map(|hashed| hashed.sha256);
                if hashed.as_deref() != Some(sha256.as_str()) { rows.push(drift(path, "content", Some(sha256.clone()), Some(hashed.unwrap_or_else(|| "link".to_owned())))); continue; }
                let Some(known) = replica.files.get(path).filter(|known| !replica.queue.contains(path) && !matches!(known.entry.operation, Operation::Delete)) else { continue };
                let wanted = entry.map(|entry| entry.hlc.clone()).unwrap_or_default();
                if known.entry.hlc != wanted { rows.push(drift(path, "state", Some(wanted), Some(known.entry.hlc.clone()))); }
                else if matches!(&known.entry.operation, Operation::Put { sha256: held, .. } if Some(held) != hashed.as_ref()) { rows.push(drift(path, "state", Some(sha256.clone()), hashed)); }
            }
        }
    }
    for (path, entry) in &replica.manifest {
        if seen.contains(path) || matches!(entry.operation, Operation::Delete) || !shared(path, false, &rules) { continue; }
        if replica.files.get(path).is_some_and(|known| matches!(known.entry.operation, Operation::Delete) && known.entry.hlc == entry.hlc) { continue; }
        let expected = match &entry.operation { Operation::Put { sha256, .. } => sha256.clone(), Operation::Link { target } => target.clone(), Operation::Delete => String::new() };
        rows.push(drift(path, "missing-local", Some(expected), None));
    }
    sort_rows(&mut rows);
    (rows, found.len(), refused)
}

/// 🌿️ Compares the stage of the local git index with the fold of the shared stage registers; a drift row of `.git/index` when they differ, nothing when they agree or the stage cannot be checked.
pub fn compare_index(replica: &mut Replica, cancelled: &dyn Fn() -> bool) -> Option<Value> {
    let host = Hosted::new(replica);
    let answer = Stage::default().verify(&Process, &host, cancelled);
    (!answer.ok).then(|| drift(".git/index", "content", answer.expected, answer.actual))
}

/// 🔍️ Opens the replica of an identity under its lock and compares it: the drift rows (the stage of the index included), the number of shared paths checked and the paths the path policy refuses.
pub fn check(identity: &Identity, context: &Context<'_>) -> Result<(Vec<Value>, usize, Vec<(String, String)>), String> {
    let cancelled = context.cancelled;
    let answer = locked(context, identity, |replica| {
        let (mut rows, checked, refused) = compare(replica, cancelled);
        if let Some(row) = compare_index(replica, cancelled) { rows.push(row); sort_rows(&mut rows); }
        Ok((rows, checked, refused))
    })?;
    answer.map_err(|code| format!("cancelled:{code}"))
}

/// 🧮️ Counts drift rows by kind and path prefix (`.git/<directory>` below `.git/`, else the first path segment), sorted by kind then prefix; twin of `driftSummaryV1`.
pub fn summarize(rows: &[Value]) -> Vec<Value> {
    let mut counts: std::collections::BTreeMap<(String, String), u64> = std::collections::BTreeMap::new();
    for row in rows {
        let path = row["path"].as_str().unwrap_or_default();
        let parts: Vec<&str> = path.split('/').collect();
        let prefix = if parts[0] == ".git" && parts.len() > 2 { format!(".git/{}", parts[1]) } else { parts[0].to_owned() };
        *counts.entry((row["kind"].as_str().unwrap_or_default().to_owned(), prefix)).or_default() += 1;
    }
    counts.into_iter().map(|((kind, prefix), count)| json!({"kind": kind, "prefix": prefix, "count": count})).collect()
}

/// 🧬️ The object id of a loose object path `.git/objects/xx/<38 hex>`.
fn loose_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix(".git/objects/")?;
    let (directory, name) = rest.split_once('/')?;
    (directory.len() == 2 && name.len() == 38 && rest.bytes().all(|byte| byte == b'/' || byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).then(|| format!("{directory}{name}"))
}

/// 📦️ The ids among `ids` that the local git object database holds, by one `git cat-file --batch-check`; empty when git cannot answer.
fn held_objects(worktree: &Path, ids: &[String]) -> BTreeSet<String> {
    let Ok(mut child) = Command::new("git").arg("-C").arg(worktree).args(["cat-file", "--batch-check"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return BTreeSet::new() };
    let Some(mut input) = child.stdin.take() else { return BTreeSet::new() };
    let wanted = ids.join("\n") + "\n";
    let writer = thread::spawn(move || { let _ = input.write_all(wanted.as_bytes()); });
    let Ok(output) = child.wait_with_output() else { return BTreeSet::new() };
    let _ = writer.join();
    String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| { let mut words = line.split(' '); let id = words.next()?; (words.next()? != "missing").then(|| id.to_owned()) }).collect()
}

/// 🧹️ Drops the loose-object rows that are no drift: a loose object that git still holds (its loose file was packed away or differs in compression only), and a missing one that git does not hold either (pruned unreachable); returns the rows left and how many were pruned. Twin of the loose scope of `verifyV1`.
pub fn scope_loose(worktree: &Path, rows: Vec<Value>) -> (Vec<Value>, usize) {
    let candidate = |row: &Value| matches!(row["kind"].as_str(), Some("missing-local" | "content" | "torn")) && row["path"].as_str().and_then(loose_id).is_some();
    let ids: Vec<String> = rows.iter().filter(|row| candidate(row)).filter_map(|row| row["path"].as_str().and_then(loose_id)).collect();
    if ids.is_empty() { return (rows, 0); }
    let held = held_objects(worktree, &ids);
    let mut pruned = 0;
    let kept = rows.into_iter().filter(|row| {
        if !candidate(row) { return true; }
        let id = row["path"].as_str().and_then(loose_id).unwrap_or_default();
        if held.contains(&id) { return false; }
        if row["kind"] == "missing-local" { pruned += 1; return false; }
        true
    }).collect();
    (kept, pruned)
}

/// 🔍️ Like `check`, with the loose-object scope applied: the drift rows, the shared paths checked, the refused paths and the pruned loose objects.
pub fn check_scoped(identity: &Identity, context: &Context<'_>) -> Result<(Vec<Value>, usize, Vec<(String, String)>, usize), String> {
    let (rows, checked, refused) = check(identity, context)?;
    let (rows, pruned) = scope_loose(&identity.worktree, rows);
    Ok((rows, checked, refused, pruned))
}

/// 🙋️ What a verify reports: the drift rows, the shared paths checked, the refused paths and the true totals of both lists.
pub struct Found { pub rows: Vec<Value>, pub checked: usize, pub refused: Vec<(String, String)>, pub total: usize, pub refused_total: usize, pub summary: Vec<Value> }

/// 🔍️ The identity (pid and start time) of the daemon that holds the lock of this machine, so that a request follows a restart: a daemon that took it and went away leaves it unanswered.
fn daemon_of(directory: &Path) -> Option<String> {
    let value: Value = serde_json::from_str(&fs::read_to_string(directory.join("daemon.lock")).ok()?).ok()?;
    Some(format!("{}:{}", value["pid"], value["startMs"]))
}

/// 📡️ Asks the running daemon of the worktree to verify through its control channel (`.cache/f/verify-request.json`, answer in `.cache/f/verify-report.json`) instead of refusing, and waits for the report that carries the nonce of the request.
pub fn ask_daemon(identity: &Identity, context: &Context<'_>, limit: Duration) -> Result<Option<Found>, String> {
    let directory = identity.worktree.join(".cache").join("f");
    let (request, report) = (directory.join("verify-request.json"), directory.join("verify-report.json"));
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(u64::from(std::process::id()) ^ wall_ms());
    let nonce = format!("{:016x}-{}", hasher.finish(), wall_ms());
    let post = || fs::write(&request, json!({"version": 1, "nonce": nonce}).to_string()).map_err(|error| error.to_string());
    post()?;
    let mut daemon = daemon_of(&directory);
    let until = wall_ms() + limit.as_millis() as u64;
    while wall_ms() < until {
        if (context.cancelled)() { let _ = fs::remove_file(&request); return Ok(None); }
        let now = daemon_of(&directory);
        if now.is_some() && now != daemon { daemon = now; post()?; }
        if let Some(value) = fs::read_to_string(&report).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).filter(|value| value["nonce"] == nonce.as_str()) {
            if let Some(error) = value["error"].as_str() { return Err(error.to_owned()); }
            let answer = &value["report"];
            let rows = answer["drift"].as_array().cloned().unwrap_or_default();
            let refused = answer["refused"].as_array().into_iter().flatten().map(|row| (row["path"].as_str().unwrap_or_default().to_owned(), row["reason"].as_str().unwrap_or_default().to_owned())).collect();
            return Ok(Some(Found { rows, checked: answer["checked"].as_u64().unwrap_or(0) as usize, refused, total: answer["total"].as_u64().unwrap_or(0) as usize, refused_total: answer["refusedTotal"].as_u64().unwrap_or(0) as usize, summary: answer["summary"].as_array().cloned().unwrap_or_default() }));
        }
        thread::sleep(Duration::from_millis(500));
    }
    let _ = fs::remove_file(&request);
    Err("Replica verify timed out waiting for the daemon".to_owned())
}

/// 🔍️ Runs `verify [--json]`: 0 when tree, state and store agree, 1 on drift.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("verify", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let (origin, group, machine_store) = machine_of(&worktree)?.ok_or_else(|| both("error.identity", &[]))?;
    let store: PathBuf = parsed.values.get("--store").map_or_else(|| machine_store.into(), |given| locate(&context.root, given));
    let key = fs::read_to_string(worktree.join(".cache").join("f").join("machine.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["key"].as_str().map(str::to_owned)).unwrap_or_default();
    let identity = Identity { worktree, store, origin, group, key };
    let daemon = match acquire(&paths(&identity.worktree), &identity.origin, context.cancelled) { Ok(guard) => { guard.release(); false } Err(Refusal::Busy(_)) => true, Err(Refusal::Cancelled) => return Ok(130), Err(Refusal::Io(error)) => return Err(error.to_string()) };
    let found = if daemon {
        match ask_daemon(&identity, context, Duration::from_secs(3600))? { Some(found) => found, None => return Ok(130) }
    } else {
        let (rows, checked, refused, pruned) = match check_scoped(&identity, context) { Ok(found) => found, Err(text) if text.starts_with("cancelled:") => return Ok(130), Err(text) => return Err(text) };
        let (total, refused_total, mut summary) = (rows.len(), refused.len(), summarize(&rows));
        if pruned > 0 { summary.push(json!({"kind": "pruned-loose", "prefix": ".git/objects", "count": pruned})); }
        Found { rows, checked, refused, total, refused_total, summary }
    };
    if (context.cancelled)() { return Ok(130); }
    let Found { rows, checked, refused, total, refused_total, summary } = found;
    let ok = total == 0;
    if parsed.flags.contains("--json") {
        let list: Vec<Value> = refused.iter().take(LIMIT).map(|(path, reason)| json!({"path": path, "reason": reason})).collect();
        let report = json!({"version": 1, "ok": ok, "checked": checked, "total": total, "truncated": total > LIMIT, "drift": rows.iter().take(LIMIT).collect::<Vec<_>>(), "summary": summary, "refusedTotal": refused_total, "refused": list});
        (context.write)(&report.to_string());
        return Ok(i32::from(!ok));
    }
    if ok { voice.say(context, "verify.ok", &[("checked", checked.to_string())])?; } else {
        voice.say(context, "verify.drift", &[("count", total.to_string()), ("checked", checked.to_string())])?;
        for row in rows.iter().take(50) { voice.say(context, "verify.item", &[("kind", format!("@verify.kind.{}", row["kind"].as_str().unwrap_or_default())), ("path", row["path"].as_str().unwrap_or_default().to_owned())])?; }
        if total > 50 { voice.say(context, "verify.more", &[("count", (total - 50).to_string())])?; }
    }
    if refused_total > 0 {
        voice.say(context, "verify.refused", &[("count", refused_total.to_string())])?;
        for (path, reason) in refused.iter().take(50) { voice.say(context, "verify.refused.item", &[("reason", reason.clone()), ("path", path.clone())])?; }
        if refused_total > 50 { voice.say(context, "verify.more", &[("count", (refused_total - 50).to_string())])?; }
    }
    Ok(i32::from(!ok))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
