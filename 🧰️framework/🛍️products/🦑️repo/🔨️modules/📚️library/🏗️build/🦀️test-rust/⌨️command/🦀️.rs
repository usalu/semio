mod merged;

use semio_framework_process_lease_status as lease_status;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_tool_process as owned_child;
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
    semio_framework_runtime_language::render(POLICY["texts"][key][language].as_str(), key, fields)
}

fn command(executable: &Path, root: &Path, language: &str) -> Command {
    let mut child = Command::new(executable);
    child.current_dir(root).arg("--repo").arg(root).arg(format!("--language={language}"));
    child
}

fn paths(args: &[String]) -> Option<(Vec<&str>, bool, Option<&str>)> {
    let mut index = 0;
    let mut direct = false;
    let mut json = false;
    let mut retained = None;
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
            value if verb && value.starts_with("--retained=") && retained.is_none() => {
                let digest = value.strip_prefix("--retained=")?;
                if digest.len() != 64 || !digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) { return None; }
                retained = Some(digest);
            }
            "--" if verb => {
                paths.extend(args[index..].iter().map(String::as_str));
                break;
            }
            value if verb && !value.starts_with('-') => paths.push(value),
            _ => return None,
        }
    }
    (verb && (direct != retained.is_some()) && !paths.is_empty()).then_some((paths, json, retained))
}

pub fn try_run(args: &[String]) -> Option<i32> {
    let head: Vec<_> = args.iter().take_while(|word| *word != "--").collect();
    let retained = head.iter().any(|word| word.as_str() == "test-rust")
        && head.iter().any(|word| word.starts_with("--retained="));
    try_selected(args).or_else(|| retained.then(|| {
        let _ = writeln!(io::stderr().lock(), "{} / {}", message("en", "usage", &[]), message("de", "usage", &[]));
        2
    }))
}

fn try_selected(args: &[String]) -> Option<i32> {
    let (paths, emit_json, retained) = paths(args)?;
    let env = |name: &str| std::env::var(name).ok();
    if ["SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "SEMIO_SOURCE_SNAPSHOT_FRESH", "SEMIO_SNAPSHOT_TERMINAL_REQUEST"].iter().any(|name| env(name).is_some_and(|value| !value.is_empty()))
        || env("SEMIO_SOURCE_SNAPSHOT_MODE").is_some_and(|mode| mode != "off")
    {
        return None;
    }
    if env("SEMIO_BUILD_WORKERS").is_some_and(|workers| !matches!(workers.as_str(), "" | "on" | "off")) {
        return None;
    }
    let start = version::start_directory(&env).ok()?;
    let paired = version::paired_root(&start).ok()??;
    let root = if retained.is_some() { paired.to_path_buf() } else { paired.canonicalize().ok()? };
    let live_policy = lease_status::snapshot::document(&root.join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🔣️.json"))?;
    if live_policy != *POLICY {
        return None;
    }
    let registry = version::registry(&root).ok()?;
    let protocol = version::language_protocol(&root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let executable = std::env::current_exe().ok()?;
    let cancelled = version::observe_cancellation()?;
    if let Some(digest) = retained {
        return Some(run_retained(&root, &executable, language, digest, &paths, emit_json, &cancelled).unwrap_or_else(|error| {
            if cancelled() || error.kind() == io::ErrorKind::Interrupted { return 130; }
            let _ = writeln!(io::stderr().lock(), "{}", message(language, "retainedRefused", &[("reason", &error.to_string())]));
            if emit_json { let _ = writeln!(io::stdout().lock(), "{}", json!({"version":1,"paths":paths,"exit":"failed","shared":false})); }
            2
        }));
    }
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
    let child_directories = |directory: &str| {
        let mut names: Vec<String> = std::fs::read_dir(root.join(directory)).into_iter().flatten().flatten().filter(|entry| entry.path().is_dir()).filter_map(|entry| entry.file_name().into_string().ok()).collect();
        names.sort();
        names
    };
    let declared = planner::declared_crates(&read_text("").unwrap_or_default(), &read_text, &child_directories);
    let base = match describe(None) {
        Some(Ok(packages)) => packages,
        Some(Err(code)) => return Some(code),
        None => {
            let _ = writeln!(io::stderr().lock(), "{}", message(language, "discoveryFailed", &[]));
            if emit_json {
                let _ = writeln!(io::stdout().lock(), "{}", json!({"version":1,"paths":paths,"exit":"failed","shared":false}));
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
                let _ = writeln!(io::stderr().lock(), "{}", message(language, "discoveryFailed", &[]));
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
            let _ = writeln!(io::stderr().lock(), "{}", message(language, "discoveryFailed", &[]));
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
                    let _ = writeln!(io::stderr().lock(), "{}", message(language, refusal.key(), &[("query", &query), ("scope", scope), ("count", &count.to_string()), ("candidates", &candidates)]));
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
                let _ = writeln!(io::stderr().lock(), "{}", message(language, key, &[("path", path), ("crate", path.split("::").next().unwrap_or_default())]));
                return Some(2);
            }
        }
    }
    let first = &selected[0];
    let label = |test: Option<&str>| test.map_or_else(|| "--lib".to_string(), |name| format!("--test {name}"));
    if let Some(other) = selected.iter().find(|row| row.test != first.test) {
        let _ = writeln!(io::stderr().lock(), "{}", message(language, "mixed", &[("first", &label(first.test.as_deref())), ("second", &label(other.test.as_deref()))]));
        return Some(2);
    }
    let parts = planner::parts(&selected);
    let packages: Vec<_> = parts.iter().map(|part| part.package.as_str()).collect();
    let _ = writeln!(io::stderr().lock(), "{}", message(language, "start", &[("count", &paths.len().to_string()), ("packages", &packages.join(", ")), ("target", &label(first.test.as_deref()))]));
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
                run_record::retain_failure_prefix(&mut captured, bytes);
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
                let _ = writeln!(io::stderr().lock(), "{error}");
                passed = false;
            }
        }
        for (path, row) in paths.iter().zip(&selected).filter(|(_, row)| row.package == part.package) {
            let success = evidence.result(&row.filter) == Some(true);
            passed &= success;
            let _ = writeln!(io::stderr().lock(), "{}", message(language, "verdict", &[("path", path), ("verdict", if success { "ok" } else { "failed" })]));
        }
    }
    if !passed {
        let lines: Vec<String> = String::from_utf8_lossy(&captured).lines().map(str::to_owned).collect();
        if let Some(failure) = run_record::first_failure(&lines) {
            let _ = writeln!(io::stderr().lock(), "{}", run_record::failure_text(&failure));
        }
    }
    let verdict = if passed { "ok" } else { "failed" };
    if emit_json {
        let _ = writeln!(io::stdout().lock(), "{}", json!({"version":1,"paths":paths,"packages":packages,"target":first.target(),"exit":verdict,"shared":false}));
    }
    Some(if passed { 0 } else { 1 })
}

fn run_retained(
    root: &Path,
    executable: &Path,
    language: &str,
    digest: &str,
    paths: &[&str],
    emit_json: bool,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> io::Result<i32> {
    use semio_framework_checkout_snapshot_lease::{HeldCheckoutLedger, override_name};
    use semio_framework_repo_scheduler_ticket::Exit;
    use std::path::PathBuf;

    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let volume = std::env::var_os(override_name()).map(PathBuf::from);
    let ledger = HeldCheckoutLedger::acquire(root, digest, home.as_deref(), volume.as_deref(), cancelled, &mut |_| {})?;
    let held = ledger.verify_closed(cancelled, &mut |_, _| {})?;
    if held.file_digest("Cargo.toml").is_none() || held.file_digest("Cargo.lock").is_none() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut discovery = command(executable, root, language);
    discovery.args(strings(&POLICY["discovery"]).take(3)).arg("--cwd").arg(held.root())
        .args(strings(&POLICY["discovery"]).skip(3));
    let metadata = owned_child::capture_output_with_stderr(
        discovery, Duration::from_secs(180), 16 << 20, Some(cancelled), || {}, || Ok(io::stderr()),
    )?;
    if cancelled() || matches!(metadata.interruption.or(metadata.child_signal), Some(2 | 15)) || metadata.exit == Some(130) {
        return Ok(130);
    }
    if metadata.exit != Some(0) || metadata.overflow {
        return Err(io::Error::other(message(language, "discoveryFailed", &[])));
    }
    held.recheck(cancelled)?;
    let document: Value = serde_json::from_slice(&metadata.stdout)?;
    let workspace_root = document["workspace_root"].as_str().map(Path::new).ok_or(io::ErrorKind::InvalidData)?;
    let workspace = planner::packages(&metadata.stdout).ok_or(io::ErrorKind::InvalidData)?;
    let mut selections = Vec::new();
    for path in paths {
        let selection = planner::select(path, &workspace).map_err(|key| {
            io::Error::new(io::ErrorKind::InvalidInput, message(language, key, &[("path", path), ("crate", path.split("::").next().unwrap_or_default())]))
        })?;
        selections.push(selection);
    }
    let first = &selections[0];
    let label = |test: Option<&str>| test.map_or_else(|| "--lib".to_owned(), |name| format!("--test {name}"));
    if let Some(other) = selections.iter().find(|row| row.test != first.test) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, message(language, "mixed", &[("first", &label(first.test.as_deref())), ("second", &label(other.test.as_deref()))])));
    }
    let parts = planner::parts(&selections);
    let paths: Vec<_> = paths.iter().map(|path| (*path).to_owned()).collect();
    let packages: Vec<_> = parts.iter().map(|part| part.package.as_str()).collect();
    let run = merged::Run {
        root, executable, language, test: first.test.as_deref(), workspace: &workspace, workspace_root, source: Some(&held),
    };
    let outcome = merged::schedule(&run, &paths, &parts, cancelled)?;
    let verdict = outcome.exit.as_str();
    for path in &paths {
        let _ = writeln!(io::stderr().lock(), "{}", message(language, "verdict", &[("path", path), ("verdict", verdict)]));
    }
    if outcome.exit == Exit::Failed {
        if let Some(bytes) = outcome.value {
            let lines: Vec<_> = String::from_utf8_lossy(&bytes).lines().map(str::to_owned).collect();
            if let Some(failure) = run_record::first_failure(&lines) {
                let _ = writeln!(io::stderr().lock(), "{}", run_record::failure_text(&failure));
            }
        }
    }
    if emit_json {
        let mut result = json!({"version":1,"paths":paths,"packages":packages,"target":first.target(),"exit":verdict,"shared":outcome.shared});
        if !outcome.job_id.is_empty() { result["jobId"] = json!(outcome.job_id); }
        let _ = writeln!(io::stdout().lock(), "{result}");
    }
    Ok(match outcome.exit { Exit::Ok => 0, Exit::Cancelled => 130, _ => 1 })
}
