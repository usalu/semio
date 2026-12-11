//! 🗑️ `repo replica restore [--path <path> | --batch <id>] [--dry-run] [--json]`: without a target it lists the delete batches of the last 24 h (origin, time, count, process, intent, examples); with `--path` it brings back what the newest batch deleted at or below that path, with `--batch` a whole batch, from the content-addressed trash of the store.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/↩️undo/🦀️.rs

use super::{locate, notice_languages, parse, undo::store_of, Context, Voice};
use semio_framework_replica_delete_breaker::ledger::{list_batches, read_decisions, trash_retention_ms};
use semio_framework_replica_undo::{restore_deleted, RestoreRequest, Stage};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

pub fn iso(ms: u64) -> String {
    let (days, rest) = ((ms / 86_400_000) as i64, ms % 86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}

/// 🗑️ Runs the verb: 0 when done (a list, or a restore that found paths), 1 when the target is ambiguous or names no path on record, 130 when cancelled.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("restore", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let (path, batch) = (parsed.values.get("--path").cloned(), parsed.values.get("--batch").cloned());
    if path.is_some() && batch.is_some() { voice.say(context, "restore.target", &[])?; return Ok(1); }
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let store = store_of(context, &worktree, parsed.values.get("--store"))?;
    if parsed.flags.contains("--audit") {
        let rows = read_decisions(&worktree.join(".cache").join("f"), 200);
        if parsed.flags.contains("--json") { (context.write)(&serde_json::Value::Array(rows.iter().map(|row| row.to_value()).collect()).to_string()); }
        if rows.is_empty() { voice.say(context, "restore.audit.none", &[])?; }
        for row in rows {
            voice.say(context, "restore.audit.row", &[("time", iso(row.wall_ms)), ("kind", row.kind.clone()), ("count", row.count.to_string()), ("origin", row.origin.clone()), ("machine", row.machine.clone()), ("pid", row.pid.to_string()), ("reason", row.reason.clone()), ("paths", row.sample.join(", "))])?;
        }
        return Ok(0);
    }
    if path.is_none() && batch.is_none() {
        let rows = list_batches(&store, now_ms().saturating_sub(trash_retention_ms()), None);
        if parsed.flags.contains("--json") { (context.write)(&serde_json::Value::Array(rows.iter().map(|row| row.to_value()).collect()).to_string()); }
        if rows.is_empty() { voice.say(context, "restore.none", &[("hours", (trash_retention_ms() / 3_600_000).to_string())])?; }
        for row in rows {
            voice.say(context, "restore.row", &[("id", row.id.clone()), ("count", row.count.to_string()), ("origin", row.origin.clone()), ("machine", row.machine.clone()), ("pid", row.pid.to_string()), ("reason", row.reason.clone()), ("time", iso(row.wall_ms)), ("process", row.process.clone().unwrap_or_else(|| "@restore.unknown".to_owned())), ("intent", row.intent.clone().unwrap_or_else(|| "@restore.nointent".to_owned())), ("paths", row.sample.join(", "))])?;
        }
        return Ok(0);
    }
    let dry_run = parsed.flags.contains("--dry-run");
    let cancelled = context.cancelled;
    let mut last: Option<Instant> = None;
    let report = restore_deleted(&store, &worktree, &RestoreRequest { target: path, batch, dry_run }, now_ms(), cancelled, &mut |stage, done, total| {
        if stage == Stage::Restore && (done >= total || last.is_none_or(|at| at.elapsed() >= Duration::from_millis(250))) {
            last = Some(Instant::now());
            let _ = voice.say(context, "restore.progress", &[("done", done.to_string()), ("total", total.to_string())]);
        }
    }).map_err(|error| error.message(semio_framework_replica_journal::Language::En))?;
    if parsed.flags.contains("--json") { (context.write)(&report.to_value().to_string()); }
    let count = |value: u64| value.to_string();
    voice.say(context, "restore.report", &[("mode", if dry_run { "@undo.mode.dry" } else { "@undo.mode.apply" }.to_owned()), ("candidates", count(report.candidates)), ("present", count(report.present)), ("restored", count(report.restored)), ("links", count(report.links)), ("blocked", count(report.blocked)), ("missing", count(report.missing_blob)), ("mismatch", count(report.mismatch)), ("unknown", count(report.unknown))])?;
    if report.cancelled { voice.say(context, "restore.cancelled", &[])?; return Ok(130); }
    Ok(if report.candidates == 0 { 1 } else { 0 })
}
