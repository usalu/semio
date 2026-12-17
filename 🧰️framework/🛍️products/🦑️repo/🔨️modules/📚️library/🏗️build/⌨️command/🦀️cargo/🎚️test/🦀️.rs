//! 🎚️ Runs `repo cargo test` and `repo cargo lint` under the test policy: level, budgets, test threads, nextest filters and stores resolved by the policy crate, every step started in the lane, job token and memory broker session of the launch.
//! @see ../../../../🏃️process/🦀️cargo/🛤️native/🎚️test-policy/🧬️schema/testPolicy.json

use super::session;
use semio_framework_repo_cargo_broker as broker;
use semio_framework_repo_cargo_test_policy as policy;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn nonce() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    format!("{:x}-{:x}", std::process::id(), nanos & 0xffff_ffff_ffff)
}

fn executable(path: &str) -> bool {
    let path = Path::new(path);
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; path.metadata().is_ok_and(|facts| facts.is_file() && facts.permissions().mode() & 0o111 != 0) }
    #[cfg(not(unix))]
    { path.is_file() }
}

fn spent_budget(step: &policy::Step, deadline: Option<(Instant, u64)>) -> u64 {
    let remaining = deadline.map(|(start, total)| total.saturating_sub(start.elapsed().as_millis() as u64));
    match remaining { None => step.budget_ms, Some(left) if step.budget_ms > 0 => step.budget_ms.min(left), Some(left) => left }
}

fn watched(budget_ms: u64, body: impl FnOnce() -> Option<i32>) -> (Option<i32>, bool) {
    if budget_ms == 0 { return (body(), false); }
    let expired = AtomicBool::new(false);
    let (stop, stopped) = mpsc::channel::<()>();
    let flag = &expired;
    let result = std::thread::scope(|scope| {
        scope.spawn(move || if stopped.recv_timeout(Duration::from_millis(budget_ms)).is_err() { flag.store(true, Ordering::Release); policy::os::interrupt_self(); });
        let result = body();
        let _ = stop.send(());
        result
    });
    (result, expired.load(Ordering::Acquire))
}

fn step_code(root_cwd: &Path, step: &policy::Step, selectors: &[String], metadata: &Path, budget_ms: u64) -> Option<i32> {
    let words: Vec<String> = ["tools", "exec", "--cwd"].into_iter().map(str::to_owned).chain([root_cwd.to_string_lossy().into_owned(), "cargo".to_owned(), "--".to_owned()]).chain(policy::invocation_arguments(step, selectors)).collect();
    let (code, expired) = watched(budget_ms, || {
        if step.capture {
            let captured = metadata.join("binaries-metadata.json");
            policy::os::redirect_stdout(&captured, || crate::repo_cli::tools::try_light_exec(&words)).unwrap_or_else(|error| { eprintln!("{error}"); None })
        } else if step.phase == "assert" {
            let mut results: Vec<String> = Vec::new();
            let code = policy::os::tee_stdout(|| crate::repo_cli::tools::try_light_exec(&words), &mut |line| { if line.starts_with("test result: ") { results.push(line.trim_end().to_owned()); } })
                .unwrap_or_else(|error| { eprintln!("{error}"); None });
            let lines: Vec<&str> = results.iter().map(String::as_str).collect();
            if code == Some(0) && policy::zero_tests::zero(&lines) {
                eprintln!("{}", policy::refuse("zeroTests", &[("args", step.args.join(" ")), ("binaries", policy::zero_tests::totals(&lines).0.to_string())]));
                Some(1)
            } else { code }
        } else { crate::repo_cli::tools::try_light_exec(&words) }
    });
    if expired {
        eprintln!("{}", policy::refuse("budgetExceeded", &[("args", step.args.join(" ")), ("budget", budget_ms.to_string())]));
        return Some(1);
    }
    if step.capture && code.is_some_and(|value| value != 0) {
        if let Ok(output) = std::fs::read(metadata.join("binaries-metadata.json")) { use std::io::Write; let _ = std::io::stderr().write_all(&output); }
    }
    code
}

fn host() -> policy::Facts {
    let cores = std::thread::available_parallelism().map_or(1, |count| count.get() as u64);
    policy::Facts { cores, host_cores: cores, memory_megabytes: broker::host_total_bytes().map_or(0, |bytes| bytes >> 20) }
}

/// 🧪 The `PATH` value with the directory of the prepared runner in front, unchanged when it already lists it.
fn path_with_runner(path: Option<std::ffi::OsString>, runner: &Path) -> std::ffi::OsString {
    let existing: Vec<PathBuf> = path.as_deref().map(|value| std::env::split_paths(value).collect()).unwrap_or_default();
    if existing.iter().any(|directory| directory == runner) { return path.unwrap_or_default(); }
    std::env::join_paths(std::iter::once(runner.to_path_buf()).chain(existing)).unwrap_or_default()
}

fn registry_words(manifest: &str) -> Vec<String> {
    ["test", "--manifest-path", manifest, "--offline"].into_iter().map(str::to_owned).collect()
}

pub(super) fn run(root: &Path, tail: &[&str], custody:session::CompilerCustody<'_>) -> i32 {
    if let Some(directory) = crate::repo_cli::tools::registered_tool_directory(root, "cargo-nextest") {
        std::env::set_var("PATH", path_with_runner(std::env::var_os("PATH"), &directory));
    }
    let args: Vec<String> = tail.iter().map(|word| (*word).to_owned()).collect();
    let ambient: policy::Environment = std::env::vars().collect();
    let Ok(directory) = std::env::current_dir() else { eprintln!("{}", policy::refuse("invalidRequest", &[("detail", "cwd".to_owned())])); return 2; };
    let request = match policy::parse_cli(&args, &ambient, &directory) { Ok(request) => request, Err(refusal) => { eprintln!("{refusal}"); return 2; } };
    let environment = match policy::effective_environment(&request) { Ok((environment, _)) => environment, Err(refusal) => { eprintln!("{refusal}"); return 2; } };
    let Some(mode) = environment.get("SEMIO_BUILD_MODE").cloned() else {
        eprintln!("{}", policy::refuse("invalidConfiguration", &[("configurations", "prototype|release".to_owned()), ("value", String::new())]));
        return 2;
    };
    let cargo: Vec<String> = ["test", "--profile", mode.as_str()].into_iter().map(str::to_owned).chain(request.packages.iter().flat_map(|name| ["-p".to_owned(), name.clone()])).collect();
    let Some(cancelled) = crate::repo_cli::script_runtime::observe_cancellation() else { return 2; };
    let interrupt = || custody.cancelled() || cancelled();
    let mut launch = match session::Launch::begin(root, &cargo, true, custody) { Ok(launch) => launch, Err(refusal) => { eprintln!("{refusal}"); return 2; } };
    let Some(lane) = session::place(launch.store(), root, &cargo, false, &mode, &interrupt) else {
        let code = if interrupt() { 130 } else { 2 };
        launch.finish();
        return code;
    };
    let placed = lane.placed();
    for name in ["TMPDIR", "TMP", "TEMP"] { std::env::set_var(name, &placed.temporaries); }
    session::bind_cargo_home(launch.store());
    std::env::set_var("RUSTC", "rustc");
    std::env::set_var("RUSTC_WRAPPER", "");
    let artifact: PathBuf = placed.temporaries.join("nextest");
    let metadata = artifact.join(format!("semio-nextest-{}", nonce()));
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let layout = policy::Layout { root: &canonical, target_directory: &placed.target, build_directory: &placed.build, artifact_directory: &artifact, metadata_directory: &metadata, host: host(), nextest: policy::nextest_available(&ambient, cfg!(windows), &executable) };
    let resolution = match policy::resolve(&request, &layout) {
        Ok(resolution) => resolution,
        Err(refusal) => { eprintln!("{refusal}"); launch.finish(); lane.release(false); return 2; }
    };
    if std::fs::create_dir_all(&metadata).is_err() { launch.finish(); lane.release(false); return 2; }
    let Some(selectors) = policy::profile::selectors(&canonical, Path::new(&request.manifest_path), &mode) else {
        eprintln!("{}", policy::refuse("invalidRequest", &[("detail", format!("workspace of {}", request.manifest_path))]));
        launch.finish(); lane.release(false); return 2;
    };
    for (name, value) in &resolution.environment { std::env::set_var(name, value); }
    session::hooks::install_incremental(Some("test"));
    let registry = registry_words(&request.manifest_path);
    let context = session::hooks::Context { root, source: &session::hooks::source_of(root, Path::new(&request.cwd), &registry), cwd: Path::new(&request.cwd), words: &registry, fresh: false, configuration: &mode, shared: true, compile: true, hold: false, stop: &interrupt };
    if let Err(code) = session::hooks::ensure_registry(&context, launch.store()) { launch.finish(); lane.release(false); return code; }
    launch.install();
    let deadline = request.deadline_ms.as_deref().and_then(|text| text.parse::<u64>().ok()).map(|total| (Instant::now(), total));
    let cwd = Path::new(&request.cwd);
    let mut code = 0;
    for step in &resolution.steps {
        eprintln!("{}", policy::refuse("progress", &[("verb", resolution.verb.clone()), ("phase", step.phase.clone()), ("level", resolution.level.clone()), ("runner", request.runner.clone())]));
        let Some(status) = step_code(cwd, step, &selectors, &metadata, spent_budget(step, deadline)) else { eprintln!("{}", super::unadmitted("cargo.test.step_code")); code = 2; break; };
        if status != 0 { code = status; break; }
    }
    let _ = std::fs::remove_dir_all(&metadata);
    session::finish();
    lane.release(false);
    code
}

#[cfg(test)]
#[test]
fn prepared_runner_directory_leads_path_once() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/runner-path.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let joined = |key: &str| row[key].as_array().map(|list| std::env::join_paths(list.iter().map(|part| part.as_str().unwrap())).unwrap());
        let expected = joined("expected").unwrap();
        assert_eq!(path_with_runner(joined("path"), Path::new(row["runner"].as_str().unwrap())), expected, "{}", row["name"]);
    }
}

#[cfg(test)]
#[test]
fn offline_test_registry_uses_requested_manifest() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/registry-words.json")).unwrap();
    for row in cases.as_array().unwrap() {
        assert_eq!(registry_words(row["manifest"].as_str().unwrap()), serde_json::from_value::<Vec<String>>(row["words"].clone()).unwrap());
    }
}
