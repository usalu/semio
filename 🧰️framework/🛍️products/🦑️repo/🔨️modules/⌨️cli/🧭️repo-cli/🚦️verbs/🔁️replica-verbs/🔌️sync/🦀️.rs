//! 🔌️ `repo replica sync off|on`: writes or removes the pause switch `.cache/f/sync.json` that the daemon reads at every turn. It opens nothing on the shared store.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json `intent`

use super::{locate, notice_languages, parse, Context, Voice};
use semio_framework_replica_lock::paths;
use serde_json::json;
use std::fs;

/// 🔌️ Runs the verb: 0 once the switch is written or removed, 1 when neither `off` nor `on` is named or the intent is not one a switch takes. A stop without an intent is deliberate: no healer switches it on again.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let (target, rest) = match args.first().map(String::as_str) { Some(word @ ("on" | "off")) => (Some(word), &args[1..]), _ => (None, args) };
    let parsed = parse("sync", rest)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let Some(target) = target else { voice.say(context, "error.sync", &[])?; return Ok(1); };
    let intent = parsed.values.get("--intent").map(String::as_str);
    if intent.is_some_and(|intent| target == "on" || !["deliberate", "temporary"].contains(&intent)) { voice.say(context, "error.sync-intent", &[])?; return Ok(1); }
    let directory = paths(&worktree).directory;
    let file = directory.join("sync.json");
    if target == "on" {
        match fs::remove_file(&file) { Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.to_string()), _ => {} }
    } else {
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let temporary = directory.join(format!("sync.json.{}.tmp", std::process::id()));
        fs::write(&temporary, json!({"version": 1, "enabled": false, "intent": intent.unwrap_or("deliberate")}).to_string()).and_then(|()| fs::rename(&temporary, &file)).map_err(|error| error.to_string())?;
    }
    voice.say(context, if target == "on" { "sync.on" } else { "sync.off" }, &[("worktree", worktree.display().to_string())])?;
    Ok(0)
}
