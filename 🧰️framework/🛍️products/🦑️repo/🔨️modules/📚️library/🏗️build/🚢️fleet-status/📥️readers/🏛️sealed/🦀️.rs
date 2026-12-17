//! 🏛️ Sealed implementation: the mode, and for every entry of the store its pointer, whether the live tree still equals the tree it was captured from (stat only, nothing is hashed unless a stamp moved), a blocked promotion and the last promotion.
//!
//! @see ../🟦️.ts `readFleetSealedV1`, ../../../🏛️sealed/🟦️.ts the closed records

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;
use serde_json::Value;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, LazyLock};
use std::time::Duration;

static NATIVE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🏛️sealed/🧬️schema/🔣️.json")).expect("sealed schema"));
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🏛️sealed/🔣️.json")).expect("sealed policy"));
const MANAGERS: [&str; 5] = ["🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "📚️library"];

fn units(text: &str) -> usize { text.encode_utf16().count() }

fn closed(value: &Json, keys: &[&str]) -> bool {
    let mut found: Vec<&str> = value.entries().iter().map(|(key, _)| key.as_str()).collect();
    let mut wanted = keys.to_vec();
    found.sort_unstable();
    wanted.sort_unstable();
    matches!(value, Json::Obj(_)) && found == wanted
}

fn text(value: &Json, maximum: usize) -> bool { value.as_str().is_some_and(|text| !text.is_empty() && units(text) <= maximum) }

fn count(value: &Json) -> bool { value.is_number() && value.num().fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&value.num()) }

fn hex(value: &Json) -> bool { value.as_str().is_some_and(|text| text.len() == 64 && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))) }

fn digits(value: &Json) -> bool { value.as_str().is_some_and(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())) }

fn tuple<'a>(row: &'a Json, size: usize) -> Option<&'a [Json]> { matches!(row, Json::Arr(items) if items.len() == size).then(|| row.list()) }

fn maximum_text() -> usize { POLICY["maximumTextCharacters"].as_u64().unwrap_or(256) as usize }

fn tree_admitted(tree: &Json) -> bool {
    let rows = |key: &str, size: usize, each: &dyn Fn(&[Json]) -> bool| matches!(tree.at(key), Json::Arr(_)) && tree.at(key).list().iter().all(|row| tuple(row, size).is_some_and(each));
    closed(tree, &["files", "directories", "listings", "absent"])
        && rows("files", 3, &|row| text(&row[0], maximum_text()) && hex(&row[1]) && text(&row[2], 200))
        && rows("directories", 3, &|row| row[0].as_str().is_some() && digits(&row[1]) && digits(&row[2]))
        && rows("listings", 2, &|row| text(&row[0], maximum_text()) && hex(&row[1]))
        && matches!(tree.at("absent"), Json::Arr(_)) && tree.at("absent").list().iter().all(|row| text(row, maximum_text()))
}

fn pointer_admitted(pointer: &Json) -> bool {
    closed(pointer, &["version", "entry", "digest", "loader", "bytes", "files", "promotedAtMs", "previous"]) && pointer.at("version").num() == 1.0 && text(pointer.at("entry"), maximum_text())
        && hex(pointer.at("digest")) && hex(pointer.at("loader")) && count(pointer.at("bytes")) && pointer.at("bytes").num() > 0.0 && count(pointer.at("files")) && pointer.at("files").num() > 0.0
        && count(pointer.at("promotedAtMs")) && matches!(pointer.at("previous"), Json::Arr(_)) && pointer.at("previous").list().iter().all(hex) && pointer.at("previous").list().len() <= 8
}

fn receipt_admitted(receipt: &Json) -> bool {
    let (changes, validation) = (receipt.at("changes"), receipt.at("validation"));
    closed(receipt, &["version", "entry", "digest", "loader", "createdAtMs", "changes", "validation", "tree"]) && receipt.at("version").num() == 1.0 && text(receipt.at("entry"), maximum_text())
        && hex(receipt.at("digest")) && hex(receipt.at("loader")) && count(receipt.at("createdAtMs"))
        && closed(changes, &["previous", "added", "removed", "changed", "paths"]) && (changes.at("previous").is_null() || hex(changes.at("previous")))
        && count(changes.at("added")) && count(changes.at("removed")) && count(changes.at("changed"))
        && matches!(changes.at("paths"), Json::Arr(_)) && changes.at("paths").list().iter().all(|row| text(row, maximum_text())) && changes.at("paths").list().len() <= 200
        && closed(validation, &["syntaxFiles", "syntaxMilliseconds", "loadMilliseconds"]) && count(validation.at("syntaxFiles")) && count(validation.at("syntaxMilliseconds"))
        && (validation.at("loadMilliseconds").is_null() || count(validation.at("loadMilliseconds")))
        && (receipt.at("tree").is_null() || tree_admitted(receipt.at("tree")))
}

fn blocked_admitted(blocked: &Json) -> bool {
    let row = |row: &Json| closed(row, &["path", "line", "column", "message"]) && text(row.at("path"), 1024) && count(row.at("line")) && count(row.at("column")) && text(row.at("message"), 300);
    closed(blocked, &["version", "entry", "atMs", "rows", "tree", "transient"]) && blocked.at("version").num() == 1.0 && blocked.at("transient").as_bool().is_some() && text(blocked.at("entry"), maximum_text()) && count(blocked.at("atMs"))
        && matches!(blocked.at("rows"), Json::Arr(_)) && blocked.at("rows").list().iter().all(row) && !blocked.at("rows").list().is_empty() && (blocked.at("tree").is_null() || tree_admitted(blocked.at("tree")))
}

fn parse(path: &Path) -> Option<Json> { Json::parse(&std::fs::read_to_string(path).ok()?) }

fn promotion(path: &Path) -> Option<Json> {
    let content = std::fs::read_to_string(path).ok()?;
    let row = Json::parse(content.split('\n').filter(|line| !line.is_empty()).last()?)?;
    ["atMs", "added", "removed", "changed"].iter().all(|key| count(row.at(key))).then(|| obj! {"atMs" => row.at("atMs").clone(), "added" => row.at("added").clone(), "removed" => row.at("removed").clone(), "changed" => row.at("changed").clone()})
}

fn store(root: &Path) -> PathBuf {
    let mut path = root.to_path_buf();
    for part in POLICY["cacheDirectory"].as_str().unwrap_or_default().split('/') { path.push(part); }
    path
}

fn short(text: &str, units_limit: usize) -> String {
    let mut used = 0;
    text.chars().take_while(|character| { used += character.len_utf16(); used <= units_limit }).collect()
}

/// 🏛️ One row per entry of the store and the trees to check, in entry order: the tree of the current snapshot (its drift is the row's `fresh`) and the tree a blocked promotion refused (a marker whose tree is gone from the live tree blocks nothing and is not reported).
pub fn entries(root: &Path) -> (Vec<Json>, Vec<(usize, bool, Json)>) {
    let directory = store(root);
    let mut names: Vec<String> = std::fs::read_dir(&directory).into_iter().flatten().filter_map(Result::ok).filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).filter_map(|entry| entry.file_name().into_string().ok()).collect();
    names.sort();
    let (mut rows, mut trees) = (Vec::new(), Vec::new());
    for name in names {
        let Some(first) = parse(&directory.join(&name).join("current.json")).filter(pointer_admitted) else { continue };
        let entry_directory = directory.join(&semio_framework_hash::sha256_hex(first.at("entry").text().as_bytes())[..16]);
        let Some(current) = parse(&entry_directory.join("current.json")).filter(|row| pointer_admitted(row) && row.at("entry").text() == first.at("entry").text()) else { continue };
        if !root.join(first.at("entry").text()).exists() { continue; }
        let digest = current.at("digest").text();
        let receipt = parse(&entry_directory.join(format!("{digest}.seal.json"))).filter(|row| receipt_admitted(row) && row.at("digest").text() == digest && row.at("entry").text() == current.at("entry").text());
        let blocked = parse(&entry_directory.join("blocked.json")).filter(|row| blocked_admitted(row) && row.at("entry").text() == current.at("entry").text());
        let last = promotion(&entry_directory.join("promotions.jsonl"));
        let parts: Vec<&str> = current.at("entry").text().split('/').collect();
        let tail = parts[parts.len().saturating_sub(3)..parts.len().saturating_sub(1)].join("/");
        if let Some(tree) = receipt.as_ref().map(|row| row.at("tree")).filter(|tree| !tree.is_null()) { trees.push((rows.len(), false, tree.clone())); }
        let blocked = blocked.filter(|row| row.at("transient").as_bool() != Some(true));
        if let Some(tree) = blocked.as_ref().map(|row| row.at("tree")).filter(|tree| !tree.is_null()) { trees.push((rows.len(), true, tree.clone())); }
        let mut row = obj! {"entry" => if tail.is_empty() { current.at("entry").text().to_owned() } else { tail }, "digest" => digest, "files" => current.at("files").clone(), "bytes" => current.at("bytes").clone(), "promotedAtMs" => current.at("promotedAtMs").clone(), "fresh" => Json::Null, "changed" => 0_u64};
        if let Some(blocked) = blocked {
            let first_row = blocked.at("rows").list().first();
            let mut summary = obj! {"atMs" => blocked.at("atMs").clone(), "rows" => blocked.at("rows").list().len()};
            if let Some(first_row) = first_row {
                let path: Vec<&str> = first_row.at("path").text().split('/').collect();
                let shown = format!("{}:{}:{} {}", path[path.len().saturating_sub(2)..].join("/"), first_row.at("line").show(), first_row.at("column").show(), first_row.at("message").text());
                summary.set("first", Json::from(short(&shown, 160)));
            }
            row.set("blocked", summary);
        }
        if let Some(last) = last { row.set("last", last); }
        rows.push(row);
    }
    (rows, trees)
}

fn manager_files(root: &Path, ctx: &Context) -> Result<Vec<String>, String> {
    let mut base = root.to_path_buf();
    for part in MANAGERS { base.push(part); }
    base.extend(["⚡️caching", "🚀️bootstrap", "📦️dependencies", "🔌️managers"]);
    let read = |path: PathBuf| -> Result<Json, String> { Json::parse(&std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?).ok_or_else(|| format!("{}: not JSON", path.display())) };
    let (catalog, selection, schema) = (read(base.join("🔣️catalog.json"))?, read(base.join("🔣️policy.json"))?, read(base.join("🧬️schema").join("🔣️.json"))?);
    let mut files: Vec<String> = Vec::new();
    for entry in POLICY["stampedFiles"].as_array().into_iter().flatten().filter(|entry| !entry.is_string()) {
        let (ecosystem, role) = (entry["ecosystem"].as_str().unwrap_or_default(), entry["role"].as_str().unwrap_or_default());
        if role != "locks" { return Err("Closed selected manager file role required".to_owned()); }
        let variable = schema.at("$defs").at("Protocol").at("const").at("selectionEnvironment").text().replace("{ECOSYSTEM}", &ecosystem.to_uppercase().replace('-', "_"));
        let id = ctx.env(&variable).filter(|value| !value.is_empty()).or_else(|| selection.at("selection").at(ecosystem).as_str().map(str::to_owned)).ok_or_else(|| format!("Selected package manager required: {ecosystem}"))?;
        let folder = catalog.at("adapters").at(&id).as_str().ok_or_else(|| format!("Registered package manager required: {id}"))?;
        let descriptor = read(base.join(folder).join("🔣️.json"))?;
        if descriptor.at("ecosystem").text() != ecosystem { return Err(format!("Package manager of the selected ecosystem required: {ecosystem} {id}")); }
        for lock in descriptor.at("locks").list() {
            let name = lock.at("name").text();
            if name.is_empty() || name.contains('\\') || name.contains(['!', '*', '?', '{', '}']) || name.split('/').any(|part| matches!(part, "" | "." | "..")) { return Err("Relative selected manager file required".to_owned()); }
            if !files.iter().any(|known| known == name) { files.push(name.to_owned()); }
        }
    }
    Ok(files)
}

fn mode(ctx: &Context) -> Result<String, String> {
    let raw = ctx.env(POLICY["modeVariable"].as_str().unwrap_or_default()).filter(|value| !value.is_empty());
    let Some(raw) = raw else { return Ok(POLICY["defaultMode"].as_str().unwrap_or("sealed").to_owned()) };
    let value = raw.to_lowercase();
    if POLICY["modes"].as_array().into_iter().flatten().any(|mode| mode.as_str() == Some(value.as_str())) { return Ok(value); }
    let template = POLICY["texts"]["mode"][ctx.language.as_str()].as_str().unwrap_or_default();
    Err(template.replace("{variable}", POLICY["modeVariable"].as_str().unwrap_or_default()).replace("{value}", &raw))
}

/// 📦️ Splits the trees into requests the native drift observer admits: at most the policy's rows, bytes and trees each.
fn batches(trees: &[Json], stamped: usize) -> Vec<(usize, Vec<Json>)> {
    let limit = |key: &str, fallback: usize| NATIVE["definitions"]["NativeDriftPolicy"]["const"][key].as_u64().map_or(fallback, |value| value as usize);
    let (rows, bytes, count) = (limit("maximumRows", 65536), limit("maximumRequestBytes", 8_388_608) / 2, NATIVE["definitions"]["NativeDriftRequest"]["properties"]["trees"]["maxItems"].as_u64().unwrap_or(64) as usize);
    let mut out: Vec<(usize, Vec<Json>)> = Vec::new();
    let (mut used, mut size) = (usize::MAX, 0);
    for (index, tree) in trees.iter().enumerate() {
        let weight = tree.entries().iter().map(|(_, part)| part.list().len()).sum::<usize>() + stamped;
        let text = tree.compact().len();
        match out.last_mut() {
            Some((_, group)) if used + weight <= rows && size + text <= bytes && group.len() < count => { group.push(tree.clone()); used += weight; size += text; }
            _ => { out.push((index, vec![tree.clone()])); used = weight; size = text; }
        }
    }
    out
}

fn snapshot(mode: &str, rows: &[Json]) -> Json { obj! {"sealed" => obj! {"mode" => mode, "entries" => Json::Arr(rows.to_vec())}} }

/// 🏛️ Reads the sealed store of this checkout and checks every captured tree against the live tree, publishing the rows as the checks arrive.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let mode = mode(ctx)?;
    let (mut rows, trees) = entries(&ctx.root);
    if trees.is_empty() || ctx.cancelled() { return Ok(snapshot(&mode, &rows)); }
    let stamped: Vec<Json> = manager_files(&ctx.root, ctx)?.into_iter().map(Json::from).collect();
    ctx.publish(snapshot(&mode, &rows));
    let (send, receive) = mpsc::channel();
    let root = ctx.root.clone();
    let batches = batches(&trees.iter().map(|(_, _, tree)| tree.clone()).collect::<Vec<_>>(), stamped.len());
    let requests: Vec<(usize, Vec<u8>)> = batches.into_iter().map(|(offset, group)| (offset, obj! {"trees" => Json::Arr(group), "stampedFiles" => Json::Arr(stamped.clone())}.compact().into_bytes())).collect();
    std::thread::spawn(move || {
        for (offset, input) in requests {
            let (inner, forwarded) = mpsc::channel();
            let root = root.clone();
            let worker = std::thread::spawn(move || crate::native::sealed_drift::collect(root, Cursor::new(input), inner.clone(), None).map_err(|error| error.to_string()));
            for mut message in forwarded {
                if message["type"] == "complete" { break; }
                if let Some(index) = message["index"].as_u64() { message["index"] = serde_json::json!(index as usize + offset); }
                if send.send(message).is_err() { return; }
            }
            if let Ok(Err(error)) = worker.join() { let _ = send.send(serde_json::json!({"type": "complete", "complete": false, "error": error})); return; }
        }
        let _ = send.send(serde_json::json!({"type": "complete", "complete": true}));
    });
    let mut completed = std::collections::BTreeSet::new();
    while completed.len() < trees.len() {
        let Ok(message) = receive.recv_timeout(ctx.remaining().max(Duration::from_millis(1))) else { break };
        if message["type"] == "complete" && message["complete"] != true { if let Some(error) = message["error"].as_str() { return Err(error.to_owned()); } break; }
        let (Some(index), Some(changed)) = (message["index"].as_u64().map(|index| index as usize), message["changed"].as_array()) else { continue };
        if message["type"] != "drift" || index >= trees.len() { continue; }
        completed.insert(index);
        let (position, refused, _) = &trees[index];
        let row = &mut rows[*position];
        if *refused { if !changed.is_empty() { if let Json::Obj(fields) = row { fields.retain(|(key, _)| key != "blocked"); } } }
        else { row.set("fresh", Json::Bool(changed.is_empty())); row.set("changed", Json::from(changed.len())); }
        ctx.publish(snapshot(&mode, &rows));
    }
    if completed.len() != trees.len() { return Err(ctx.timeout()); }
    Ok(snapshot(&mode, &rows))
}
