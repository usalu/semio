//! 🧪 Capture contract tests: the observer, the capacity settlement and the shared schemas.

use super::*;
use super::graph::{plan, read_graph, Compiler, Port, Request};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::collections::BTreeMap;

fn schema(name: &str) -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/🧬️schema/{name}", env!("CARGO_MANIFEST_DIR").trim_end_matches("/📦️packages/🦀️rust"))).expect("schema")).expect("json") }

#[test]
fn policy_subset_equals_the_full_schema() {
    let full = schema("capture.json");
    for name in ["PlanningLimits", "ObservationLimits", "Projection", "CapacityRefusal", "Messages", "Profile"] { assert_eq!(definition(name), &full["definitions"][name], "{name}"); }
}

#[test]
fn observer_collects_one_successful_invocation() {
    let mut observer = Observer::new();
    observer.line("{\"reason\":\"compiler-artifact\",\"filenames\":[\"/x/liba.rlib\"]}", true);
    observer.line("{\"reason\":\"build-finished\",\"success\":true}", true);
    let seen = observer.finish(0).expect("complete");
    assert_eq!((seen.units.len(), seen.build_scripts.len()), (1, 0));
}

#[test]
fn observer_refuses_a_failed_invocation() {
    let mut observer = Observer::new();
    observer.line("{\"reason\":\"build-finished\",\"success\":false}", true);
    assert!(observer.finish(101).is_err());
}

#[test]
fn diagnostic_projection_uses_shared_row_and_utf8_budgets() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/diagnostic-projection.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let limits = DiagnosticLimits { bytes: case["bytes"].as_u64().unwrap() as usize, rows: case["rows"].as_u64().unwrap() as usize };
        let mut projection = DiagnosticProjection::default();
        for row in case["input"].as_array().unwrap() {
            projection.observe(row[0].as_str().unwrap(), row[1].as_str(), row[2].as_str().unwrap(), limits);
        }
        let expected = case["expected"]["kept"].as_array().unwrap().iter().map(|index| case["input"][index.as_u64().unwrap() as usize][2].as_str().unwrap()).collect::<Vec<_>>();
        let observed = projection.rows.iter().map(|row| row.message.as_str()).collect::<Vec<_>>();
        assert_eq!(observed, expected, "{}", case["id"]);
        assert_eq!(json!([projection.errors, projection.warnings, projection.truncated]), json!([case["expected"]["errors"], case["expected"]["warnings"], case["expected"]["truncated"]]), "{}", case["id"]);
    }
}

#[test]
fn rendered_diagnostics_survive_projection_truncation() {
    let mut observer = Observer::new();
    let line = json!({"reason":"compiler-message","message":{"level":"error","message":"x".repeat(limit("maximumDiagnosticBytes") as usize),"rendered":"full diagnostic"}});
    assert_eq!(observer.line(&line.to_string(), true).as_deref(), Some("full diagnostic"));
    assert_eq!(observer.diagnostics(0), json!({"errors":1,"warnings":0,"refusedUnits":0,"rows":[],"truncated":true}));
}

#[test]
fn capacity_refusals_end_not_run() {
    let mut observer = CapacityObserver::default();
    observer.line("error: could not compile `a` (lib)");
    observer.line("process didn't exit successfully: `rustc` (exit status: 75)");
    assert_eq!(observer.settle(101, "check").0, 3);
    assert_eq!(CapacityObserver::default().settle(101, "check"), (101, None));
}

#[test]
fn attesting_command_appends_the_json_format_once() {
    let command: Vec<String> = ["check", "--", "-q"].map(String::from).to_vec();
    assert_eq!(attesting_command(&command, "json").unwrap(), ["check", "--message-format=json", "--", "-q"].map(String::from));
    assert!(attesting_command(&["check".into(), "--message-format=short".into()], "json").is_err());
}

fn graph_vectors() -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/🧪️tests/🧫️fixtures/🕸️graph.json", env!("CARGO_MANIFEST_DIR").trim_end_matches("/📦️packages/🦀️rust"))).expect("fixture")).expect("json") }

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut full = schema("capture.json");
    full["$ref"] = Value::String(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&full.to_string()).expect("schema")
}

#[test]
fn the_graph_of_every_unit_graph_equals_the_typescript_reader() {
    let vectors = graph_vectors();
    for (name, case) in vectors["cases"].as_object().unwrap() {
        let graph = read_graph(&case["units"], &vectors["metadata"], "/w").unwrap();
        assert_eq!(graph, case["graph"], "{name}");
    }
}

struct Stub { metadata: String, units: String, calls: std::sync::Mutex<Vec<Vec<String>>> }

impl Port for Stub {
    fn capture(&self, args: &[String]) -> Result<String, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        Ok(if args.contains(&"config".to_owned()) { "{}".into() } else if args[0] == "metadata" { self.metadata.clone() } else { self.units.clone() })
    }
    fn cfg(&self, _target: Option<&str>) -> Result<Vec<String>, String> { Ok(vec!["debug_assertions".into()]) }
    fn compiler(&self) -> Result<Compiler, String> { Ok(Compiler { program: "/bin/rustc".into(), digest: "d".repeat(64), host_triple: "aarch64-apple-darwin".into(), cargo_program: "/bin/cargo".into() }) }
    fn source_inputs(&self, _manifest: &str) -> Result<Vec<Value>, String> { Ok(Vec::new()) }
}

#[test]
fn a_planned_graph_is_complete_stable_and_valid_against_the_shared_schema() {
    let vectors = graph_vectors();
    let case = &vectors["cases"]["check"];
    let stub = Stub { metadata: vectors["metadata"].to_string(), units: case["units"].to_string(), calls: Default::default() };
    let args: Vec<String> = case["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
    let environment = BTreeMap::from([("PATH".to_owned(), "/bin".to_owned())]);
    let request = Request { workspace_root: "/w", args: &args, environment: &environment };
    let first = plan(&request, &stub).unwrap();
    assert_eq!(first.graph, plan(&request, &stub).unwrap().graph);
    let calls = stub.calls.lock().unwrap();
    let compile = calls.iter().find(|call| call.contains(&"--unit-graph".to_owned())).unwrap();
    assert_eq!(compile[..2], ["check".to_owned(), "-p".to_owned()]);
    assert!(compile.ends_with(&["--locked".to_owned(), "--offline".to_owned(), "--unit-graph".to_owned(), "-Zunstable-options".to_owned()]) || compile.contains(&"-Zunstable-options".to_owned()));
    assert!(validator("Graph").is_valid_json(&first.graph.to_string()));
    assert!(first.graph["units"].as_array().unwrap().iter().all(|unit| unit["compiler"]["hostTriple"] == "aarch64-apple-darwin" && unit["compilerFlags"].is_array()));
}

#[test]
fn the_result_follows_the_shared_schema() {
    let ok = result(&["check".to_owned()], 0, None, "none", Some((2, 1)), None, Observer::new().diagnostics(0), Some(("/x/r.json", &"a".repeat(64))), Some("/overlay"));
    assert!(validator("Result").is_valid_json(&ok.to_string()), "{ok}");
    assert_eq!(ok["sourceRoot"], "/overlay");
    let mut missing = ok.clone(); missing.as_object_mut().unwrap().remove("sourceRoot");
    assert!(!validator("Result").is_valid_json(&missing.to_string()));
    let refused = result(&["check".to_owned()], 3, None, "not-run", None, None, Observer::new().diagnostics(2), None, None);
    assert!(validator("Result").is_valid_json(&refused.to_string()));
    assert!(refused["sourceRoot"].is_null());
    assert!(!validator("Result").is_valid_json(&json!({"schema":"semio.cargo.capture/v1"}).to_string()));
}

#[test]
fn locale_order_matches_typescript_local_compare() {
    use graph::locale_cmp;
    use std::cmp::Ordering::{Greater, Less};
    for (left, right, expected) in [("a", "b", Less), ("a", "B", Less), ("A", "a", Greater), ("a_b", "a-b", Less), ("a-b", "a1", Less), ("a1", "aa", Less), ("b", "a1", Greater)] { assert_eq!(locale_cmp(left, right), expected, "{left} {right}"); }
}

fn memo_vectors() -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/🧪️tests/🧫️fixtures/🧠️memo.json", env!("CARGO_MANIFEST_DIR").trim_end_matches("/📦️packages/🦀️rust"))).expect("fixture")).expect("json") }

#[test]
fn memo_keys_equal_the_typescript_keys() {
    for row in memo_vectors().as_array().expect("rows") {
        let material = &row["material"];
        let words = |name: &str| -> Vec<String> { material[name].as_array().expect("list").iter().map(|word| word.as_str().expect("word").to_owned()).collect() };
        let environment: BTreeMap<String, String> = material["environment"].as_object().expect("environment").iter().map(|(name, value)| (name.clone(), value.as_str().expect("value").to_owned())).collect();
        let (prefix, args) = (words("prefix"), words("args"));
        let text = |name: &str| material[name].as_str().expect("text").to_owned();
        let (program, cwd, root, digest, compiler, cargo) = (text("program"), text("cwd"), text("workspaceRoot"), text("configurationDigest"), text("compiler"), text("cargo"));
        let key = memo::key(&memo::Material { program: &program, prefix: &prefix, args: &args, cwd: &cwd, workspace_root: &root, configuration_digest: &digest, compiler: &compiler, cargo: &cargo, environment: &environment });
        assert_eq!(key, row["key"].as_str().expect("key"));
    }
}

#[test]
fn memo_serves_a_plan_only_while_its_inputs_answer_the_same() {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let root = std::env::temp_dir().join(format!("semio-pm-{stamp}"));
    let package = root.join("a");
    std::fs::create_dir_all(package.join("src")).expect("package");
    std::fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = [\"a\"]\n").expect("workspace");
    std::fs::write(package.join("Cargo.toml"), "[package]\nname = \"a\"\n").expect("manifest");
    std::fs::write(package.join("src/lib.rs"), "").expect("source");
    let metadata = json!({"workspace_root": root.to_string_lossy(), "packages": [{"manifest_path": package.join("Cargo.toml").to_string_lossy(), "source": null}]});
    let graph = json!({"units": [1]});
    let directory = root.join("plans");
    let key = "0".repeat(64);
    memo::remember(&directory, &key, &graph, &metadata, std::time::SystemTime::now() + std::time::Duration::from_secs(60));
    assert_eq!(memo::recall(&directory, &key), Some((graph.clone(), metadata.clone())));
    assert_eq!(memo::recall(&directory, &"1".repeat(64)), None);
    std::fs::write(package.join("src/main.rs"), "fn main() {}").expect("new target");
    assert_eq!(memo::recall(&directory, &key), None);
    memo::remember(&directory, &key, &graph, &metadata, std::time::SystemTime::now());
    assert_eq!(memo::recall(&directory, &key), None);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn memo_refuses_a_workspace_that_expands_its_members_from_a_glob() {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let root = std::env::temp_dir().join(format!("semio-pg-{stamp}"));
    std::fs::create_dir_all(&root).expect("root");
    std::fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\n").expect("workspace");
    assert!(memo::questions(&json!({"workspace_root": root.to_string_lossy(), "packages": []})).is_none());
    let _ = std::fs::remove_dir_all(&root);
}
