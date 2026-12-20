//! 🦀 Runs public repository Cargo usage natively: validation, store selection, capacity grant, child custody and exit status.
//! @see 📥️request/🧬️schema/🔣️.json

use crate::repo_cli::build_request;
#[path = "🛤️session/🦀️.rs"]
mod session;
use session::RetainedSourceOwner;
#[path = "🍎️sdk-environment/🦀️.rs"]
mod sdk_environment;
#[path = "🎚️test/🦀️.rs"]
mod test_verb;
mod retained_test;
use semio_framework_repo_cargo_request::{component_profile, diagnostic, message, offload_variable, profiled, read_request, take_offload, Request, CONTRACT};
use std::path::{Path, PathBuf};

const LIVE_CONTRACT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json";
const UNAVAILABLE: &str = "Repository Cargo ingress unavailable: the checkout contract or environment is not admitted. / Repository-Cargo-Eingang nicht verfügbar: Vertrag oder Umgebung des Checkouts sind nicht zugelassen.";
const STALE: &str = "Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract; reinstall it with `repo run repo-mcp:install`. / Repository-Cargo-Eingang nicht verfügbar: das installierte repo ist älter als der Cargo-Vertrag des Checkouts; mit `repo run repo-mcp:install` neu installieren.";
const MISSING: &str = "Repository Cargo ingress unavailable: checkout's Cargo contract not found at {path}; the installed repo predates a contract move; reinstall it with `repo run repo-mcp:install`. / Repository-Cargo-Eingang nicht verfügbar: Cargo-Vertrag des Checkouts nicht gefunden unter {path}; das installierte repo ist älter als eine Vertragsverschiebung; mit `repo run repo-mcp:install` neu installieren.";
const REFUSED: &str = "Repository Cargo cannot start natively / Repository-Cargo kann nicht nativ starten";

/// 🧱 A stale binary contract refusal text with the marker of its kind, so no reader matches the message.
fn marked(text: &str) -> String { format!("{text} [{}]", crate::repo_cli::capacity_observation::stale_binary_contract_marker()) }
fn missing(path: &Path) -> String { MISSING.replace("{path}", &path.display().to_string()) }

/// 🚫 The refusal text of a Cargo start that no tool admission accepted: the reason the capacity gate recorded, else the pre-admission text.
pub(super) fn unadmitted(site: &str) -> String {
    if crate::repo_cli::capacity_observation::refusal_is_stale_binary_contract() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Some(code) = build_request::reinstall::heal(&args) { std::process::exit(code); }
    }
    format!("{REFUSED}: {}", crate::repo_cli::capacity_observation::take_refusal().unwrap_or_else(|| crate::repo_cli::capacity_observation::unrecorded_refusal(site))) }

pub(super) fn try_run(args: &[String]) -> Option<i32> {

    let Some((tail, root)) = build_request::read_native(args, "cargo", LIVE_CONTRACT, CONTRACT) else {
        let help = args.iter().any(|word| matches!(word.as_str(), "-h" | "--help"));
        let refusal = if help { None } else { build_request::contract_refusal(LIVE_CONTRACT, CONTRACT) };
        if refusal.is_some() {
            if let Some(code) = build_request::reinstall::heal(args) { return Some(code); }
        }
        eprintln!("{}", if help { message("helpUnavailable", &[]) } else { match refusal { Some((build_request::ContractState::Stale, _)) => marked(STALE), Some((build_request::ContractState::Missing, path)) => marked(&missing(&path)), _ => UNAVAILABLE.to_owned() } });
        return Some(2);
    };
    let routed = semio_framework_repo_cargo_request::check_route::expand(&tail).or_else(|| semio_framework_repo_cargo_request::build_route::expand(&tail));
    let tail: Vec<&str> = routed.as_ref().map_or(tail, |words| words.iter().map(String::as_str).collect());
    if crate::repo_cli::capacity_observation::contract_stale(&root) {
        if let Some(code) = build_request::reinstall::heal(args) { return Some(code); }
    }
    build_request::release_private_caller();
    let retained_options = tail.iter().take_while(|word| **word != "--").any(|word| {
        let option = word.split('=').next().unwrap_or(word);
        matches!(option, "--source-root" | "--source-digest" | "--release-transaction")
    });
    if !retained_options {
        if let Some(code) = boundary(&root, &tail, None) { return Some(code); }
    }
    if matches!(tail.first(), Some(&"test" | &"lint")) {
        if retained_options {
            eprintln!("Retained Cargo requires the exact native compiler route / Eingefrorenes Cargo benötigt den exakten nativen Compilerpfad");
            return Some(2);
        }
        let (kept, offload) = match take_offload(&tail) { Ok(taken) => taken, Err(refusal) => return build_request::refuse(&root, args, |language| diagnostic(&refusal, language)).or(Some(2)) };
        let held = |word: &&str| matches!(*word, "--capture" | "--hold") || word.starts_with("--capture=");
        if kept.iter().take_while(|word| **word != "--").any(|word| held(word)) { eprintln!("{}", semio_framework_repo_cargo_capture::message("captureUnsupported", &[])); return Some(2); }
        if std::env::var_os(semio_framework_repo_cargo_receipts::request_variable()).is_some() { eprintln!("{}", message("receiptNeedsCompile", &[])); return Some(2); }
        if let Some(setting) = offload { std::env::set_var(offload_variable(), setting); }
        semio_framework_repo_profile::mark("cargo.ingress.checked", Some("test-policy"));
        return Some(session::with_compiler_custody(&root, |custody|test_verb::run(&root, &kept, custody)));
    }
    let mode = std::env::var("SEMIO_BUILD_MODE").ok();
    match read_request(&tail, mode.as_deref()) {
        Ok(request) => {
            let stop = crate::repo_cli::script_runtime::observe_cancellation();
            let cancelled = || stop.as_ref().is_some_and(|check| check());
            if let Some(test) = semio_framework_repo_cargo_request::retained_test::read(&request) {
                if !semio_framework_repo_cargo_request::retained_test::supports(&root) { return Some(2); }
                return Some(session::with_compiler_custody(&root, |custody| retained_test::run(&root, &request, &test, custody)));
            }
            let retained = match request.source_root.zip(request.source_digest) {
                None => None,
                Some((source, digest)) => {
                    if std::env::var("SEMIO_HOST_CAPACITY").is_ok_and(|value| value == "off") {
                        eprintln!("{}", message("retainedSource", &[("detail", "host capacity is disabled".to_owned())]));
                        return Some(2);
                    }
                    let manifest = semio_framework_repo_cargo_request::retained_release_manifest(&request).expect("admitted retained selection");
                    match std::env::current_dir().and_then(|cwd| RetainedSourceOwner::acquire(&root, Path::new(source), digest, &cwd, manifest, &cancelled)) {
                        Ok(owner) => Some(owner),
                        Err(error) => {
                            eprintln!("{}", message("retainedSource", &[("detail", error.to_string())]));
                            return Some(if cancelled() { 130 } else { 2 });
                        }
                    }
                }
            };
            if let Some(source) = retained.as_ref().map(RetainedSourceOwner::root) {
                if let Some(code) = boundary(source, &tail, Some(source)) { return Some(code); }
            }
            semio_framework_repo_profile::mark("cargo.ingress.checked", None);
            Some(session::with_compiler_custody(&root, |custody|run(&root, &request, custody, retained)))
        }
        Err(refusal) => build_request::refuse(&root, args, |language| diagnostic(&refusal, language)).or(Some(2)),
    }
}

/// 🚧 Measures the crates a compiling Cargo command selects against their source boundary before anything is admitted: a crate over it prints its counts and, under the `refuse` enforcement of the limits policy, stops the command with status 2; under `report` the same line is printed as a warning and the command continues.
/// @see ../../../🚧️limits/🚧️boundary/🧬️schema/🔣️.json
fn boundary(root: &Path, tail: &[&str], source: Option<&Path>) -> Option<i32> {
    let words: Vec<String> = tail.iter().map(|word| (*word).to_owned()).collect();
    let cwd = source.map(Path::to_path_buf).or_else(|| std::env::current_dir().ok())?;
    let cancelled = crate::repo_cli::script_runtime::observe_cancellation();
    let stop = || cancelled.as_ref().is_some_and(|check| check());
    let resolve = |names: &[String]| semio_framework_repo_cargo_request::package_manifest::manifests(root, names);
    let verdict = crate::repo_cli::limits::boundary::admit(root, &cwd, &words, &resolve, &stop);
    for line in verdict.near.iter().chain(&verdict.over) { eprintln!("{line}"); }
    verdict.refused().then_some(2)
}

const OWNER: &str = "owner";

/// 🧹 Removes the isolated store directories whose owning launch was killed: the directory names its owner by process id, and a directory of a live owner stays.
fn sweep_isolated(base: &Path, alive: &dyn Fn(u32) -> bool) -> usize {
    let Ok(entries) = std::fs::read_dir(base) else { return 0 };
    entries.flatten().filter(|entry| entry.path().join(OWNER).is_file() && std::fs::read_to_string(entry.path().join(OWNER)).ok().and_then(|text| text.trim().parse::<u32>().ok()).is_some_and(|owner| !alive(owner)) && std::fs::remove_dir_all(entry.path()).is_ok()).count()
}

struct Scratch(PathBuf);

impl Scratch {
    fn born(store: &Path, request: &Request<'_>) -> std::io::Result<Option<Self>> {
        if request.kind != "compile" || request.store != "isolated" { return Ok(None); }
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
        let nonce = format!("{:012x}", (nanos ^ (u128::from(std::process::id()) << 24)) & 0xffff_ffff_ffff);
        let base = store.join("u");
        let directory = base.join("isolated").join(nonce);
        sweep_isolated(&base.join("isolated"), &semio_framework_repo_cargo_base::process_alive);
        for part in ["t", "b", "tmp"] { std::fs::create_dir_all(directory.join(part))?; }
        std::fs::write(directory.join(OWNER), std::process::id().to_string())?;
        Ok(Some(Self(directory)))
    }

    fn bind(&self) {
        std::env::set_var("CARGO_TARGET_DIR", self.0.join("t"));
        std::env::set_var("CARGO_BUILD_BUILD_DIR", self.0.join("b"));
        std::env::set_var("TMPDIR", self.0.join("tmp"));
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

/// 📋 Classifies closed offline, locked manifest inspection for query admission.
fn manifest_only(words: &[String]) -> bool {
    let Some((command, options)) = words.split_first() else { return false; };
    if command != "metadata" { return false; }
    let mut args = options.iter().map(String::as_str);
    let (mut no_deps, mut locked, mut offline, mut frozen) = (false, false, false, false);
    let (mut format, mut manifest) = (false, false);
    while let Some(word) = args.next() {
        let path_value = |value: &str| !value.is_empty() && !value.starts_with('-');
        match word {
            "--no-deps" if !no_deps => no_deps = true,
            "--locked" if !locked => locked = true,
            "--offline" if !offline => offline = true,
            "--frozen" if !frozen => frozen = true,
            "--format-version" if !format && args.next() == Some("1") => format = true,
            "--format-version=1" if !format => format = true,
            "--manifest-path" if !manifest && args.next().is_some_and(path_value) => manifest = true,
            _ if !manifest && word.strip_prefix("--manifest-path=").is_some_and(path_value) => manifest = true,
            _ => return false,
        }
    }
    no_deps && format && (frozen || locked && offline)
}

fn limit_jobs(words: &mut Vec<String>, limit: u32) -> Result<(), &'static str> {
    let mut index = 1;
    let mut selected = None;
    while index < words.len() && words[index] != "--" {
        let word = &words[index];
        let (value, count) = if word == "-j" || word == "--jobs" {
            (words.get(index + 1).map(String::as_str), 2)
        } else if let Some(value) = word.strip_prefix("--jobs=") {
            (Some(value), 1)
        } else if let Some(value) = word.strip_prefix("-j").filter(|value| !value.is_empty()) {
            (Some(value), 1)
        } else { index += 1; continue; };
        if selected.is_some() { return Err("Duplicate Cargo jobs / Cargo-Jobs mehrfach angegeben"); }
        let jobs = value.and_then(|value| value.parse::<u32>().ok()).filter(|value| *value > 0)
            .ok_or("Invalid Cargo jobs / Ungültige Cargo-Jobs")?;
        selected = Some(jobs.min(limit));
        words.drain(index..index + count);
    }
    words.splice(1..1, ["-j".to_owned(), selected.unwrap_or(limit).to_string()]);
    Ok(())
}

fn run(root: &Path, request: &Request<'_>, custody:session::CompilerCustody<'_>, retained: Option<RetainedSourceOwner>) -> i32 {
    let source_root = retained.as_ref().map(RetainedSourceOwner::root);
    let cwd = match source_root.map(Path::to_path_buf).map_or_else(std::env::current_dir, Ok) {
        Ok(cwd) => cwd,
        Err(error) => { eprintln!("{error}"); return 2; }
    };
    let mut words = semio_framework_repo_cargo_request::package_manifest::bind(source_root.unwrap_or(root), &cwd, &request.cargo.iter().map(|word| (*word).to_owned()).collect::<Vec<String>>());
    let compile = request.kind == "compile";
    if compile {
        match profiled(request.configuration, &words).and_then(|selected| component_profile(root, request.configuration, &selected)) { Ok(selected) => words = selected, Err(refusal) => { eprintln!("{refusal}"); return 2; } }
        if let Some(cores) = request.parallelism {
            if let Err(reason) = limit_jobs(&mut words, u32::from(cores)) { eprintln!("{reason}"); return 2; }
        }
    }
    if let Some(source) = retained.as_ref() {
        if !compile || !source.admits(&cwd, &words).unwrap_or(false) {
            eprintln!("Cargo invocation differs from its owned retained source / Cargo-Aufruf weicht von seiner eingefrorenen Quelle ab");
            return 2;
        }
    }
    if let Some(setting) = source_root.map(|_| "never").or(request.offload) { std::env::set_var(offload_variable(), setting); }
    if compile { session::fleet_grant::export(root); }
    sdk_environment::release();
    let mut launch = match session::Launch::begin(root, &words, compile, custody) { Ok(launch) => launch, Err(refusal) => { eprintln!("{refusal}"); return 2; } };
    if !request.release_transaction {
        if let Err(reason) = launch.arguments(&mut words, &session::Options { capture: request.capture, hold: request.hold }) { eprintln!("{reason}"); launch.finish_with(2); return 2; }
    } else if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        eprintln!("{}", message("holdNeedsInput", &[]));
        launch.finish_with(2);
        return 2;
    }
    let store = launch.store().to_path_buf();
    let scratch = match Scratch::born(&store, request) {
        Ok(scratch) => scratch,
        Err(error) => { eprintln!("Cannot prepare the Cargo store / Cargo-Speicher nicht vorbereitbar: {error}"); launch.finish_with(2); return 2; }
    };
    if let Some(scratch) = &scratch { scratch.bind(); }
    std::env::set_var("SEMIO_BUILD_MODE", request.configuration);
    session::bind_cargo_home(&store);
    std::env::set_var("RUSTC", "rustc");
    std::env::set_var("RUSTC_WRAPPER", "");
    let cancelled = crate::repo_cli::script_runtime::observe_cancellation();
    let interrupt = || custody.cancelled() || cancelled.as_ref().is_some_and(|check| check());
    if request.release_transaction {
        let Some((source, scratch)) = retained.zip(scratch) else { launch.close_release(2); return 2; };
        if source.root().join(semio_framework_repo_cargo_request::transaction_manifest()) != source.manifest() {
            eprintln!("{}", message("retainedSource", &[("detail", "canonical repository release manifest required".to_owned())]));
            launch.close_release(2);
            return 2;
        }
        let owned = launch.retain_source(source);
        let source_root = owned.source().root();
        let context = session::hooks::Context { root, source: source_root, cwd: &cwd, words: &words, fresh: false, configuration: request.configuration, shared: false, compile: true, hold: false, stop: &interrupt };
        let capture = scratch.0.join("release.json");
        launch.arm_release();
        let work = session::hooks::host_guard(&context, &store)
            .and_then(|_| session::release_transaction::run(&mut launch, root, &owned, &words, &capture, &interrupt))
            .and_then(|_| session::release_transaction::capture_release(&mut launch, &owned, &scratch.0.join("t"), &capture, &interrupt));
        let code = work.err().unwrap_or(0);
        launch.close_release(code);
        if code != 0 { return code; }
        if session::await_hold(0, None, &store, Some(capture), &interrupt).is_err() { return if interrupt() { 130 } else { 2 }; }
        if let Err(error) = owned.source().recheck(&interrupt) {
            eprintln!("{}", message("retainedSource", &[("detail", error.to_string())]));
            return if interrupt() { 130 } else { 2 };
        }
        return 0;
    }
    let hooked = words.clone();
    let original = request.cargo.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>();
    let mut invocation = vec!["tools".to_owned(), "exec".to_owned()];
    if manifest_only(&original) && manifest_only(&words) {
        invocation.push("--light".to_owned());
    }
    invocation.extend(["--cwd".to_owned(), cwd.to_string_lossy().into_owned(), "cargo".to_owned(), "--".to_owned()]);
    invocation.extend(words);
    let owned = retained.map(|source| launch.retain_source(source));
    let source = owned.as_ref().map_or_else(|| session::hooks::source_of(root, &cwd, &hooked), |rounds| rounds.source().root().to_path_buf());
    launch.install();
    let context = session::hooks::Context { root, source: &source, cwd: &cwd, words: &hooked, fresh: request.fresh_lane, configuration: request.configuration, shared: compile && request.store == "shared", compile, hold: request.hold, stop: &interrupt };
    let code = session::hooks::drive_with_owned(&context, &store, owned.as_deref(), &|| crate::repo_cli::tools::try_light_exec(&invocation).or_else(|| { eprintln!("{}", unadmitted("cargo.try_light_exec")); None }));
    session::finish_with(code);
    semio_framework_repo_profile::mark("cargo.native.finished", Some(request.kind));
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_jobs_respect_the_admitted_limit() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/jobs.json")).unwrap();
        for row in rows {
            let mut args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
            let result = limit_jobs(&mut args, row["limit"].as_u64().unwrap() as u32);
            if row["error"] == true { assert!(result.is_err(), "{}", row["name"]); }
            else { assert!(result.is_ok(), "{}", row["name"]); assert_eq!(args, serde_json::from_value::<Vec<String>>(row["expected"].clone()).unwrap(), "{}", row["name"]); }
        }
    }

    #[test]
    fn only_closed_frozen_manifest_inspection_is_light() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/manifest-only.json")).unwrap();
        for row in rows {
            let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
            assert_eq!(manifest_only(&args), row["light"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn a_killed_owner_is_swept_and_a_live_owner_stays() {
        let base = std::env::temp_dir().join(format!("semio-cargo-isolated-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for (name, owner) in [("a00000000001", "111"), ("a00000000002", "222")] {
            std::fs::create_dir_all(base.join(name).join("t")).unwrap();
            std::fs::write(base.join(name).join(OWNER), owner).unwrap();
        }
        std::fs::create_dir_all(base.join("a00000000003")).unwrap();
        assert_eq!(sweep_isolated(&base, &|pid| pid == 222), 1);
        assert!(!base.join("a00000000001").exists());
        assert!(base.join("a00000000002").exists());
        assert!(base.join("a00000000003").exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
