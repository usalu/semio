//! 🏷️ `repo replica intend --revert --path <path> [--max <count>] [--minutes <m>] [--reason <text>] [--agent <name>] [--origin <origin>]`: declares that the disk content of the path (or up to `--max`, default 1, paths below it) is published as the new head although it is an older copy of the head: the publish-side guards for a stale copy stay silent for the covered path, once per path, with the current head as base. Check the disk bytes first.
//! 🏷️ `repo replica intend --prefix <path> --max <count> [--minutes <m>] [--reason <text>] [--agent <name>] [--origin <origin>]`: declares a large delete in the store before it happens, so the breaker of this and every other machine lets up to `--max` deletes at or below the prefix pass until the intent expires.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🧬️schema/🔣️.json `Intent`

use super::{locate, machine_of, notice_languages, parse, undo::store_of, Context, Voice};
use semio_framework_replica_delete_breaker::{ledger::write_intent, Intent};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

fn iso(ms: u64) -> String { super::restore::iso(ms) }

/// 🏷️ Runs the verb: 0 when the intent is recorded, 1 when the prefix, the budget or the origin is not usable.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("intend", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let revert = parsed.flags.contains("--revert");
    let prefix = parsed.values.get("--path").or(parsed.values.get("--prefix")).map(|text| text.strip_prefix("./").unwrap_or(text).trim_end_matches('/').to_owned());
    let usable = prefix.as_deref().is_some_and(|text| !text.is_empty() && !std::path::Path::new(text).is_absolute() && !text.contains('\\') && text.split('/').all(|part| !part.is_empty() && part != "." && part != ".."));
    if !usable { voice.say(context, if revert { "intend.path" } else { "intend.prefix" }, &[])?; return Ok(1); }
    let maximum = parsed.values.get("--max").map(String::as_str).or(revert.then_some("1")).and_then(|text| text.parse::<u64>().ok()).filter(|value| (1..=10_000_000).contains(value));
    let minutes = match parsed.values.get("--minutes") { Some(text) => text.parse::<u64>().ok(), None => Some(60) }.filter(|value| (1..=240).contains(value));
    let (Some(maximum), Some(minutes)) = (maximum, minutes) else { voice.say(context, "intend.maximum", &[])?; return Ok(1); };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let store = store_of(context, &worktree, parsed.values.get("--store"))?;
    let origin = match parsed.values.get("--origin") { Some(origin) => Some(origin.clone()), None => machine_of(&worktree)?.map(|machine| machine.0) };
    let Some(origin) = origin else { voice.say(context, "intend.origin", &[])?; return Ok(1); };
    let now = now_ms();
    let id = format!("{}-{:06x}", radix36(now), (std::process::id() as u64 ^ now) & 0xff_ffff);
    let prefix = prefix.expect("usable prefix");
    let intent = Intent { id: id.clone(), origin: origin.clone(), prefix: prefix.clone(), maximum, wall_ms: now, until_ms: now + minutes * 60_000, reason: parsed.values.get("--reason").cloned().unwrap_or_default(), agent: parsed.values.get("--agent").cloned(), revert };
    write_intent(&store, &intent).map_err(|error| error.to_string())?;
    voice.say(context, if revert { "intend.recorded.revert" } else { "intend.recorded" }, &[("id", id), ("origin", origin), ("maximum", maximum.to_string()), ("prefix", prefix), ("until", iso(intent.until_ms))])?;
    Ok(0)
}

fn radix36(mut value: u64) -> String {
    if value == 0 { return "0".to_owned(); }
    let mut digits = Vec::new();
    while value > 0 { digits.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(value % 36) as usize]); value /= 36; }
    digits.reverse();
    String::from_utf8(digits).expect("ascii")
}
