use super::*;
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicU64;

static COUNT: AtomicU64 = AtomicU64::new(0);
fn here() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests") }
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("staleness-{name}-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn sha(text: &str) -> String { sha256_hex(text.as_bytes()) }
fn write(root: &Path, files: &Value) {
    for (path, text) in files.as_object().unwrap() {
        let Some(text) = text.as_str() else { continue };
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
}
fn strings(value: &Value) -> Vec<String> { value.as_array().map(|rows| rows.iter().map(|row| row.as_str().unwrap().to_string()).collect()).unwrap_or_default() }
fn entries_of(scenario: &Value) -> Vec<Entry> {
    scenario["entries"].as_array().unwrap().iter().map(|row| Entry {
        key: row["key"].as_str().unwrap().to_string(),
        stored_at: row["storedAt"].as_i64().unwrap(),
        refs: strings(&row["refs"]).iter().map(|blob| sha(blob)).collect(),
        declaration: row["declared"].as_bool().unwrap().then(|| {
            let mut sources: Vec<(String, String)> = row["sources"].as_object().unwrap().iter().filter_map(|(path, text)| text.as_str().map(|text| (path.clone(), sha(text)))).collect();
            sources.sort();
            Declaration {
                version: row["version"].as_u64().unwrap_or(2) as u32,
                kind: row["kind"].as_str().unwrap_or("rust-unit").to_string(),
                name: row["self"].as_str().map(sha),
                toolchain: sha(row["toolchain"].as_str().unwrap()),
                sources,
                externs: strings(&row["externs"]).iter().map(|blob| sha(blob)).collect(),
                units: strings(&row["units"]).iter().map(|name| sha(name)).collect(),
            }
        }),
    }).collect()
}
fn tombstones_of(scenario: &Value) -> HashMap<String, Cause> {
    scenario["retired"].as_array().unwrap().iter().map(|row| (sha(row["blob"].as_str().unwrap()), match row["path"].as_str() {
        Some(path) => Cause::Path { path: path.to_string(), sha256: sha(row["content"].as_str().unwrap()) },
        None => Cause::Toolchain { toolchain: sha(row["toolchain"].as_str().unwrap()) },
    })).collect()
}
fn judged(scenario: &Value) -> Value {
    let root = scratch("judge");
    write(&root, &scenario["tree"]);
    let tree = Tree::open(&root, None);
    let digest = |path: &str| tree.digest(path);
    let toolchains: Option<HashSet<String>> = scenario["toolchains"].as_array().map(|rows| rows.iter().map(|row| sha(row.as_str().unwrap())).collect());
    let retired = tombstones_of(scenario);
    let never = || false;
    let input = Input { now: scenario["now"].as_i64().unwrap(), grace_milliseconds: scenario["grace"].as_i64().unwrap(), unreached_grace_milliseconds: None, digest: &digest, toolchains: toolchains.as_ref(), roots: None, retired: &retired, cancelled: &never };
    let verdicts = judge(&entries_of(scenario), &input).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    Value::Object(verdicts.iter().map(|(key, verdict)| (key.clone(), Value::String(verdict.label()))).collect())
}
fn oracle(scenarios: &[Value]) -> Vec<Value> {
    let mut child = Command::new("python3").arg("-I").arg(here().join("🐍️oracle/🐍️.py")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("python3");
    child.stdin.take().unwrap().write_all(json!({"scenarios": scenarios}).to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}
fn fixtures() -> Vec<Value> { serde_json::from_slice::<Value>(&std::fs::read(here().join("🧫️fixtures/🔣️.json")).unwrap()).unwrap()["scenarios"].as_array().unwrap().clone() }

#[test]
fn the_verdicts_equal_the_expectation_of_every_scenario_of_the_shared_fixture() {
    for scenario in fixtures() { assert_eq!(judged(&scenario), scenario["expected"], "{}", scenario["name"]); }
}

#[test]
fn the_independent_python_model_reaches_the_same_verdicts_on_the_shared_fixture() {
    let scenarios = fixtures();
    for (model, scenario) in oracle(&scenarios).iter().zip(&scenarios) { assert_eq!(model, &scenario["expected"], "{}", scenario["name"]); }
}

fn random_scenario(seed: u64) -> Value {
    let mut state = seed;
    let mut next = move || { state = (state.wrapping_mul(1664525).wrapping_add(1013904223)) & 0xffff_ffff; state as f64 / 4294967296.0 };
    let files: Vec<String> = (0..8).map(|index| format!("f{index}.rs")).collect();
    let kinds = ["rust-unit", "rust-unit", "build-script-run", "stage-output", "graph"];
    let (now, grace) = (10_000_000i64, 600_000i64);
    let mut entries: Vec<Value> = Vec::new();
    for index in 0..40 {
        let declared = next() < 0.85;
        let count = if next() < 0.4 { 0 } else { 1 + (next() * 3.0) as usize };
        let mut sources = serde_json::Map::new();
        for _ in 0..count { sources.insert(files[(next() * 8.0) as usize].clone(), json!(format!("v{}", (next() * 2.0) as usize))); }
        let stored = if next() < 0.15 { now - (next() * grace as f64) as i64 } else { 0 };
        let mut refs = vec![format!("blob:k{index}")];
        if next() < 0.2 { refs.push(format!("blob:shared{}", (next() * 3.0) as usize)); }
        let mut row = json!({"key": format!("k{index}"), "storedAt": stored, "refs": refs, "declared": declared});
        if declared {
            let kind = kinds[(next() * 5.0) as usize];
            let toolchain = if next() < 0.9 { "t1" } else { "t2" };
            let externs: Vec<String> = if index == 0 { vec![] } else { (0..(next() * 3.0) as usize).map(|_| if next() < 0.1 { "blob:gone".to_string() } else { format!("blob:k{}", (next() * index as f64) as usize) }).collect() };
            let units: Vec<String> = if index == 0 || next() < 0.6 { vec![] } else { vec![format!("self:k{}", (next() * index as f64) as usize)] };
            row.as_object_mut().unwrap().extend([("kind".to_string(), json!(kind)), ("toolchain".to_string(), json!(toolchain)), ("sources".to_string(), Value::Object(sources)), ("externs".to_string(), json!(externs)), ("self".to_string(), json!(format!("self:k{index}"))), ("units".to_string(), json!(units))]);
        }
        entries.push(row);
    }
    let mut tree = serde_json::Map::<String, Value>::new();
    for path in &files { if next() >= 0.1 { tree.insert(path.clone(), json!(format!("v{}", (next() * 2.0) as usize))); } }
    let toolchains = if next() < 0.5 { Value::Null } else { json!(["t1"]) };
    let retired = if next() < 0.5 { json!([]) } else { json!([{"blob": "blob:gone", "path": files[(next() * 8.0) as usize], "content": "v0"}]) };
    json!({"name": format!("seed {seed}"), "now": now, "grace": grace, "toolchains": toolchains, "retired": retired, "tree": tree, "entries": entries})
}

#[test]
fn two_hundred_seeded_scenarios_reach_the_verdicts_of_the_independent_python_model() {
    let scenarios: Vec<Value> = (0..200).map(|index| random_scenario(20261204 + index)).collect();
    for (model, scenario) in oracle(&scenarios).iter().zip(&scenarios) { assert_eq!(&judged(scenario), model, "{}", scenario["name"]); }
}

#[test]
fn a_cancelled_judgement_answers_cancelled_and_a_verdict_serializes_with_its_cause() {
    let scenario = &fixtures()[1];
    let root = scratch("cancel");
    write(&root, &scenario["tree"]);
    let tree = Tree::open(&root, None);
    let digest = |path: &str| tree.digest(path);
    let retired = tombstones_of(scenario);
    let always = || true;
    let input = Input { now: 1, grace_milliseconds: 1, unreached_grace_milliseconds: None, digest: &digest, toolchains: None, roots: None, retired: &retired, cancelled: &always };
    assert_eq!(judge(&entries_of(scenario), &input).unwrap_err(), Cancelled);
    let never = || false;
    let verdicts = judge(&entries_of(scenario), &Input { cancelled: &never, now: scenario["now"].as_i64().unwrap(), grace_milliseconds: scenario["grace"].as_i64().unwrap(), ..input }).unwrap();
    let edited = verdicts.iter().find(|(_, verdict)| verdict.state == State::Stale && verdict.reason == Some(Reason::Edited)).expect("one entry is edited");
    let value = serde_json::to_value(&edited.1).unwrap();
    assert_eq!(value["state"], "stale");
    assert_eq!(value["reason"], "edited");
    assert!(value["cause"]["path"].is_string() && value["cause"]["sha256"].is_string());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn tree_digests_equal_the_sha256_of_the_file_are_remembered_survive_a_restart_and_notice_an_edit() {
    let root = scratch("tree");
    let memo = scratch("memo").join("digests.jsonl");
    write(&root, &json!({"a/x.rs": "one", "b.rs": "two"}));
    let first = Tree::open(&root, Some(&memo));
    assert_eq!(first.digest("a/x.rs"), Some(sha("one")));
    assert_eq!(first.digest("b.rs"), Some(sha("two")));
    assert_eq!(first.digest("missing.rs"), None);
    assert_eq!(first.digest("a"), None);
    assert_eq!(first.digest("../escape"), None);
    assert_eq!(first.digest("/etc/hosts"), None);
    assert_eq!(first.hashed(), 2);
    first.digest("a/x.rs");
    assert_eq!(first.hashed(), 2, "a second ask costs a stat");
    first.flush().unwrap();
    let second = Tree::open(&root, Some(&memo));
    assert_eq!(second.digest("a/x.rs"), Some(sha("one")));
    assert_eq!(second.hashed(), 0, "the memory survived the restart");
    let file = root.join("a/x.rs");
    std::fs::write(&file, "changed").unwrap();
    std::fs::OpenOptions::new().write(true).open(&file).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
    assert_eq!(second.digest("a/x.rs"), Some(sha("changed")));
    assert_eq!(second.hashed(), 1);
}

#[test]
fn workspace_rows_keep_sources_below_the_workspace_drop_generated_roots_tokens_and_unreadable_files_and_sort() {
    let workspace = Path::new("/work/tree");
    let rows = workspace_rows(&[
        ("zeta/src/lib.rs".into(), Some(sha("z"))), ("/work/tree/alpha/src/lib.rs".into(), Some(sha("a"))), ("/work/tree/.cache/b/out/gen.rs".into(), Some(sha("g"))), ("target/debug/build/x/out/y.rs".into(), Some(sha("t"))),
        ("/home/u/.cargo/registry/src/serde/lib.rs".into(), Some(sha("s"))), ("@@semio-lane@@/x.rs".into(), Some(sha("l"))), ("broken/lib.rs".into(), None), ("zeta/src/lib.rs".into(), Some(sha("z"))),
    ], workspace, Some(workspace), &[".cache".to_string(), "target".to_string()]);
    assert_eq!(rows, vec![("alpha/src/lib.rs".to_string(), sha("a")), ("zeta/src/lib.rs".to_string(), sha("z"))]);
}

#[test]
fn the_publish_gate_refuses_a_declaration_whose_sources_differ_looks_again_so_a_lagging_replica_passes_and_refuses_a_foreign_toolchain() {
    let root = scratch("gate");
    write(&root, &json!({"c/lib.rs": "v2"}));
    let tree = Tree::open(&root, None);
    let digest = |path: &str| tree.digest(path);
    let declaration = |text: &str, source: &str| Declaration { version: 2, kind: "rust-unit".into(), toolchain: sha("t1"), sources: vec![(source.to_string(), sha(text))], ..Declaration::default() };
    let waits = std::cell::Cell::new(0);
    let wait = || waits.set(waits.get() + 1);
    assert_eq!(on_arrival(&declaration("v2", "c/lib.rs"), &digest, None, &wait), None);
    assert_eq!(waits.get(), 0);
    assert_eq!(on_arrival(&declaration("v1", "c/lib.rs"), &digest, None, &wait), Some((Reason::Edited, "c/lib.rs".into())));
    assert_eq!(waits.get(), 1);
    let lagging = || { std::fs::write(root.join("c/lib.rs"), "v1-replicated-late").unwrap(); std::fs::OpenOptions::new().write(true).open(root.join("c/lib.rs")).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(9)).unwrap(); };
    assert_eq!(on_arrival(&declaration("v1-replicated-late", "c/lib.rs"), &digest, None, &lagging), None, "the tree caught up during the recheck");
    assert_eq!(on_arrival(&declaration("x", "gone.rs"), &digest, None, &wait).map(|row| row.0), Some(Reason::Deleted));
    let foreign: HashSet<String> = [sha("t2")].into();
    assert_eq!(on_arrival(&declaration("v1-replicated-late", "c/lib.rs"), &digest, Some(&foreign), &wait).map(|row| row.0), Some(Reason::Toolchain));
}

#[test]
fn the_report_counts_states_and_reasons_and_keeps_the_first_examples() {
    let scenario = &fixtures()[1];
    let root = scratch("report");
    write(&root, &scenario["tree"]);
    let tree = Tree::open(&root, None);
    let digest = |path: &str| tree.digest(path);
    let retired = tombstones_of(scenario);
    let never = || false;
    let input = Input { now: scenario["now"].as_i64().unwrap(), grace_milliseconds: scenario["grace"].as_i64().unwrap(), unreached_grace_milliseconds: None, digest: &digest, toolchains: None, roots: None, retired: &retired, cancelled: &never };
    let verdicts = judge(&entries_of(scenario), &input).unwrap();
    let refused: BTreeMap<String, usize> = [("edited".to_string(), 2)].into();
    let sweep = report("observe", 99, &verdicts, 3, &refused, 2);
    assert_eq!(sweep.entries, verdicts.len());
    assert_eq!(sweep.declared + verdicts.iter().filter(|(_, verdict)| verdict.state == State::Undeclared).count(), verdicts.len());
    assert_eq!(sweep.stale.values().sum::<usize>(), verdicts.iter().filter(|(_, verdict)| verdict.state == State::Stale).count());
    assert_eq!((sweep.retired, sweep.swept_at, sweep.refused["edited"]), (3, 99, 2));
    assert_eq!(sweep.examples.len(), 2);
    assert_eq!(serde_json::to_value(&sweep).unwrap()["sweptAt"], 99);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn explicit_cut_roots_reach_only_their_transitive_producers_of_the_shared_vectors() {
    let cases: Value = serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🧪️tests/cut-roots.json")).unwrap();
    let edges = [("a", "b"), ("b", "c")];
    let entries: Vec<Entry> = ["a", "b", "c", "d"].iter().map(|key| Entry {
        key: key.to_string(),
        stored_at: 1,
        refs: Vec::new(),
        declaration: Some(Declaration { version: 2, kind: "rust-unit".to_string(), name: Some(sha(key)), toolchain: sha("tool"), sources: Vec::new(), externs: Vec::new(), units: edges.iter().filter(|(consumer, _)| consumer == key).map(|(_, producer)| sha(producer)).collect() }),
    }).collect();
    let root = scratch("cut-roots");
    let tree = Tree::open(&root, None);
    let digest = |path: &str| tree.digest(path);
    let (retired, never) = (HashMap::new(), || false);
    for case in cases.as_array().unwrap() {
        let roots: HashSet<String> = HashSet::from([case["root"].as_str().unwrap().to_string()]);
        let input = Input { now: 100, grace_milliseconds: 0, unreached_grace_milliseconds: None, digest: &digest, toolchains: None, roots: Some(&roots), retired: &retired, cancelled: &never };
        let mut live: Vec<String> = judge(&entries, &input).unwrap().into_iter().filter(|(_, verdict)| verdict.state == State::Live).map(|(key, _)| key).collect();
        live.sort();
        assert_eq!(live, strings(&case["expected"]), "{}", case["root"]);
    }
    let _ = std::fs::remove_dir_all(&root);
}
