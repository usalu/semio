//! 📣️ `repo replica conflicts`: lists the edits this machine and the others lost to a newer write (the local ledger and the ledgers of the store), writes the lost bytes of one conflict to a file, acknowledges the notice. Twin of `conflicts` of `../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/📣️conflicts/🧬️schema/🔣️.json

use semio_framework_repo_cli_replica_verbs::{both, locate, notice_languages, parse, undo::store_of, Context, Voice};
use semio_framework_replica_journal::{blob::{blob_path, copy_verified, CopyOptions}, store::store_paths};
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, sync::LazyLock};

const LEDGER_SCHEMA: &str = include_str!("../../../../../🤝️shared-worktree/🔁️replica/📣️conflicts/🧬️schema/🔣️.json");
const PUBLIC: [&str; 11] = ["path", "loserOrigin", "loserSha256", "loserBytes", "retrievable", "winnerOrigin", "winnerHlc", "winnerOperation", "winnerSha256", "baseSha256", "atMs"];

static LEDGER: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(LEDGER_SCHEMA).expect("conflict schema"));

fn closed(definition: &str, value: &Value) -> bool {
    let mut schema = LEDGER.clone();
    schema["$ref"] = Value::from(format!("#/definitions/{definition}"));
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).ok().is_some_and(|validator| validator.validate_json(&value.to_string()).is_ok())
}

fn public(item: &Value) -> Value {
    let mut out = serde_json::Map::new();
    for name in PUBLIC { if let Some(value) = item.get(name) { out.insert(name.to_owned(), value.clone()); } }
    Value::Object(out)
}

fn key(item: &Value) -> String { format!("{}\0{}\0{}", item["path"].as_str().unwrap_or_default(), item["winnerHlc"].as_str().unwrap_or_default(), item["loserSha256"].as_str().unwrap_or_default()) }

fn read(file: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

/// 📖️ The local ledger of this origin: the records that are closed, in order.
pub fn local_records(worktree: &Path) -> Vec<Value> {
    let ledger = read(&worktree.join(".cache").join("f").join("conflicts.json"));
    ledger.as_ref().and_then(|value| value["conflicts"].as_array()).into_iter().flatten().map(public).filter(|item| closed("Record", item)).collect()
}

/// 🔭️ The ledgers of the store (of one origin, or of all), oldest first; an absent, damaged or foreign ledger is an empty one.
pub fn store_records(store: &Path, only: Option<&str>) -> Vec<Value> {
    let base = store_paths(store).origins;
    let origins: Vec<String> = match only { Some(origin) => vec![origin.to_owned()], None => fs::read_dir(&base).into_iter().flatten().flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.file_name().to_string_lossy().into_owned()).collect() };
    let mut all: Vec<Value> = origins.iter().filter_map(|origin| read(&base.join(origin).join("conflicts.json")).filter(|ledger| closed("Ledger", ledger) && ledger["originId"] == origin.as_str())).flat_map(|ledger| ledger["conflicts"].as_array().cloned().unwrap_or_default()).collect();
    all.sort_by(|left, right| left["atMs"].as_u64().cmp(&right["atMs"].as_u64()).then_with(|| left["path"].as_str().cmp(&right["path"].as_str())));
    all
}

/// 🕰️ A millisecond time as ISO 8601 UTC with milliseconds, as `Date.prototype.toISOString` writes it.
pub fn iso(milliseconds: u64) -> String {
    let (days, rest) = ((milliseconds / 86_400_000) as i64, milliseconds % 86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}

enum Retrieved { Ok(u64), Missing, Corrupt }

fn retrieve(store: &Path, sha: &str, target: &Path, cancelled: &dyn Fn() -> bool) -> Result<Retrieved, String> {
    let source = blob_path(store, sha).map_err(|error| error.to_string())?;
    if !source.is_file() { return Ok(Retrieved::Missing); }
    if let Some(parent) = target.parent() { fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    let mut options = CopyOptions::plain(cancelled);
    if copy_verified(&source, target, sha, &mut options).map_err(|error| error.to_string())? { Ok(Retrieved::Ok(fs::metadata(target).map_err(|error| error.to_string())?.len())) } else { Ok(Retrieved::Corrupt) }
}

fn acknowledge(worktree: &Path, now: u64) -> Result<usize, String> {
    let count = local_records(worktree).len();
    let file: PathBuf = worktree.join(".cache").join("f").join("conflicts-ack.json");
    let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
    if let Some(parent) = file.parent() { fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    fs::write(&temporary, json!({"version": 1, "ackMs": now}).to_string()).and_then(|()| fs::rename(&temporary, &file)).map_err(|error| error.to_string())?;
    Ok(count)
}

fn is_sha(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 📣️ Runs the verb: 0 when listed, shown or acknowledged, 1 when the lost content is missing or damaged or `--out` is absent.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("conflicts", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let worktree = locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str));
    let store = store_of(context, &worktree, parsed.values.get("--store"))?;
    if let Some(show) = parsed.values.get("--show") {
        if !is_sha(show) { return Err(both("error.value", &[("option", "--show".to_owned())])); }
        let Some(out) = parsed.values.get("--out") else { return Err(both("conflicts.out", &[])); };
        let file = locate(&context.root, out);
        let cancelled = context.cancelled;
        return match retrieve(&store, show, &file, cancelled)? {
            Retrieved::Ok(bytes) => { voice.say(context, "conflicts.shown", &[("sha", show.clone()), ("file", file.to_string_lossy().into_owned()), ("bytes", bytes.to_string())])?; Ok(0) }
            Retrieved::Missing => { voice.say(context, "conflicts.missing", &[("sha", show.clone())])?; Ok(1) }
            Retrieved::Corrupt => { voice.say(context, "conflicts.corrupt", &[("sha", show.clone())])?; Ok(1) }
        };
    }
    let own = local_records(&worktree);
    let seen: std::collections::BTreeSet<String> = own.iter().map(key).collect();
    let loser = parsed.values.get("--loser");
    let mut records: Vec<Value> = store_records(&store, None).into_iter().filter(|item| !seen.contains(&key(item))).chain(own).filter(|item| loser.is_none_or(|name| item["loserOrigin"] == name.as_str())).collect();
    records.sort_by_key(|item| item["atMs"].as_u64().unwrap_or(0));
    if parsed.flags.contains("--json") { (context.write)(&Value::Array(records).to_string()); }
    else if records.is_empty() { voice.say(context, "conflicts.none", &[])?; }
    else {
        voice.say(context, "conflicts.header", &[("count", records.len().to_string())])?;
        for item in &records {
            let text = |name: &str| item[name].as_str().unwrap_or_default().to_owned();
            voice.say(context, "conflicts.item", &[("time", iso(item["atMs"].as_u64().unwrap_or(0))), ("path", text("path")), ("loser", text("loserOrigin")), ("winner", text("winnerOrigin")), ("operation", text("winnerOperation")), ("sha", text("loserSha256").chars().take(12).collect()), ("state", if item["retrievable"] == true { "@conflicts.state.retrievable" } else { "@conflicts.state.gone" }.to_owned())])?;
        }
    }
    if parsed.flags.contains("--ack") { let count = acknowledge(&worktree, semio_framework_replica_lock::wall_ms())?; voice.say(context, "conflicts.acked", &[("count", count.to_string())])?; }
    Ok(0)
}
