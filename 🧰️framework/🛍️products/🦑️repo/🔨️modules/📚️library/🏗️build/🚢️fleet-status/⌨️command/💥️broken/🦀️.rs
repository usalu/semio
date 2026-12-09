//! 💥️ Reads and merges per-origin crate check boards under the fleet status deadline.
use super::{policy, session_store, store_gate, text};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, LazyLock};
use std::time::{Duration, Instant};

pub(crate) static RULES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../💥️broken/🔣️.json")).unwrap());
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../💥️broken/📖️texts/🔣️.json")).unwrap());
static BOARD: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema: Value = serde_json::from_str(include_str!("../../../💥️broken/🧬️schema/🔣️.json")).unwrap();
    schema["$ref"] = json!("#/definitions/Board");
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("broken board schema")
});

#[cfg(unix)]
#[path = "../../../../../../../../🔨️modules/📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod physical;

pub(crate) fn read_board_text(path: &Path) -> Option<String> {
    let maximum = RULES["limits"]["maximumBoardBytes"].as_u64()?;
    if !fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(physical::physical_flags(false, true));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000);
    }
    let file = options.open(path).ok()?;
    let facts = file.metadata().ok()?;
    if !facts.is_file() || facts.len() > maximum {
        return None;
    }
    let mut raw = String::new();
    file.take(maximum + 1).read_to_string(&mut raw).ok()?;
    if raw.len() as u64 > maximum {
        return None;
    }
    BOARD.validate_json(&raw).ok()?;
    Some(raw)
}

fn read_board(path: &Path) -> Option<Value> { serde_json::from_str(&read_board_text(path)?).ok() }

fn seconds(now: u64, past: u64) -> u64 {
    now.saturating_sub(past).saturating_add(500) / 1000
}

fn section(boards: impl IntoIterator<Item = Value>, now: u64) -> Option<Value> {
    let mut best = BTreeMap::<String, Value>::new();
    let mut origins = Vec::new();
    for board in boards {
        let origin = &board["origin"];
        let rows = board["rows"].as_array()?;
        origins.push(json!({"origin":origin,"ageSeconds":seconds(now,board["atMs"].as_u64()?),"crates":rows.len()}));
        for row in rows {
            let name = row["crate"].as_str()?;
            if best.get(name).is_some_and(|known| row["status"] == "unchecked" || (known["status"] != "unchecked" && row["checkedAtMs"].as_u64() <= known["checkedAtMs"].as_u64())) {
                continue;
            }
            let mut selected = row.clone();
            if selected["origin"].is_null() {
                selected["origin"] = origin.clone();
            }
            best.insert(name.into(), selected);
        }
    }
    if origins.is_empty() {
        return None;
    }
    let mut counts = json!({"ok":0,"broken":0,"blocked":0,"unchecked":0});
    let rank = |row: &Value| ["broken", "blocked", "unchecked", "ok"].iter().position(|status| row["status"] == *status);
    let mut rows: Vec<_> = best.into_values().collect();
    for row in &rows {
        let status = row["status"].as_str()?;
        counts[status] = json!(counts[status].as_u64()? + 1);
    }
    rows.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a["crate"].as_str().unwrap().encode_utf16().cmp(b["crate"].as_str().unwrap().encode_utf16())));
    rows.truncate(RULES["limits"]["maximumRows"].as_u64()? as usize);
    origins.sort_by(|a, b| a["origin"].as_str().unwrap().encode_utf16().cmp(b["origin"].as_str().unwrap().encode_utf16()));
    Some(json!({"atMs":now,"origins":origins,"counts":counts,"rows":rows}))
}

pub(crate) fn read(root: impl FnOnce() -> Option<PathBuf> + Send + 'static, language: &str) -> (Option<Value>, Option<String>) {
    let duration = Duration::from_millis(policy()["readers"]["timeoutMilliseconds"].as_u64().unwrap());
    let deadline = Instant::now() + duration;
    let (writer, reader) = mpsc::sync_channel(1);
    let worker = std::thread::Builder::new().name("fleet-broken".into()).spawn(move || {
        let Some(store) = root() else {
            let _ = writer.send(Ok(None));
            return;
        };
        let access = store_gate::probe(&store);
        if access != "ok" {
            let _ = writer.send(Err(access));
            return;
        }
        let directory = session_store::rows(&RULES["store"]["directory"]).iter().filter_map(Value::as_str).fold(store, |path, word| path.join(word));
        let mut files: Vec<_> = fs::read_dir(directory).into_iter().flatten().filter_map(Result::ok).map(|origin| origin.path()).collect();
        files.sort_by(|a, b| a.as_os_str().to_string_lossy().encode_utf16().cmp(b.as_os_str().to_string_lossy().encode_utf16()));
        let board_file = RULES["store"]["boardFile"].as_str().unwrap();
        let boards = files.into_iter().take_while(|_| Instant::now() < deadline).filter_map(|path| read_board(&path.join(board_file)));
        let value = section(boards, session_store::now());
        if Instant::now() < deadline {
            let _ = writer.send(Ok(value));
        }
    });
    if worker.is_ok() {
        match reader.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Ok(value)) => return (value, None),
            Ok(Err(access)) => return (None, store_gate::skip(access)[language].as_str().map(str::to_owned)),
            Err(_) => {}
        }
    }
    (None, Some(text(language, "error.timeout", &[("seconds", &duration.as_secs().to_string())])))
}

fn age(now: u64, time: &Value) -> String {
    let Some(past) = time.as_u64() else { return "?".into() };
    let elapsed = seconds(now, past);
    if elapsed < 90 {
        format!("{elapsed} s")
    } else if elapsed < 5400 {
        format!("{} min", (elapsed + 30) / 60)
    } else {
        format!("{} h", elapsed.saturating_add(1800) / 3600)
    }
}

pub(crate) fn render(value: &Value, language: &str, limit: usize) -> String {
    let say = |key: &str, args: &[(&str, String)]| {
        let template = MESSAGES["messages"][key][language].as_str().unwrap();
        super::format_template(template, &args.iter().map(|(k, v)| (*k, v.as_str())).collect::<Vec<_>>())
    };
    let origins = value["origins"].as_array().unwrap();
    let counts = &value["counts"];
    let mut args: Vec<_> = ["broken", "blocked", "ok", "unchecked"].into_iter().map(|k| (k, counts[k].to_string())).collect();
    args.push(("origins", origins.len().to_string()));
    let mut lines = vec![say("section.head", &args)];
    for origin in origins {
        lines.push(say("section.origin", &[("origin", origin["origin"].as_str().unwrap().into()), ("crates", origin["crates"].to_string()), ("age", origin["ageSeconds"].to_string())]));
    }
    let now = value["atMs"].as_u64().unwrap();
    for row in value["rows"].as_array().unwrap().iter().filter(|row| row["status"] == "broken" || row["status"] == "blocked").take(limit) {
        let name = row["crate"].as_str().unwrap().to_owned();
        if row["status"] == "blocked" {
            lines.push(say("row.blocked", &[("crate", name)]));
            continue;
        }
        let error = &row["firstError"];
        let place = error["file"].as_str().map_or_else(|| "-".into(), |file| error["line"].as_u64().map_or_else(|| file.into(), |line| format!("{file}:{line}")));
        let editor = if let Some(origin) = row["lastEditor"]["origin"].as_str() { say("editor.known", &[("origin", origin.into()), ("age", age(now, &row["lastEditor"]["atMs"]))]) } else { say("editor.unknown", &[]) };
        let message =
            format!("{}{}{}", error["target"].as_str().map(|s| format!("[{s}] ")).unwrap_or_default(), error["code"].as_str().map(|s| format!("{s} ")).unwrap_or_default(), error["message"].as_str().unwrap_or("?").split('\n').next().unwrap_or(""));
        lines.push(say("row.broken", &[("crate", name), ("error", message), ("where", place), ("age", age(now, &row["brokenSinceMs"])), ("editor", editor)]));
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_boards_select_recent_known_status() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for board in fixture["boards"].as_array().unwrap() {
            BOARD.validate_json(&board.to_string()).unwrap();
        }
        let result = section(fixture["boards"].as_array().unwrap().clone(), fixture["now"].as_u64().unwrap()).unwrap();
        for (field, expected) in [("status", "statuses"), ("origin", "origins")] {
            assert_eq!(json!(result["rows"].as_array().unwrap().iter().map(|r| &r[field]).collect::<Vec<_>>()), fixture[expected]);
        }
        assert_eq!(json!(result["origins"].as_array().unwrap().iter().map(|r| &r["ageSeconds"]).collect::<Vec<_>>()), fixture["ages"]);
    }
}
