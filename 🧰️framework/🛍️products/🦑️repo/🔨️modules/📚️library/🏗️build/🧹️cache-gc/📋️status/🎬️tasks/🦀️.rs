//! 🎬️ Admits the exact public Semio task cache observation.

use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use semio_framework_repo_cache_custody::{GraphReservationError, GraphStoreBackend, observe_settled_repository_products};
use serde::Serialize;
use serde_json::Value;
use std::{ffi::OsString, path::Path, sync::LazyLock, time::{Duration, Instant}};

const STORAGE: &[u8] = include_bytes!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json");
const BACKENDS: &[u8] = include_bytes!("../../../🔌️backends/📋️registry/🔣️.json");
const ENGINE: &[u8] = include_bytes!("../../../🔧️tools/🐙️semio/🧬️schema/🔣️.json");
const IMAGE: &[u8] = include_bytes!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json");
const ADAPTER: &[u8] = include_bytes!("../../../🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
const STORE: &[u8] = include_bytes!("../../../🔧️tools/🐙️semio/🗄️store/🟦️.ts");
const BUDGET: &[u8] = include_bytes!("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json");
const LEDGER: &[u8] = include_bytes!("../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json");
const SCHEMA: &str = include_str!("🔣️.json");
static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("task status schema")["definitions"]["Protocol"]["const"].take());
static STORAGE_SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_slice(STORAGE).expect("storage backend selector"));

/// 🧭️ Selects precisely the supported public arguments without claiming another cache operation.
pub fn selects(arguments: &[String]) -> bool {
    if !arguments.iter().any(|word| word == "--tasks") { return false; }
    let flags = &PROTOCOL["flags"];
    let Some(command) = PROTOCOL["command"].as_array() else { return false; };
    let mut position = 0;
    let (mut tool, mut tasks, mut json, mut language) = (false, false, false, false);
    let mut words = arguments.iter().map(String::as_str);
    while let Some(word) = words.next() {
        let (flag, value) = word.split_once('=').map_or((word, None), |(name, value)| (name, Some(value)));
        if flags["tool"] == flag && !tool {
            if value.or_else(|| words.next()).is_none_or(|value| PROTOCOL["tool"] != value) { return false; }
            tool = true;
        } else if flags["language"] == flag && !language {
            if value.or_else(|| words.next()).is_none_or(|value| value.is_empty() || value.starts_with('-')) { return false; }
            language = true;
        } else if flags["json"] == flag && value.is_none() && !json {
            json = true;
        } else if flags["tasks"] == flag && value.is_none() && !tasks && position == command.len() {
            tasks = true;
        } else if command.get(position).is_some_and(|part| part == word) {
            position += 1;
        } else {
            return false;
        }
    }
    tool && tasks && position == command.len()
}

/// 📋️ Keeps custom registered entry scripts with their declared owner.
pub fn registered_entry(entry: &Value) -> bool { *entry == PROTOCOL["buildEntry"] }

fn declaration_facts(workspace: &Workspace, stop: &dyn Fn() -> bool) -> Option<Vec<EntryFacts>> {
    let declarations = [("backends", BACKENDS), ("engine", ENGINE), ("budget", BUDGET), ("ledger", LEDGER),
        ("storage", STORAGE), ("image", IMAGE), ("adapter", ADAPTER), ("store", STORE)];
    declarations.into_iter().map(|(name, bytes)| {
        let path = PROTOCOL["declarations"][name].as_str()?;
        let mut offset = 0usize;
        let mut equal = true;
        let facts = workspace.observe_file_bytes(path, bytes.len() as u64, stop, &mut |chunk| {
            let end = offset + chunk.len();
            equal &= bytes.get(offset..end) == Some(chunk);
            offset = end;
        }).ok()?;
        (equal && offset == bytes.len()).then_some(facts)
    }).collect()
}

fn storage_backend(platform: &str, environment: &dyn Fn(&str) -> Option<OsString>) -> Option<GraphStoreBackend> {
    let definitions = &STORAGE_SCHEMA["definitions"];
    let protocol = &definitions["Protocol"]["const"];
    let names = &protocol["environment"];
    let setting = |name: &str| Some(environment(names[name].as_str()?).map(|value| value.into_string()).transpose().ok()?);
    let (explicit, require, prefer) = (setting("backend")?, setting("require")?, setting("prefer")?);
    let list = |value: &str| value.split(',').map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    let requires = require.as_deref().map_or_else(Vec::new, list);
    let preferred = prefer.as_deref().filter(|value| !value.is_empty()).map_or_else(
        || protocol["preferred"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect(), list);
    let known = definitions["Capability"]["enum"].as_array()?;
    if !requires.iter().chain(&preferred).all(|name| known.iter().any(|candidate| candidate == name)) { return None; }
    let contains = |row: &Value, key: &str, value: &str| row[key].as_array().is_some_and(|items| items.iter().any(|item| item == value));
    let mut candidates = protocol["backends"].as_array()?.iter().filter(|row| {
        contains(row, "platforms", platform) && requires.iter().all(|capability| contains(row, "capabilities", capability))
    });
    let selected = if let Some(name) = explicit {
        candidates.find(|row| row["id"] == name)?
    } else {
        let score = |row: &Value| preferred.iter().filter(|value| contains(row, "capabilities", value)).count();
        candidates.reduce(|first, second| if score(second) > score(first) { second } else { first })?
    };
    match selected["id"].as_str()? {
        "directory-partition" => Some(GraphStoreBackend::Directory),
        "mounted-image" => Some(GraphStoreBackend::Mounted),
        _ => None,
    }
}

#[derive(Serialize)]
struct Report<'a> {
    version: u8,
    tool: &'a str,
    available: bool,
    directory: &'a str,
    entries: u64,
    bytes: u64,
}

/// 📊️ Answers from the current Products attachment and its exact checkout declarations.
pub fn read(root: &Path, budget: &Path, environment: &dyn Fn(&str) -> Option<OsString>, cancelled: &dyn Fn() -> bool,
    progress: &dyn Fn(&str), scanned: &dyn Fn(u64)) -> Option<Vec<u8>> {
    let deadline = Instant::now() + Duration::from_millis(PROTOCOL["timeoutMilliseconds"].as_u64()?);
    let stop = || cancelled() || Instant::now() >= deadline;
    let platform = if cfg!(target_os = "macos") { "darwin" } else if cfg!(target_os = "linux") { "linux" }
        else if cfg!(target_os = "windows") { "win32" } else { return None; };
    let backend = storage_backend(platform, environment)?;
    let workspace = Workspace::new(root).ok()?;
    let source = declaration_facts(&workspace, &stop)?;
    let tool = PROTOCOL["tool"].as_str()?;
    let adapters: Value = serde_json::from_slice(BACKENDS).ok()?;
    let adapter = adapters["backends"].as_array()?.iter().find(|row| row["id"] == tool)?;
    if adapter["kind"] != "in-house" || adapter["operations"]["cache"] != "native" { return None; }
    let engine: Value = serde_json::from_slice(ENGINE).ok()?;
    let engine = &engine["definitions"]["Policy"]["const"];
    let relative = engine["ledgerDirectory"].as_str()?;
    let ledger: Value = serde_json::from_slice(LEDGER).ok()?;
    let area = ledger["areas"].as_array()?.iter().find(|area| engine["ledgerArea"] == area["id"])?;
    if area["kind"] != "nested" || area["partition"] != "products" || area["directory"] != relative || area["managed"]["owner"] != tool { return None; }
    let limits: Value = serde_json::from_slice(BUDGET).ok()?;
    let partition = limits["partitions"]["products"]["directory"].as_str()?.strip_prefix(".cache/b/")?;
    let mount = semio_framework_native_storage_contract::definitions()["ImageProtocol"]["const"]["mountDirectory"].as_str()?;
    let expected = budget.join(partition).join(mount).join(relative);
    let report = observe_settled_repository_products(budget, backend, deadline, &stop, progress, |products| {
        let (directory, entries, bytes) = products.task_cache_usage(relative, &stop, scanned)?;
        if directory != expected || declaration_facts(&workspace, &stop).as_ref() != Some(&source) {
            return Err(GraphReservationError::Changed);
        }
        products.recheck(&stop)?;
        Ok((entries, bytes))
    }).ok()?;
    if stop() || report.0.max(report.1) > (1u64 << 53) - 1 { return None; }
    let report = Report { version: 1, tool, available: true, directory: expected.to_str()?, entries: report.0, bytes: report.1 };
    let mut output = serde_json::to_vec_pretty(&report).ok()?;
    output.push(b'\n');
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_arguments_match_the_neutral_task_status_cases() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in cases["arguments"].as_array().unwrap() {
            let argv: Vec<String> = serde_json::from_value(case["argv"].clone()).unwrap();
            assert_eq!(selects(&argv), case["native"].as_bool().unwrap(), "{argv:?}");
        }
    }

    #[test]
    fn storage_choices_match_the_shared_backend_vectors() {
        let cases: Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧪️tests/🧭️selection/🧫️fixtures/🔣️.json")).unwrap();
        let names = &STORAGE_SCHEMA["definitions"]["Protocol"]["const"]["environment"];
        for case in cases["rows"].as_array().unwrap() {
            let selection = &case["selection"];
            let env = |name: &str| {
                let key = ["backend", "require", "prefer"].into_iter().find(|key| names[key] == name)?;
                let value = &selection[key];
                if let Some(value) = value.as_str() { return Some(OsString::from(value)); }
                let values = value.as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();
                Some(if values.is_empty() { ",".into() } else { values.join(",").into() })
            };
            let observed = storage_backend(selection["platform"].as_str().unwrap_or_default(), &env).map(|backend| match backend {
                GraphStoreBackend::Directory => "directory-partition",
                GraphStoreBackend::Mounted => "mounted-image",
            });
            assert_eq!(observed, case["expect"].as_str(), "{}", case["id"]);
        }
    }
}
