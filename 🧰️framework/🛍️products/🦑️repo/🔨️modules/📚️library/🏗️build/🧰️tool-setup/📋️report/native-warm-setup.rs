//! 🧾️ Answers the exact warm Go setup request from its current verification receipt.

use super::{Verification, fill, text};
use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{Value, json};
use std::fs;
use std::path::{Component, Path};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

const SETUP: &str = include_str!("../🔣️.json");
const SETUP_SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");
const RECEIPTS: &str = include_str!("../🧾️receipts/🧬️schema/🔣️.json");
const DISK: &str = include_str!("../💽️disk-preflight/🧬️schema/🔣️.json");
const PINS: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json");
const SETUP_ROOT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup";

static SETUP_POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SETUP_SCHEMA).expect("authored setup command schema"));
static RECEIPT_POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(RECEIPTS).expect("authored setup receipt"));
static DISK_POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(DISK).expect("authored setup disk rule"));
static RECEIPT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile(&json!({
        "$ref":"#/definitions/Receipt","definitions":RECEIPT_POLICY["definitions"]
    }).to_string()).expect("authored setup receipt schema")
});

fn selection() -> &'static Value { &RECEIPT_POLICY["definitions"]["NativeWarm"]["const"] }

/// 🚪️ Admits a single explicit Go setup with the ordinary language and Semio selections.
pub fn selects(args: &[String], language_flag: &str, env: &dyn Fn(&str) -> Option<String>) -> bool {
    let mut operands = Vec::new();
    let mut arguments = args.iter();
    let (mut language, mut tool) = (false, false);
    while let Some(word) = arguments.next() {
        let (option, inline) = word.split_once('=').map_or((word.as_str(), None), |(key, value)| (key, Some(value)));
        let accept = if option == language_flag {
            if language { return false; }
            language = true;
            inline.or_else(|| arguments.next().map(String::as_str)).is_some_and(|value| super::languages().iter().any(|language| language == value))
        } else if option == "--tool" {
            if tool { return false; }
            tool = true;
            inline.or_else(|| arguments.next().map(String::as_str)) == Some("semio")
        } else {
            if word.starts_with('-') { return false; }
            operands.push(word.as_str());
            true
        };
        if !accept { return false; }
    }
    selection()["arguments"].as_array().is_some_and(|expected| {
        expected.len() == operands.len() && expected.iter().zip(operands).all(|(expected, actual)| expected == actual)
    }) && {
        let scope = &SETUP_POLICY["definitions"]["WarmScope"]["const"];
        let variable = scope["environment"].as_str().expect("authored setup scope environment");
        env(variable).is_none_or(|value| scope["required"] == value.as_str())
    }
}

/// 📜️ Checks the live policy bytes before using a compiled warm-setup rule.
pub fn contracts_current(root: &Path, cancelled: &dyn Fn() -> bool) -> bool {
    let Ok(owner) = Workspace::new(root) else { return false; };
    for (path, expected) in [
        (format!("{SETUP_ROOT}/🔣️.json"), SETUP),
        (format!("{SETUP_ROOT}/🧬️schema/🔣️.json"), SETUP_SCHEMA),
        (format!("{SETUP_ROOT}/🧾️receipts/🧬️schema/🔣️.json"), RECEIPTS),
        (format!("{SETUP_ROOT}/💽️disk-preflight/🧬️schema/🔣️.json"), DISK),
        ("🧰️framework/🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json".to_owned(), PINS),
    ] {
        if owner.read_opened_record(&path, expected.len(), cancelled).ok().flatten().as_deref() != Some(expected.as_bytes()) {
            return false;
        }
    }
    true
}

fn relative(path: &Path, root: &Path) -> Option<String> {
    let parts: Vec<_> = path.strip_prefix(root).ok()?.components().map(|component| match component {
        Component::Normal(name) => name.to_str(),
        _ => None,
    }).collect::<Option<_>>()?;
    (!parts.is_empty()).then(|| parts.join("/"))
}

fn directory_facts(owner: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Option<EntryFacts> {
    let facts = if path.is_empty() { owner.root_entry_facts(cancelled).ok()? } else { owner.entry_facts(path, cancelled).ok()?? };
    facts.directory.then_some(facts)
}

fn no_cleanup(owner: &Workspace, root: &Path, cancelled: &dyn Fn() -> bool) -> Option<()> {
    let rule = &DISK_POLICY["definitions"]["Policy"]["const"]["temporary"];
    let prefix = rule["prefix"].as_str()?;
    let maximum_depth = rule["maximumDepth"].as_u64()?;
    let mut remaining = rule["maximumEntries"].as_u64()?;
    let mut pending = vec![(String::new(), 0)];
    let mut observed = Vec::new();
    while let Some((path, depth)) = pending.pop() {
        let directory = if path.is_empty() { owner.clone() } else { owner.anchored_directory(&path, cancelled).ok()? };
        let facts = directory.root_entry_facts(cancelled).ok()?;
        let names = directory.physical_names("", cancelled).ok()?;
        remaining = remaining.checked_sub(names.len() as u64)?;
        for name in names {
            if cancelled() || name.starts_with(prefix) { return None; }
            if depth + 1 == maximum_depth { continue; }
            let child = if path.is_empty() { name.clone() } else { format!("{path}/{name}") };
            match directory.entry_facts(&name, cancelled) {
                Ok(Some(entry)) if entry.directory => pending.push((child, depth + 1)),
                Ok(Some(_)) => {}
                Err(_) if !cancelled() && fs::symlink_metadata(root.join(&child)).is_ok_and(|entry| entry.file_type().is_symlink()) => {}
                _ => return None,
            }
        }
        observed.push((path, facts));
    }
    (observed.into_iter().all(|(path, facts)| directory_facts(owner, &path, cancelled) == Some(facts)) && !cancelled()).then_some(())
}

fn file_stamp(owner: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let maximum = selection()["maximumProgramBytes"].as_u64()?;
    owner.with_indexed_entry(path, maximum, cancelled, |facts| {
        let modified = facts.modified?.duration_since(UNIX_EPOCH).ok()?.as_millis();
        Some(format!("{}:{modified}", facts.byte_length()))
    }).ok().flatten()
}

/// 🧮️ Reads the matching retained Go receipt and proves setup has no changes to make.
pub fn read(tools: &Path, program: &Path, pin: &str, now: u64, language: &str, cancelled: &dyn Fn() -> bool) -> Option<Verification> {
    let pins: Value = serde_json::from_str(PINS).ok()?;
    if pins.pointer("/go/tool/version")?.as_str()? != pin { return None; }
    let owner = Workspace::new(tools).ok()?;
    let canonical = tools.canonicalize().ok()?;
    let approved = relative(program, &canonical)?;
    let policy = &RECEIPT_POLICY["definitions"]["Policy"]["const"];
    let path = format!("{}/go.json", policy["directory"].as_str()?);
    let maximum = usize::try_from(selection()["maximumReceiptBytes"].as_u64()?).ok()?;
    let bytes = owner.read_opened_record(&path, maximum, cancelled).ok()??;
    let document = std::str::from_utf8(&bytes).ok()?;
    if !RECEIPT.is_valid_json(document) { return None; }
    let receipt: Value = serde_json::from_str(document).ok()?;
    if receipt["id"] != "go" || receipt["pin"] != pin || receipt["found"] != pin {
        return None;
    }
    let location = Path::new(receipt["location"].as_str()?);
    if !location.is_absolute() || relative(location, tools).or_else(|| relative(location, &canonical))? != approved {
        return None;
    }
    let age = now.checked_sub(receipt["verifiedAtMs"].as_u64()?)?;
    if age > policy["maximumAgeMilliseconds"].as_u64()? { return None; }
    let stamp = file_stamp(&owner, &approved, cancelled)?;
    if receipt["fingerprint"] != stamp { return None; }
    no_cleanup(&owner, tools, cancelled)?;
    if owner.read_opened_record(&path, maximum, cancelled).ok().flatten().as_deref() != Some(bytes.as_slice())
        || file_stamp(&owner, &approved, cancelled).as_deref() != Some(stamp.as_str()) || cancelled()
    { return None; }
    let minutes = ((age + 30_000) / 60_000).to_string();
    let words = &RECEIPT_POLICY["definitions"]["Texts"]["const"]["kept"];
    let lines = ["en", "de"].map(|language| {
        fill(words[language].as_str().expect("authored warm setup text"), &[("tool", "go"), ("found", pin), ("minutes", &minutes)])
    });
    Some(Verification { exit: 0, lines: vec![text(Some(language), "starting", &[("count", "1")]), lines.join(" / ")] })
}

#[cfg(test)]
#[path = "🧪️tests/native-warm-setup.rs"]
mod tests;
