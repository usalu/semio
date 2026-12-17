//! 🧭 Selects the supported native Stage request without changing its Cargo argument boundary.

use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("Stage schema"));

pub struct Request<'a> {
    pub stage: &'a str,
    pub json: bool,
    pub operation: Operation<'a>,
}

pub enum Operation<'a> {
    Lock,
    Cargo { kind: CargoKind, store: &'a str, configuration: &'a str, manifest: &'a str, args: &'a [String] },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CargoKind { Metadata, Build, Check, Test }

impl CargoKind {
    /// 🛠️ Identifies scoped compiler commands that hold immutable source custody.
    pub fn compiler(self) -> bool { self != Self::Metadata }
}

impl Operation<'_> {
    /// 🗄️ Selects private Cargo artifacts for lock generation and honors explicit metadata settings.
    pub fn cargo_settings(&self) -> (&str, &str) {
        match self {
            Self::Lock => (
                SCHEMA["definitions"]["Lock"]["const"]["store"].as_str().expect("Stage lock store"),
                SCHEMA["definitions"]["Cargo"]["const"]["defaultConfiguration"].as_str().expect("Stage Cargo configuration"),
            ),
            Self::Cargo { store, configuration, .. } => (store, configuration),
        }
    }

    /// 📛 Names the published Stage verdict.
    pub fn name(&self) -> &'static str {
        match self { Self::Lock => "lock", Self::Cargo { .. } => "cargo" }
    }
}

/// 📏 Returns the declared Stage Cargo result tail.
pub fn tail_lines() -> usize {
    SCHEMA["definitions"]["Cargo"]["const"]["tailLines"].as_u64().expect("Stage Cargo output tail") as usize
}

/// 📓 Keeps nested Cargo receipts in their own registered run.
pub fn cargo_run_variables() -> impl Iterator<Item = &'static str> {
    SCHEMA["definitions"]["Cargo"]["const"]["runVariables"].as_array().expect("Stage run variables")
        .iter().map(|name| name.as_str().expect("Stage run variable"))
}

/// 📨 Keeps all words after the authored delimiter under the Cargo owner.
pub fn parse(args: &[String]) -> Option<Request<'_>> {
    let tail = args.iter().position(|word| word == "--");
    let mut options = args[..tail.unwrap_or(args.len())].iter().map(String::as_str);
    let mut normalized = Vec::new();
    while let Some(word) = options.next() {
        let language = if word == "--language" { Some(options.next()?) } else { word.strip_prefix("--language=") };
        match language {
            Some("en" | "de") => (),
            Some(_) => return None,
            None => normalized.push(word),
        }
    }
    let words = normalized.strip_prefix(&["build"]).unwrap_or(&normalized);
    let selected = words.strip_prefix(&["--tool", "semio"]).or_else(|| words.strip_prefix(&["--tool=semio"]));
    let ["stage", operation, words @ ..] = selected.unwrap_or(words) else { return None; };
    if !matches!(*operation, "lock" | "cargo") { return None; }
    let cargo = &SCHEMA["definitions"]["Cargo"]["const"];
    let mut store = cargo["defaultStore"].as_str()?;
    let mut configuration = cargo["defaultConfiguration"].as_str()?;
    let mut stage = None;
    let mut json = false;
    let mut options = words.iter().copied();
    while let Some(word) = options.next() {
        if word == "--json" { json = true; continue; }
        let (key, inline) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        if *operation == "cargo" && matches!(key, "--store" | "--configuration") {
            let value = inline.or_else(|| options.next())?;
            if key == "--store" && cargo["stores"].as_array()?.iter().any(|entry| entry == value) { store = value; }
            else if key == "--configuration" && cargo["configurations"].as_array()?.iter().any(|entry| entry == value) { configuration = value; }
            else { return None; }
        } else if word.is_empty() || word.starts_with("--") || stage.replace(word).is_some() {
            return None;
        }
    }
    let operation = match (*operation, tail) {
        ("lock", None) => Operation::Lock,
        ("lock", Some(index)) if args.len() == index + 1 => Operation::Lock,
        ("cargo", Some(index)) => {
            let args = &args[index + 1..];
            let (kind, manifest) = if let Some(manifest) = metadata(args) {
                (CargoKind::Metadata, manifest)
            } else {
                compiler(args)?
            };
            Operation::Cargo { kind, store, configuration, manifest, args }
        }
        _ => return None,
    };
    Some(Request { stage: stage?, json, operation })
}

fn metadata(args: &[String]) -> Option<&str> {
    let mut words = args.iter().map(String::as_str);
    if words.next() != Some("metadata") { return None; }
    let mut no_dependencies = false;
    let mut version = false;
    let mut manifest = None;
    while let Some(word) = words.next() {
        match word {
            "--no-deps" if !no_dependencies => no_dependencies = true,
            "--format-version=1" if !version => version = true,
            "--format-version" if !version && words.next() == Some("1") => version = true,
            "--offline" | "--locked" | "--frozen" => (),
            _ if manifest.is_none() => {
                let value = if word == "--manifest-path" { words.next()? } else { word.strip_prefix("--manifest-path=")? };
                manifest = Some(portable_manifest(value, "Cargo.toml")?);
            }
            _ => return None,
        }
    }
    (no_dependencies && version).then_some(manifest.unwrap_or("Cargo.toml"))
}

fn portable_manifest<'a>(value: &'a str, leaf: &str) -> Option<&'a str> {
    (super::document::portable(value) && value.rsplit('/').next() == Some(leaf)).then_some(value)
}

fn compiler(args: &[String]) -> Option<(CargoKind, &str)> {
    let rule = &SCHEMA["definitions"]["NativeCompiler"]["const"];
    let leaf = rule["manifest"].as_str()?;
    let mut words = args.iter().map(String::as_str);
    let command = words.next()?;
    if !rule["commands"].as_array()?.iter().any(|entry| entry == command) { return None; }
    let kind = match command {
        "build" => CargoKind::Build,
        "check" => CargoKind::Check,
        "test" => CargoKind::Test,
        _ => return None,
    };
    let immutable = rule["immutableOffline"].as_array()?;
    let equivalent = rule["equivalent"].as_array()?;
    let mut flags = std::collections::BTreeSet::new();
    let mut manifest = None;
    while let Some(word) = words.next() {
        if immutable.iter().chain(equivalent).any(|flag| flag == word) {
            if !flags.insert(word) { return None; }
        } else if manifest.is_none() {
            let path = if word == "--manifest-path" { words.next()? } else { word.strip_prefix("--manifest-path=")? };
            manifest = Some(portable_manifest(path, leaf)?);
        } else { return None; }
    }
    [immutable, equivalent].into_iter().any(|form| {
        flags.len() == form.len() && form.iter().all(|flag| flag.as_str().is_some_and(|flag| flags.contains(flag)))
    }).then_some((kind, manifest.unwrap_or(leaf)))
}

/// 🧷 Supplies the immutable offline compiler arguments for the verified physical overlay.
pub fn compiler_arguments(command: CargoKind, manifest: &str) -> Vec<&str> {
    let rule = &SCHEMA["definitions"]["NativeCompiler"]["const"];
    let verb = match command {
        CargoKind::Build => "build",
        CargoKind::Check => "check",
        CargoKind::Test => "test",
        CargoKind::Metadata => unreachable!(),
    };
    std::iter::once(verb)
        .chain(rule["immutableOffline"].as_array().expect("Stage compiler custody").iter().map(|word| word.as_str().expect("Stage compiler flag")))
        .chain(["--manifest-path", manifest]).collect()
}

pub(super) fn compiler_source_extension() -> &'static str {
    SCHEMA["definitions"]["NativeCompiler"]["const"]["sourceExtension"].as_str().expect("Stage compiler source extension")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stage_selection_matches_neutral_cases() {
        let locks: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        assert_eq!(json!(Operation::Lock.cargo_settings().0), locks["lockStore"]);
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/ingress.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let args: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
            let observed = parse(&args).map(|request| {
                let arguments: &[String] = match request.operation { Operation::Lock => &[], Operation::Cargo { args, .. } => args };
                json!({"command":request.operation.name(),"stage":request.stage,"json":request.json,"arguments":arguments})
            });
            assert_eq!(json!(observed), row["selection"], "{}", row["name"]);
        }
    }
}
