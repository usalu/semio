//! 🏠️ Local-only paths: only the local output worker may delete below them; every other deleter is refused and audited.
//!
//! @see ./🧬️schema/🔣️.json
//! @see ../../../🤝️shared-worktree/🚧️boundary/🧬️schema/🔣️.json

use crate::protection::{lexical, relative};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::sync::LazyLock;

static BOUNDARY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../🤝️shared-worktree/🚧️boundary/🧬️schema/🔣️.json")).expect("boundary schema")["definitions"]["LocalOnlyPolicy"]["const"].clone());
static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("local output schema")["definitions"]["Messages"]["const"]["messages"].clone());
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("local output schema")["definitions"]["Policy"]["const"].clone());

fn plain(name: &str) -> String {
    name.replace('\u{FE0F}', "")
}

/// 🏠️ Whether a worktree-relative path is local-only.
pub fn local_only_path(path: &str) -> bool {
    let rooted = BOUNDARY["rooted"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|root| path == root || path.starts_with(&format!("{root}/")));
    rooted || path.split('/').any(|part| BOUNDARY["names"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|name| plain(name) == plain(part)))
}

fn refusal(actor: &str, path: &str, language: &str) -> String {
    BOUNDARY["texts"]["refused"][language].as_str().unwrap_or_default().replace("{actor}", actor).replace("{path}", path).replace("{owner}", BOUNDARY["owner"].as_str().unwrap_or_default())
}

fn iso(milliseconds: u128) -> String {
    let days = (milliseconds / 86_400_000) as i64;
    let rest = milliseconds % 86_400_000;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}

fn audit(root: &Path, row: &Value) {
    let segments: Vec<&str> = POLICY["auditPath"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let file = segments.iter().fold(root.to_path_buf(), |path, segment| path.join(segment));
    let maximum = POLICY["auditMaxBytes"].as_u64().unwrap_or(u64::MAX);
    let written = (|| -> std::io::Result<()> {
        if let Some(parent) = file.parent() { std::fs::create_dir_all(parent)?; }
        if std::fs::metadata(&file).is_ok_and(|state| state.len() > maximum) {
            let mut rotated = file.clone().into_os_string();
            rotated.push(".1");
            let _ = std::fs::rename(&file, rotated);
        }
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(&file)?, "{row}")
    })();
    let _ = written;
}

/// 🚫️ A deletion of a local-only path by anyone but the worker: nothing is deleted, the refusal is audited and returned as a bilingual line.
pub fn refuse_foreign_removal(root: &Path, absolute: &Path, actor: &str) -> Option<String> {
    let path = relative(&lexical(root), &lexical(absolute))?.to_string_lossy().replace('\\', "/");
    if path.is_empty() || !local_only_path(&path) { return None; }
    let (en, de) = (refusal(actor, &path, "en"), refusal(actor, &path, "de"));
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    audit(root, &json!({"version": 1, "at": iso(at), "actor": actor, "path": path, "outcome": "refused", "reason": "foreign-actor", "dryRun": false, "text": {"en": en, "de": de}}));
    Some(format!("{en} / {de}"))
}

fn say(key: &str, language: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(TEXTS[key][language].as_str().unwrap_or_default().to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

/// 📒️ Appends the decision of one removal (`removed`, `would-remove`, `refused` or `failed`, with the reason of the schema) to the audit log of this machine, in both languages; a log that cannot be written never stops the caller.
pub fn audit_removal(root: &Path, actor: &str, absolute: &Path, outcome: &str, reason: &str, dry: bool, message: &str) {
    let Some(path) = relative(&lexical(root), &lexical(absolute)).map(|path| path.to_string_lossy().replace('\\', "/")) else { return };
    let allowed = matches!(outcome, "removed" | "would-remove");
    let text = |language: &str| if outcome == "failed" { say("removal.failed", language, &[("path", &path), ("message", message)]) } else { say(if allowed { "verdict.allow" } else { "verdict.refuse" }, language, &[("path", &path), ("reason", &say(&format!("reason.{reason}"), language, &[("pids", "")]))]) };
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    audit(root, &json!({"version": 1, "at": iso(at), "actor": actor, "path": path, "outcome": outcome, "reason": reason, "dryRun": dry, "text": {"en": text("en"), "de": text("de")}}));
}
