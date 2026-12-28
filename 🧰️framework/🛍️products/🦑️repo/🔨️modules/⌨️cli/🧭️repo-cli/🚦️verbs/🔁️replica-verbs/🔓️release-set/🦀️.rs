//! 🔓️ `repo replica release-set`: lists the members of a set its author never completed (`origins/<origin>/open-set.json`) and, once `--count` names their number, releases them on this machine (`.cache/f/released-sets.jsonl`).
//! @see ../../../../../🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json `OpenSetRecord`

use super::{locate, notice_languages, parse, undo::store_of, Context, Voice};
use semio_framework_replica_lock::{paths, wall_ms};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, io::Write};

/// 🔓️ Runs the verb: 0 when the members are released, 1 when nothing is held or the number is not confirmed.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("release-set", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let Some(origin) = parsed.values.get("--origin") else { voice.say(context, "releaseSet.origin", &[])?; return Ok(1); };
    let directory = store_of(context, &worktree, parsed.values.get("--store"))?.join("v1").join("origins").join(origin);
    let record = fs::read(directory.join("open-set.json")).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).filter(|record| record["complete"] == false);
    let local = paths(&worktree);
    let ledger = local.directory.join("released-sets.jsonl");
    let id = record.as_ref().and_then(|record| record["id"].as_str()).unwrap_or_default().to_owned();
    let released = fs::read_to_string(&ledger).unwrap_or_default().lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).filter(|row| row["origin"] == origin.as_str() && row["id"] == id.as_str()).filter_map(|row| row["count"].as_u64()).max().unwrap_or(0);
    let held: Vec<&str> = record.iter().flat_map(|record| record["members"].as_array().into_iter().flatten()).skip(released as usize).filter_map(Value::as_str).collect();
    if held.is_empty() { voice.say(context, "releaseSet.none", &[("origin", origin.clone())])?; return Ok(1); }
    let mut named: HashMap<String, String> = HashMap::new();
    for segment in fs::read_dir(directory.join("segments")).map_err(|error| error.to_string())?.flatten() {
        if (context.cancelled)() { return Ok(130); }
        for line in fs::read_to_string(segment.path()).unwrap_or_default().lines() {
            let Ok(event) = serde_json::from_str::<Value>(line) else { continue };
            if let (Some(hlc), Some(path)) = (event["hlc"].as_str(), event["path"].as_str()) { if held.contains(&hlc) { named.insert(hlc.to_owned(), path.to_owned()); } }
        }
    }
    voice.say(context, "releaseSet.list", &[("origin", origin.clone()), ("count", held.len().to_string())])?;
    for hlc in &held { voice.say(context, "releaseSet.member", &[("path", named.get(*hlc).cloned().unwrap_or_else(|| (*hlc).to_owned()))])?; }
    let count = record.as_ref().and_then(|record| record["count"].as_u64()).unwrap_or_default();
    if parsed.values.get("--count").map(String::as_str) != Some(count.to_string().as_str()) { voice.say(context, "releaseSet.confirm", &[("origin", origin.clone()), ("count", count.to_string())])?; return Ok(1); }
    fs::create_dir_all(&local.directory).map_err(|error| error.to_string())?;
    let mut file = fs::OpenOptions::new().create(true).append(true).open(&ledger).map_err(|error| error.to_string())?;
    writeln!(file, "{}", json!({"version": 1, "origin": origin, "id": id, "count": count, "atMs": wall_ms()})).map_err(|error| error.to_string())?;
    voice.say(context, "releaseSet.released", &[("origin", origin.clone()), ("count", held.len().to_string())])?;
    Ok(0)
}
