//! 🛂 Resolves native public build requests against the selected checkout's physical contract.

use super::{entrypoint::build_operation_index, script_runtime::namespace::bounded_file, version};
use std::path::{Path, PathBuf};

fn ordinary_arguments<'a>(args: &'a [String], owner: &str) -> Option<Vec<&'a str>> {
    let at = build_operation_index(args)?;
    let nested = (args[at] == "build").then_some(at);
    let at = match nested { Some(index) => index + 1 + build_operation_index(&args[index+1..])?, None => at };
    if args[at] != owner { return None; }
    let mut args = args.iter().enumerate();
    let mut tail = Vec::new();
    while let Some((index, word)) = args.next() {
        if index == at || nested == Some(index) { continue; }
        if word == "--" { tail.push(word); tail.extend(args.map(|(_, word)| word)); break; }
        let (flag, value) = word.split_once('=').map_or((word.as_str(), None), |(key,value)| (key,Some(value)));
        let allowed: &[&str] = match flag {
            "-h" | "--help" | "--offload" | "--service" => return None,
            "--lang" => &["en", "de"],
            "--tool" => &["nx", "bazel", "semio"],
            "--workers" => &["on", "off"],
            "--graph-policy" => &["fresh", "current"],
            _ => { tail.push(word); continue; }
        };
        let value = value.or_else(|| args.next().map(|(_,word)| word.as_str()))?;
        if !allowed.contains(&value) { return None; }
    }
    Some(tail.into_iter().map(String::as_str).collect())
}

pub(super) fn read<'a>(args: &'a [String], owner: &str, contract_path: &str, contract: &str) -> Option<(Vec<&'a str>, PathBuf)> {
    let tail = ordinary_arguments(args, owner)?;
    let env = |name: &str| std::env::var(name).ok();
    for (name, allowed) in [
        ("SEMIO_BUILD_TOOL", &["nx", "bazel", "semio"][..]),
        ("SEMIO_BUILD_WORKERS", &["on", "off", ""][..]),
        ("SEMIO_BUILD_GRAPH_POLICY", &["fresh", "current", ""][..]),
        ("SEMIO_BUILD_MODE", &["prototype", "release"][..]),
    ] {
        if env(name).is_some_and(|value| !allowed.contains(&value.as_str())) { return None; }
    }
    if ["SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"]
        .iter().any(|name| env(name).is_some_and(|value| !value.is_empty())) { return None; }
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??.canonicalize().ok()?;
    if bounded_file(&root.join(contract_path), contract.len() as u64)?.as_slice() != contract.as_bytes() { return None; }
    Some((tail, root))
}

pub(super) fn refuse(root: &Path, args: &[String], diagnostic: impl FnOnce(&str) -> String) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    if !matches!(language, "en" | "de") { return None; }
    eprintln!("{}", diagnostic(language));
    Some(2)
}
