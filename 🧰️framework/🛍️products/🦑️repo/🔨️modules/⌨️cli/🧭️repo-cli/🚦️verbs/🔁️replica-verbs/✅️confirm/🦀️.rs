//! ✅️ `repo replica confirm`: reads the finding of the health record that holds the daemon back (paused own deletes, quarantined peer deletes), shows it in the chosen languages and leaves the operator's answer at `.cache/f/delete-breaker-confirm.json` for the daemon.
//! @see ../../../../🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🧬️schema/🔣️.json `Confirm`

use super::{locate, notice_languages, parse, Context, Voice};
use semio_framework_replica_lock::{health, paths, wall_ms};
use serde_json::{json, Value};
use std::fs;

const BREAKER_SCHEMA: &str = include_str!("../../../../../🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🧬️schema/🔣️.json");

fn validated(answer: &Value) -> Result<(), String> {
    let mut schema: Value = serde_json::from_str(BREAKER_SCHEMA).map_err(|error| error.to_string())?;
    schema["$ref"] = json!("#/definitions/Confirm");
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).map_err(|error| format!("{error:?}"))?.validate_json(&answer.to_string()).map(|_| ()).map_err(|error| format!("Closed delete breaker confirm required: {error:?}"))
}

/// ✍️ Writes the answer through a temporary file and a rename.
pub fn write_answer(directory: &std::path::Path, answer: &Value) -> Result<(), String> {
    validated(answer)?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let (file, temporary) = (directory.join("delete-breaker-confirm.json"), directory.join(format!("delete-breaker-confirm.json.{}.tmp", std::process::id())));
    fs::write(&temporary, answer.to_string()).and_then(|()| fs::rename(&temporary, &file)).map_err(|error| { let _ = fs::remove_file(&temporary); error.to_string() })
}

/// ✅️ Runs the verb: 0 when the answer is recorded, 1 when there is nothing to confirm, the health record is unreadable or `--discard` names no origin.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("confirm", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let (origin, discard) = (parsed.values.get("--origin"), parsed.flags.contains("--discard"));
    if discard && origin.is_none() { voice.say(context, "confirm.discard", &[])?; return Ok(1); }
    let local = paths(&worktree);
    let Some(record) = health::read(&local) else { voice.say(context, "confirm.unreadable", &[("reason", "health.json".to_owned())])?; return Ok(1); };
    let found = record["findings"].as_array().into_iter().flatten().find(|item| match origin { None => item["kind"] == "publish-paused", Some(origin) => item["kind"] == "apply-quarantined" && item["origin"] == origin.as_str() });
    let Some(found) = found else { voice.say(context, "confirm.nothing", &[])?; return Ok(1); };
    for language in &voice.languages { (context.notice)(found[*language].as_str().unwrap_or_default()); }
    let count = found["count"].as_u64().unwrap_or_default();
    let mut answer = json!({"version": 1, "wallMs": wall_ms(), "scope": if origin.is_none() { "publish" } else { "origin" }, "decision": if discard { "discard" } else { "confirm" }, "count": count});
    if let Some(origin) = origin { answer["origin"] = json!(origin); }
    write_answer(&local.directory, &answer)?;
    let scope = origin.map_or("publish".to_owned(), |origin| format!("{origin}{}", if discard { " (discard)" } else { "" }));
    voice.say(context, "confirm.recorded", &[("count", count.to_string()), ("scope", scope)])?;
    Ok(0)
}
