use super::*;
use serde_json::Value;
use std::cell::RefCell;

struct Aliases { events: std::rc::Rc<RefCell<Vec<String>>> }

impl temporary::Port for Aliases {
    fn realpath(&self, path: &str) -> Result<String, String> { Ok(path.to_owned()) }
    fn same_directory(&self, first: &str, second: &str) -> bool { first == "Z:\\" || first == second }
    fn junction(&self, _: &str, _: &str) -> Option<temporary::Lease> { None }
    fn drive(&self, _: &str) -> Option<temporary::Lease> {
        self.events.borrow_mut().push("opened".to_owned());
        let events = self.events.clone();
        Some(temporary::Lease::owned("Z:\\".to_owned(), move || { events.borrow_mut().push("closed".to_owned()); Ok(()) }))
    }
}

struct Fake { calls: RefCell<Vec<(String, Vec<String>, Vec<(String, String)>)>>, code: i32, aliases: Aliases }

impl Fake { fn new(code: i32) -> Self { Self { calls: RefCell::new(Vec::new()), code, aliases: Aliases { events: Default::default() } } } }

impl Host for Fake {
    fn run(&self, program: &Path, arguments: &[String], _: &Path, environment: &[(String, String)], _: &dyn Fn() -> bool) -> Result<i32, String> {
        self.calls.borrow_mut().push((program.to_string_lossy().into_owned(), arguments.to_vec(), environment.to_vec()));
        Ok(self.code)
    }
    fn capture(&self, _: &str, _: &[&str]) -> Option<String> { Some(String::new()) }
    fn executable(&self) -> PathBuf { PathBuf::from("repo") }
    fn temporary(&self) -> &dyn temporary::Port { &self.aliases }
}

fn words(row: &Value) -> Vec<String> { row.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-setup-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn context<'a>(root: &'a Path, platform: &'a str, environment: &'a dyn Fn(&str) -> Option<String>, out: &'a dyn Fn(&str), err: &'a dyn Fn(&str)) -> Context<'a> {
    Context { root, language: "en", platform, architecture: "x64", environment, cancelled: &|| false, out, err }
}

#[test]
fn plans_match_the_retired_router() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["plans"].as_array().unwrap() {
        let result = plan(&words(&row["segments"]));
        match (row["plan"].as_str(), row["refusal"].as_str()) {
            (Some(label), None) => assert_eq!(result.unwrap().label(), label, "{row}"),
            (None, Some(key)) => assert_eq!(result.unwrap_err(), key, "{row}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn host_vectors_match_the_retired_tables() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["lightningcss"].as_array().unwrap() {
        assert_eq!(lightningcss_package(row["platform"].as_str().unwrap(), row["architecture"].as_str().unwrap(), row["libc"].as_str().unwrap()), row["package"].as_str(), "{row}");
    }
    for row in fixture["libc"].as_array().unwrap() { assert_eq!(linux_native_libc(row["ldd"].as_str().unwrap()), row["libc"].as_str().unwrap()); }
}

#[test]
fn long_paths_and_git_settings_match_the_bootstrap_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🥾️cross-platform-bootstrap/🔣️.json")).unwrap();
    for row in fixture["windowsLongPaths"]["cases"].as_array().unwrap() {
        assert_eq!(parse_windows_long_paths_enabled(row["output"].as_str().unwrap()), row["expected"].as_bool(), "{row}");
    }
    let expected: Vec<(String, String)> = fixture["repoLocalGitConfig"].as_array().unwrap().iter().map(|pair| (pair[0].as_str().unwrap().to_owned(), pair[1].as_str().unwrap().to_owned())).collect();
    let actual: Vec<(String, String)> = REPO_LOCAL_GIT_CONFIG.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())).collect();
    assert_eq!(actual, expected);
}

#[test]
fn the_catalog_speaks_both_languages_for_every_message() {
    for (key, value) in TEXTS.as_object().unwrap() {
        for language in ["en", "de"] { assert!(value[language].as_str().is_some_and(|message| !message.is_empty()), "{key}.{language}"); }
    }
}

#[test]
fn refusals_print_the_localized_usage_and_fail() {
    let (out, err) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let environment = |_: &str| None;
    let root = Path::new("/");
    let (say, warn) = (|line: &str| out.borrow_mut().push(line.to_owned()), |line: &str| err.borrow_mut().push(line.to_owned()));
    let mut german = context(root, "linux", &environment, &say, &warn);
    german.language = "de";
    let host = Fake::new(0);
    assert_eq!(run(&german, &host, &["bogus".to_owned()]), 1);
    assert!(err.borrow()[0].starts_with("Verwendung: repo setup"));
    assert!(host.calls.borrow().is_empty());
}

#[test]
fn prepare_prints_the_completion_line() {
    let (out, err) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let environment = |_: &str| None;
    let (say, warn) = (|line: &str| out.borrow_mut().push(line.to_owned()), |line: &str| err.borrow_mut().push(line.to_owned()));
    assert_eq!(run(&context(Path::new("/"), "linux", &environment, &say, &warn), &Fake::new(0), &["prepare".to_owned()]), 0);
    assert_eq!(*out.borrow(), ["[prepare] Build prerequisites completed"]);
}

#[test]
fn native_bootstrap_runs_the_shell_script_with_the_ticket_as_temporary_directory() {
    let root = sandbox("native");
    let ticket = root.join(TICKETS).join("a");
    std::fs::create_dir_all(&ticket).unwrap();
    std::fs::write(ticket.join("🎫️ticket.json"), "{}").unwrap();
    let script = root.join(BOOTSTRAP_DIRECTORY);
    std::fs::create_dir_all(&script).unwrap();
    std::fs::write(script.join("🐚️.sh"), "").unwrap();
    let host = Fake::new(3);
    let environment = |name: &str| (name == "SEMIO_TICKET_DIR").then(|| ticket.to_string_lossy().into_owned());
    let (say, warn) = (|_: &str| {}, |_: &str| {});
    let code = run(&context(&root, "darwin", &environment, &say, &warn), &host, &["native".to_owned(), "rust".to_owned()]);
    assert_eq!(code, 3);
    let calls = host.calls.borrow();
    assert_eq!(calls[0].0, "bash");
    assert!(calls[0].1[0].ends_with("🐚️.sh") && calls[0].1[1] == "rust");
    assert_eq!(calls[0].2, [("TMPDIR".to_owned(), display(&ticket.join("🗑️generated")))]);
    drop(calls);
    let host = Fake::new(0);
    assert_eq!(run(&context(&root, "darwin", &|_| None, &say, &warn), &host, &["native".to_owned(), "node".to_owned()]), 0);
    assert!(host.calls.borrow()[0].2.is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_missing_bootstrap_script_and_a_foreign_ticket_fail() {
    let root = sandbox("missing");
    let err = RefCell::new(Vec::new());
    let (say, warn) = (|_: &str| {}, |line: &str| err.borrow_mut().push(line.to_owned()));
    assert_eq!(run(&context(&root, "linux", &|_| None, &say, &warn), &Fake::new(0), &["native".to_owned()]), 1);
    assert!(err.borrow()[0].starts_with("[native] missing"));
    assert!(ticket_generated(&root, ".").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn deps_run_in_the_owner_and_a_non_ascii_windows_bootstrap_runs_through_an_owned_alias() {
    let root = sandbox("delegate");
    let script = root.join(BOOTSTRAP_DIRECTORY);
    std::fs::create_dir_all(&script).unwrap();
    std::fs::write(script.join("🔵️.ps1"), "").unwrap();
    let (say, warn) = (|_: &str| {}, |_: &str| {});
    let host = Fake::new(0);
    assert_eq!(run(&context(&root, "linux", &|_| None, &say, &warn), &host, &["deps".to_owned(), "cargo".to_owned()]), 0);
    let temporary = |name: &str| (name == "TEMP").then(|| "C:\\Users\\Jürg\\Temp".to_owned());
    assert_eq!(run(&context(&root, "win32", &temporary, &say, &warn), &host, &["native".to_owned(), "rust".to_owned()]), 0);
    let calls = host.calls.borrow();
    assert_eq!(calls[0].1[1..].join(" "), "setup deps cargo");
    assert_eq!(calls[1].0, "powershell.exe");
    assert_eq!(calls[1].2, [("TEMP".to_owned(), "Z:\\".to_owned()), ("TMP".to_owned(), "Z:\\".to_owned())]);
    assert_eq!(*host.aliases.events.borrow(), ["opened", "closed"]);
    drop(calls);
    let ascii = |name: &str| (name == "TEMP").then(|| "C:\\Temp".to_owned());
    let host = Fake::new(0);
    assert_eq!(run(&context(&root, "win32", &ascii, &say, &warn), &host, &["native".to_owned(), "rust".to_owned()]), 0);
    let calls = host.calls.borrow();
    assert_eq!(calls[0].0, "powershell.exe");
    assert_eq!(calls[0].2, [("TEMP".to_owned(), "C:\\Temp".to_owned()), ("TMP".to_owned(), "C:\\Temp".to_owned())]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn postinstall_needs_nothing_without_lightningcss_or_with_its_platform_package() {
    let root = sandbox("postinstall");
    let (say, warn) = (|_: &str| {}, |_: &str| {});
    let host = Fake::new(0);
    assert_eq!(run(&context(&root, "darwin", &|_| None, &say, &warn), &host, &["postinstall".to_owned()]), 0);
    std::fs::create_dir_all(root.join("node_modules/lightningcss")).unwrap();
    std::fs::write(root.join("node_modules/lightningcss/package.json"), "{\"version\":\"1.2.3\"}").unwrap();
    let mut mac = context(&root, "darwin", &|_| None, &say, &warn);
    mac.architecture = "arm64";
    assert_eq!(run(&mac, &host, &["postinstall".to_owned()]), 0);
    assert_eq!(host.calls.borrow().iter().map(|call| (call.0.clone(), call.1.clone())).collect::<Vec<_>>(), [("bun".to_owned(), vec!["add".to_owned(), "--no-save".to_owned(), "lightningcss-darwin-arm64@1.2.3".to_owned()])]);
    host.calls.borrow_mut().clear();
    std::fs::create_dir_all(root.join("node_modules/lightningcss-darwin-arm64")).unwrap();
    assert_eq!(run(&mac, &host, &["postinstall".to_owned()]), 0);
    assert!(host.calls.borrow().is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn staged_binary_freshness_follows_the_sources_record() {
    let times = |path: &Path| match path.to_str().unwrap() { "bin" => Some(10.0), "old" => Some(5.0), "new" => Some(50.0), _ => None };
    let record = |sources: &str| format!("{{\"schema\":\"semio.cargo.binary-sources/v1\",\"builtAtMs\":20,\"sources\":{sources}}}");
    assert_eq!(binary_freshness(Path::new("gone"), None, &times).unwrap_err().0, "reasonNoBinary");
    assert_eq!(binary_freshness(Path::new("bin"), None, &times).unwrap_err().0, "reasonNoRecord");
    assert_eq!(binary_freshness(Path::new("bin"), Some("{"), &times).unwrap_err().0, "reasonMalformed");
    assert_eq!(binary_freshness(Path::new("bin"), Some(&record("[\"\"]")), &times).unwrap_err().0, "reasonMalformed");
    assert_eq!(binary_freshness(Path::new("bin"), Some(&record("[\"old\"]")), &times), Ok(1));
    assert_eq!(binary_freshness(Path::new("bin"), Some(&record("[\"old\",\"new\"]")), &times).unwrap_err(), ("reasonChanged", "new".to_owned()));
    assert_eq!(binary_freshness(Path::new("bin"), Some(&record("[\"missing\"]")), &times).unwrap_err().0, "reasonChanged");
}

#[test]
fn full_setup_stages_a_stale_binary_through_the_run_operation_and_requires_it() {
    let root = sandbox("full");
    let binary = root.join(MCP_ARTIFACT);
    std::fs::create_dir_all(&binary).unwrap();
    let name = if cfg!(windows) { "semio-os-mcp.exe" } else { "semio-os-mcp" };
    std::fs::write(binary.join(name), "").unwrap();
    let (out, err) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let (say, warn) = (|line: &str| out.borrow_mut().push(line.to_owned()), |line: &str| err.borrow_mut().push(line.to_owned()));
    let host = Fake::new(0);
    let platform = if cfg!(windows) { "win32" } else { "linux" };
    assert_eq!(run(&context(&root, platform, &|_| None, &say, &warn), &host, &[]), 0);
    assert_eq!(host.calls.borrow()[0].1, ["run", MCP_TARGET, "--output=stream"]);
    assert_eq!(out.borrow().len(), 2);
    assert!(err.borrow()[0].contains("no sources record") || err.borrow()[0].contains("staging binary"));
    let failing = Fake::new(2);
    assert_eq!(run(&context(&root, platform, &|_| None, &say, &warn), &failing, &[]), 1);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn git_setup_writes_repo_local_settings_hooks_and_the_agent_alias() {
    let root = sandbox("git");
    let clone = root.join("clone");
    assert!(std::process::Command::new("git").args(["init", "-q"]).arg(&clone).status().unwrap().success());
    std::fs::write(clone.join("AGENTS.md"), "# agents\n").unwrap();
    let (say, warn) = (|_: &str| {}, |_: &str| {});
    assert_eq!(run(&context(&clone, "linux", &|_| None, &say, &warn), &System, &["git".to_owned()]), 0);
    for (key, value) in REPO_LOCAL_GIT_CONFIG {
        let output = std::process::Command::new("git").args(["config", "--local", "--get", key]).current_dir(&clone).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), value);
    }
    assert_eq!(std::fs::read_to_string(clone.join("CLAUDE.md")).unwrap(), "# agents\n");
    #[cfg(unix)]
    assert!(std::fs::symlink_metadata(clone.join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert!(clone.join(".git/hooks/prepare-commit-msg").exists());
    assert_eq!(run(&context(&clone, "linux", &|_| None, &say, &warn), &System, &["git".to_owned()]), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_raised_cancellation_stops_a_running_child() {
    if cfg!(windows) { return; }
    let started = std::time::Instant::now();
    let code = System.run(Path::new("sleep"), &["30".to_owned()], Path::new("."), &[], &|| true).unwrap();
    assert_eq!(code, 130);
    assert!(started.elapsed().as_secs() < 5);
}

#[test]
fn the_package_manager_is_the_one_the_runtime_registry_declares_for_bun() {
    let registry = include_str!("../../../../../../../🔨️modules/⚙️runtime/🧭️selection/🟦️.ts");
    let row = format!("\"packageManager\": {{\"executable\": \"{PACKAGE_MANAGER}\", \"add\": [{}], \"exec\": [\"x\"]}}", PACKAGE_ADD.map(|word| format!("\"{word}\"")).join(", "));
    assert!(registry.contains(&row), "{row}");
}
