//! 🔍️ `repo replica verify`: rehashes the shared tree and compares it with the persisted state and the folded store; the drift list is empty exactly when all three agree on every shared path. Twin of `verifyV1` of `../../../../../🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts` (the git index check stays with the daemon).
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json `VerifyReport`

use semio_framework_repo_cli_replica_verbs::{both, identity::{locked, Identity}, locate, machine_of, notice_languages, parse, Context, Voice};
use semio_framework_replica_boundary::{hash::hash_file, policy::shared, scan::scan_shared};
use semio_framework_replica_engine::{absolute, stage::Hosted, Replica};
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_git::{runner::Process, stage::Stage};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::PathBuf};

const LIMIT: usize = 1000;

fn drift(path: &str, kind: &str, expected: Option<String>, actual: Option<String>) -> Value {
    let mut row = json!({"path": path, "kind": kind});
    if let Some(expected) = expected { row["expected"] = Value::from(expected); }
    if let Some(actual) = actual { row["actual"] = Value::from(actual); }
    row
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
    rows.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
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
        if let Some(row) = compare_index(replica, cancelled) { rows.push(row); rows.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str())); }
        Ok((rows, checked, refused))
    })?;
    answer.map_err(|code| format!("cancelled:{code}"))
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
    let (rows, checked, refused) = match check(&identity, context) { Ok(found) => found, Err(text) if text.starts_with("cancelled:") => return Ok(130), Err(text) => return Err(text) };
    if (context.cancelled)() { return Ok(130); }
    let ok = rows.is_empty();
    if parsed.flags.contains("--json") {
        let list: Vec<Value> = refused.iter().take(LIMIT).map(|(path, reason)| json!({"path": path, "reason": reason})).collect();
        let report = json!({"version": 1, "ok": ok, "checked": checked, "total": rows.len(), "truncated": rows.len() > LIMIT, "drift": rows.iter().take(LIMIT).collect::<Vec<_>>(), "refusedTotal": refused.len(), "refused": list});
        (context.write)(&report.to_string());
        return Ok(i32::from(!ok));
    }
    if ok { voice.say(context, "verify.ok", &[("checked", checked.to_string())])?; } else {
        voice.say(context, "verify.drift", &[("count", rows.len().to_string()), ("checked", checked.to_string())])?;
        for row in rows.iter().take(50) { voice.say(context, "verify.item", &[("kind", format!("@verify.kind.{}", row["kind"].as_str().unwrap_or_default())), ("path", row["path"].as_str().unwrap_or_default().to_owned())])?; }
        if rows.len() > 50 { voice.say(context, "verify.more", &[("count", (rows.len() - 50).to_string())])?; }
    }
    if !refused.is_empty() {
        voice.say(context, "verify.refused", &[("count", refused.len().to_string())])?;
        for (path, reason) in refused.iter().take(50) { voice.say(context, "verify.refused.item", &[("reason", reason.clone()), ("path", path.clone())])?; }
        if refused.len() > 50 { voice.say(context, "verify.more", &[("count", (refused.len() - 50).to_string())])?; }
    }
    Ok(i32::from(!ok))
}
