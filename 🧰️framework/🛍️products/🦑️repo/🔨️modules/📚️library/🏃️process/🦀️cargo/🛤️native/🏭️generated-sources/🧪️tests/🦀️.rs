//! 🧪 Proves the native generated-source preparation against the vectors the TypeScript module dumps (`lanes-generated-oracle.ts` of the ticket) and against a real child process on a real tree.
//! @see ../🧬️schema/generated.json

use super::*;
use std::path::PathBuf;

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn vectors() -> Value { serde_json::from_slice(&std::fs::read(native().join("🏭️generated-sources/🧪️tests/🧫️fixtures/🔣️.json")).expect("vectors")).expect("vectors json") }
fn scratch(name: &str) -> PathBuf {
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!("semio-generated-{name}-{}-{}", std::process::id(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn root() -> PathBuf { native().join("../../../../../../../..") }
fn write_tree(base: &Path, files: &Value) {
    let declaration = text("scriptProvidersDeclaration");
    std::fs::create_dir_all(base.join(declaration).parent().unwrap()).unwrap();
    std::fs::copy(root().join(declaration), base.join(declaration)).unwrap();
    for (name, body) in files.as_object().unwrap() {
        let path = base.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body.as_str().unwrap()).unwrap();
    }
}
fn scrub(text: &str, base: &Path) -> String { text.replace(&*base.to_string_lossy(), "<root>").replace(&*base.parent().unwrap().to_string_lossy(), "<parent>") }
fn contracts_of(files: &Value) -> Vec<(String, Contract)> {
    let taxonomy: Value = serde_json::from_str(files[text("taxonomy")].as_str().unwrap()).unwrap();
    taxonomy["generatorContracts"].as_object().unwrap().iter().map(|(id, row)| (id.clone(), serde_json::from_value(row.clone()).unwrap())).collect()
}

#[test]
fn the_closure_policy_equals_the_typescript_manifest_closure_policy() {
    let closure: Value = serde_json::from_slice(&std::fs::read(native().join("../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🧬️schema/🔣️.json")).unwrap()).unwrap();
    let theirs = &closure["definitions"]["Policy"]["const"];
    assert_eq!((&theirs["manifest"], &theirs["maximumCrates"], &theirs["kinds"]), (&policy()["manifest"], &policy()["maximumCrates"], &policy()["dependencyKinds"]));
    for name in ["escapes", "missing"] { assert_eq!(theirs["texts"][name], SCHEMA["definitions"]["Messages"]["const"][if name == "escapes" { "closureEscapes" } else { "closureMissing" }]); }
    assert_eq!(theirs["texts"]["limit"], SCHEMA["definitions"]["Messages"]["const"]["closureLimit"]);
}

#[test]
fn the_order_of_identifiers_equals_the_locale_compare_of_the_typescript_runtime() {
    let order = &vectors()["localeOrder"];
    let mut ids: Vec<String> = serde_json::from_value(order["unsorted"].clone()).unwrap();
    ids.sort_by(|left, right| locale_compare(left, right));
    assert_eq!(serde_json::json!(ids), order["sorted"]);
}

#[test]
fn the_selected_producers_equal_the_typescript_selection_for_every_manifest() {
    let vectors = vectors();
    let base = scratch("selection");
    write_tree(&base, &vectors["tree"]);
    let contracts = contracts_of(&vectors["tree"]);
    for row in vectors["selections"].as_array().unwrap() {
        let manifest = resolve(&base.join(row["manifest"].as_str().unwrap()));
        let found = producers(&base, &manifest, &contracts, &Scope::Workspace).unwrap();
        let shown: Vec<Value> = found.iter().map(|item| serde_json::json!({"id": item.id, "target": item.target, "cwd": item.cwd, "owner": item.owner, "args": item.args})).collect();
        assert_eq!(serde_json::json!(shown), row["producers"], "{}", row["manifest"]);
    }
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn every_refusal_of_a_producer_says_what_the_typescript_module_says() {
    for row in vectors()["failures"].as_array().unwrap() {
        let base = scratch("failure");
        write_tree(&base, &row["files"]);
        if row["link"].as_bool().unwrap() {
            let (project, script) = (base.join("own/0/📋️project.json"), base.join("own/0/📜️script.ts"));
            std::fs::remove_file(&project).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(&script, &project).unwrap();
            #[cfg(not(unix))]
            std::fs::copy(&script, &project).unwrap();
        }
        let outcome = producers(&base, &base.join("crates/lib/Cargo.toml"), &contracts_of(&row["files"]), &Scope::Workspace);
        match (row["message"].as_str(), outcome) {
            (None, Ok(found)) => assert_eq!(found.len(), 1, "{}", row["name"]),
            (Some(message), Err(failure)) if message.starts_with("ENOENT") => assert!(failure.en.contains("physical"), "{}: {failure}", row["name"]),
            (Some(message), Err(failure)) => { assert_eq!(scrub(&failure.en, &base), scrub(message, &base), "{}", row["name"]); assert_ne!(failure.en, failure.de); }
            (message, outcome) => panic!("{}: {message:?} {outcome:?}", row["name"]),
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn the_local_crate_closure_equals_the_typescript_manifest_closure() {
    for row in vectors()["closures"].as_array().unwrap() {
        let base = scratch("closure");
        write_tree(&base, &row["files"]);
        let roots: Vec<String> = serde_json::from_value(row["roots"].clone()).unwrap();
        match (closure_directories(&base, &roots), row["crates"].as_array()) {
            (Ok(found), Some(wanted)) => assert_eq!(serde_json::json!(found.into_iter().collect::<Vec<_>>()), serde_json::json!(wanted), "{} {:?}", row["name"], roots),
            (Err(failure), None) => assert_eq!(scrub(&format!("{} | {}", failure.en, failure.de), &base), scrub(row["message"].as_str().unwrap(), &base), "{}", row["name"]),
            (outcome, _) => panic!("{}: {outcome:?}", row["name"]),
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}

struct Record(std::cell::RefCell<Vec<(PathBuf, Vec<String>, PathBuf, String, Vec<(String, String)>)>>);

impl Runner for Record {
    fn run(&self, program: &Path, arguments: &[String], cwd: &Path, label: &str, environment: &[(String, String)]) -> Result<(), (String, String)> {
        self.0.borrow_mut().push((program.to_owned(), arguments.to_vec(), cwd.to_owned(), label.to_owned(), environment.to_vec()));
        Ok(())
    }
}

#[test]
fn the_preparation_runs_each_producer_in_its_owner_with_the_admitted_runtime_and_the_documented_environment() {
    let vectors = vectors();
    let base = scratch("prepare");
    write_tree(&base, &vectors["tree"]);
    let manifest = base.join("crates/excl/Cargo.toml");
    let record = Record(Default::default());
    let runtime = Path::new("/admitted/bun");
    let ran = prepare(&base, &manifest, &[("A".to_owned(), "1".to_owned())], Some(runtime), None, &Scope::Workspace, None, &record, &|| false, &|_| ()).unwrap();
    let calls = record.0.borrow();
    assert_eq!(calls.len(), ran.len());
    assert!(ran.len() > 20);
    let first = &calls[0];
    assert_eq!(first.0, runtime);
    assert_eq!(first.3, format!("generated-source:{}", ran[0].id));
    assert!(first.1[0].ends_with("📜️script.ts") && first.1[1].starts_with("--id="));
    assert_eq!(first.2.parent().unwrap().file_name().unwrap(), "own");
    let environment: BTreeMap<&str, &str> = first.4.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect();
    assert_eq!((environment["A"], environment["BUN_RUNTIME_TRANSPILER_CACHE_PATH"]), ("1", "0"));
    assert_eq!(environment["SEMIO_WORKSPACE_ROOT"], environment["REPO_ROOT"]);
    assert_eq!(serde_json::from_str::<Vec<String>>(environment[text("ancestryEnvironment")]).unwrap(), vec![ran[0].id.clone()]);
    let designation: Value = serde_json::from_str(environment[text("scriptProvidersEnvironment")]).unwrap();
    assert_eq!(designation, serde_json::from_slice::<Value>(&std::fs::read(native().join("🏭️generated-sources/🧪️tests/🧫️fixtures/🔌️providers.json")).unwrap()).unwrap());
    let wire: Value = serde_json::from_str(environment[text("envelopeEnvironment")]).unwrap();
    assert_eq!((&wire["policy"]["owner"], &wire["policy"]["maximumElapsedMilliseconds"], &wire["deadlineEpochMilliseconds"]), (&serde_json::json!(first.3), &serde_json::json!(0), &Value::Null));
    let active = vec![(text("ancestryEnvironment").to_owned(), serde_json::to_string(&vec![ran[0].id.clone()]).unwrap())];
    let nested = Record(Default::default());
    let again = prepare(&base, &manifest, &active, Some(runtime), None, &Scope::Workspace, None, &nested, &|| false, &|_| ()).unwrap();
    assert_eq!(again.len() + 1, ran.len());
    assert!(again.iter().all(|item| item.id != ran[0].id));
    let cycle = vec![(text("ancestryEnvironment").to_owned(), serde_json::to_string(&vec![ran[0].id.clone(), ran[1].id.clone()]).unwrap())];
    assert!(prepare(&base, &manifest, &cycle, Some(runtime), None, &Scope::Workspace, None, &nested, &|| false, &|_| ()).unwrap_err().en.contains("dependency cycle"));
    for bad in ["not-json", "[\"x\",\"x\"]"] {
        assert!(prepare(&base, &manifest, &[(text("ancestryEnvironment").to_owned(), bad.to_owned())], Some(runtime), None, &Scope::Workspace, None, &nested, &|| false, &|_| ()).unwrap_err().en.contains("ancestry is invalid"));
    }
    let under_task = prepare(&base, &manifest, &[("SEMIO_TASK_PROJECT".to_owned(), "x".to_owned())], None, None, &Scope::Workspace, None, &record, &|| false, &|_| ()).unwrap();
    assert!(under_task.is_empty());
    let without = prepare(&base, &manifest, &[], None, None, &Scope::Workspace, None, &record, &|| false, &|_| ()).unwrap_err();
    assert_eq!(without.en, "Generated source preparation requires the admitted Bun runtime");
    assert!(prepare(&base, &manifest, &[], Some(runtime), None, &Scope::Workspace, None, &record, &|| true, &|_| ()).is_err());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_real_child_process_regenerates_a_source_and_a_failing_producer_is_refused_in_both_languages() {
    let base = scratch("real");
    let owner = "own/real";
    let files = serde_json::json!({
        "Cargo.toml": "[workspace]\nmembers = [\"crate\"]\n",
        "crate/Cargo.toml": "[package]\nname = \"c\"\nversion = \"0.1.0\"\n",
        text("taxonomy"): serde_json::json!({"generatorContracts": {"real": {"ownership": "owned", "ownerPath": owner, "target": "real:generate", "nativeConsumers": ["crate"]}}}).to_string(),
        "own/real/📋️project.json": serde_json::json!({"name": "real", "targets": {"generate": {"executor": "repo:script", "options": {"cwd": owner, "command": "repo ./write.mjs generated.rs"}}}}).to_string(),
        "own/real/write.mjs": "import { writeFileSync } from 'node:fs'; writeFileSync(process.argv[2], process.env.REPO_ROOT + '\\n' + process.env.BUN_RUNTIME_TRANSPILER_CACHE_PATH + '\\n' + process.cwd() + '\\n' + process.env.SEMIO_SCRIPT_PROVIDERS);",
    });
    write_tree(&base, &files);
    let node = which_node();
    let runner = ProcessRunner { cancelled: &|| false };
    let manifest = base.join("crate/Cargo.toml");
    let ran = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false, &|_| ()).unwrap();
    assert_eq!(ran.len(), 1);
    let written = std::fs::read_to_string(base.join("own/real/generated.rs")).unwrap();
    let lines: Vec<&str> = written.lines().collect();
    assert_eq!((lines[0], lines[1]), (resolve(&base).to_str().unwrap(), "0"));
    assert!(std::fs::canonicalize(lines[2]).unwrap().ends_with("own/real"));
    let designated: Value = serde_json::from_str(lines[3]).unwrap();
    assert_eq!(designated, serde_json::from_slice::<Value>(&std::fs::read(native().join("🏭️generated-sources/🧪️tests/🧫️fixtures/🔌️providers.json")).unwrap()).unwrap());
    assert!(designated["providers"].as_object().unwrap().values().all(|path| root().join(path.as_str().unwrap()).is_file()));
    std::fs::write(base.join("own/real/write.mjs"), "console.error('boom'); process.exit(3);").unwrap();
    let failure = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false, &|_| ()).unwrap_err();
    assert!(failure.en.contains("real") && failure.en.contains("failed with 3: boom") && failure.de.contains("fehlgeschlagen"), "{failure}");
    std::fs::write(base.join("own/real/write.mjs"), "process.exit(5);").unwrap();
    let silent = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false, &|_| ()).unwrap_err();
    assert!(silent.en.contains("failed with 5: the producer wrote no output") && silent.de.contains("mit 5 fehlgeschlagen: der Producer hat keine Ausgabe geschrieben"), "{silent}");
    std::fs::write(base.join("own/real/write.mjs"), "console.log('first line'); for (let line = 0; line < 300; line++) console.error('noise ' + line); console.error('the real cause'); process.exit(7);").unwrap();
    let records = scratch("failure-records");
    let noisy = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, Some(&records), &runner, &|| false, &|_| ()).unwrap_err();
    let log = records.join("logs/real.log");
    assert!(noisy.en.contains("failed with 7:") && noisy.en.contains("the real cause") && noisy.en.contains("noise 299") && !noisy.en.contains("first line"), "the tail of the output is shown: {noisy}");
    assert!(noisy.en.contains(&format!("Full output: {}", log.display())) && noisy.de.contains(&format!("Vollständige Ausgabe: {}", log.display())), "{noisy}");
    assert!(std::fs::read_to_string(&log).unwrap().starts_with("first line"), "the log holds the whole output");
    let _ = std::fs::remove_dir_all(&records);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn producers_are_refused_without_a_complete_script_provider_declaration_and_are_not_spawned() {
    let base = scratch("providers");
    write_tree(&base, &vectors()["tree"]);
    let declaration = base.join(text("scriptProvidersDeclaration"));
    let manifest = base.join("crates/excl/Cargo.toml");
    let record = Record(Default::default());
    for body in ["", "{\"version\":1,\"providers\":{}}", "{\"version\":1,\"providers\":{\"a\":\"../../../../../../../../../../../x.ts\"}}", "{\"version\":1,\"providers\":{\"a\":1}}"] {
        std::fs::write(&declaration, body).unwrap();
        let failure = prepare(&base, &manifest, &[], Some(Path::new("/admitted/bun")), None, &Scope::Workspace, None, &record, &|| false, &|_| ()).unwrap_err();
        assert!(failure.en.contains("script provider declaration") && failure.de.contains("Skript-Provider-Deklaration"), "{failure}");
    }
    std::fs::remove_file(&declaration).unwrap();
    assert!(prepare(&base, &manifest, &[], Some(Path::new("/admitted/bun")), None, &Scope::Workspace, None, &record, &|| false, &|_| ()).is_err());
    assert!(record.0.borrow().is_empty());
    let _ = std::fs::remove_dir_all(&base);
}

fn which_node() -> PathBuf {
    std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths).map(|directory| directory.join(if cfg!(windows) { "node.exe" } else { "node" })).find(|candidate| candidate.is_file())).expect("node on PATH")
}

fn scope_vectors() -> Value { serde_json::from_slice(&std::fs::read(native().join("🏭️generated-sources/🧪️tests/🧫️fixtures/🧭️scope.json")).expect("scope vectors")).expect("scope json") }

#[test]
fn producer_ancestry_skips_only_self_and_refuses_indirect_cycles() {
    let rows: Value = serde_json::from_str(include_str!("🧫️fixtures/ancestry.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let stack: Vec<String> = serde_json::from_value(row["stack"].clone()).unwrap();
        let selected: Vec<String> = serde_json::from_value(row["selected"].clone()).unwrap();
        let actual: Result<Vec<String>, String> = selected.into_iter().filter_map(|id| match ancestry_decision(&stack, &id) { Ok(true) => Some(Ok(id)), Ok(false) => None, Err(_) => Some(Err(id)) }).collect();
        if let Some(cycle) = row["cycle"].as_str() { assert_eq!(actual.unwrap_err(), cycle); }
        else { assert_eq!(actual.unwrap(), serde_json::from_value::<Vec<String>>(row["run"].clone()).unwrap()); }
    }
}

fn shown(scope: &Scope) -> Value {
    match scope { Scope::Workspace => serde_json::json!({"workspace": true}), Scope::Packages { names, tests } => serde_json::json!({"packages": names, "tests": tests}) }
}

#[test]
fn the_scope_of_the_cargo_words_names_the_packages_and_whether_tests_compile() {
    for row in scope_vectors()["scopes"].as_array().unwrap() {
        let words: Vec<String> = serde_json::from_value(row["words"].clone()).unwrap();
        assert_eq!(shown(&scope_of(&words)), row["scope"], "{:?}", row["words"]);
    }
}

#[test]
fn a_package_runs_only_the_producers_of_its_dependency_closure_and_the_workspace_runs_all() {
    let vectors = scope_vectors();
    let base = scratch("scoped");
    write_tree(&base, &vectors["tree"]);
    let contracts = contracts_of(&vectors["tree"]);
    for row in vectors["scopes"].as_array().unwrap() {
        let words: Vec<String> = serde_json::from_value(row["words"].clone()).unwrap();
        let found: Vec<String> = producers(&base, &base.join("Cargo.toml"), &contracts, &scope_of(&words)).unwrap().into_iter().map(|item| item.id).collect();
        assert_eq!(serde_json::json!(found), row["ids"], "{:?}", row["words"]);
    }
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_package_that_consumes_no_generated_source_runs_no_producer_and_no_process() {
    let vectors = scope_vectors();
    let base = scratch("zero");
    write_tree(&base, &vectors["tree"]);
    std::fs::create_dir_all(base.join("crates/plain")).unwrap();
    std::fs::write(base.join("crates/plain/Cargo.toml"), "[package]\nname = \"plain\"\nversion = \"0.1.0\"\n").unwrap();
    let record = Record(Default::default());
    let words = vec!["check".to_owned(), "-p".to_owned(), "plain".to_owned()];
    let ran = prepare(&base, &base.join("Cargo.toml"), &[], Some(Path::new("/admitted/bun")), Some(&contracts_of(&vectors["tree"])), &scope_of(&words), None, &record, &|| false, &|_| ()).unwrap();
    assert!(ran.is_empty() && record.0.borrow().is_empty());
    let without = prepare(&base, &base.join("Cargo.toml"), &[], None, Some(&contracts_of(&vectors["tree"])), &scope_of(&words), None, &record, &|| false, &|_| ()).unwrap();
    assert!(without.is_empty());
    let _ = std::fs::remove_dir_all(&base);
}

fn digest_producer(vectors: &Value) -> Producer {
    let digest = &vectors["digest"];
    Producer { id: "p0".to_owned(), target: "p0:generate".to_owned(), cwd: "own/0".to_owned(), owner: "own/0".to_owned(), args: vec!["./📜️script.ts".to_owned(), "--id=0".to_owned()], inputs: serde_json::from_value(digest["patterns"].clone()).unwrap(), outputs: serde_json::from_value(digest["roots"].clone()).unwrap() }
}

#[test]
fn the_digests_equal_those_of_an_independent_hashlib_oracle() {
    let vectors = scope_vectors();
    let base = scratch("digest");
    write_tree(&base, &vectors["digest"]["files"]);
    let producer = digest_producer(&vectors);
    assert_eq!(digest::inputs(&base, &producer).as_deref(), vectors["digest"]["inputs"].as_str());
    assert_eq!(digest::outputs(&base, &producer).as_deref(), vectors["digest"]["outputs"].as_str());
    let mut undeclared = producer.clone();
    undeclared.outputs = Vec::new();
    assert_eq!(digest::outputs(&base, &undeclared), None);
    undeclared.outputs = vec!["gone".to_owned()];
    assert_eq!(digest::outputs(&base, &undeclared), None);
    let mut everything = producer.clone();
    everything.inputs = vec!["**".to_owned()];
    assert!(digest::inputs(&base, &everything).is_some());
    let _ = std::fs::remove_dir_all(&base);
}

struct Failing;

impl Runner for Failing {
    fn run(&self, _: &Path, _: &[String], _: &Path, _: &str, _: &[(String, String)]) -> Result<(), (String, String)> { Err(("3".to_owned(), "boom".to_owned())) }
}

#[test]
fn a_producer_is_skipped_while_its_inputs_and_outputs_hold_and_runs_again_when_one_changes() {
    let vectors = scope_vectors();
    let base = scratch("fresh");
    let mut tree = vectors["tree"].as_object().unwrap().clone();
    let contract: Value = serde_json::from_str(vectors["tree"][text("taxonomy")].as_str().unwrap()).unwrap();
    let mut rows = contract["generatorContracts"].clone();
    rows["tokens"]["inputPatterns"] = serde_json::json!(["own/0/in/**/*.txt", "own/0/missing.txt", "own/0/📜️script.ts"]);
    rows["tokens"]["outputRoots"] = serde_json::json!([{"path": "own/0/out", "inclusion": "ignored"}]);
    tree.insert(text("taxonomy").to_owned(), Value::String(serde_json::json!({"generatorContracts": rows}).to_string()));
    tree.insert("own/0/in/a.txt".to_owned(), Value::String("alpha".to_owned()));
    tree.insert("own/0/out/x".to_owned(), Value::String("written".to_owned()));
    let tree = Value::Object(tree);
    write_tree(&base, &tree);
    let contracts = contracts_of(&tree);
    let records = scratch("records");
    let words = vec!["check".to_owned(), "-p".to_owned(), "lib".to_owned()];
    let runtime = Path::new("/admitted/bun");
    let said = std::cell::RefCell::new(Vec::<String>::new());
    let last = || said.borrow_mut().pop().unwrap_or_default();
    let ran = |runner: &dyn Runner, records: Option<&Path>| prepare(&base, &base.join("Cargo.toml"), &[], Some(runtime), Some(&contracts), &scope_of(&words), records, runner, &|| false, &|why| said.borrow_mut().push(why.to_string())).map(|ran| ran.into_iter().map(|item| item.id).collect::<Vec<_>>());
    let write = |path: &str, body: &str| { let target = base.join(path); std::fs::create_dir_all(target.parent().unwrap()).unwrap(); std::fs::write(target, body).unwrap(); };
    let tokens = vec!["tokens".to_owned()];
    let spawned = Record(Default::default());
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "first run");
    let reason = last();
    assert!(reason.contains("no record of an earlier run"), "{reason}");
    assert!(reason.contains("keine Aufzeichnung"), "{reason}");

    assert_eq!(ran(&spawned, Some(&records)).unwrap(), Vec::<String>::new(), "unchanged");
    assert_eq!(spawned.0.borrow().len(), 1);
    assert_eq!(ran(&spawned, None).unwrap(), tokens, "no records");
    write("own/0/in/a.txt", "changed");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "input edited");
    let reason = last();
    assert!(reason.contains("input digests differ from the recorded run at ~own/0/in/a.txt"), "{reason}");
    assert!(reason.contains("Eingabe-Digests weichen"), "{reason}");

    assert_eq!(ran(&spawned, Some(&records)).unwrap(), Vec::<String>::new());
    write("own/0/in/sub/deep/b.txt", "new");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "input added below **");
    let reason = last();
    assert!(reason.contains("+own/0/in/sub/deep/b.txt"), "{reason}");

    write("own/0/in/node_modules/c.txt", "ignored");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), Vec::<String>::new(), "skipped directory");
    write("own/0/missing.txt", "appeared");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "literal input appeared");
    write("own/0/out/x", "tampered");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "output edited");
    let reason = last();
    assert!(reason.contains("output digests differ from the recorded run at ~own/0/out/x"), "{reason}");
    assert!(reason.contains("Ausgabe-Digests weichen"), "{reason}");

    assert_eq!(ran(&spawned, Some(&records)).unwrap(), Vec::<String>::new());
    std::fs::remove_dir_all(base.join("own/0/out")).unwrap();
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "output removed");
    let reason = last();
    assert!(reason.contains("an output root is missing"), "{reason}");
    assert!(reason.contains("Ausgabewurzel fehlt"), "{reason}");

    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "output still missing: never recorded");
    let _ = last();
    write("own/0/out/x", "back");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "output restored");
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), Vec::<String>::new());
    write("own/0/in/a.txt", "again");
    assert!(ran(&Failing, Some(&records)).is_err());
    assert_eq!(ran(&spawned, Some(&records)).unwrap(), tokens, "a failed run records nothing");
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&records);
}

fn imported_fixture() -> (PathBuf, Value) {
    let vectors = scope_vectors();
    let base = scratch("imports");
    write_tree(&base, &vectors["imports"]["files"]);
    (resolve(&base), vectors["imports"].clone())
}

#[test]
fn the_import_closure_of_a_script_equals_that_of_an_independent_resolver() {
    let (base, row) = imported_fixture();
    let producer = digest_row(&row);
    let script = base.join(&producer.cwd).join(producer.args[0].trim_start_matches("./"));
    let (files, externals) = digest::imports::imported(&base, &script).unwrap();
    let found: Vec<String> = files.iter().map(|path| semio_framework_repo_cargo_lanes::posix(path.strip_prefix(&base).unwrap())).collect();
    assert_eq!(serde_json::json!(found), row["imported"]);
    assert_eq!(serde_json::json!(externals), row["externals"]);
    assert_eq!(digest::inputs(&base, &producer).as_deref(), row["inputs"].as_str());
    let _ = std::fs::remove_dir_all(&base);
}

fn digest_row(row: &Value) -> Producer {
    let producer = &row["producer"];
    Producer { id: producer["id"].as_str().unwrap().to_owned(), target: producer["target"].as_str().unwrap().to_owned(), cwd: producer["cwd"].as_str().unwrap().to_owned(), owner: producer["owner"].as_str().unwrap().to_owned(), args: serde_json::from_value(producer["args"].clone()).unwrap(), inputs: serde_json::from_value(row["patterns"].clone()).unwrap(), outputs: Vec::new() }
}

#[test]
fn an_edit_anywhere_in_the_import_closure_changes_the_digest_and_an_unrelated_edit_does_not() {
    let (base, row) = imported_fixture();
    let producer = digest_row(&row);
    let before = digest::inputs(&base, &producer).unwrap();
    for (path, changes) in [("own/0/deep/d.ts", true), ("packages/ws-lib/src/helper.ts", true), ("own/shared/types.ts", true), ("own/0/data.json", true), ("own/0/unrelated.ts", false), ("packages/other/index.ts", false)] {
        let original = std::fs::read(base.join(path)).unwrap();
        std::fs::write(base.join(path), "changed").unwrap();
        assert_eq!(digest::inputs(&base, &producer).unwrap() != before, changes, "{path}");
        std::fs::write(base.join(path), original).unwrap();
    }
    assert_eq!(digest::inputs(&base, &producer).unwrap(), before);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_producer_whose_transitive_import_changed_is_not_skipped() {
    let vectors = scope_vectors();
    let base = scratch("stale");
    let mut tree = vectors["tree"].as_object().unwrap().clone();
    let mut rows = serde_json::from_str::<Value>(vectors["tree"][text("taxonomy")].as_str().unwrap()).unwrap()["generatorContracts"].clone();
    rows["tokens"]["outputRoots"] = serde_json::json!([{"path": "own/0/out", "inclusion": "ignored"}]);
    tree.insert(text("taxonomy").to_owned(), Value::String(serde_json::json!({"generatorContracts": rows}).to_string()));
    tree.insert("own/0/📜️script.ts".to_owned(), Value::String("import {x} from \"./deep/x.ts\";".to_owned()));
    tree.insert("own/0/deep/x.ts".to_owned(), Value::String("import \"../../shared.ts\";".to_owned()));
    tree.insert("own/shared.ts".to_owned(), Value::String("one".to_owned()));
    tree.insert("own/0/out/x".to_owned(), Value::String("written".to_owned()));
    let tree = Value::Object(tree);
    write_tree(&base, &tree);
    let contracts = contracts_of(&tree);
    let records = scratch("stale-records");
    let words = vec!["check".to_owned(), "-p".to_owned(), "lib".to_owned()];
    let run = |record: &Record| prepare(&base, &base.join("Cargo.toml"), &[], Some(Path::new("/admitted/bun")), Some(&contracts), &scope_of(&words), Some(&records), record, &|| false, &|_| ()).unwrap().len();
    let spawned = Record(Default::default());
    assert_eq!((run(&spawned), run(&spawned)), (1, 0));
    std::fs::write(base.join("own/shared.ts"), "two").unwrap();
    assert_eq!((run(&spawned), run(&spawned)), (1, 0));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&records);
}

#[test]
fn the_specifiers_of_a_source_are_the_string_operands_of_the_import_forms() {
    let found = digest::imports::specifiers("import a from 'x'; import {b,\n c} from\n \"y\"; export * from \"z\"; import \"w\"; await import(\"v\"); require('u'); import.meta.url; import type {T} from \"t\"; const from = 1; foo.from(\"no\");");
    assert_eq!(found, ["x", "y", "z", "w", "v", "u", "t"]);
}

#[test]
fn a_crate_that_reaches_generated_output_without_being_declared_is_found() {
    let vectors = scope_vectors();
    let row = &vectors["consumers"];
    let base = scratch("consumers");
    write_tree(&base, &row["files"]);
    let contracts: Vec<(String, Contract)> = row["contracts"].as_object().unwrap().iter().map(|(id, value)| (id.clone(), serde_json::from_value(value.clone()).unwrap())).collect();
    let directories: Vec<String> = serde_json::from_value(row["directories"].clone()).unwrap();
    let found: Vec<Value> = consumers::undeclared(&resolve(&base), &directories, &contracts).into_iter().map(|item| serde_json::json!({"directory": item.directory, "id": item.id, "file": item.file})).collect();
    assert_eq!(serde_json::json!(found), row["undeclared"]);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn the_references_of_a_rust_source_are_its_file_modules_and_literal_includes() {
    let found = consumers::references("// mod no;\n#[path = \"a/b.rs\"]\npub(crate) mod named;\nmod inline { }\nmod plain;\n/* include!(\"no\") */ const A: &str = include_str!(\"x/y.txt\"); include!(concat!(env!(\"OUT_DIR\"), \"/g.rs\")); include_bytes!( \"z.bin\" );");
    assert_eq!(found, [consumers::Reference::Module { name: "named".to_owned(), path: Some("a/b.rs".to_owned()) }, consumers::Reference::Module { name: "plain".to_owned(), path: None }, consumers::Reference::Include("x/y.txt".to_owned()), consumers::Reference::Include("z.bin".to_owned())]);
}

#[test]
fn every_crate_of_the_repository_that_mounts_generated_output_is_a_declared_consumer_of_its_contract() {
    let root = native().join("../../../../../../../..");
    let (Ok(index), Ok(contracts)) = (std::fs::read(root.join("📋️build-owners.json")), read_contracts(&root)) else { return };
    let owners: Value = serde_json::from_slice(&index).unwrap();
    let directories: BTreeSet<String> = owners["owners"].as_array().unwrap().iter().filter_map(|owner| owner["root"].as_str()).filter(|path| root.join(path).join("Cargo.toml").is_file()).map(str::to_owned).collect();
    let found = consumers::undeclared(&resolve(&root), &directories.into_iter().collect::<Vec<_>>(), &contracts);
    assert!(found.is_empty(), "undeclared consumers of generated output (add them to nativeConsumers of the contract): {found:#?}");
}

#[test]
fn a_declared_native_consumer_implies_ingress_preparation_and_an_empty_list_does_not() {
    let vectors = vectors();
    let base = scratch("derived");
    write_tree(&base, &vectors["tree"]);
    let found: Vec<String> = producers(&base, &base.join("Cargo.toml"), &contracts_of(&vectors["tree"]), &Scope::Workspace).unwrap().into_iter().map(|item| item.id).collect();
    assert!(!found.iter().any(|id| id == "no-consumers"));
    assert!(!found.is_empty());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn every_real_contract_with_native_consumers_is_a_plain_producer_and_unrelated_packages_select_none() {
    let root = resolve(&native().join("../../../../../../../.."));
    let Ok(contracts) = read_contracts(&root) else { return };
    let manifest = root.join("Cargo.toml");
    if !manifest.is_file() { return }
    let declared: Vec<String> = contracts.iter().filter(|(_, contract)| contract.ownership.as_deref() == Some("owned") && contract.native_consumers.iter().flatten().next().is_some()).map(|(id, _)| id.clone()).collect();
    assert!(!declared.is_empty());
    let mut manifests = vec![manifest.clone()];
    for (_, contract) in contracts.iter().filter(|(id, _)| declared.contains(id)) {
        for consumer in contract.native_consumers.iter().flatten() {
            let mut at = root.join(consumer);
            while at != root && at.pop() {
                let each = at.join("Cargo.toml");
                if each.is_file() && std::fs::read_to_string(&each).is_ok_and(|source| source.lines().any(|line| line == "[workspace]")) && !manifests.contains(&each) { manifests.push(each); }
            }
        }
    }
    let mut everything: BTreeSet<String> = BTreeSet::new();
    for each in &manifests { everything.extend(producers(&root, each, &contracts, &Scope::Workspace).expect("every declared contract resolves to a plain producer").into_iter().map(|item| item.id)); }
    for id in &declared { assert!(everything.contains(id), "{id} has nativeConsumers but no workspace selects it"); }
    let unrelated = scope_of(&["check", "-p", "semio-framework-filesystem-workspace"].map(str::to_owned));
    assert!(producers(&root, &manifest, &contracts, &unrelated).unwrap().is_empty());
}

#[test]
fn an_unrelated_dependency_change_skips_the_producer_and_the_imported_package_change_does_not() {
    let (base, row) = imported_fixture();
    let mut producer = digest_row(&row);
    producer.outputs = vec!["own/0/out".to_owned()];
    std::fs::create_dir_all(base.join("own/0/out")).unwrap();
    std::fs::write(base.join("own/0/out/x"), "written").unwrap();
    let records = scratch("dependency-records");
    let edit = |path: &str, from: &str, to: &str| { let text = std::fs::read_to_string(base.join(path)).unwrap(); assert!(text.contains(from), "{path}"); std::fs::write(base.join(path), text.replace(from, to)).unwrap(); };
    let stamp = || digest::stamp_inputs(&base, &producer).unwrap();
    digest::record(&records, &base, &producer, &stamp()).unwrap();
    assert_eq!(digest::verdict(&records, &base, &producer, Some(&stamp())), None);
    edit("bun.lock", "sha512-CCC", "sha512-DDD");
    edit("package.json", "\"unrelated\":\"2.0.0\"", "\"unrelated\":\"3.0.0\",\"added\":\"1.0.0\"");
    assert_eq!(digest::verdict(&records, &base, &producer, Some(&stamp())), None, "an unrelated dependency is not an input");
    edit("bun.lock", "ajv@8.17.1", "ajv@8.18.0");
    let reason = digest::verdict(&records, &base, &producer, Some(&stamp())).expect("the lock entry of an imported package is an input");
    assert_eq!((reason.key, reason.paths), ("reasonInputs", vec!["~bun.lock#ajv".to_owned()]));
    digest::record(&records, &base, &producer, &stamp()).unwrap();
    edit("package.json", "\"ajv\":\"^8.0.0\"", "\"ajv\":\"^8.1.0\"");
    assert_eq!(digest::verdict(&records, &base, &producer, Some(&stamp())).map(|reason| reason.paths), Some(vec!["~package.json#ajv".to_owned()]));
    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_dir_all(&records);
}

#[test]
fn a_snapshot_rooted_closure_admits_dependencies_inside_the_snapshot_and_refuses_those_that_escape_it() {
    let live = scratch("live");
    let snapshot = scratch("snapshot");
    let manifest = |path: &Path, name: &str, dependency: &str| {
        std::fs::create_dir_all(path).unwrap();
        std::fs::write(path.join("Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\n\n[workspace]\n\n[dependencies]\n{dependency}\n")).unwrap();
    };
    manifest(&snapshot.join("inside"), "inside", "");
    manifest(&snapshot.join("host"), "host", &format!("inside = {{ path = \"{}\" }}", snapshot.join("inside").display()));
    manifest(&live.join("outside"), "outside", "");
    manifest(&snapshot.join("escaping"), "escaping", &format!("outside = {{ path = \"{}\" }}", live.join("outside").display()));
    assert_eq!(closure_directories(&snapshot, &["host".to_owned()]).unwrap(), BTreeSet::from(["host".to_owned(), "inside".to_owned()]));
    assert!(closure_directories(&live, &["outside".to_owned()]).is_ok());
    let refused = closure_directories(&snapshot, &["escaping".to_owned()]).unwrap_err();
    assert!(refused.en.contains("leaves the repository") && refused.de.contains("verlässt das Repository"), "{}", refused.en);
    let scope = Scope::Workspace;
    assert!(producers(&snapshot, &live.join("outside/Cargo.toml"), &[], &scope).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&live);
    let _ = std::fs::remove_dir_all(&snapshot);
}
