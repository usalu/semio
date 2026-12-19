//! 🧪 Proves the native lock ensure against the vectors the TypeScript module dumps (`lanes-lock-oracle.ts` of the ticket), against the `regex` and `sha2` crates, and against a real Cargo on the corpus of the TypeScript tests.
//! @see ../🧬️schema/lock.json

use super::*;
use semio_framework_repo_cargo_lanes::posix;
use std::cell::RefCell;
use std::path::PathBuf;

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn framework() -> PathBuf { native().join("../../../../../../..") }
fn vectors() -> Value { serde_json::from_slice(&std::fs::read(native().join("🔒️lock/🧪️tests/🧫️fixtures/🔣️.json")).expect("vectors")).expect("vectors json") }
fn ts(name: &str) -> Value { serde_json::from_slice(&std::fs::read(framework().join("🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock").join(name)).expect("ts file")).expect("ts json") }
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-lock-{name}-{}-{}", std::process::id(), semio_framework_repo_cargo_lanes::now_ms()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn write_tree(base: &Path, files: &Value) {
    for (name, body) in files.as_object().unwrap() {
        let path = base.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body.as_str().unwrap()).unwrap();
    }
}
fn third_party_sha(text: &str) -> String { use sha2::Digest; sha2::Sha256::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect() }

#[test]
fn the_policy_subset_equals_the_typescript_schema() {
    let full = ts("🧬️schema/🔣️.json");
    for name in ["Hash", "Input", "Receipt", "Policy", "Messages"] { assert_eq!(SCHEMA["definitions"][name], full["definitions"][name], "{name}"); }
}

#[test]
fn the_failure_markers_equal_the_typescript_answers_and_the_regex_crate_on_the_policy_patterns() {
    let stale: Vec<regex::Regex> = strings("staleMarkers").iter().map(|pattern| regex::Regex::new(pattern).unwrap()).collect();
    let missing: Vec<regex::Regex> = strings("missingCrateMarkers").iter().map(|pattern| regex::Regex::new(pattern).unwrap()).collect();
    let absent: Vec<regex::Regex> = strings("missingPathManifestMarkers").iter().map(|pattern| regex::Regex::new(pattern).unwrap()).collect();
    for row in vectors()["classify"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        assert_eq!(stale_output(text), row["stale"].as_bool().unwrap(), "{text:?}");
        assert_eq!(missing_crate(text).as_deref(), row["crate"].as_str(), "{text:?}");
        assert_eq!(missing_path_manifest(text).as_deref(), row["pathManifest"].as_str(), "{text:?}");
        let by_regex = |patterns: &[regex::Regex]| patterns.iter().find_map(|pattern| pattern.captures(text).and_then(|found| found.get(1)).map(|group| group.as_str().to_owned()));
        assert_eq!(stale.iter().any(|pattern| pattern.is_match(text)), stale_output(text), "{text:?}");
        assert_eq!(by_regex(&missing), missing_crate(text), "{text:?}");
        assert_eq!(by_regex(&absent), missing_path_manifest(text), "{text:?}");
    }
}

#[test]
fn duplicate_package_rows_equal_the_typescript_repair() {
    for row in vectors()["dedup"].as_array().unwrap() {
        let (text, dropped) = lock_deduplicated(row["input"].as_str().unwrap());
        assert_eq!(text.as_deref(), row["text"].as_str(), "{row}");
        assert_eq!(serde_json::json!(dropped), row["dropped"], "{row}");
    }
}

#[test]
fn the_receipt_path_equals_the_typescript_digest_and_a_third_party_sha() {
    for row in vectors()["receipts"].as_array().unwrap() {
        let path = receipt_path(Path::new("/r"), Path::new(row["root"].as_str().unwrap()), Path::new(row["manifest"].as_str().unwrap()));
        assert_eq!(posix(&path), row["path"].as_str().unwrap());
        let key = serde_json::to_string(&[resolve(Path::new(row["root"].as_str().unwrap())).to_string_lossy(), resolve(Path::new(row["manifest"].as_str().unwrap())).to_string_lossy()]).unwrap();
        assert_eq!(path.file_name().unwrap().to_string_lossy(), format!("{}.lock.json", third_party_sha(&key)));
    }
}

#[test]
fn the_manifest_set_of_a_workspace_equals_the_typescript_walk() {
    for row in vectors()["manifests"].as_array().unwrap() {
        let base = scratch("manifests");
        write_tree(&base, &row["files"]);
        let members: Vec<PathBuf> = row["members"].as_array().unwrap().iter().map(|member| base.join(member.as_str().unwrap())).collect();
        let found: Vec<String> = lock_manifests(&base.join(row["root"].as_str().unwrap()), &members).iter().map(|path| posix(path.strip_prefix(&base).unwrap())).collect();
        assert_eq!(serde_json::json!(found), row["manifests"], "{}", row["name"]);
        let _ = std::fs::remove_dir_all(&base);
    }
}

struct Script { steps: RefCell<Vec<Value>>, calls: RefCell<Vec<Vec<String>>>, lines: RefCell<Vec<String>>, on_run: Option<Box<dyn Fn(&[String]) -> Option<Run>>>, registry: Option<Box<dyn Fn() -> Result<usize, Failure>>> }

impl Script {
    fn new(steps: &[Value]) -> Self { Self { steps: RefCell::new(steps.to_vec()), calls: RefCell::default(), lines: RefCell::default(), on_run: None, registry: None } }
}

impl Port for Script {
    fn run(&self, args: &[String]) -> Run {
        self.calls.borrow_mut().push(args.to_vec());
        if let Some(run) = self.on_run.as_ref().and_then(|answer| answer(args)) { return run; }
        let step = if self.steps.borrow().is_empty() { serde_json::json!({"status": 0}) } else { self.steps.borrow_mut().remove(0) };
        Run { status: step["status"].as_i64().map(|code| code as i32), stdout: step["stdout"].as_str().unwrap_or("").to_owned(), stderr: step["stderr"].as_str().unwrap_or("").to_owned() }
    }
    fn try_hold(&self, _resource: &str) -> Option<Hold> { Some(Box::new(())) }
    fn pause(&self, _milliseconds: u64) -> bool { true }
    fn report(&self, line: &str) { self.lines.borrow_mut().push(line.to_owned()); }
    fn ensure_registry(&self, _manifest: &Path) -> Option<Result<usize, Failure>> { self.registry.as_ref().map(|fetch| fetch()) }
}

fn summary(diagnostic: &Diagnostic) -> Value {
    let count = |text: &str| text.chars().count();
    serde_json::json!({"version": diagnostic.version, "status": diagnostic.status, "truncated": diagnostic.truncated, "stderrChars": count(&diagnostic.stderr), "stderrSha": third_party_sha(&diagnostic.stderr), "stdoutChars": count(&diagnostic.stdout), "stdoutSha": third_party_sha(&diagnostic.stdout)})
}

#[test]
fn a_scripted_ensure_makes_the_calls_reports_and_refusals_of_the_typescript_module() {
    for row in vectors()["ensure"].as_array().unwrap() {
        let script = Script::new(row["steps"].as_array().unwrap());
        let request = Request { workspace_root: Path::new("/original"), manifest: Path::new("/original/Cargo.toml"), receipt_directory: None, offline: row["offline"].as_bool().unwrap(), force: row["force"].as_bool().unwrap(), refresh: !row["immutable"].as_bool().unwrap() };
        let result = ensure(&request, &script);
        let (english, german) = (&row["en"], &row["de"]);
        assert_eq!(serde_json::json!(script.calls.borrow().clone()), english["calls"], "{}", row["name"]);
        let lines: Vec<String> = english["lines"].as_array().unwrap().iter().zip(german["lines"].as_array().unwrap()).map(|(en, de)| format!("{} / {}", en.as_str().unwrap(), de.as_str().unwrap())).collect();
        assert_eq!(*script.lines.borrow(), lines, "{}", row["name"]);
        match result {
            Ok(outcome) => assert_eq!(outcome.name(), english["outcome"].as_str().unwrap(), "{}", row["name"]),
            Err(Failure::Refused(refused)) => {
                assert_eq!(refused.en, english["refused"]["en"].as_str().unwrap(), "{}", row["name"]);
                assert_eq!(refused.de, german["refused"]["de"].as_str().unwrap(), "{}", row["name"]);
                assert_eq!(refused.crate_name.as_deref(), english["refused"]["crate"].as_str(), "{}", row["name"]);
                assert_eq!(summary(&refused.diagnostic), english["refused"]["diagnostic"], "{}", row["name"]);
            }
            Err(Failure::Cancelled) => panic!("not cancelled: {}", row["name"]),
        }
        assert!(english.get("outcome").is_some() != english.get("refused").is_some());
    }
}

#[test]
fn the_bounded_diagnostics_equal_the_typescript_streams_on_the_authored_corpus() {
    let corpus = ts("🧪️tests/🧫️fixtures/🧾️diagnostic.json");
    for (row, expected) in corpus["cases"].as_array().unwrap().iter().zip(vectors()["diagnostics"].as_array().unwrap()) {
        assert_eq!(row["name"], expected["name"]);
        let repeat = row["repeat"].as_u64().unwrap() as usize;
        let (stderr, stdout) = (row["stderr"].as_str().unwrap().repeat(repeat), row["stdout"].as_str().unwrap().repeat(repeat));
        let status = row["status"].as_i64().map(|code| code as i32);
        let script = Script { on_run: Some(Box::new(move |args| Some(if args[0] == "locate-project" { Run { status: Some(0), stdout: "/original/Cargo.toml\n".into(), stderr: String::new() } } else { Run { status, stdout: stdout.clone(), stderr: stderr.clone() } }))), ..Script::new(&[]) };
        let request = Request { workspace_root: Path::new("/original"), manifest: Path::new("/original/Cargo.toml"), receipt_directory: None, offline: false, force: true, refresh: true };
        let Err(Failure::Refused(refused)) = ensure(&request, &script) else { panic!("refused") };
        assert_eq!(summary(&refused.diagnostic), expected["diagnostic"], "{}", row["name"]);
        assert_eq!(third_party_sha(&refused.en), expected["enSha"].as_str().unwrap());
        assert_eq!(third_party_sha(&refused.de), expected["deSha"].as_str().unwrap());
        assert!(refused.diagnostic.stderr.len() <= 4 * limit("diagnosticCharacters"));
    }
}

#[test]
fn the_receipt_is_written_like_the_typescript_one_vouches_until_a_manifest_changes_and_spares_cargo() {
    let row = &vectors()["receipt"];
    let base = scratch("receipt");
    let receipts = scratch("receipts");
    write_tree(&base, &row["files"]);
    let root = base.to_string_lossy().into_owned();
    let (lock, manifest_a) = (base.join("Cargo.toml"), base.join("a/Cargo.toml"));
    let script = Script { on_run: Some(Box::new({ let lock = lock.clone(); let manifest_a = manifest_a.clone(); move |args: &[String]| match args[0].as_str() {
        "locate-project" => Some(Run { status: Some(0), stdout: format!("{}\n", lock.display()), stderr: String::new() }),
        "metadata" => Some(Run { status: Some(0), stdout: serde_json::json!({"packages": [{"manifest_path": manifest_a.to_string_lossy()}]}).to_string(), stderr: String::new() }),
        _ => Some(Run { status: Some(0), ..Run::default() }),
    } })), ..Script::new(&[]) };
    let request = Request { workspace_root: &base, manifest: &manifest_a, receipt_directory: Some(&receipts), offline: true, force: false, refresh: true };
    assert_eq!(ensure(&request, &script).unwrap().name(), row["first"].as_str().unwrap());
    let calls: Vec<Vec<String>> = script.calls.borrow().iter().map(|call| call.iter().map(|arg| arg.replace(&root, "<root>")).collect()).collect();
    assert_eq!(serde_json::json!(calls), row["calls"]);
    let path = receipt_path(&receipts, &base, &manifest_a);
    let written: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&written.to_string().replace(&root, "<root>")).unwrap(), row["receipt"]);
    assert_eq!(receipt_current(&path), row["current"].as_bool().unwrap());
    assert_eq!(ensure(&request, &script).unwrap().name(), row["second"].as_str().unwrap());
    assert_eq!(script.calls.borrow().len() as u64, row["secondCalls"].as_u64().unwrap());
    std::fs::write(base.join("b/Cargo.toml"), "[package]\nname = \"b\"\nversion = \"9\"\n").unwrap();
    assert_eq!(receipt_current(&path), row["afterEdit"].as_bool().unwrap());
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&receipts);
}

#[test]
fn a_receipt_that_breaks_its_schema_never_vouches() {
    let base = scratch("closed");
    let file = base.join("x");
    std::fs::write(&file, "x").unwrap();
    let hash = sha256_hex(b"x");
    let good = serde_json::json!({"version": 1, "lock": {"path": file.to_string_lossy(), "sha256": hash}, "manifests": [{"path": file.to_string_lossy(), "sha256": hash}]});
    let path = base.join("receipt.json");
    let holds = |value: &Value| { std::fs::write(&path, value.to_string()).unwrap(); receipt_current(&path) };
    assert!(holds(&good));
    for (key, replacement) in [("version", serde_json::json!(2)), ("manifests", serde_json::json!([])), ("extra", serde_json::json!(1))] {
        let mut broken = good.clone();
        broken[key] = replacement;
        assert!(!holds(&broken), "{key}");
    }
    let mut upper = good.clone();
    upper["lock"]["sha256"] = serde_json::json!(hash.to_uppercase());
    assert!(!holds(&upper));
    std::fs::write(&path, "{").unwrap();
    assert!(!receipt_current(&path));
    let _ = std::fs::remove_dir_all(&base);
}

fn cargo_program() -> String { std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()) }

fn real_cargo(args: &[&str], cwd: &Path, home: &Path) -> Run {
    let environment = [("CARGO_HOME".to_owned(), home.to_string_lossy().into_owned()), ("CARGO_TARGET_DIR".to_owned(), cwd.join(".target").to_string_lossy().into_owned())];
    let sink = |_: &str| {};
    let never = || false;
    let port = ProcessPort { home: None, program: &cargo_program(), prefix: &[], cwd, environment: &environment, lease_directory: &cwd.join(".leases"), cancelled: &never, sink: &sink };
    port.run(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
}

#[test]
fn the_real_cargo_corpus_of_the_typescript_tests_ends_as_expected_and_cargo_agrees() {
    let corpus = ts("🧪️tests/🧫️fixtures/🔣️.json");
    for case in corpus["cases"].as_array().unwrap() {
        let root = scratch("cargo");
        let (home, receipts) = (root.join(".home"), root.join(".receipts"));
        std::fs::create_dir_all(&home).unwrap();
        write_tree(&root, &case["files"]);
        let manifest = root.join(case["manifest"].as_str().unwrap_or("Cargo.toml"));
        let online = case["online"].as_bool().unwrap_or(false);
        let environment = [("CARGO_HOME".to_owned(), home.to_string_lossy().into_owned()), ("CARGO_TARGET_DIR".to_owned(), root.join(".target").to_string_lossy().into_owned())];
        let program = cargo_program();
        let (sink, never) = (|_: &str| {}, || false);
        let leases = root.join(".leases");
        let port = ProcessPort { home: None, program: &program, prefix: &[], cwd: &root, environment: &environment, lease_directory: &leases, cancelled: &never, sink: &sink };
        let request = |force: bool| Request { workspace_root: &root, manifest: &manifest, receipt_directory: Some(&receipts), offline: !online, force, refresh: true };
        for step in case["steps"].as_array().unwrap() {
            let expect = &step["expect"];
            match step["do"].as_str().unwrap() {
                "write" => write_tree(&root, &step["files"]),
                "ensure-concurrent" => {
                    let outcomes: Vec<&'static str> = std::thread::scope(|scope| (0..4).map(|_| scope.spawn(|| ensure(&request(false), &port).unwrap().name())).collect::<Vec<_>>().into_iter().map(|handle| handle.join().unwrap()).collect());
                    let mut sorted = outcomes.clone();
                    sorted.sort();
                    let mut wanted: Vec<&str> = expect["outcomes"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
                    wanted.sort();
                    assert_eq!(sorted, wanted, "{}", case["name"]);
                }
                action => {
                    if let Some(wanted) = expect["refusedCrate"].as_str() {
                        let Err(Failure::Refused(refused)) = ensure(&request(false), &port) else { panic!("refused: {}", case["name"]) };
                        assert_eq!(refused.crate_name.as_deref(), Some(wanted));
                        assert!(refused.en.contains(wanted) && refused.de.contains(wanted) && refused.en != refused.de);
                    } else {
                        let outcome = ensure(&request(action == "ensure-force"), &port).unwrap().name();
                        assert_eq!(outcome, expect["outcomes"][0].as_str().unwrap(), "{}", case["name"]);
                    }
                }
            }
            if let Some(oracle) = expect["oracle"].as_str() {
                let probe = real_cargo(&["update", "--workspace", "--locked", "--offline", "--manifest-path", &manifest.to_string_lossy()], &root, &home);
                assert_eq!(probe.status == Some(0), oracle == "locked-ok", "{} {}", case["name"], probe.stderr);
                if oracle == "locked-stale" { assert!(stale_output(&probe.stderr), "{}", probe.stderr); }
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[test]
fn a_stale_lock_is_refused_with_the_lock_command_and_no_unlocked_call_is_made() {
    let stale = "error: the lock file /original/Cargo.lock needs to be updated but --locked was passed to prevent this";
    let script = Script { on_run: Some(Box::new(move |args| Some(if args[0] == "locate-project" { Run { status: Some(0), stdout: "/original/Cargo.toml\n".into(), stderr: String::new() } } else { Run { status: Some(101), stdout: String::new(), stderr: stale.into() } }))), ..Script::new(&[]) };
    let request = Request { workspace_root: Path::new("/original"), manifest: Path::new("/original/Cargo.toml"), receipt_directory: None, offline: false, force: true, refresh: false };
    let Err(Failure::Refused(refused)) = ensure(&request, &script) else { panic!("refused") };
    for text in [&refused.en, &refused.de] { assert!(text.contains("repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path /original/Cargo.toml"), "{text}"); }
    assert!(refused.en.contains("never rewrites") && refused.de.contains("schreibt nie"));
    assert!(script.calls.borrow().iter().filter(|call| call[0] != "locate-project").all(|call| call.iter().any(|word| word == "--locked") || call.starts_with(&locked_arguments::refresh_arguments())));
}

#[test]
fn a_cold_registry_is_fetched_once_before_the_offline_refresh_retries_on_the_typescript_corpus() {
    let before = "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.0\"\nsource = \"registry+https://example.test\"\n";
    let after = format!("{before}\n[[package]]\nname = \"b\"\nversion = \"0.1.0\"\n");
    for row in ts("🧷️locked-arguments/🧪️tests/cold-registry.json").as_array().unwrap() {
        let base = scratch("cold");
        let (manifest, lock) = (base.join("Cargo.toml"), base.join("Cargo.lock"));
        std::fs::write(&manifest, "[workspace]\n").unwrap();
        std::fs::write(&lock, before).unwrap();
        let (offline, kind, gap) = (row["offline"].as_bool().unwrap(), row["kind"].as_str().unwrap().to_owned(), row["gap"].as_i64().unwrap());
        let metadata_calls = std::cell::Cell::new(0);
        let fetches = std::rc::Rc::new(std::cell::Cell::new(0));
        let offline_flags = std::rc::Rc::new(RefCell::new(Vec::<bool>::new()));
        let flags = offline_flags.clone();
        let mut script = Script::new(&[]);
        let (manifest_text, lock_text, before_text, after_text, kind_text) = (manifest.to_string_lossy().into_owned(), lock.clone(), before.to_owned(), after.clone(), kind.clone());
        script.on_run = Some(Box::new(move |args| {
            if args[0] == "locate-project" { return Some(Run { status: Some(0), stdout: manifest_text.clone(), stderr: String::new() }); }
            if args[0] == "metadata" && !args.iter().any(|word| word == "--no-deps") {
                metadata_calls.set(metadata_calls.get() + 1);
                flags.borrow_mut().push(args.iter().any(|word| word == "--offline"));
                std::fs::write(&lock_text, if kind_text == "changed" { before_text.replace("1.0.0", "1.0.1") } else { after_text.clone() }).unwrap();
                let stderr = match kind_text.as_str() { "other" => "error: missing path", "emptyIndex" => "error: no matching package named `serde_json` found\nlocation searched: crates.io index", _ => "error: failed to download `matrixmultiply v0.3.10`\nCaused by: attempting to make an HTTP request, but --offline was specified" };
                return Some(if metadata_calls.get() == 1 { Run { status: Some(101), stdout: String::new(), stderr: stderr.to_owned() } } else { Run { status: Some(0), ..Run::default() } });
            }
            Some(Run { status: Some(if args[0] == "update" && metadata_calls.get() == 0 { 101 } else { 0 }), ..Run::default() })
        }));
        let counter = fetches.clone();
        script.registry = Some(Box::new(move || {
            counter.set(counter.get() + 1);
            if gap == -2 { return Err(Failure::Refused(Box::new(Refused { crate_name: None, diagnostic: Diagnostic { version: 1, status: Some(101), stderr: "error: cannot update the lock file /w/Cargo.lock because --locked was passed to prevent this".to_owned(), stdout: String::new(), truncated: false }, en: "x".to_owned(), de: "y".to_owned() }))); }
            if gap < 0 { Err(Failure::Cancelled) } else { Ok(gap as usize) }
        }));
        let request = Request { workspace_root: &base, manifest: &manifest, receipt_directory: None, offline, force: true, refresh: false };
        let success = ensure(&request, &script).is_ok();
        assert_eq!(success, row["success"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(success, !offline && ((matches!(kind.as_str(), "cold" | "emptyIndex") && gap > 0) || kind == "stale"), "{}", row["id"]);
        assert_eq!(fetches.get() as i64, row["fetches"].as_i64().unwrap(), "{}", row["id"]);
        if kind == "stale" && success { assert_eq!(*offline_flags.borrow(), vec![true, false], "{}", row["id"]); }
        assert_eq!(std::fs::read_to_string(&lock).unwrap(), if success { after.as_str() } else { before }, "{}", row["id"]);
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn the_cold_registry_marker_equals_the_policy_regex_on_the_corpus() {
    let pattern = regex::Regex::new(policy()["coldRegistryMarker"].as_str().unwrap()).unwrap();
    for text in ["error: no matching package named `serde_json` found\nlocation searched: crates.io index", "error: failed to download `a v1.0.0`\nCaused by: attempting to make an HTTP request, but --offline was specified", "error: failed to download `a v1.0.0`\nCaused by: connection refused", "error: missing path", "failed to select a version for `a`"] {
        assert_eq!(cold_registry(text), pattern.is_match(text), "{text:?}");
    }
}
