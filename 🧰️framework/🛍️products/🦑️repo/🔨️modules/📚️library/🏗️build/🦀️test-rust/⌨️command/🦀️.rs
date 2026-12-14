use super::{owned_child, script_runtime, version};
use serde_json::{Value, json};
use std::{
    io::{self, Write},
    path::Path,
    process::Command,
    sync::LazyLock,
    time::Duration,
};

use semio_framework_repo_run_record as run_record;
use semio_framework_repo_test_runner::test_rust as planner;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("test-rust policy"));

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn message(language: &str, key: &str, fields: &[(&str, &str)]) -> String {
    let mut line = POLICY["texts"][key][language].as_str().expect("test-rust translation").to_owned();
    for (name, value) in fields {
        line = line.replace(&format!("{{{name}}}"), value);
    }
    line
}

fn command(executable: &Path, root: &Path, language: &str) -> Command {
    let mut child = Command::new(executable);
    child.current_dir(root).arg("--repo").arg(root).arg(format!("--language={language}"));
    child
}

fn paths(args: &[String]) -> Option<(Vec<&str>, bool)> {
    let mut index = 0;
    let mut direct = false;
    let mut json = false;
    let mut paths = Vec::new();
    let mut verb = false;
    while let Some(word) = args.get(index) {
        index += 1;
        match word.as_str() {
            "--language" => {
                args.get(index)?;
                index += 1;
            }
            value if value.starts_with("--language=") => {}
            "build" if !verb => {}
            "test-rust" if !verb => verb = true,
            "--no-merge" if verb => direct = true,
            "--json" if verb => json = true,
            "--" if verb => {
                paths.extend(args[index..].iter().map(String::as_str));
                break;
            }
            value if verb && !value.starts_with('-') => paths.push(value),
            _ => return None,
        }
    }
    (verb && direct && !paths.is_empty()).then_some((paths, json))
}

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let (paths, emit_json) = paths(args)?;
    let env = |name: &str| std::env::var(name).ok();
    if ["SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "SEMIO_SOURCE_SNAPSHOT_FRESH", "SEMIO_SNAPSHOT_TERMINAL_REQUEST"].iter().any(|name| env(name).is_some_and(|value| !value.is_empty()))
        || env("SEMIO_SOURCE_SNAPSHOT_MODE").is_some_and(|mode| mode != "off")
    {
        return None;
    }
    if env("SEMIO_BUILD_WORKERS").is_some_and(|workers| !matches!(workers.as_str(), "" | "on" | "off")) {
        return None;
    }
    let root = version::paired_root(&version::start_directory(&env).ok()?).ok()??.canonicalize().ok()?;
    let live_policy = super::lease_status::snapshot::document(&root.join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🔣️.json"))?;
    if live_policy != *POLICY {
        return None;
    }
    let registry = version::registry(&root).ok()?;
    let protocol = version::language_protocol(&root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let executable = std::env::current_exe().ok()?;
    let cancelled = script_runtime::observe_cancellation()?;
    let describe = |manifest: Option<&str>| -> Option<Result<Vec<planner::Package>, i32>> {
        let mut discovery = command(&executable, &root, language);
        discovery.args(strings(&POLICY["discovery"]));
        if let Some(manifest) = manifest {
            discovery.args([POLICY["manifestArgument"].as_str().unwrap_or("--manifest-path"), manifest]);
        }
        let metadata = owned_child::capture_output_with_stderr(discovery, Duration::from_secs(300), 64 << 20, Some(&cancelled), || {}, || Ok(io::stderr()));
        if cancelled() || metadata.as_ref().is_ok_and(|run| matches!(run.interruption.or(run.child_signal), Some(2 | 15)) || run.exit == Some(130)) {
            return Some(Err(130));
        }
        Some(Ok(metadata.ok().filter(|result| result.exit == Some(0) && !result.overflow).and_then(|result| planner::packages(&result.stdout))?))
    };
    let read_text = |directory: &str| std::fs::read_to_string(root.join(directory).join("Cargo.toml")).ok();
    let declared = planner::declared_crates(&read_text("").unwrap_or_default(), &read_text);
    let base = match describe(None) {
        Some(Ok(packages)) => packages,
        Some(Err(code)) => return Some(code),
        None => {
            eprintln!("{}", message(language, "discoveryFailed", &[]));
            if emit_json {
                println!("{}", json!({"version":1,"paths":paths,"exit":"failed","shared":false}));
            }
            return Some(1);
        }
    };
    let mut nested: Vec<String> = Vec::new();
    for path in &paths {
        let manifest = if planner::is_file(path) {
            let absolute = if Path::new(path).is_absolute() { Path::new(path).to_path_buf() } else { root.join(path) };
            Some(planner::file_workspace(&absolute.strip_prefix(&root).unwrap_or(&absolute).to_string_lossy().replace(char::from(92), "/"), &read_text, &declared))
        } else {
            let crate_name = path.split("::").next().unwrap_or_default().replace('-', "_");
            declared.iter().find(|(name, _)| name.replace('-', "_") == crate_name).map(|(_, workspace)| workspace.clone()).filter(|_| !base.iter().any(|row| row.knows(&crate_name)))
        };
        if let Some(manifest) = manifest.filter(|manifest| manifest != "Cargo.toml" && !nested.contains(manifest)) {
            nested.push(manifest);
        }
    }
    let mut workspace = base;
    for manifest in &nested {
        match describe(Some(manifest)) {
            Some(Ok(packages)) => workspace.extend(packages),
            Some(Err(code)) => return Some(code),
            None => {
                eprintln!("{}", message(language, "discoveryFailed", &[]));
                return Some(1);
            }
        }
    }
    let mut paths: Vec<String> = paths.iter().map(|path| if planner::is_file(path) && !Path::new(path).is_absolute() { root.join(path).to_string_lossy().replace(char::from(92), "/") } else { (*path).to_owned() }).collect();
    if paths.iter().any(|path| !planner::is_qualified(path, &workspace)) {
        let queries: Vec<&str> = paths.iter().map(String::as_str).collect();
        let mut list = command(&executable, &root, language);
        list.args(planner::list_arguments(&queries, &workspace));
        let output = owned_child::capture_output_with_stderr(list, Duration::from_secs(1800), 256 << 20, Some(&cancelled), || {}, || Ok(io::stderr()));
        if cancelled() {
            return Some(130);
        }
        let Some(output) = output.ok().filter(|run| run.exit == Some(0) && !run.overflow) else {
            eprintln!("{}", message(language, "discoveryFailed", &[]));
            return Some(1);
        };
        let lines: Vec<String> = String::from_utf8_lossy(&output.stdout).lines().map(str::to_owned).collect();
        let tests = planner::listing(&lines, &workspace);
        let mut resolved: Vec<String> = Vec::new();
        for path in &paths {
            match planner::resolve(path, &tests, &workspace) {
                Ok(found) => {
                    for value in found {
                        if !resolved.contains(&value) {
                            resolved.push(value);
                        }
                    }
                }
                Err(refusal) => {
                    let (query, scope, count, candidates) = match &refusal {
                        planner::Refusal::NoMatch { query, scope } => (query.clone(), *scope, 0, String::new()),
                        planner::Refusal::Ambiguous { query, paths } => (query.clone(), "name", paths.len(), format!("{}{}", paths.iter().take(8).cloned().collect::<Vec<_>>().join(", "), if paths.len() > 8 { ", …" } else { "" })),
                    };
                    eprintln!("{}", message(language, refusal.key(), &[("query", &query), ("scope", scope), ("count", &count.to_string()), ("candidates", &candidates)]));
                    return Some(2);
                }
            }
        }
        paths = resolved;
    }
    let mut selected = Vec::new();
    for path in &paths {
        match planner::select(path, &workspace) {
            Ok(selection) => selected.push(selection),
            Err(key) => {
                eprintln!("{}", message(language, key, &[("path", path), ("crate", path.split("::").next().unwrap_or_default())]));
                return Some(2);
            }
        }
    }
    let first = &selected[0];
    let label = |test: Option<&str>| test.map_or_else(|| "--lib".to_string(), |name| format!("--test {name}"));
    if let Some(other) = selected.iter().find(|row| row.test != first.test) {
        eprintln!("{}", message(language, "mixed", &[("first", &label(first.test.as_deref())), ("second", &label(other.test.as_deref()))]));
        return Some(2);
    }
    let parts = planner::parts(&selected);
    let packages: Vec<_> = parts.iter().map(|part| part.package.as_str()).collect();
    eprintln!("{}", message(language, "start", &[("count", &paths.len().to_string()), ("packages", &packages.join(", ")), ("target", &label(first.test.as_deref()))]));
    let mut passed = true;
    let mut captured: Vec<u8> = Vec::new();
    for part in &parts {
        if cancelled() {
            return Some(130);
        }
        let filters: Vec<_> = part.filters.iter().map(String::as_str).collect();
        let mut child = command(&executable, &root, language);
        child.args(planner::arguments(first.test.as_deref(), std::slice::from_ref(part)));
        let mut evidence = planner::HarnessEvidence::new(&part.binary, &filters);
        let result = owned_child::stream_combined(
            child,
            None,
            Some(&cancelled),
            || {},
            |bytes| {
                let _ = io::stderr().lock().write_all(bytes);
                captured.extend_from_slice(bytes);
                evidence.observe(bytes);
            },
        );
        evidence.finish();
        if cancelled() {
            return Some(130);
        }
        match result {
            Ok(run) if matches!(run.interruption.or(run.child_signal), Some(2 | 15)) || run.exit == Some(130) => return Some(130),
            Ok(run) => passed &= run.exit == Some(0),
            Err(error) => {
                eprintln!("{error}");
                passed = false;
            }
        }
        for (path, row) in paths.iter().zip(&selected).filter(|(_, row)| row.package == part.package) {
            let success = evidence.result(&row.filter) == Some(true);
            passed &= success;
            eprintln!("{}", message(language, "verdict", &[("path", path), ("verdict", if success { "ok" } else { "failed" })]));
        }
    }
    if !passed {
        let lines: Vec<String> = String::from_utf8_lossy(&captured).lines().map(str::to_owned).collect();
        if let Some(failure) = run_record::first_failure(&lines) {
            eprintln!("{}", run_record::failure_text(&failure));
        }
    }
    let verdict = if passed { "ok" } else { "failed" };
    if emit_json {
        println!("{}", json!({"version":1,"paths":paths,"packages":packages,"target":first.target(),"exit":verdict,"shared":false}));
    }
    Some(if passed { 0 } else { 1 })
}
