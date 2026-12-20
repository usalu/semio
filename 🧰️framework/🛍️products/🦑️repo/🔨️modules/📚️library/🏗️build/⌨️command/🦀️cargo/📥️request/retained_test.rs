//! 🛂 Validates the closed retained test form before the native Cargo owner acquires source.

use super::Request;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, sync::LazyLock};

const POLICY: &str = include_str!("🧬️schema/retained-test.json");

/// 🛂 Requires the same retained test policy as the installed native request owner.
pub fn supports(root: &Path) -> bool {
    const PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/retained-test.json";
    std::fs::read(root.join(PATH)).is_ok_and(|bytes| bytes == POLICY.as_bytes())
}

static CONTRACT: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str::<Value>(POLICY)
        .expect("retained test policy")["const"].take()
});

fn text(name: &str) -> &'static str { CONTRACT[name].as_str().expect("retained test word") }
fn limit(name: &str) -> usize { CONTRACT[name].as_u64().expect("retained test limit") as usize }
fn words(name: &str) -> Vec<&'static str> {
    CONTRACT[name].as_array().expect("retained test words").iter()
        .map(|word| word.as_str().expect("retained test word")).collect()
}

fn package_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= limit("maximumNameBytes")
        && bytes.next().is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn filter_name(name: &str) -> bool {
    name.len() <= limit("maximumFilterBytes") && name.split("::").all(|part| {
        let mut characters = part.chars();
        characters.next().is_some_and(|letter| letter.is_alphabetic() || letter == '_')
            && characters.all(|letter| letter.is_alphanumeric() || letter == '_')
    })
}

#[derive(Debug, PartialEq, Eq)]
pub enum Target<'a> {
    Library,
    Integration(&'a str),
}

/// 🎯 Exact request coordinates for the native held checkout and Cargo metadata.
#[derive(Debug, PartialEq, Eq)]
pub struct RetainedTest<'a> {
    pub source: &'a Path,
    pub digest: &'a str,
    pub manifest: &'a str,
    pub packages: Vec<&'a str>,
    pub target: Target<'a>,
    pub filters: &'a [&'a str],
}

/// 🔏 Reads the isolated prototype test form. Its owner still acquires source and manifest authority.
pub fn read<'a>(request: &Request<'a>) -> Option<RetainedTest<'a>> {
    if request.store != text("store") || request.configuration != text("configuration")
        || request.offload != Some(text("offload")) || request.kind != "compile" || request.fresh_lane
        || request.capture.is_some() || request.hold || request.release_transaction || request.parallelism.is_some() {
        return None;
    }
    let source = Path::new(request.source_root?);
    let digest = request.source_digest?;
    if !source.is_absolute() || digest.len() != 64 || !digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let prefix = words("prefix");
    let manifest = *request.cargo.get(2)?;
    let mut cargo = request.cargo.strip_prefix(prefix.as_slice())?;
    let mut packages = Vec::new();
    let mut seen = BTreeSet::new();
    while let [flag, package, tail @ ..] = cargo {
        if *flag != text("package") { break; }
        if packages.len() == limit("maximumPackages") || !package_name(package) || !seen.insert(*package) { return None; }
        packages.push(*package);
        cargo = tail;
    }
    if packages.is_empty() { return None; }
    let (target, tail) = match cargo {
        [flag, tail @ ..] if *flag == text("library") => (Target::Library, tail),
        [flag, name, tail @ ..] if *flag == text("integration") && package_name(name) => (Target::Integration(name), tail),
        _ => return None,
    };
    let tail = tail.strip_prefix(words("cargoTail").as_slice())?;
    let (end, filters) = tail.split_last()?;
    if *end != text("harnessTail") || filters.is_empty() || filters.len() > limit("maximumFilters") { return None; }
    seen.clear();
    if !filters.iter().all(|filter| filter_name(filter) && seen.insert(*filter)) { return None; }
    Some(RetainedTest { source, digest, manifest, packages, target, filters })
}

/// 🧭 Renders one batch of the exact Cargo form the native retained request parser admits.
pub fn arguments(
    source: &Path,
    digest: &str,
    packages: &[&str],
    test: Option<&str>,
    filters: &[&str],
) -> Option<Vec<String>> {
    let source = source.to_str()?;
    let mut cargo = words("prefix");
    for package in packages {
        cargo.extend([text("package"), package]);
    }
    if let Some(name) = test { cargo.extend([text("integration"), name]); }
    else { cargo.push(text("library")); }
    cargo.extend(words("cargoTail"));
    cargo.extend_from_slice(filters);
    cargo.push(text("harnessTail"));
    let request = Request {
        store: text("store"), configuration: text("configuration"), parallelism: None, kind: "compile",
        fresh_lane: false, capture: None, source_root: Some(source), source_digest: Some(digest),
        release_transaction: false, hold: false, offload: Some(text("offload")), cargo: &cargo,
    };
    read(&request)?;
    let policy = super::option;
    let mut head = vec!["cargo".into(), format!("{}={}", policy("store"), text("store")),
        format!("{}={}", policy("configuration"), text("configuration")),
        format!("{}={}", policy("offload"), text("offload")), format!("{}={source}", policy("sourceRoot")),
        format!("{}={digest}", policy("sourceDigest")), "--".into()];
    head.extend(cargo.into_iter().map(str::to_owned));
    Some(head)
}

#[cfg(test)]
#[path = "🧪️tests/retained-test.rs"]
mod tests;
